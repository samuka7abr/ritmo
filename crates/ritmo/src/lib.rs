//! Composição: cria as implementações, liga as camadas e inicia a UI.
//!
//! - Desktop: `src/main.rs` chama [`run`] (`cargo run -p ritmo`).
//! - Android: o `cargo-ndk` empacota esta biblioteca (`cdylib`) e a Activity chama
//!   `android_main`, que também chama [`run`].
//!
//! Nenhuma outra camada chama a composição (docs/arquitetura/estrutura-do-projeto.md).

use std::path::PathBuf;
use std::rc::Rc;

use ritmo_app::usecases::reminders;
use ritmo_app::{App, FixedClock, Platform, SystemClock};
use ritmo_storage::{SqliteStore, StorageError, seed::REFERENCE_DATE};

pub mod background;

// Pontos de entrada JNI dos receptores Kotlin. Só no Android; no host, só com a feature
// `host-check` (checagem de tipos sem NDK).
#[cfg(any(target_os = "android", feature = "host-check"))]
mod native;

#[cfg(target_os = "android")]
mod logcat;

/// Erro que não impede o app de seguir: logcat no Android, stderr fora dele.
fn log_error(message: &str) {
    #[cfg(target_os = "android")]
    logcat::error(message);
    #[cfg(not(target_os = "android"))]
    eprintln!("{message}");
}

/// Onde ficam os dados do app.
#[derive(Debug, Clone)]
pub enum DataSource {
    /// Banco em memória com o seed de `docs/dados/seed.md` e relógio fixo em
    /// 2026-11-30 10:00. Padrão do desktop: dados reproduzíveis para desenvolver telas.
    DevSeed,
    /// Arquivo SQLite real e relógio do sistema (Android, ou desktop com `RITMO_DB`).
    File(PathBuf),
}

impl DataSource {
    /// Desktop: `RITMO_DB=<arquivo>` usa um banco real; sem a variável, seed em memória.
    pub fn from_env() -> Self {
        match std::env::var_os("RITMO_DB") {
            Some(path) if !path.is_empty() => DataSource::File(PathBuf::from(path)),
            _ => DataSource::DevSeed,
        }
    }
}

/// Monta o `App`: portas de dados, relógio e plataforma. Ponto único de montagem.
///
/// A plataforma é a da ponte `ritmo-android`: no Android, a que chama o Kotlin por JNI; fora dele,
/// a `DesktopPlatform` (PROVISÓRIO, só para desenvolver). No Android, chame na thread da UI.
pub fn build_app(source: &DataSource) -> Result<App, StorageError> {
    build_app_with(source, ritmo_android::platform())
}

/// Como [`build_app`], com a plataforma dada (os testes passam a `NullPlatform`).
pub fn build_app_with(
    source: &DataSource,
    platform: Box<dyn Platform>,
) -> Result<App, StorageError> {
    match source {
        DataSource::DevSeed => {
            let store = SqliteStore::open_in_memory()?;
            store.seed_reference(REFERENCE_DATE)?;
            let now = REFERENCE_DATE
                .and_hms_opt(10, 0, 0)
                .expect("10:00:00 é uma hora válida");
            Ok(App::new(
                Box::new(store),
                Box::new(FixedClock::new(now)),
                platform,
            ))
        }
        DataSource::File(path) => {
            let store = SqliteStore::open(path)?;
            Ok(App::new(Box::new(store), Box::new(SystemClock), platform))
        }
    }
}

/// Erro ao iniciar o app.
#[derive(Debug)]
pub enum RunError {
    Storage(StorageError),
    Ui(slint::PlatformError),
}

impl std::fmt::Display for RunError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RunError::Storage(e) => write!(f, "banco de dados: {e}"),
            RunError::Ui(e) => write!(f, "interface: {e}"),
        }
    }
}

impl std::error::Error for RunError {}

/// Monta o app e roda o loop de eventos da UI até a janela fechar.
pub fn run(source: &DataSource) -> Result<(), RunError> {
    let app = build_app(source).map_err(RunError::Storage)?;
    // Reconstrói os alarmes ao abrir: o app pode ter sido atualizado ou ter ficado dias fechado, e
    // a lista agendada cobre só 24 horas. O reinício do aparelho e cada mudança de estado também
    // reagendam. Falha não impede abrir o app, como em `reminders::refresh`.
    if let Err(error) = reminders::reschedule(&app) {
        log_error(&format!(
            "ritmo: não reagendou os lembretes ao abrir: {error}"
        ));
    }
    // Aquece o cache do Analytics numa thread própria, com outra conexão ao mesmo arquivo
    // (docs/arquitetura/performance.md). Se a tela abrir antes, ela calcula o que faltar.
    if let DataSource::File(path) = source {
        let path = path.clone();
        let spawned = std::thread::Builder::new()
            .name("ritmo-agregados".to_string())
            .spawn(move || {
                if let Err(error) = background::warm_analytics(&path) {
                    log_error(&format!("ritmo: não aqueceu o cache do Analytics: {error}"));
                }
            });
        if let Err(error) = spawned {
            log_error(&format!(
                "ritmo: não iniciou o aquecimento do cache do Analytics: {error}"
            ));
        }
    }
    ritmo_ui::run(Rc::new(app)).map_err(RunError::Ui)
}

/// Entrada do Android (`NativeActivity`, feature `backend-android-activity-06` do
/// Slint). O Android chama este símbolo.
#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
fn android_main(app: slint::android::AndroidApp) {
    logcat::install_panic_hook();
    let db = app
        .internal_data_path()
        .map(|dir| dir.join("ritmo.sqlite"))
        .unwrap_or_else(|| PathBuf::from("ritmo.sqlite"));
    logcat::info(&format!("ritmo: android_main, banco em {}", db.display()));
    if let Err(error) = slint::android::init(app) {
        logcat::error(&format!(
            "ritmo: falha ao iniciar o backend Android do Slint: {error}"
        ));
        return;
    }
    if let Err(error) = run(&DataSource::File(db)) {
        logcat::error(&format!("ritmo: o app terminou com erro: {error}"));
    }
    logcat::info("ritmo: android_main terminou");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dev_seed_builds_app_on_reference_day() {
        let app = build_app(&DataSource::DevSeed).expect("seed em memória abre");
        assert_eq!(app.today(), REFERENCE_DATE);
        let view = ritmo_app::usecases::today::today_view(&app).expect("visão do dia");
        assert!(!view.habits.is_empty());
    }

    #[test]
    fn build_app_with_hands_the_given_platform_to_the_app() {
        let platform = ritmo_app::NullPlatform::new();
        let app = build_app_with(&DataSource::DevSeed, Box::new(platform.clone()))
            .expect("seed em memória abre");
        // O mesmo reagendamento que `run` faz ao abrir o app.
        reminders::reschedule(&app).expect("reagenda");
        assert_eq!(platform.schedule_calls(), 1);
        assert!(!platform.alarms().is_empty(), "o seed tem lembretes");
    }
}
