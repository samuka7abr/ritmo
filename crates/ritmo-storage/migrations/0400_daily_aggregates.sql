-- Ritmo · migration 0400 (agregados diários de Analytics)
--
-- Desenho: docs/arquitetura/performance.md ("Agregados diários") e
-- docs/dados/banco.md ("Agregados diários"). Duas tabelas de CACHE, só de dias
-- FECHADOS (antes de hoje):
--
--   day_aggregate        uma linha por data     heatmap, taxa, dias perfeitos, sequência,
--                                               recorde, evolução, melhores dias da semana
--   habit_day_aggregate  uma linha por hábito   taxa por hábito, metas quantitativas
--                        programado e data
--
-- Os agregados são derivados: podem ser apagados e reconstruídos a partir dos
-- registros sem perda, e nenhuma regra de estado mora aqui. Quem calcula e grava
-- é o caso de uso `ensure_aggregates` (ritmo-app), com o domínio em Rust. Hoje
-- nunca é gravado: é calculado ao vivo.
--
-- Invalidação por triggers, que SÓ APAGAM (nunca recalculam):
--   * mudou o registro de uma data (habit_log, subtask_log, water_entry, meal e
--     meal_nutrient) -> apaga as linhas daquela data;
--   * mudou o que define programação, metas ou estado (habit, habit_status_period,
--     subtask, nutrition_goal) -> apaga o cache inteiro.
-- Sem linha = ainda não calculado; o próximo acesso recalcula só o que falta.
--
-- Datas 'YYYY-MM-DD'. Sem PRAGMA (esta migration roda numa transação).

CREATE TABLE day_aggregate (
    date        TEXT    PRIMARY KEY,
    scheduled   INTEGER NOT NULL CHECK (scheduled >= 0),     -- |P(d)|: programados, sem os pulados
    done        INTEGER NOT NULL CHECK (done >= 0),          -- concluídos (meta ideal ou manual)
    min_reached INTEGER NOT NULL CHECK (min_reached >= 0),   -- meta mínima atingida (inclui os concluídos)
    perfect     INTEGER NOT NULL CHECK (perfect IN (0, 1)),  -- todos concluídos
    goals_met   INTEGER NOT NULL CHECK (goals_met IN (0, 1)),-- todos na meta mínima (conta para a sequência)
    neutral     INTEGER NOT NULL CHECK (neutral IN (0, 1)),  -- D8: nenhum hábito programado
    percent     REAL,                                        -- concluídos / programados * 100; NULL no dia neutro
    CHECK (done <= min_reached AND min_reached <= scheduled)
);

CREATE TABLE habit_day_aggregate (
    habit_id    INTEGER NOT NULL REFERENCES habit(id) ON DELETE CASCADE,
    date        TEXT    NOT NULL,
    state       TEXT    NOT NULL CHECK (state IN ('done', 'partial', 'missed', 'skipped')),
    min_reached INTEGER NOT NULL CHECK (min_reached IN (0, 1)),
    progress    REAL,                                        -- na unidade das metas; NULL = nenhum registro no dia
    goal_min    REAL,                                        -- metas efetivas do dia (alimentação: nutrition_goal, D5)
    goal_ideal  REAL,
    PRIMARY KEY (habit_id, date)
);
CREATE INDEX habit_day_aggregate_date ON habit_day_aggregate(date);

-- ------------------------------------------------ invalidação por data

-- habit_log
CREATE TRIGGER aggregate_habit_log_insert AFTER INSERT ON habit_log
BEGIN
    DELETE FROM day_aggregate WHERE date = NEW.date;
    DELETE FROM habit_day_aggregate WHERE date = NEW.date;
END;
CREATE TRIGGER aggregate_habit_log_update AFTER UPDATE ON habit_log
BEGIN
    DELETE FROM day_aggregate WHERE date IN (OLD.date, NEW.date);
    DELETE FROM habit_day_aggregate WHERE date IN (OLD.date, NEW.date);
