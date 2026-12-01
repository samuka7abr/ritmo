//! Persistência SQLite: migrations, seed e implementação das portas de dados.
//!
//! - [`db`]: abertura de conexão (pragmas) e migrations embutidas.
//! - [`seed`]: dados de desenvolvimento de `docs/dados/seed.md`.
//! - [`SqliteStore`]: as portas de `ritmo-app` (`HabitRepo`, `LogRepo`,
//!   `WaterRepo`, `NutritionRepo`, `SettingsRepo`, `TemplateRepo`) sobre uma
//!   conexão SQLite. Um arquivo por área em `src/repo/`.

pub mod db;
mod error;
mod repo;
pub mod seed;
mod store;

pub use db::{SCHEMA_VERSION, open, open_in_memory};
pub use error::StorageError;
pub use rusqlite::Connection;
pub use store::SqliteStore;
