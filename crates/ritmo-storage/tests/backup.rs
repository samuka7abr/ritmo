//! Backup contra arquivos SQLite reais, em pasta temporária (docs/dominio/backup.md): exportar,
//! importar, apagar tudo e os números de "Dados locais".
//!
//! Casos 1 e 2 de backup.md (integração), mais a validação do arquivo importado, que o handoff
//! deixava em aberto.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use chrono::NaiveDate;
use ritmo_app::ports::{BackupRepo, OpenResponse, SaveResponse, SettingsRepo};
use ritmo_app::usecases::{analytics, backup, settings, today};
use ritmo_app::{App, AppError, FixedClock, NullPlatform, ValidationError};
use ritmo_domain::backup::BackupFileProblem;
use ritmo_storage::seed::REFERENCE_DATE;
use ritmo_storage::{Connection, SCHEMA_VERSION, SqliteStore, db};
use rusqlite::OpenFlags;

// ------------------------------------------------------------------ apoio

/// Pasta temporária de um teste, apagada no fim.
struct TestDir(PathBuf);

impl TestDir {
    fn new() -> Self {
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        let dir = std::env::temp_dir().join(format!(
            "ritmo-backup-it-{}-{}",
            std::process::id(),
            COUNTER.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&dir).expect("cria a pasta do teste");
        TestDir(dir)
    }

    fn path(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }
}

impl Drop for TestDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// Banco em arquivo (WAL, como o app) com o seed de desenvolvimento.
fn seeded(dir: &TestDir, name: &str) -> SqliteStore {
    let store = SqliteStore::open(dir.path(name)).expect("abre o banco");
    store
        .seed_reference(REFERENCE_DATE)
        .expect("carrega o seed");
    store
}

/// Banco em arquivo, vazio e migrado.
fn empty(dir: &TestDir, name: &str) -> SqliteStore {
    SqliteStore::open(dir.path(name)).expect("abre o banco")
}

/// Todas as linhas de todas as tabelas, em ordem estável, e a versão do esquema: o "retrato" do
/// banco para comparar antes e depois.
fn snapshot(store: &SqliteStore) -> Vec<String> {
    store.with_conn(|conn| {
        let tables: Vec<String> = conn
            .prepare(
                "SELECT name FROM sqlite_master WHERE type = 'table' AND name NOT LIKE 'sqlite_%' \
                 ORDER BY name",
            )
            .and_then(|mut stmt| stmt.query_map([], |row| row.get(0))?.collect())
            .expect("lista as tabelas");
        let mut lines = vec![format!(
            "user_version={}",
            db::schema_version(conn).expect("versão")
        )];
        for table in tables {
            let mut stmt = conn
                .prepare(&format!("SELECT * FROM {table} ORDER BY rowid"))
                .expect("prepara");
            let columns = stmt.column_count();
            let rows: Vec<String> = stmt
                .query_map([], |row| {
                    let mut cells = Vec::new();
                    for index in 0..columns {
                        cells.push(format!("{:?}", row.get_ref(index)?));
                    }
                    Ok(cells.join("|"))
                })
                .and_then(Iterator::collect)
                .expect("lê as linhas");
            lines.push(format!("{table}: {} linhas", rows.len()));
            lines.extend(rows.into_iter().map(|row| format!("{table}> {row}")));
        }
        lines
    })
}

fn count(store: &SqliteStore, table: &str) -> i64 {
    store.with_conn(|conn| {
        conn.query_row(&format!("SELECT COUNT(*) FROM {table}"), [], |row| {
            row.get(0)
        })
        .expect("conta")
    })
}

fn setting(store: &SqliteStore, key: &str) -> Option<String> {
    store.get_setting(key).expect("lê a configuração")
}

fn read_only(path: &Path) -> Connection {
    Connection::open_with_flags(
        path,
        OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )
    .expect("abre o arquivo exportado")
}

fn appended(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(suffix);
    PathBuf::from(name)
}

fn now() -> chrono::NaiveDateTime {
    REFERENCE_DATE
        .and_hms_opt(10, 0, 0)
        .expect("10:00 é uma hora válida")
}

fn app_over(store: SqliteStore, platform: &NullPlatform) -> App {
    App::new(
        Box::new(store),
        Box::new(FixedClock::new(now())),
        Box::new(platform.clone()),
    )
}

// ------------------------------------------------------------------ casos 1 e 2

#[test]
fn export_then_import_into_an_empty_database_gives_identical_data() {
    let dir = TestDir::new();
    let origin = seeded(&dir, "origem.sqlite");
    let backup_file = dir.path("backup.sqlite");
    origin.export_to(&backup_file).expect("exporta");

    let target = empty(&dir, "destino.sqlite");
    assert_ne!(
        snapshot(&target),
        snapshot(&origin),
        "o destino começa vazio"
    );
    target.import_from(&backup_file).expect("importa");

    assert_eq!(snapshot(&target), snapshot(&origin));
    assert!(count(&target, "habit") > 0);
    assert!(count(&target, "habit_log") > 0);
    assert!(count(&target, "water_entry") > 0);
    assert!(count(&target, "meal_nutrient") > 0);
    assert!(count(&target, "habit_status_period") > 0);
}

#[test]
fn import_drops_the_aggregate_cache_of_the_file_before_replacing_the_database() {
    let dir = TestDir::new();
    let platform = NullPlatform::new();
    let origin = app_over(seeded(&dir, "origem.sqlite"), &platform);
    let first = NaiveDate::from_ymd_opt(2026, 11, 1).expect("data válida");
    analytics::ensure_aggregates(&origin, first, REFERENCE_DATE).expect("preenche o cache");
    let backup_file = dir.path("backup.sqlite");
    origin.store().export_to(&backup_file).expect("exporta");
    let cached: i64 = read_only(&backup_file)
        .query_row("SELECT COUNT(*) FROM day_aggregate", [], |row| row.get(0))
        .expect("conta");
    assert!(cached > 0, "o arquivo leva o cache");

    let target = empty(&dir, "destino.sqlite");
    target.import_from(&backup_file).expect("importa");

    assert_eq!(count(&target, "day_aggregate"), 0);
    assert_eq!(count(&target, "habit_day_aggregate"), 0);
    assert!(count(&target, "habit_log") > 0, "os dados vieram");
}

#[test]
fn dashboard_and_streak_are_the_same_after_import() {
    let dir = TestDir::new();
    let origin = seeded(&dir, "origem.sqlite");
    let backup_file = dir.path("backup.sqlite");
    origin.export_to(&backup_file).expect("exporta");
    let origin_platform = NullPlatform::new();
    let origin_app = app_over(origin, &origin_platform);

    let target_platform = NullPlatform::new();
    let target_app = app_over(empty(&dir, "destino.sqlite"), &target_platform);
    target_platform.set_scratch_dir(dir.0.clone());
    target_platform.set_open_response(OpenResponse::Pick(backup_file));
    assert_eq!(
        backup::import_backup(&target_app),
        Ok(backup::ImportResult::Imported)
    );

    let expected = today::today_view(&origin_app).expect("origem");
    let imported = today::today_view(&target_app).expect("destino");
    assert!(!expected.habits.is_empty());
    assert_eq!(imported, expected);
    assert_eq!(
        today::streaks(&target_app, REFERENCE_DATE).expect("sequência"),
        today::streaks(&origin_app, REFERENCE_DATE).expect("sequência")
    );
}

#[test]
fn export_contains_writes_that_are_still_in_the_wal() {
    let dir = TestDir::new();
    let path = dir.path("origem.sqlite");
    let store = SqliteStore::open(&path).expect("abre");
    store.set_setting("teste.recente", "no wal").expect("grava");

    // A escrita está só no WAL: o arquivo principal sozinho não é um backup completo.
    let wal = appended(&path, "-wal");
    assert!(
        fs::metadata(&wal).expect("o WAL existe").len() > 0,
        "a escrita recente ainda está no WAL"
    );

    let out = dir.path("exportado.sqlite");
    store.export_to(&out).expect("exporta");

    assert!(!appended(&out, "-wal").exists(), "o export não leva WAL");
    assert!(!appended(&out, "-shm").exists());
    let exported = read_only(&out);
    let value: String = exported
        .query_row(
            "SELECT value FROM setting WHERE key = 'teste.recente'",
            [],
            |row| row.get(0),
        )
        .expect("a escrita recente está no export");
    assert_eq!(value, "no wal");
    let integrity: String = exported
        .query_row("PRAGMA integrity_check", [], |row| row.get(0))
        .expect("integridade");
    assert_eq!(integrity, "ok");
    assert_eq!(
        db::schema_version(&exported).expect("versão"),
        SCHEMA_VERSION
    );
}

#[test]
fn exporting_leaves_the_live_database_untouched() {
    let dir = TestDir::new();
    let store = seeded(&dir, "origem.sqlite");
    let before = snapshot(&store);
    store.export_to(&dir.path("a.sqlite")).expect("exporta");
    store
        .export_to(&dir.path("b.sqlite"))
        .expect("exporta de novo");
    assert_eq!(snapshot(&store), before);
}

#[test]
fn export_refuses_to_overwrite_an_existing_file() {
    let dir = TestDir::new();
    let store = seeded(&dir, "origem.sqlite");
    let out = dir.path("existe.sqlite");
    fs::write(&out, "conteúdo que não pode sumir").expect("cria");
    assert!(matches!(store.export_to(&out), Err(AppError::Storage(_))));
    assert_eq!(
        fs::read_to_string(&out).expect("lê"),
        "conteúdo que não pode sumir"
    );
}

// ------------------------------------------------------------------ importar

#[test]
fn import_replaces_the_current_data_instead_of_merging() {
    let dir = TestDir::new();
    let origin = seeded(&dir, "origem.sqlite");
    let backup_file = dir.path("backup.sqlite");
    origin.export_to(&backup_file).expect("exporta");

    let target = seeded(&dir, "destino.sqlite");
    target
        .set_setting("teste.so-no-destino", "1")
        .expect("grava");
    target.with_conn(|conn| {
        conn.execute("DELETE FROM habit_log", []).expect("apaga");
    });
    target.import_from(&backup_file).expect("importa");

    assert_eq!(snapshot(&target), snapshot(&origin));
    assert_eq!(setting(&target, "teste.so-no-destino"), None);
}

#[test]
fn the_connection_keeps_foreign_keys_and_wal_after_an_import() {
    let dir = TestDir::new();
    let origin = seeded(&dir, "origem.sqlite");
    let backup_file = dir.path("backup.sqlite");
    origin.export_to(&backup_file).expect("exporta");

    let target = empty(&dir, "destino.sqlite");
    target.import_from(&backup_file).expect("importa");

    target.with_conn(|conn| {
        let foreign_keys: i64 = conn
            .pragma_query_value(None, "foreign_keys", |row| row.get(0))
            .expect("pragma");
        assert_eq!(foreign_keys, 1, "foreign_keys continua ligado");
        let mode: String = conn
            .pragma_query_value(None, "journal_mode", |row| row.get(0))
            .expect("pragma");
        assert_eq!(mode.to_lowercase(), "wal");
        // O cascade funciona no banco importado.
        let habit: i64 = conn
            .query_row("SELECT MIN(id) FROM habit", [], |row| row.get(0))
            .expect("hábito");
        conn.execute("DELETE FROM habit WHERE id = ?1", [habit])
            .expect("exclui");
        let orphans: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM habit_log WHERE habit_id = ?1",
                [habit],
                |row| row.get(0),
            )
            .expect("conta");
        assert_eq!(orphans, 0, "o cascade apagou os registros");
    });
}