END;
CREATE TRIGGER aggregate_habit_log_delete AFTER DELETE ON habit_log
BEGIN
    DELETE FROM day_aggregate WHERE date = OLD.date;
    DELETE FROM habit_day_aggregate WHERE date = OLD.date;
END;

-- subtask_log
CREATE TRIGGER aggregate_subtask_log_insert AFTER INSERT ON subtask_log
BEGIN
    DELETE FROM day_aggregate WHERE date = NEW.date;
    DELETE FROM habit_day_aggregate WHERE date = NEW.date;
END;
CREATE TRIGGER aggregate_subtask_log_update AFTER UPDATE ON subtask_log
BEGIN
    DELETE FROM day_aggregate WHERE date IN (OLD.date, NEW.date);
    DELETE FROM habit_day_aggregate WHERE date IN (OLD.date, NEW.date);
END;
CREATE TRIGGER aggregate_subtask_log_delete AFTER DELETE ON subtask_log
BEGIN
    DELETE FROM day_aggregate WHERE date = OLD.date;
    DELETE FROM habit_day_aggregate WHERE date = OLD.date;
END;

-- water_entry
CREATE TRIGGER aggregate_water_entry_insert AFTER INSERT ON water_entry
BEGIN
    DELETE FROM day_aggregate WHERE date = NEW.date;
    DELETE FROM habit_day_aggregate WHERE date = NEW.date;
END;
CREATE TRIGGER aggregate_water_entry_update AFTER UPDATE ON water_entry
BEGIN
    DELETE FROM day_aggregate WHERE date IN (OLD.date, NEW.date);
    DELETE FROM habit_day_aggregate WHERE date IN (OLD.date, NEW.date);
END;
CREATE TRIGGER aggregate_water_entry_delete AFTER DELETE ON water_entry
BEGIN
    DELETE FROM day_aggregate WHERE date = OLD.date;
    DELETE FROM habit_day_aggregate WHERE date = OLD.date;
END;

-- meal
CREATE TRIGGER aggregate_meal_insert AFTER INSERT ON meal
BEGIN
    DELETE FROM day_aggregate WHERE date = NEW.date;
    DELETE FROM habit_day_aggregate WHERE date = NEW.date;
END;
CREATE TRIGGER aggregate_meal_update AFTER UPDATE ON meal
BEGIN
    DELETE FROM day_aggregate WHERE date IN (OLD.date, NEW.date);
    DELETE FROM habit_day_aggregate WHERE date IN (OLD.date, NEW.date);
END;
CREATE TRIGGER aggregate_meal_delete AFTER DELETE ON meal
BEGIN
    DELETE FROM day_aggregate WHERE date = OLD.date;
    DELETE FROM habit_day_aggregate WHERE date = OLD.date;
END;

-- meal_nutrient: a data é a da refeição. Quando a refeição inteira some, o
-- trigger de `meal` acima já apagou a data (a subconsulta aqui devolve NULL).
CREATE TRIGGER aggregate_meal_nutrient_insert AFTER INSERT ON meal_nutrient
BEGIN
    DELETE FROM day_aggregate WHERE date = (SELECT date FROM meal WHERE id = NEW.meal_id);
    DELETE FROM habit_day_aggregate WHERE date = (SELECT date FROM meal WHERE id = NEW.meal_id);
END;
CREATE TRIGGER aggregate_meal_nutrient_update AFTER UPDATE ON meal_nutrient
BEGIN
    DELETE FROM day_aggregate
     WHERE date IN (SELECT date FROM meal WHERE id IN (OLD.meal_id, NEW.meal_id));
    DELETE FROM habit_day_aggregate
     WHERE date IN (SELECT date FROM meal WHERE id IN (OLD.meal_id, NEW.meal_id));
