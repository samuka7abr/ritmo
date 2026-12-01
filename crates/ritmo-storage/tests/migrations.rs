//! Migrations do zero e invariantes do esquema (docs/dados/banco.md), contra SQLite em memória.
//! Os testes de arquivo usam um banco temporário próprio, apagado no fim.

use std::path::{Path, PathBuf};

use ritmo_storage::{Connection, SCHEMA_VERSION, StorageError, db, open, open_in_memory};
use rusqlite::{ErrorCode, types::FromSql};

fn memory() -> Connection {
    open_in_memory().expect("banco em memória deve migrar")
}

fn scalar<T: FromSql>(conn: &Connection, sql: &str) -> T {
    conn.query_row(sql, [], |row| row.get(0))
        .unwrap_or_else(|err| panic!("consulta falhou ({err}): {sql}"))
}

fn count(conn: &Connection, sql: &str) -> i64 {
    scalar(conn, sql)
}

fn exec(conn: &Connection, sql: &str) {
    conn.execute_batch(sql)
        .unwrap_or_else(|err| panic!("comando falhou ({err}): {sql}"));
}

fn column(conn: &Connection, sql: &str) -> Vec<String> {
    let mut stmt = conn.prepare(sql).expect("consulta válida");
    stmt.query_map([], |row| row.get::<_, String>(0))
        .expect("consulta executa")
        .collect::<Result<_, _>>()
        .expect("linhas legíveis")
}

/// O comando deve ser recusado por restrição (CHECK, UNIQUE, NOT NULL, chave estrangeira).
fn assert_rejected(conn: &Connection, sql: &str) {
    let err = conn
        .execute_batch(sql)
        .expect_err(&format!("deveria ser recusado: {sql}"));
    assert!(
        matches!(
            &err,
            rusqlite::Error::SqliteFailure(failure, _)
                if failure.code == ErrorCode::ConstraintViolation
        ),
        "esperava violação de restrição, veio {err}: {sql}"
    );
}

fn insert_habit(conn: &Connection, id: i64, kind: &str) {
    exec(
        conn,
        &format!(
            "INSERT INTO habit (id, name, kind, category, icon, tracking, start_date) \
             VALUES ({id}, 'Hábito {id}', '{kind}', '{kind}', 'cat-{kind}', 'checkbox', '2026-11-30')"
        ),
    );
}

/// Banco de arquivo temporário (sem crate extra): remove o arquivo e os auxiliares do WAL.
struct TempDb(PathBuf);

impl TempDb {
    fn new(name: &str) -> Self {
        let path =
            std::env::temp_dir().join(format!("ritmo-storage-{}-{name}.db", std::process::id()));
        let db = TempDb(path);
        db.remove();
        db
    }

    fn path(&self) -> &Path {
        &self.0
    }

    fn remove(&self) {
        for suffix in ["", "-wal", "-shm", "-journal"] {
            let mut file = self.0.clone().into_os_string();
            file.push(suffix);
            let _ = std::fs::remove_file(file);
        }
    }
}

impl Drop for TempDb {
    fn drop(&mut self) {
        self.remove();
    }
}

// ------------------------------------------------------------------ migrations e abertura

#[test]
fn migrations_from_scratch_set_user_version_to_the_number_of_migrations() {
    let conn = memory();
    assert_eq!(SCHEMA_VERSION, 2, "0001 (esquema) e 0400 (agregados)");
    assert_eq!(db::schema_version(&conn).unwrap(), SCHEMA_VERSION);
    assert_eq!(
        count(&conn, "PRAGMA user_version"),
        i64::from(SCHEMA_VERSION)
    );
}

