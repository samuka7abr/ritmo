-- Ritmo · esquema SQLite sugerido
-- Proposta derivada do design. Ajuste livremente; as regras que ele precisa
-- respeitar estão em DESIGN.md §6 (principalmente: nutriente não informado
-- é AUSÊNCIA de linha, nunca zero).
--
-- Convenções: datas 'YYYY-MM-DD' (dia local do aparelho), horas 'HH:MM',
-- timestamps ISO-8601. Dias da semana em bitmask: dom=1, seg=2, ter=4,
-- qua=8, qui=16, sex=32, sáb=64 (todos = 127).

PRAGMA foreign_keys = ON;
PRAGMA journal_mode = WAL;

CREATE TABLE schema_version (version INTEGER NOT NULL);
INSERT INTO schema_version VALUES (1);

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
    goal_min         REAL,                          -- meta mínima: mantém a sequência
    goal_ideal       REAL,                          -- meta ideal: conta como "concluído"
    frequency        TEXT    NOT NULL DEFAULT 'daily' CHECK (frequency IN ('daily','weekly','monthly')),
    weekdays_mask    INTEGER NOT NULL DEFAULT 127,  -- usado em daily/weekly
    month_days       TEXT,                          -- '1,15' para monthly
    time_of_day      TEXT,                          -- 'HH:MM' ou NULL (sem horário)
    start_date       TEXT    NOT NULL,
    end_date         TEXT,                          -- opcional
    auto_complete    INTEGER NOT NULL DEFAULT 1,    -- subtarefas: concluir ao marcar todas
    status           TEXT    NOT NULL DEFAULT 'active' CHECK (status IN ('active','paused','archived')),
    status_changed_at TEXT,
    sort_order       INTEGER NOT NULL DEFAULT 0,
    created_at       TEXT    NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%S','now','localtime')),
    updated_at       TEXT    NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%S','now','localtime')),
    CHECK (goal_min IS NULL OR goal_ideal IS NULL OR goal_min <= goal_ideal)
);
CREATE INDEX habit_status ON habit(status, sort_order);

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
    enabled   INTEGER NOT NULL DEFAULT 1
);

-- ---------------------------------------------------------------- registros

-- Uma linha por hábito por dia em que houve qualquer interação.
-- Sem linha = nada registrado (pendente se hoje/futuro, não cumprido se passado e programado).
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
CREATE TABLE water_entry (
    id         INTEGER PRIMARY KEY,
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
INSERT INTO nutrient_def VALUES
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

CREATE TABLE saved_meal_nutrient (
    saved_meal_id INTEGER NOT NULL REFERENCES saved_meal(id) ON DELETE CASCADE,
    nutrient      TEXT    NOT NULL REFERENCES nutrient_def(key),
    amount        REAL    NOT NULL,
    PRIMARY KEY (saved_meal_id, nutrient)
);

CREATE TABLE meal (
    id            INTEGER PRIMARY KEY,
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
INSERT INTO setting VALUES
    ('theme','system'),               -- 'light' | 'dark' | 'system'
    ('unit.water','ml'),              -- 'ml' | 'oz'
    ('unit.energy','kcal'),           -- 'kcal' | 'kJ'
    ('unit.weight','kg'),             -- 'kg' | 'lb'
    ('time.format','24h'),
    ('week.first_day','0'),           -- 0 = domingo
    ('home.screen','dashboard'),
    ('notify.reminders','1'),
    ('notify.daily_summary','21:00'),
    ('notify.streak_risk','20:00'),
    ('notify.dnd','22:00-07:00'),
    ('feedback.haptics','1'),
    ('feedback.sounds','0'),
    ('confirm.uncheck','0');
