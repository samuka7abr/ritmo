//! Camada de aplicação: portas (traits) e casos de uso.
//!
//! - [`ports`]: o que a aplicação precisa de fora (dados, relógio, plataforma).
//!   Um arquivo por área, para o SQLite e a ponte Android implementarem sem
//!   conflito.
//! - [`memory`]: `MemoryStore`, implementação das portas de dados em memória
//!   (testes e prévia de UI).
//! - [`usecases`]: funções livres `pub fn caso(app: &App, ...)`, um arquivo por
//!   área. [`App`] só agrupa as portas.
//! - [`testing`]: relógio fixo, `NullPlatform` e construtores de hábito.

pub mod app;
pub mod error;
mod lock;
pub mod memory;
pub mod ports;
pub mod testing;
pub mod usecases;

pub use app::App;
pub use error::{AppError, AppResult, Entity, ValidationError};
pub use memory::MemoryStore;
pub use ports::{Clock, FixedClock, NullPlatform, Platform, Store, SystemClock};