#[test]
fn schema_has_exactly_the_expected_tables_views_and_indexes() {
    let conn = memory();
    let names = |kind: &str| {
        column(
            &conn,
            &format!(
                "SELECT name FROM sqlite_master WHERE type = '{kind}' \
                 AND name NOT LIKE 'sqlite_%' ORDER BY name"
            ),
        )
    };
    assert_eq!(
        names("table"),
        [
            "day_aggregate",
            "habit",
            "habit_day_aggregate",
            "habit_dependency",
            "habit_log",
            "habit_status_period",
            "meal",
            "meal_nutrient",
            "nutrient_def",
            "nutrition_goal",
            "reminder",
            "saved_meal",
            "saved_meal_nutrient",
            "setting",
            "subtask",
            "subtask_log",
            "template",
            "water_entry",
        ],
        "sem schema_version: a versão fica em PRAGMA user_version"
    );
    assert_eq!(names("view"), ["v_daily_nutrient", "v_daily_water"]);
    assert_eq!(
        names("index"),
        [
            "habit_day_aggregate_date",
            "habit_log_date",
            "habit_one_food",
            "habit_one_water",
            "habit_status",
            "habit_status_period_open",
            "meal_date",
            "subtask_habit",
            "water_entry_date",
        ]
    );
}

#[test]
fn foreign_keys_are_on_in_memory_and_file_connections() {
    let memory = memory();
    assert_eq!(count(&memory, "PRAGMA foreign_keys"), 1);

    let file = TempDb::new("fk");
    let conn = open(file.path()).expect("banco em arquivo deve abrir");
    assert_eq!(count(&conn, "PRAGMA foreign_keys"), 1);
}

#[test]
fn file_database_uses_wal_and_reopens_without_losing_data() {
    let file = TempDb::new("wal");
    {
        let conn = open(file.path()).expect("primeira abertura");
        let mode: String = scalar(&conn, "PRAGMA journal_mode");
        assert_eq!(mode, "wal");
        insert_habit(&conn, 1, "generic");
    }
    let conn = open(file.path()).expect("reabertura aplica só o que falta");
    assert_eq!(db::schema_version(&conn).unwrap(), SCHEMA_VERSION);
    assert_eq!(count(&conn, "SELECT COUNT(*) FROM habit"), 1);
    assert_eq!(count(&conn, "SELECT COUNT(*) FROM setting"), 17);
}

#[test]
fn newer_database_is_refused_and_left_untouched() {
    let file = TempDb::new("newer");
    {
        let raw = Connection::open(file.path()).unwrap();
        raw.execute_batch("PRAGMA user_version = 99; CREATE TABLE futuro (x INTEGER);")
            .unwrap();
    }

    let err = open(file.path()).expect_err("versão maior deve ser recusada");
    assert!(
        matches!(
            err,
            StorageError::SchemaTooNew {
                found: 99,
                supported: SCHEMA_VERSION
            }
        ),
        "veio {err:?}"
    );

    let raw = Connection::open(file.path()).unwrap();
    assert_eq!(count(&raw, "PRAGMA user_version"), 99);
    assert_eq!(
        column(
            &raw,
            "SELECT name FROM sqlite_master WHERE name NOT LIKE 'sqlite_%'"
        ),
        ["futuro"],
        "nenhuma migration pode ter rodado"
    );
    let mode: String = scalar(&raw, "PRAGMA journal_mode");
    assert_eq!(
        mode, "delete",
        "recusar não pode nem trocar o arquivo para WAL"
    );
}

#[test]
fn migrate_refuses_a_newer_version_on_an_open_connection() {
    let mut conn = Connection::open_in_memory().unwrap();
    conn.execute_batch("PRAGMA user_version = 5").unwrap();
    let err = db::migrate(&mut conn).expect_err("versão maior deve ser recusada");
    assert!(
        matches!(
            err,
            StorageError::SchemaTooNew {
                found: 5,
                supported: SCHEMA_VERSION
            }
        ),
        "veio {err:?}"
    );
    assert_eq!(count(&conn, "SELECT COUNT(*) FROM sqlite_master"), 0);
}

