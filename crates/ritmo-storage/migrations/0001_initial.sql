-- Ritmo · migration 0001 (esquema inicial)
--
-- Base: docs/ritmo-design-handoff/sql/schema.sql, com as mudanças de
-- docs/dados/banco.md ("Mudanças da migration 0001 sobre o schema.sql"):
--   D9  sem schema_version (a versão fica em PRAGMA user_version)
--   D1  habit_status_period + índice único do período aberto
--   D4  índices únicos parciais water/food; habit_id NOT NULL CASCADE em
--       water_entry e meal
--   D7  reminder por intervalo; novas chaves em setting
--   #7  CHECK (amount >= 0) em saved_meal_nutrient
--
-- Sem PRAGMA: foreign_keys e journal_mode são configuração de conexão e
-- ficam em db.rs. Esta migration roda numa transação.
--
-- Convenções: datas 'YYYY-MM-DD' (dia local do aparelho), horas 'HH:MM',
-- timestamps ISO-8601 local sem fuso. Dias da semana em bitmask: dom=1,
-- seg=2, ter=4, qua=8, qui=16, sex=32, sáb=64 (todos = 127).
-- O código sempre informa os timestamps a partir do relógio injetado; os
-- DEFAULT são só rede de segurança.

-- ---------------------------------------------------------------- hábitos

CREATE TABLE habit (
    id               INTEGER PRIMARY KEY,
    name             TEXT    NOT NULL,
    description      TEXT,
    kind             TEXT    NOT NULL CHECK (kind IN ('generic','workout','food','water','reading','study','sleep')),
    category         TEXT    NOT NULL CHECK (category IN ('generic','workout','food','water','reading','study','sleep')),
    icon             TEXT    NOT NULL,              -- nome do arquivo em assets/icons, sem .svg
    color_index      INTEGER NOT NULL DEFAULT 0,    -- índice em tokens.color.habit-color-picker
    tracking         TEXT    NOT NULL CHECK (tracking IN ('checkbox','subtasks','counter','duration','quantity')),
    unit             TEXT,                          -- 'min', 'páginas', 'ml', 'kcal', 'vezes'... NULL para checkbox/subtasks
    step_value       REAL,                          -- incremento padrão de um toque (contador/quantidade)
    goal_min         REAL,                          -- meta mínima: mantém a sequência. NULL = goal_ideal (D3). Sempre NULL em kind = 'food' (D5)
    goal_ideal       REAL,                          -- meta ideal: conta como "concluído". Sempre NULL em kind = 'food' (D5)
    frequency        TEXT    NOT NULL DEFAULT 'daily' CHECK (frequency IN ('daily','weekly','monthly')),
    weekdays_mask    INTEGER NOT NULL DEFAULT 127,  -- usado em daily/weekly
    month_days       TEXT,                          -- '1,15' para monthly
    time_of_day      TEXT,                          -- 'HH:MM' ou NULL (sem horário)
    start_date       TEXT    NOT NULL,
    end_date         TEXT,                          -- opcional
    auto_complete    INTEGER NOT NULL DEFAULT 1,    -- subtarefas: concluir ao marcar todas
    status           TEXT    NOT NULL DEFAULT 'active' CHECK (status IN ('active','paused','archived')), -- cache do período aberto (D1)
    status_changed_at TEXT,
    sort_order       INTEGER NOT NULL DEFAULT 0,
    created_at       TEXT    NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%S','now','localtime')),
    updated_at       TEXT    NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%S','now','localtime')),
    CHECK (goal_min IS NULL OR goal_ideal IS NULL OR goal_min <= goal_ideal)
);
CREATE INDEX habit_status ON habit(status, sort_order);

-- D4: no máximo um hábito 'water' e um 'food' (pausado e arquivado contam).
CREATE UNIQUE INDEX habit_one_water ON habit(kind) WHERE kind = 'water';
CREATE UNIQUE INDEX habit_one_food  ON habit(kind) WHERE kind = 'food';

-- D1: histórico de status. to_date NULL = período aberto.
CREATE TABLE habit_status_period (
    id        INTEGER PRIMARY KEY,
    habit_id  INTEGER NOT NULL REFERENCES habit(id) ON DELETE CASCADE,
    status    TEXT    NOT NULL CHECK (status IN ('active','paused','archived')),
    from_date TEXT    NOT NULL,
    to_date   TEXT                                  -- NULL = período aberto
);
CREATE UNIQUE INDEX habit_status_period_open ON habit_status_period(habit_id) WHERE to_date IS NULL;