#[test]
fn import_works_into_an_in_memory_database_too() {
    let dir = TestDir::new();
    let origin = seeded(&dir, "origem.sqlite");
    let backup_file = dir.path("backup.sqlite");
    origin.export_to(&backup_file).expect("exporta");

    let target = SqliteStore::open_in_memory().expect("memória");
    target.import_from(&backup_file).expect("importa");
    assert_eq!(snapshot(&target), snapshot(&origin));
}

/// O banco atual fica intacto e o problema é o esperado.
fn assert_refused(store: &SqliteStore, file: &Path, acceptable: &[BackupFileProblem]) {
    let before = snapshot(store);
    let error = store
        .import_from(file)
        .expect_err("o arquivo deveria ser recusado");
    match error {
        AppError::Validation(ValidationError::Backup(problem)) => assert!(
            acceptable.contains(&problem),
            "problema {problem:?} fora do esperado {acceptable:?}"
        ),
        other => panic!("esperava um problema do arquivo, veio {other:?}"),
    }
    assert_eq!(snapshot(store), before, "o banco atual foi tocado");
}

#[test]
fn a_text_file_is_refused_without_touching_the_database() {
    let dir = TestDir::new();
    let store = seeded(&dir, "atual.sqlite");
    let file = dir.path("texto.txt");
    fs::write(&file, "isto não é um banco de dados").expect("cria");
    assert_refused(&store, &file, &[BackupFileProblem::NotADatabase]);
}

