//! Trabalho sem UI que os receptores Android pedem ao Rust com o app fechado: reagendar os alarmes,
//! montar o conteúdo da notificação e concluir um hábito pela ação "Concluir".
//!
//! Cada função abre o banco do arquivo (uma conexão própria, como a de qualquer processo que acorda
//! só para isso), monta um `App` com o relógio do sistema e usa os casos de uso de `ritmo-app`. Não
//! há regra aqui: a de lembretes é do domínio, a de check-in é do caso de uso. Fica na composição
//! porque só ela enxerga o banco e a plataforma ao mesmo tempo (a ponte Android não conhece SQLite).
//!
//! Os pontos de entrada JNI que chamam isto estão em `native.rs`.

use std::fmt;
use std::path::Path;

use ritmo_app::usecases::reminders::{self, AlarmContent};
use ritmo_app::{App, AppError, Clock, NullPlatform, Platform, SystemClock};
use ritmo_domain::ids::HabitId;
use ritmo_domain::reminders::AlarmKind;
use ritmo_storage::{SqliteStore, StorageError};

#[derive(Debug)]
pub enum BackgroundError {
    Storage(StorageError),
    App(AppError),
}

impl fmt::Display for BackgroundError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BackgroundError::Storage(error) => write!(f, "banco de dados: {error}"),
            BackgroundError::App(error) => write!(f, "{error}"),
        }
    }
}

impl std::error::Error for BackgroundError {}

impl From<StorageError> for BackgroundError {
    fn from(error: StorageError) -> Self {
        BackgroundError::Storage(error)
    }
}

impl From<AppError> for BackgroundError {
    fn from(error: AppError) -> Self {
        BackgroundError::App(error)
    }
}

fn open(
    db: &Path,
    clock: Box<dyn Clock>,
    platform: Box<dyn Platform>,
) -> Result<App, BackgroundError> {
    let store = SqliteStore::open(db)?;
    Ok(App::new(Box::new(store), clock, platform))
}

/// Reconstrói os alarmes das próximas 24 horas a partir do banco e os entrega à plataforma.
/// Devolve quantos alarmes foram agendados.
pub fn reschedule(db: &Path, platform: Box<dyn Platform>) -> Result<usize, BackgroundError> {
    reschedule_with(db, Box::new(SystemClock), platform)
}

fn reschedule_with(
    db: &Path,
    clock: Box<dyn Clock>,
    platform: Box<dyn Platform>,
) -> Result<usize, BackgroundError> {
    let app = open(db, clock, platform)?;
    Ok(reminders::reschedule(&app)?.len())
}

/// Ação "Concluir" da notificação: marca o hábito checkbox no dia local atual e reagenda (o caso de
/// uso de check-in já reagenda). `Ok(true)` = marcou agora; `Ok(false)` = já estava marcado.
pub fn complete_habit(
    db: &Path,
    habit_id: HabitId,
    platform: Box<dyn Platform>,
) -> Result<bool, BackgroundError> {
    complete_habit_with(db, habit_id, Box::new(SystemClock), platform)
}

fn complete_habit_with(
    db: &Path,
    habit_id: HabitId,
    clock: Box<dyn Clock>,
    platform: Box<dyn Platform>,
) -> Result<bool, BackgroundError> {
    let app = open(db, clock, platform)?;
    Ok(reminders::complete_from_notification(&app, habit_id)?)
}

/// Preenche o cache de agregados do Analytics (`analytics::warm_up`). Roda numa thread própria ao
/// abrir o app, com a sua conexão: com o cache vazio, a primeira leitura do Ano leva centenas de ms
/// (docs/arquitetura/performance.md) e travaria a thread da UI. Idempotente.
pub fn warm_analytics(db: &Path) -> Result<(), BackgroundError> {
    warm_analytics_with(db, Box::new(SystemClock))
}

fn warm_analytics_with(db: &Path, clock: Box<dyn Clock>) -> Result<(), BackgroundError> {
    let app = open(db, clock, Box::new(NullPlatform::new()))?;
    Ok(ritmo_app::usecases::analytics::warm_up(&app)?)
}