#[test]
fn migrate_upgrades_a_database_without_migrations() {
    let mut conn = Connection::open_in_memory().unwrap();
    db::enable_foreign_keys(&conn).unwrap();
    assert_eq!(db::schema_version(&conn).unwrap(), 0);
    db::migrate(&mut conn).unwrap();
    assert_eq!(db::schema_version(&conn).unwrap(), SCHEMA_VERSION);
    assert_eq!(count(&conn, "SELECT COUNT(*) FROM setting"), 17);
}

// ------------------------------------------------------------------ dados padrão

#[test]
fn default_settings_come_from_the_migration() {
    let conn = memory();
    assert_eq!(count(&conn, "SELECT COUNT(*) FROM setting"), 17);
    let value = |key: &str| -> String {
        scalar(
            &conn,
            &format!("SELECT value FROM setting WHERE key = '{key}'"),
        )
    };
    assert_eq!(value("theme"), "system");
    assert_eq!(value("unit.water"), "ml");
    assert_eq!(value("unit.energy"), "kcal");
    assert_eq!(value("unit.weight"), "kg");
    assert_eq!(value("time.format"), "24h");
    assert_eq!(value("week.first_day"), "0");
    assert_eq!(value("home.screen"), "dashboard");
    assert_eq!(value("notify.reminders"), "1");
    assert_eq!(value("notify.daily_summary"), "21:00");
    assert_eq!(value("notify.streak_risk"), "20:00");
    assert_eq!(value("notify.dnd"), "22:00-07:00");
    assert_eq!(value("notify.daily_summary.enabled"), "1");
    assert_eq!(value("notify.streak_risk.enabled"), "1");
    assert_eq!(value("notify.dnd.enabled"), "1");
    assert_eq!(value("feedback.haptics"), "1");
    assert_eq!(value("feedback.sounds"), "0");
    assert_eq!(value("confirm.uncheck"), "0");
    assert_eq!(
        count(
            &conn,
            "SELECT COUNT(*) FROM setting \
             WHERE key IN ('backup.last_at', 'ui.day_complete_shown_on')"
        ),
        0,
        "sem linha = nunca"
    );
}

#[test]
fn nutrient_catalog_comes_from_the_factory() {
    let conn = memory();
    assert_eq!(
        column(
            &conn,
            "SELECT key FROM nutrient_def WHERE builtin = 1 ORDER BY sort_order"
        ),
        ["kcal", "protein", "carbs", "fat", "fiber"]
    );
    assert_eq!(
        column(
            &conn,
            "SELECT key FROM nutrient_def WHERE builtin = 0 ORDER BY sort_order"
        ),
        ["sodium", "sugar"]
    );
    assert_eq!(count(&conn, "SELECT COUNT(*) FROM nutrition_goal"), 0);
    assert_eq!(count(&conn, "SELECT COUNT(*) FROM template"), 0);
}

// ------------------------------------------------------------------ cascade

#[test]
fn deleting_a_habit_cascades_to_subtasks_logs_periods_reminders_and_dependencies() {
    let conn = memory();
    insert_habit(&conn, 1, "workout");
    insert_habit(&conn, 2, "generic");
    exec(
        &conn,
        "INSERT INTO subtask (id, habit_id, position, name) VALUES (1, 1, 1, 'Supino');
         INSERT INTO subtask_log (subtask_id, date, done_at) VALUES (1, '2026-11-30', '2026-11-30T16:12:00');
         INSERT INTO habit_log (habit_id, date, value) VALUES (1, '2026-11-30', 1), (2, '2026-11-30', 1);
         INSERT INTO habit_status_period (habit_id, status, from_date) VALUES (1, 'active', '2026-08-16'), (2, 'active', '2026-08-16');
         INSERT INTO reminder (habit_id, time) VALUES (1, '18:30'), (2, '07:00');
         INSERT INTO habit_dependency (habit_id, depends_on_id) VALUES (1, 2), (2, 1);",
    );

    exec(&conn, "DELETE FROM habit WHERE id = 1");

    for table in ["subtask", "subtask_log"] {
        assert_eq!(
            count(&conn, &format!("SELECT COUNT(*) FROM {table}")),
            0,
            "{table}"
        );
    }
    for table in ["habit_log", "habit_status_period", "reminder"] {
        assert_eq!(
            count(
                &conn,
                &format!("SELECT COUNT(*) FROM {table} WHERE habit_id = 1")
            ),
            0,
            "{table} do hábito apagado"
        );
        assert_eq!(
            count(
                &conn,
                &format!("SELECT COUNT(*) FROM {table} WHERE habit_id = 2")
            ),
            1,
            "{table} do outro hábito permanece"
        );
    }
    assert_eq!(
        count(&conn, "SELECT COUNT(*) FROM habit_dependency"),
        0,
        "dependências somem nos dois sentidos"
    );
}