#[test]
fn empty_and_tiny_files_are_refused_without_touching_the_database() {
    let dir = TestDir::new();
    let store = seeded(&dir, "atual.sqlite");
    let empty_file = dir.path("vazio.sqlite");
    fs::write(&empty_file, []).expect("cria");
    assert_refused(&store, &empty_file, &[BackupFileProblem::NotADatabase]);
    let tiny = dir.path("pequeno.sqlite");
    fs::write(&tiny, b"SQLite").expect("cria");
    assert_refused(&store, &tiny, &[BackupFileProblem::NotADatabase]);
}

#[test]
fn a_missing_file_is_a_storage_error_and_leaves_the_database_alone() {
    let dir = TestDir::new();
    let store = seeded(&dir, "atual.sqlite");
    let before = snapshot(&store);
    let error = store
        .import_from(&dir.path("nao-existe.sqlite"))
        .expect_err("não existe");
    assert!(matches!(error, AppError::Storage(_)), "{error:?}");
    assert_eq!(snapshot(&store), before);
}

#[test]
fn a_valid_sqlite_header_with_garbage_after_it_is_refused() {
    let dir = TestDir::new();
    let store = seeded(&dir, "atual.sqlite");
    let file = dir.path("falso.sqlite");
    let mut bytes = b"SQLite format 3\0".to_vec();
    bytes.extend(std::iter::repeat_n(0xAB_u8, 8192));
    fs::write(&file, bytes).expect("cria");
    assert_refused(
        &store,
        &file,
        &[BackupFileProblem::NotADatabase, BackupFileProblem::Corrupt],
    );
}