END;
CREATE TRIGGER aggregate_meal_nutrient_delete AFTER DELETE ON meal_nutrient
BEGIN
    DELETE FROM day_aggregate WHERE date = (SELECT date FROM meal WHERE id = OLD.meal_id);
    DELETE FROM habit_day_aggregate WHERE date = (SELECT date FROM meal WHERE id = OLD.meal_id);
END;

-- ------------------------------------------------ invalidação total

-- habit: só as colunas que entram na programação, nas metas ou no estado. Nome,
-- ícone, cor, horário, passo e ordem não invalidam.
CREATE TRIGGER aggregate_habit_insert AFTER INSERT ON habit
BEGIN
    DELETE FROM day_aggregate;
    DELETE FROM habit_day_aggregate;
END;
CREATE TRIGGER aggregate_habit_update AFTER UPDATE ON habit
WHEN OLD.kind          IS NOT NEW.kind
  OR OLD.tracking      IS NOT NEW.tracking
  OR OLD.goal_min      IS NOT NEW.goal_min
  OR OLD.goal_ideal    IS NOT NEW.goal_ideal
  OR OLD.frequency     IS NOT NEW.frequency
  OR OLD.weekdays_mask IS NOT NEW.weekdays_mask
  OR OLD.month_days    IS NOT NEW.month_days
  OR OLD.start_date    IS NOT NEW.start_date
  OR OLD.end_date      IS NOT NEW.end_date
  OR OLD.auto_complete IS NOT NEW.auto_complete
  OR OLD.status        IS NOT NEW.status
BEGIN
    DELETE FROM day_aggregate;
    DELETE FROM habit_day_aggregate;
END;
CREATE TRIGGER aggregate_habit_delete AFTER DELETE ON habit
BEGIN
    DELETE FROM day_aggregate;
    DELETE FROM habit_day_aggregate;
END;

-- habit_status_period (D1)
CREATE TRIGGER aggregate_habit_status_period_insert AFTER INSERT ON habit_status_period
BEGIN
    DELETE FROM day_aggregate;
    DELETE FROM habit_day_aggregate;
END;
CREATE TRIGGER aggregate_habit_status_period_update AFTER UPDATE ON habit_status_period
BEGIN
    DELETE FROM day_aggregate;
    DELETE FROM habit_day_aggregate;
END;
CREATE TRIGGER aggregate_habit_status_period_delete AFTER DELETE ON habit_status_period
BEGIN
    DELETE FROM day_aggregate;
    DELETE FROM habit_day_aggregate;
END;

-- subtask: o total de subtarefas define a meta do hábito de treino.
CREATE TRIGGER aggregate_subtask_insert AFTER INSERT ON subtask
BEGIN
    DELETE FROM day_aggregate;
    DELETE FROM habit_day_aggregate;
END;
CREATE TRIGGER aggregate_subtask_update AFTER UPDATE ON subtask
BEGIN
    DELETE FROM day_aggregate;
    DELETE FROM habit_day_aggregate;
END;
CREATE TRIGGER aggregate_subtask_delete AFTER DELETE ON subtask
BEGIN
    DELETE FROM day_aggregate;
    DELETE FROM habit_day_aggregate;
END;

-- nutrition_goal: a meta de kcal define o estado do hábito de alimentação (D5).
CREATE TRIGGER aggregate_nutrition_goal_insert AFTER INSERT ON nutrition_goal
BEGIN
    DELETE FROM day_aggregate;
    DELETE FROM habit_day_aggregate;
END;
CREATE TRIGGER aggregate_nutrition_goal_update AFTER UPDATE ON nutrition_goal
BEGIN
    DELETE FROM day_aggregate;
    DELETE FROM habit_day_aggregate;
END;
CREATE TRIGGER aggregate_nutrition_goal_delete AFTER DELETE ON nutrition_goal
BEGIN
    DELETE FROM day_aggregate;
    DELETE FROM habit_day_aggregate;
END;