CREATE TABLE subtask (
    id        INTEGER PRIMARY KEY,
    habit_id  INTEGER NOT NULL REFERENCES habit(id) ON DELETE CASCADE,
    position  INTEGER NOT NULL,
    name      TEXT    NOT NULL,
    detail    TEXT                                  -- ex.: '4 séries × 10 · 60 kg'
);
CREATE INDEX subtask_habit ON subtask(habit_id, position);

-- "Este hábito só fica disponível depois que <depends_on> for concluído no dia."
CREATE TABLE habit_dependency (
    habit_id      INTEGER NOT NULL REFERENCES habit(id) ON DELETE CASCADE,
    depends_on_id INTEGER NOT NULL REFERENCES habit(id) ON DELETE CASCADE,
    PRIMARY KEY (habit_id, depends_on_id),
    CHECK (habit_id <> depends_on_id)
);

CREATE TABLE reminder (
    id        INTEGER PRIMARY KEY,
    habit_id  INTEGER NOT NULL REFERENCES habit(id) ON DELETE CASCADE,
    time      TEXT    NOT NULL,                     -- 'HH:MM'
    only_if_pending INTEGER NOT NULL DEFAULT 0,     -- dispara só se o hábito ainda estiver pendente
    enabled   INTEGER NOT NULL DEFAULT 1,
    interval_minutes INTEGER,                       -- D7: NULL = horário único (time)
    window_start     TEXT,                          -- D7: 'HH:MM', janela do lembrete por intervalo
    window_end       TEXT                           -- D7: 'HH:MM'
);

-- ---------------------------------------------------------------- registros

-- Uma linha por hábito por dia em que houve qualquer interação.
-- Sem linha = nada registrado (pendente se hoje/futuro, não cumprido se passado e programado).
-- Checkbox marcado = value 1; desmarcar apaga a linha (D6).
CREATE TABLE habit_log (
    habit_id     INTEGER NOT NULL REFERENCES habit(id) ON DELETE CASCADE,
    date         TEXT    NOT NULL,
    value        REAL,                              -- contador/duração/quantidade acumulados no dia
    manual_done  INTEGER,                           -- NULL = sem override; 1 = concluído manualmente; 0 = desmarcado manualmente
    skipped      INTEGER NOT NULL DEFAULT 0,        -- "Pular hoje": não conta como não cumprido nem quebra a sequência
    note         TEXT,
    updated_at   TEXT    NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%S','now','localtime')),
    PRIMARY KEY (habit_id, date)
);
CREATE INDEX habit_log_date ON habit_log(date);

CREATE TABLE subtask_log (
    subtask_id INTEGER NOT NULL REFERENCES subtask(id) ON DELETE CASCADE,
    date       TEXT    NOT NULL,
    done_at    TEXT    NOT NULL,
    PRIMARY KEY (subtask_id, date)
);

-- Hidratação: cada toque é uma linha. Desfazer = DELETE da linha.
-- habit_id aponta o hábito 'water' (a Aplicação garante o kind; D4).
CREATE TABLE water_entry (
    id         INTEGER PRIMARY KEY,
    habit_id   INTEGER NOT NULL REFERENCES habit(id) ON DELETE CASCADE,
    date       TEXT    NOT NULL,
    time       TEXT    NOT NULL,
    ml         INTEGER NOT NULL CHECK (ml > 0),
    created_at TEXT    NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%S','now','localtime'))
);
CREATE INDEX water_entry_date ON water_entry(date);

-- ---------------------------------------------------------------- alimentação

CREATE TABLE nutrient_def (
    key        TEXT PRIMARY KEY,                    -- 'kcal','protein','carbs','fat','fiber','sodium','sugar'...
    label      TEXT NOT NULL,
    unit       TEXT NOT NULL,                       -- 'kcal','g','mg'
    sort_order INTEGER NOT NULL,
    builtin    INTEGER NOT NULL DEFAULT 0
);
INSERT OR IGNORE INTO nutrient_def (key, label, unit, sort_order, builtin) VALUES
    ('kcal','Calorias','kcal',0,1),
    ('protein','Proteínas','g',1,1),
    ('carbs','Carboidratos','g',2,1),
    ('fat','Gorduras','g',3,1),
    ('fiber','Fibras','g',4,1),
    ('sodium','Sódio','mg',5,0),
    ('sugar','Açúcar','g',6,0);

CREATE TABLE saved_meal (
    id    INTEGER PRIMARY KEY,
    name  TEXT NOT NULL,
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%S','now','localtime'))
);