#[test]
fn a_sqlite_database_that_is_not_from_ritmo_is_refused() {
    let dir = TestDir::new();
    let store = seeded(&dir, "atual.sqlite");

    let foreign = dir.path("outro-app.sqlite");
    let conn = Connection::open(&foreign).expect("cria");
    conn.execute_batch("CREATE TABLE notas (id INTEGER PRIMARY KEY, texto TEXT); INSERT INTO notas (texto) VALUES ('oi');")
        .expect("cria a tabela");
    drop(conn);
    assert_refused(&store, &foreign, &[BackupFileProblem::NotRitmo]);

    // Versão 1, mas sem a tabela `habit`.
    let versioned = dir.path("versionado.sqlite");
    let conn = Connection::open(&versioned).expect("cria");
    conn.execute_batch("PRAGMA user_version = 1; CREATE TABLE notas (id INTEGER PRIMARY KEY);")
        .expect("cria");
    drop(conn);
    assert_refused(&store, &versioned, &[BackupFileProblem::NotRitmo]);
}

#[test]
fn a_backup_from_a_newer_version_is_refused() {
    let dir = TestDir::new();
    let store = seeded(&dir, "atual.sqlite");
    let file = dir.path("novo.sqlite");
    store.export_to(&file).expect("exporta");
    let conn = Connection::open(&file).expect("abre");
    conn.pragma_update(None, "user_version", SCHEMA_VERSION + 1)
        .expect("muda a versão");
    drop(conn);

    let target = empty(&dir, "destino.sqlite");
    let before = snapshot(&target);
    let error = target.import_from(&file).expect_err("versão mais nova");
    assert_eq!(
        error,
        AppError::Validation(ValidationError::Backup(BackupFileProblem::NewerVersion {
            found: SCHEMA_VERSION + 1,
            supported: SCHEMA_VERSION,
        }))
    );
    assert_eq!(snapshot(&target), before);
}

#[test]
fn a_corrupted_backup_is_refused_without_touching_the_database() {
    let dir = TestDir::new();
    let store = seeded(&dir, "atual.sqlite");
    let file = dir.path("corrompido.sqlite");
    store.export_to(&file).expect("exporta");

    let mut bytes = fs::read(&file).expect("lê");
    assert!(bytes.len() > 16_384, "o seed ocupa várias páginas");
    for byte in &mut bytes[8192..9216] {
        *byte = 0xAB;
    }
    fs::write(&file, bytes).expect("grava corrompido");

    assert_refused(
        &store,
        &file,
        &[BackupFileProblem::Corrupt, BackupFileProblem::NotADatabase],
    );
}