#[test]
fn deleting_the_water_habit_deletes_its_entries() {
    let conn = memory();
    insert_habit(&conn, 1, "water");
    insert_habit(&conn, 2, "generic");
    exec(
        &conn,
        "INSERT INTO water_entry (habit_id, date, time, ml) VALUES (1, '2026-11-30', '07:30', 500), (1, '2026-11-30', '09:45', 250);",
    );
    exec(&conn, "DELETE FROM habit WHERE id = 2");
    assert_eq!(count(&conn, "SELECT COUNT(*) FROM water_entry"), 2);
    exec(&conn, "DELETE FROM habit WHERE id = 1");
    assert_eq!(count(&conn, "SELECT COUNT(*) FROM water_entry"), 0);
    assert_eq!(count(&conn, "SELECT COUNT(*) FROM v_daily_water"), 0);
}

#[test]
fn deleting_the_food_habit_deletes_meals_and_their_nutrients_but_keeps_saved_meals() {
    let conn = memory();
    insert_habit(&conn, 1, "food");
    exec(
        &conn,
        "INSERT INTO saved_meal (id, name) VALUES (1, 'Café padrão');
         INSERT INTO saved_meal_nutrient (saved_meal_id, nutrient, amount) VALUES (1, 'kcal', 420);
         INSERT INTO meal (id, habit_id, date, time, name, saved_meal_id) VALUES (1, 1, '2026-11-30', '07:40', 'Café', 1);
         INSERT INTO meal_nutrient (meal_id, nutrient, amount) VALUES (1, 'kcal', 420), (1, 'protein', 26);",
    );
    exec(&conn, "DELETE FROM habit WHERE id = 1");
    assert_eq!(count(&conn, "SELECT COUNT(*) FROM meal"), 0);
    assert_eq!(count(&conn, "SELECT COUNT(*) FROM meal_nutrient"), 0);
    assert_eq!(count(&conn, "SELECT COUNT(*) FROM saved_meal"), 1);
    assert_eq!(count(&conn, "SELECT COUNT(*) FROM saved_meal_nutrient"), 1);
}

#[test]
fn deleting_a_meal_deletes_its_nutrients() {
    let conn = memory();
    insert_habit(&conn, 1, "food");
    exec(
        &conn,
        "INSERT INTO meal (id, habit_id, date, time, name) VALUES (1, 1, '2026-11-30', '07:40', 'Café'), (2, 1, '2026-11-30', '12:30', 'Almoço');
         INSERT INTO meal_nutrient (meal_id, nutrient, amount) VALUES (1, 'kcal', 420), (2, 'kcal', 720);
         DELETE FROM meal WHERE id = 1;",
    );
    assert_eq!(count(&conn, "SELECT COUNT(*) FROM meal_nutrient"), 1);
    assert_eq!(
        count(
            &conn,
            "SELECT COUNT(*) FROM meal_nutrient WHERE meal_id = 1"
        ),
        0
    );
}