/// Título e ação da notificação de um alarme que disparou. `None` = nada a exibir (o hábito já não
/// existe).
pub fn describe_alarm(
    db: &Path,
    kind: AlarmKind,
    habit_id: Option<HabitId>,
) -> Result<Option<AlarmContent>, BackgroundError> {
    describe_alarm_with(db, kind, habit_id, Box::new(SystemClock))
}

fn describe_alarm_with(
    db: &Path,
    kind: AlarmKind,
    habit_id: Option<HabitId>,
    clock: Box<dyn Clock>,
) -> Result<Option<AlarmContent>, BackgroundError> {
    // Ler o conteúdo não agenda nem vibra: a plataforma é a neutra.
    let app = open(db, clock, Box::new(NullPlatform::new()))?;
    Ok(reminders::alarm_content(&app, kind, habit_id)?)
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU64, Ordering};

    use ritmo_app::FixedClock;
    use ritmo_app::testing::{checkbox, counter};
    use ritmo_app::usecases::habits::create_habit;
    use ritmo_storage::seed::REFERENCE_DATE;

    use super::*;

    /// Arquivo de banco próprio do teste, apagado no fim (com os auxiliares do WAL).
    struct TempDb(PathBuf);

    impl TempDb {
        fn new() -> Self {
            static COUNTER: AtomicU64 = AtomicU64::new(0);
            let path = std::env::temp_dir().join(format!(
                "ritmo-test-background-{}-{}.sqlite",
                std::process::id(),
                COUNTER.fetch_add(1, Ordering::Relaxed)
            ));
            TempDb(path)
        }
    }

    impl Drop for TempDb {
        fn drop(&mut self) {
            for suffix in ["", "-wal", "-shm"] {
                let mut path = self.0.as_os_str().to_owned();
                path.push(suffix);
                let _ = fs::remove_file(PathBuf::from(path));
            }
        }
    }

    /// 2026-11-30 10:00, a data do seed.
    fn clock() -> Box<dyn Clock> {
        let now = REFERENCE_DATE
            .and_hms_opt(10, 0, 0)
            .expect("10:00:00 é uma hora válida");
        Box::new(FixedClock::new(now))
    }

    fn seeded() -> TempDb {
        let db = TempDb::new();
        let store = SqliteStore::open(&db.0).expect("abre");
        store.seed_reference(REFERENCE_DATE).expect("semeia");
        db
    }

    fn create(db: &TempDb, write: ritmo_app::ports::habits::HabitWrite) -> HabitId {
        let app = open(&db.0, clock(), Box::new(NullPlatform::new())).expect("abre");
        create_habit(&app, write).expect("cria")
    }

    #[test]
    fn reschedule_reads_the_file_and_hands_the_alarms_to_the_platform() {
        let db = seeded();
        let platform = NullPlatform::new();

        let count = reschedule_with(&db.0, clock(), Box::new(platform.clone())).expect("reagenda");

        assert!(count > 0, "o seed tem lembretes e avisos nas próximas 24 h");
        assert_eq!(platform.schedule_calls(), 1);
        assert_eq!(platform.alarms().len(), count);
    }

    #[test]
    fn reschedule_on_a_missing_database_creates_an_empty_one_and_schedules_only_the_globals() {
        let db = TempDb::new();
        let platform = NullPlatform::new();

        reschedule_with(&db.0, clock(), Box::new(platform.clone())).expect("reagenda");

        assert_eq!(platform.schedule_calls(), 1);
        assert!(
            platform
                .alarms()
                .iter()
                .all(|alarm| alarm.habit_id.is_none()),
            "sem hábitos, só os avisos globais"
        );
    }

    #[test]
    fn complete_habit_marks_the_checkbox_and_reschedules() {
        let db = seeded();
        let id = create(&db, checkbox("Ler"));
        let platform = NullPlatform::new();

        let marked =
            complete_habit_with(&db.0, id, clock(), Box::new(platform.clone())).expect("conclui");

        assert!(marked);
        assert_eq!(platform.schedule_calls(), 1, "o check-in reagenda");
        let again = complete_habit_with(&db.0, id, clock(), Box::new(platform)).expect("conclui");
        assert!(!again, "já estava marcado");
    }

    #[test]
    fn complete_habit_refuses_a_habit_that_is_not_a_checkbox() {
        let db = seeded();
        let id = create(&db, counter("Páginas", None, 20.0));
        let error = complete_habit_with(&db.0, id, clock(), Box::new(NullPlatform::new()))
            .expect_err("não é checkbox");
        assert!(matches!(error, BackgroundError::App(_)));
    }

    #[test]
    fn describe_alarm_gives_the_habit_name_and_the_complete_action() {
        let db = seeded();
        let id = create(&db, checkbox("Ler"));

        let content = describe_alarm_with(&db.0, AlarmKind::HabitReminder, Some(id), clock())
            .expect("lê")
            .expect("tem conteúdo");

        assert_eq!(content.title, "Ler");
        assert!(content.complete_action);
        let gone = describe_alarm_with(
            &db.0,
            AlarmKind::HabitReminder,
            Some(HabitId(9_999)),
            clock(),
        )
        .expect("lê");
        assert_eq!(gone, None, "hábito que não existe não exibe nada");
    }

    #[test]
    fn warming_fills_the_analytics_cache_that_the_ui_connection_reads() {
        let db = seeded();
        let ui = open(&db.0, clock(), Box::new(NullPlatform::new())).expect("abre a da UI");
        let first = ritmo_app::testing::date(2025, 1, 1);
        let before = ui
            .store()
            .day_aggregates_between(first, REFERENCE_DATE)
            .expect("lê");
        assert!(before.is_empty(), "o seed não traz cache");

        let worker = {
            let path = db.0.clone();
            std::thread::spawn(move || warm_analytics_with(&path, clock()))
        };
        worker.join().expect("a thread termina").expect("aquece");

        let after = ui
            .store()
            .day_aggregates_between(first, REFERENCE_DATE)
            .expect("lê");
        assert!(
            !after.is_empty(),
            "a UI lê o cache que a outra conexão gravou"
        );
        assert!(
            after.iter().all(|row| row.date < REFERENCE_DATE),
            "hoje nunca entra no cache"
        );
    }

    #[test]
    fn warming_drops_the_cache_if_another_connection_wrote_meanwhile() {
        let db = seeded();
        let ui = open(&db.0, clock(), Box::new(NullPlatform::new())).expect("abre a da UI");
        let worker = open(&db.0, clock(), Box::new(NullPlatform::new())).expect("abre a do cache");
        let first = ritmo_app::testing::date(2025, 1, 1);

        // A UI escreve depois de o aquecimento ler e gravar o cache: o que ele gravou pode ser
        // velho, então não fica. A escrita é uma configuração, que não tem trigger de cache:
        // só a marca de escrita alheia pode apagar o cache aqui.
        ritmo_app::usecases::analytics::warm_up_observed(&worker, || {
            ritmo_app::usecases::settings::update_settings(&ui, |s| s.haptics = !s.haptics)
                .expect("a UI grava");
        })
        .expect("aquece");
        let cached = ui
            .store()
            .day_aggregates_between(first, REFERENCE_DATE)
            .expect("lê");
        assert!(cached.is_empty(), "cache apagado: a tela recalcula");

        // Sem escrita alheia no meio, o cache fica.
        ritmo_app::usecases::analytics::warm_up(&worker).expect("aquece");
        let cached = ui
            .store()
            .day_aggregates_between(first, REFERENCE_DATE)
            .expect("lê");
        assert!(!cached.is_empty());
    }

    #[test]
    fn two_connections_share_the_file_the_ui_may_have_open() {
        let db = seeded();
        // A conexão da UI continua aberta enquanto o receptor trabalha (WAL).
        let ui = open(&db.0, clock(), Box::new(NullPlatform::new())).expect("abre a da UI");
        let id = create_habit(&ui, checkbox("Ler")).expect("cria");

        let marked = complete_habit_with(&db.0, id, clock(), Box::new(NullPlatform::new()))
            .expect("conclui");
        assert!(marked);
        let log = ui
            .store()
            .habit_log(id, REFERENCE_DATE)
            .expect("lê")
            .expect("a UI vê a escrita do receptor");
        assert_eq!(log.value, Some(1.0));
    }
}