#[test]
fn the_picked_file_is_never_modified_by_the_import() {
    let dir = TestDir::new();
    let origin = seeded(&dir, "origem.sqlite");
    let backup_file = dir.path("backup.sqlite");
    origin.export_to(&backup_file).expect("exporta");
    let before = fs::read(&backup_file).expect("lê");

    empty(&dir, "destino.sqlite")
        .import_from(&backup_file)
        .expect("importa");

    assert_eq!(fs::read(&backup_file).expect("lê"), before);
}

// ------------------------------------------------------------------ casos de uso com SQLite

#[test]
fn export_use_case_records_the_last_backup_only_after_saving() {
    let dir = TestDir::new();
    let platform = NullPlatform::new();
    platform.set_scratch_dir(dir.0.clone());
    let app = app_over(seeded(&dir, "atual.sqlite"), &platform);

    // Seletor cancelado: nada muda.
    assert_eq!(
        backup::export_backup(&app),
        Ok(backup::ExportResult::Cancelled)
    );
    assert_eq!(settings::last_backup_at(&app).expect("lê"), None);

    // Gravação falha: nada muda.
    platform.set_save_response(SaveResponse::Fail("sem espaço".to_string()));
    assert!(backup::export_backup(&app).is_err());
    assert_eq!(settings::last_backup_at(&app).expect("lê"), None);

    // Salvo: grava a data e a hora.
    platform.set_save_response(SaveResponse::Save);
    assert_eq!(backup::export_backup(&app), Ok(backup::ExportResult::Saved));
    assert_eq!(settings::last_backup_at(&app).expect("lê"), Some(now()));

    // O arquivo entregue é um banco do Ritmo que abre sozinho.
    let saved = platform.saved_backups();
    assert_eq!(saved.len(), 1);
    let delivered = dir.path("entregue.sqlite");
    fs::write(&delivered, &saved[0].bytes).expect("grava");
    let conn = read_only(&delivered);
    let habits: i64 = conn
        .query_row("SELECT COUNT(*) FROM habit", [], |row| row.get(0))
        .expect("conta");
    assert!(habits > 0);

    // Os temporários do app foram apagados.
    let leftovers: Vec<String> = fs::read_dir(&dir.0)
        .expect("lê a pasta")
        .filter_map(Result::ok)
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .filter(|name| name.starts_with("ritmo-export-"))
        .collect();
    assert!(leftovers.is_empty(), "sobrou {leftovers:?}");
}

#[test]
fn import_use_case_refuses_a_bad_file_and_keeps_the_data() {
    let dir = TestDir::new();
    let platform = NullPlatform::new();
    platform.set_scratch_dir(dir.0.clone());
    let app = app_over(seeded(&dir, "atual.sqlite"), &platform);
    let before = today::today_view(&app).expect("lê");
    assert!(!before.habits.is_empty());
    let alarms_before = platform.schedule_calls();
    let junk = dir.path("lixo.txt");
    fs::write(&junk, "não sou um banco").expect("cria");
    platform.set_open_response(OpenResponse::Pick(junk));

    let error = backup::import_backup(&app).expect_err("recusa");
    assert_eq!(
        error,
        AppError::Validation(ValidationError::Backup(BackupFileProblem::NotADatabase))
    );

    // Dados intactos e alarmes como estavam.
    assert_eq!(today::today_view(&app).expect("lê"), before);
    assert_eq!(platform.schedule_calls(), alarms_before);
}

// ------------------------------------------------------------------ apagar tudo