#[test]
fn deleting_a_saved_meal_clears_the_reference_and_keeps_registered_meals() {
    let conn = memory();
    insert_habit(&conn, 1, "food");
    exec(
        &conn,
        "INSERT INTO saved_meal (id, name) VALUES (1, 'Café padrão');
         INSERT INTO saved_meal_nutrient (saved_meal_id, nutrient, amount) VALUES (1, 'kcal', 420);
         INSERT INTO meal (id, habit_id, date, time, name, saved_meal_id) VALUES (1, 1, '2026-11-30', '07:40', 'Café padrão', 1);
         INSERT INTO meal_nutrient (meal_id, nutrient, amount) VALUES (1, 'kcal', 420);
         DELETE FROM saved_meal WHERE id = 1;",
    );
    assert_eq!(count(&conn, "SELECT COUNT(*) FROM saved_meal_nutrient"), 0);
    assert_eq!(count(&conn, "SELECT COUNT(*) FROM meal"), 1);
    assert_eq!(
        count(
            &conn,
            "SELECT COUNT(*) FROM meal WHERE saved_meal_id IS NULL"
        ),
        1
    );
    assert_eq!(count(&conn, "SELECT COUNT(*) FROM meal_nutrient"), 1);
}

#[test]
fn nutrient_in_use_cannot_be_deleted() {
    let conn = memory();
    insert_habit(&conn, 1, "food");
    exec(
        &conn,
        "INSERT INTO meal (id, habit_id, date, time, name) VALUES (1, 1, '2026-11-30', '07:40', 'Café');
         INSERT INTO meal_nutrient (meal_id, nutrient, amount) VALUES (1, 'fiber', 5);
         INSERT INTO nutrition_goal (nutrient, daily_target) VALUES ('protein', 160);
         INSERT INTO saved_meal (id, name) VALUES (1, 'Sopa');
         INSERT INTO saved_meal_nutrient (saved_meal_id, nutrient, amount) VALUES (1, 'carbs', 24);",
    );
    for nutrient in ["fiber", "protein", "carbs"] {
        assert_rejected(
            &conn,
            &format!("DELETE FROM nutrient_def WHERE key = '{nutrient}'"),
        );
    }
    exec(&conn, "DELETE FROM nutrient_def WHERE key = 'sodium'");
}

// ------------------------------------------------------------------ nutriente ausente