-- REGRA: só existe linha para nutriente informado (nunca amount = 0 para "vazio").
CREATE TABLE saved_meal_nutrient (
    saved_meal_id INTEGER NOT NULL REFERENCES saved_meal(id) ON DELETE CASCADE,
    nutrient      TEXT    NOT NULL REFERENCES nutrient_def(key),
    amount        REAL    NOT NULL CHECK (amount >= 0),
    PRIMARY KEY (saved_meal_id, nutrient)
);

-- habit_id aponta o hábito 'food' (a Aplicação garante o kind; D4).
CREATE TABLE meal (
    id            INTEGER PRIMARY KEY,
    habit_id      INTEGER NOT NULL REFERENCES habit(id) ON DELETE CASCADE,
    date          TEXT NOT NULL,
    time          TEXT NOT NULL,
    name          TEXT NOT NULL,
    description   TEXT,
    saved_meal_id INTEGER REFERENCES saved_meal(id) ON DELETE SET NULL,
    created_at    TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%S','now','localtime'))
);
CREATE INDEX meal_date ON meal(date);

-- REGRA: só existe linha para nutriente informado. Nunca inserir amount = 0
-- para representar "não informado". Zero explícito digitado pelo usuário é válido.
CREATE TABLE meal_nutrient (
    meal_id  INTEGER NOT NULL REFERENCES meal(id) ON DELETE CASCADE,
    nutrient TEXT    NOT NULL REFERENCES nutrient_def(key),
    amount   REAL    NOT NULL CHECK (amount >= 0),
    PRIMARY KEY (meal_id, nutrient)
);

-- Fonte única da meta de kcal e de macros (D5).
CREATE TABLE nutrition_goal (
    nutrient     TEXT PRIMARY KEY REFERENCES nutrient_def(key),
    daily_target REAL NOT NULL
);

-- Totais do dia por nutriente + em quantas refeições ele foi informado.
CREATE VIEW v_daily_nutrient AS
SELECT m.date,
       n.nutrient,
       SUM(n.amount)            AS total,
       COUNT(*)                 AS meals_with_value,
       (SELECT COUNT(*) FROM meal m2 WHERE m2.date = m.date) AS meals_in_day
FROM meal m
JOIN meal_nutrient n ON n.meal_id = m.id
GROUP BY m.date, n.nutrient;

-- Média diária por nutriente considerando SÓ os dias em que ele foi informado.
-- (AVG ignora dias sem linha, que é o comportamento desejado.)
-- SELECT nutrient, AVG(total), COUNT(*) AS days_with_value
-- FROM v_daily_nutrient WHERE date BETWEEN ? AND ? GROUP BY nutrient;

CREATE VIEW v_daily_water AS
SELECT date, SUM(ml) AS total_ml, COUNT(*) AS entries
FROM water_entry GROUP BY date;

-- ---------------------------------------------------------------- outros

-- Template = snapshot de um ou mais hábitos (configuração + subtarefas), em JSON.
-- Sem templates embutidos na 0001: o formato do payload está pendente (banco.md, pendência 8).
CREATE TABLE template (
    id          INTEGER PRIMARY KEY,
    name        TEXT NOT NULL,
    description TEXT,
    payload     TEXT NOT NULL,                      -- JSON
    builtin     INTEGER NOT NULL DEFAULT 0,
    created_at  TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%S','now','localtime'))
);

CREATE TABLE setting (
    key   TEXT PRIMARY KEY,
    value TEXT NOT NULL
);
-- backup.last_at e ui.day_complete_shown_on não têm padrão: sem linha = nunca.
INSERT OR IGNORE INTO setting (key, value) VALUES
    ('theme','system'),                    -- 'light' | 'dark' | 'system'
    ('unit.water','ml'),                   -- 'ml' | 'oz'
    ('unit.energy','kcal'),                -- 'kcal' | 'kJ'
    ('unit.weight','kg'),                  -- 'kg' | 'lb'
    ('time.format','24h'),
    ('week.first_day','0'),                -- 0 = domingo
    ('home.screen','dashboard'),
    ('notify.reminders','1'),
    ('notify.daily_summary','21:00'),
    ('notify.streak_risk','20:00'),
    ('notify.dnd','22:00-07:00'),
    ('notify.daily_summary.enabled','1'),  -- D7
    ('notify.streak_risk.enabled','1'),    -- D7
    ('notify.dnd.enabled','1'),            -- D7
    ('feedback.haptics','1'),
    ('feedback.sounds','0'),
    ('confirm.uncheck','0');