#[test]
fn wipe_removes_the_user_data_and_keeps_schema_catalog_builtin_templates_and_settings() {
    let dir = TestDir::new();
    let store = seeded(&dir, "atual.sqlite");
    store
        .set_setting("backup.last_at", "2026-11-21T09:00:00")
        .expect("grava");
    store
        .set_setting("ui.day_complete_shown_on", "2026-11-30")
        .expect("grava");
    store.set_setting("theme", "dark").expect("grava");
    store.with_conn(|conn| {
        conn.execute_batch(
            "INSERT INTO template (name, payload, builtin) VALUES ('Embutido', '{}', 1);
             INSERT INTO template (name, payload, builtin) VALUES ('Do usuário', '{}', 0);
             INSERT INTO saved_meal (name) VALUES ('Lanche');",
        )
        .expect("insere");
    });
    let catalog = count(&store, "nutrient_def");
    assert!(count(&store, "habit") > 0);
    assert!(count(&store, "nutrition_goal") > 0);

    store.wipe_user_data().expect("apaga");

    for table in [
        "habit",
        "habit_status_period",
        "subtask",
        "subtask_log",
        "habit_dependency",
        "reminder",
        "habit_log",
        "water_entry",
        "meal",
        "meal_nutrient",
        "saved_meal",
        "saved_meal_nutrient",
        "nutrition_goal",
    ] {
        assert_eq!(count(&store, table), 0, "{table} deveria estar vazia");
    }
    assert_eq!(count(&store, "nutrient_def"), catalog, "catálogo intacto");
    let templates: Vec<String> = store.with_conn(|conn| {
        conn.prepare("SELECT name FROM template ORDER BY name")
            .and_then(|mut stmt| stmt.query_map([], |row| row.get(0))?.collect())
            .expect("lê")
    });
    assert_eq!(templates, ["Embutido"], "só o template embutido fica");
    assert_eq!(setting(&store, "backup.last_at"), None);
    assert_eq!(setting(&store, "ui.day_complete_shown_on"), None);
    assert_eq!(setting(&store, "theme"), Some("dark".to_string()));
    assert_eq!(setting(&store, "unit.water"), Some("ml".to_string()));

    store.with_conn(|conn| {
        let version = db::schema_version(conn).expect("versão");
        assert_eq!(version, SCHEMA_VERSION, "o esquema continua íntegro");
        let violations: i64 = conn
            .query_row("SELECT COUNT(*) FROM pragma_foreign_key_check", [], |row| {
                row.get(0)
            })
            .expect("foreign_key_check");
        assert_eq!(violations, 0);
    });
}

#[test]
fn wipe_is_all_or_nothing() {
    let dir = TestDir::new();
    let store = seeded(&dir, "atual.sqlite");
    // Uma tabela que o apagar tem de limpar por último falha: nada pode ter sido apagado.
    store.with_conn(|conn| {
        conn.execute_batch(
            "CREATE TRIGGER impede BEFORE DELETE ON setting BEGIN SELECT RAISE(ABORT, 'não pode'); END;
             INSERT INTO setting (key, value) VALUES ('backup.last_at', 'x');",
        )
        .expect("cria o gatilho");
    });
    let before = snapshot(&store);
    assert!(store.wipe_user_data().is_err());
    assert_eq!(snapshot(&store), before, "a transação desfez tudo");
}

#[test]
fn wipe_use_case_cancels_the_alarms() {
    let dir = TestDir::new();
    let platform = NullPlatform::new();
    let app = app_over(seeded(&dir, "atual.sqlite"), &platform);
    settings::mark_day_complete_shown(&app).expect("grava");

    backup::wipe_all_data(&app).expect("apaga");

    assert_eq!(platform.cancel_calls(), 1);
    assert!(platform.alarms().is_empty());
    assert!(
        ritmo_app::usecases::day_complete::is_first_use(&app).expect("lê"),
        "sem hábitos: volta ao estado vazio"
    );
}

// ------------------------------------------------------------------ dados locais

#[test]
fn stats_report_the_database_size_and_the_record_count() {
    let dir = TestDir::new();
    let store = seeded(&dir, "atual.sqlite");
    let stats = store.stats().expect("estatísticas");

    let expected: i64 = ["habit_log", "subtask_log", "water_entry", "meal"]
        .iter()
        .map(|table| count(&store, table))
        .sum();
    assert!(expected > 0);
    assert_eq!(stats.record_count, expected as u64);

    let (pages, page_size): (i64, i64) = store.with_conn(|conn| {
        (
            conn.pragma_query_value(None, "page_count", |row| row.get(0))
                .expect("pragma"),
            conn.pragma_query_value(None, "page_size", |row| row.get(0))
                .expect("pragma"),
        )
    });
    assert_eq!(stats.size_bytes, (pages * page_size) as u64);
    assert!(stats.size_bytes > 0);
}

#[test]
fn stats_of_an_empty_database_have_no_records() {
    let dir = TestDir::new();
    let stats = empty(&dir, "vazio.sqlite").stats().expect("estatísticas");
    assert_eq!(stats.record_count, 0);
    assert!(stats.size_bytes > 0, "o esquema ocupa páginas");
}

#[test]
fn reference_date_is_the_seed_day() {
    // Guarda de leitura dos testes acima: o relógio dos casos de uso é o dia do seed.
    assert_eq!(
        REFERENCE_DATE,
        NaiveDate::from_ymd_opt(2026, 11, 30).expect("data")
    );
}
