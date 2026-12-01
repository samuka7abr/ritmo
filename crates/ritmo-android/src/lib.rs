//! Ponte de plataforma: implementa a porta `Platform` de `ritmo-app` (alarmes, tema do sistema,
//! vibração, seletor de arquivos de backup, permissão de notificações).
//!
//! - **Android** ([`android`], só no alvo Android): chama, por JNI, o módulo Kotlin do projeto Gradle
//!   em `android/` (`xyz.ritmo.app.RitmoBridge`).
//! - **Fora do Android** ([`DesktopPlatform`]): só para desenvolver as telas no desktop. PROVISÓRIO.
//!
//! [`platform`] devolve a certa para o alvo. A ponte não conhece SQLite nem a UI (regras 5 e 6 de
//! docs/arquitetura/estrutura-do-projeto.md); o que o Kotlin pede ao Rust com o app fechado
//! (reagendar, "Concluir") fica na composição (`crates/ritmo`), que enxerga o banco.
//!
//! A feature `host-check` só liga o código JNI no host, para o compilador checá-lo sem NDK
//! (`cargo check -p ritmo-android --features host-check`). Não é um modo de execução.

mod desktop;
pub mod wire;

#[cfg(any(target_os = "android", feature = "host-check"))]
pub mod android;

pub use desktop::DesktopPlatform;
use ritmo_app::Platform;

/// A plataforma do alvo atual. Chame na thread da UI (no Android, a que roda `android_main`, depois
/// de o `android-activity` iniciar).
#[cfg(target_os = "android")]
pub fn platform() -> Box<dyn Platform> {
    match android::AndroidPlatform::from_ndk_context() {
        Some(platform) => Box::new(platform),
        // Sem `ndk_context` o app nem chegou aqui; a plataforma neutra evita derrubá-lo.
        None => Box::new(ritmo_app::NullPlatform::new()),
    }
}

/// A plataforma do alvo atual: fora do Android, a `DesktopPlatform` (PROVISÓRIO, só desenvolvimento).
#[cfg(not(target_os = "android"))]
pub fn platform() -> Box<dyn Platform> {
    Box::new(DesktopPlatform::new())
}