#[test]
fn absent_nutrient_has_no_row_and_is_not_counted_as_zero() {
    let conn = memory();
    insert_habit(&conn, 1, "food");
    exec(
        &conn,
        "INSERT INTO meal (id, habit_id, date, time, name) VALUES (1, 1, '2026-11-30', '07:40', 'Café'), (2, 1, '2026-11-30', '16:00', 'Lanche');
         INSERT INTO meal_nutrient (meal_id, nutrient, amount) VALUES (1, 'kcal', 420), (1, 'fiber', 5), (2, 'kcal', 340);",
    );
    // O Lanche não informou fibra: sem linha, fora do total e da contagem.
    assert_eq!(
        count(
            &conn,
            "SELECT COUNT(*) FROM meal_nutrient WHERE meal_id = 2 AND nutrient = 'fiber'"
        ),
        0
    );
    let fiber: (f64, i64, i64) = conn
        .query_row(
            "SELECT total, meals_with_value, meals_in_day FROM v_daily_nutrient \
             WHERE date = '2026-11-30' AND nutrient = 'fiber'",
            [],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .unwrap();
    assert_eq!(fiber, (5.0, 1, 2), "informada em 1 de 2 refeições");

    // Zero digitado é valor válido: entra na contagem.
    exec(
        &conn,
        "INSERT INTO meal_nutrient (meal_id, nutrient, amount) VALUES (2, 'fiber', 0)",
    );
    let fiber: (f64, i64, i64) = conn
        .query_row(
            "SELECT total, meals_with_value, meals_in_day FROM v_daily_nutrient \
             WHERE date = '2026-11-30' AND nutrient = 'fiber'",
            [],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .unwrap();
    assert_eq!(fiber, (5.0, 2, 2), "zero explícito conta como informado");
}

// ------------------------------------------------------------------ CHECKs

#[test]
fn water_ml_must_be_positive() {
    let conn = memory();
    insert_habit(&conn, 1, "water");
    for ml in ["0", "-250"] {
        assert_rejected(
            &conn,
            &format!(
                "INSERT INTO water_entry (habit_id, date, time, ml) VALUES (1, '2026-11-30', '07:30', {ml})"
            ),
        );
    }
    exec(
        &conn,
        "INSERT INTO water_entry (habit_id, date, time, ml) VALUES (1, '2026-11-30', '07:30', 1)",
    );
}

#[test]
fn nutrient_amounts_must_not_be_negative_in_meals_and_saved_meals() {
    let conn = memory();
    insert_habit(&conn, 1, "food");
    exec(
        &conn,
        "INSERT INTO meal (id, habit_id, date, time, name) VALUES (1, 1, '2026-11-30', '07:40', 'Café');
         INSERT INTO saved_meal (id, name) VALUES (1, 'Café padrão');",
    );
    assert_rejected(
        &conn,
        "INSERT INTO meal_nutrient (meal_id, nutrient, amount) VALUES (1, 'fiber', -1)",
    );
    assert_rejected(
        &conn,
        "INSERT INTO saved_meal_nutrient (saved_meal_id, nutrient, amount) VALUES (1, 'fiber', -1)",
    );
    // Pendência 7: o CHECK de saved_meal_nutrient entrou na própria 0001.
    exec(
        &conn,
        "INSERT INTO meal_nutrient (meal_id, nutrient, amount) VALUES (1, 'fiber', 0);
         INSERT INTO saved_meal_nutrient (saved_meal_id, nutrient, amount) VALUES (1, 'fiber', 0);",
    );
}

#[test]
fn goal_min_must_not_exceed_goal_ideal() {
    let conn = memory();
    let insert = |id: i64, min: &str, ideal: &str| {
        format!(
            "INSERT INTO habit (id, name, kind, category, icon, tracking, goal_min, goal_ideal, start_date) \
             VALUES ({id}, 'H', 'generic', 'generic', 'cat-generic', 'counter', {min}, {ideal}, '2026-11-30')"
        )
    };
    assert_rejected(&conn, &insert(1, "9", "8"));
    exec(&conn, &insert(2, "8", "8"));
    exec(&conn, &insert(3, "7", "8"));
    exec(&conn, &insert(4, "NULL", "8"));
    exec(&conn, &insert(5, "4", "NULL"));
    exec(&conn, &insert(6, "NULL", "NULL"));
}

#[test]
fn habit_enums_are_constrained() {
    let conn = memory();
    let insert = |kind: &str, tracking: &str, status: &str, frequency: &str| {
        format!(
            "INSERT INTO habit (name, kind, category, icon, tracking, status, frequency, start_date) \
             VALUES ('H', '{kind}', 'generic', 'cat-generic', '{tracking}', '{status}', '{frequency}', '2026-11-30')"
        )
    };
    exec(&conn, &insert("generic", "checkbox", "active", "daily"));
    assert_rejected(&conn, &insert("gym", "checkbox", "active", "daily"));
    assert_rejected(&conn, &insert("generic", "timer", "active", "daily"));
    assert_rejected(&conn, &insert("generic", "checkbox", "deleted", "daily"));
    assert_rejected(&conn, &insert("generic", "checkbox", "active", "yearly"));
}

#[test]
fn a_habit_cannot_depend_on_itself() {
    let conn = memory();
    insert_habit(&conn, 1, "generic");
    insert_habit(&conn, 2, "generic");
    assert_rejected(
        &conn,
        "INSERT INTO habit_dependency (habit_id, depends_on_id) VALUES (1, 1)",
    );
    exec(
        &conn,
        "INSERT INTO habit_dependency (habit_id, depends_on_id) VALUES (1, 2)",
    );
    assert_rejected(
        &conn,
        "INSERT INTO habit_dependency (habit_id, depends_on_id) VALUES (1, 2)",
    );
}

// ------------------------------------------------------------------ índices únicos parciais

#[test]
fn only_one_water_and_one_food_habit_can_exist() {
    let conn = memory();
    insert_habit(&conn, 1, "water");
    insert_habit(&conn, 2, "food");
    assert_rejected(
        &conn,
        "INSERT INTO habit (id, name, kind, category, icon, tracking, status, start_date) \
         VALUES (3, 'Outra água', 'water', 'water', 'cat-water', 'counter', 'archived', '2026-11-30')",
    );
    assert_rejected(
        &conn,
        "INSERT INTO habit (id, name, kind, category, icon, tracking, status, start_date) \
         VALUES (4, 'Outra comida', 'food', 'food', 'cat-food', 'quantity', 'paused', '2026-11-30')",
    );
    // Os demais tipos não têm limite.
    insert_habit(&conn, 5, "generic");
    insert_habit(&conn, 6, "generic");
    insert_habit(&conn, 7, "workout");
    insert_habit(&conn, 8, "workout");
    // Só excluir o hábito libera o tipo.
    exec(&conn, "DELETE FROM habit WHERE id = 1");
    insert_habit(&conn, 9, "water");
}

#[test]
fn only_one_status_period_can_be_open_per_habit() {
    let conn = memory();
    insert_habit(&conn, 1, "generic");
    insert_habit(&conn, 2, "generic");
    exec(
        &conn,
        "INSERT INTO habit_status_period (habit_id, status, from_date, to_date) VALUES (1, 'active', '2026-08-16', '2026-11-11');
         INSERT INTO habit_status_period (habit_id, status, from_date) VALUES (1, 'paused', '2026-11-12');
         INSERT INTO habit_status_period (habit_id, status, from_date) VALUES (2, 'active', '2026-08-16');",
    );
    assert_rejected(
        &conn,
        "INSERT INTO habit_status_period (habit_id, status, from_date) VALUES (1, 'active', '2026-11-30')",
    );
    // Fechar o período aberto libera a abertura de outro (pausar, retomar...).
    exec(
        &conn,
        "UPDATE habit_status_period SET to_date = '2026-11-29' WHERE habit_id = 1 AND to_date IS NULL;
         INSERT INTO habit_status_period (habit_id, status, from_date) VALUES (1, 'active', '2026-11-30');",
    );
    assert_rejected(
        &conn,
        "INSERT INTO habit_status_period (habit_id, status, from_date, to_date) VALUES (1, 'bogus', '2026-01-01', '2026-01-02')",
    );
}

// ------------------------------------------------------------------ chaves obrigatórias

#[test]
fn water_entries_and_meals_require_an_existing_habit() {
    let conn = memory();
    assert_rejected(
        &conn,
        "INSERT INTO water_entry (habit_id, date, time, ml) VALUES (NULL, '2026-11-30', '07:30', 250)",
    );
    assert_rejected(
        &conn,
        "INSERT INTO water_entry (habit_id, date, time, ml) VALUES (99, '2026-11-30', '07:30', 250)",
    );
    assert_rejected(
        &conn,
        "INSERT INTO meal (habit_id, date, time, name) VALUES (NULL, '2026-11-30', '07:40', 'Café')",
    );
    assert_rejected(
        &conn,
        "INSERT INTO meal (habit_id, date, time, name) VALUES (99, '2026-11-30', '07:40', 'Café')",
    );
}

#[test]
fn reminder_interval_columns_are_optional() {
    let conn = memory();
    insert_habit(&conn, 1, "water");
    exec(
        &conn,
        "INSERT INTO reminder (id, habit_id, time) VALUES (1, 1, '07:00');
         INSERT INTO reminder (id, habit_id, time, interval_minutes, window_start, window_end)
             VALUES (2, 1, '09:00', 120, '09:00', '21:00');",
    );
    assert_eq!(
        count(
            &conn,
            "SELECT COUNT(*) FROM reminder WHERE id = 1 AND interval_minutes IS NULL \
             AND window_start IS NULL AND window_end IS NULL"
        ),
        1,
        "horário único: nulo = sem intervalo"
    );
    assert_eq!(
        count(&conn, "SELECT interval_minutes FROM reminder WHERE id = 2"),
        120
    );
}
