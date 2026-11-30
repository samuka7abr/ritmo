//! Persistência SQLite: migrations, seed e implementação das portas.
//!
//! - [`db`]: abertura de conexão (pragmas) e migrations embutidas.
//! - [`seed`]: dados de desenvolvimento de `docs/dados/seed.md`.
//!
//! repositórios: um arquivo por área em src/repo/<area>.rs (onda 1 fase B)

pub mod db;
mod error;
pub mod seed;

pub use db::{SCHEMA_VERSION, open, open_in_memory};
pub use error::StorageError;
pub use rusqlite::Connection;
