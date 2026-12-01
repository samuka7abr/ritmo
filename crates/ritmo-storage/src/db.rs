//! Abertura de conexão e migrations (docs/dados/banco.md, "Pragmas" e "Migrations").
//!
//! Toda conexão do app passa por aqui: `PRAGMA foreign_keys = ON` vem antes de qualquer
//! migration (o SQLite ignora a troca desse pragma dentro de uma transação) e banco de versão
//! mais nova que a do app é recusado sem alteração.

use std::path::Path;

use rusqlite::Connection;
use rusqlite_migration::{M, Migrations};

use crate::StorageError;

/// Migrations embutidas, em ordem. A versão do esquema (`PRAGMA user_version`) é a posição
/// da última aplicada. Nunca editar uma migration já aplicada: acrescentar outra no fim.
const MIGRATION_LIST: &[M<'static>] = &[
    M::up(include_str!("../migrations/0001_initial.sql")),
    M::up(include_str!("../migrations/0400_daily_aggregates.sql")),
];
const MIGRATIONS: Migrations<'static> = Migrations::from_slice(MIGRATION_LIST);

/// Versão do esquema que este build conhece (número de migrations embutidas).
pub const SCHEMA_VERSION: u32 = MIGRATION_LIST.len() as u32;

/// Abre (ou cria) o banco em arquivo: foreign keys, WAL e migrations pendentes.
///
/// Recusa com [`StorageError::SchemaTooNew`] um arquivo de versão maior que
/// [`SCHEMA_VERSION`], antes de qualquer escrita (inclusive a troca para WAL).
pub fn open(path: impl AsRef<Path>) -> Result<Connection, StorageError> {
    let mut conn = Connection::open(path)?;
    enable_foreign_keys(&conn)?;
    ensure_supported_version(&conn)?;
    enable_wal(&conn)?;
    MIGRATIONS.to_latest(&mut conn)?;
    Ok(conn)
}

/// Abre um banco em memória já migrado (testes e ferramentas). Sem WAL: não existe em memória.
pub fn open_in_memory() -> Result<Connection, StorageError> {
    let mut conn = Connection::open_in_memory()?;
    enable_foreign_keys(&conn)?;
    MIGRATIONS.to_latest(&mut conn)?;
    Ok(conn)
}

/// Aplica as migrations pendentes numa conexão já aberta (por exemplo, depois de importar um
/// backup mais antigo). Recusa versão maior que [`SCHEMA_VERSION`] sem alterar o banco.
///
/// A conexão deve ter passado por [`enable_foreign_keys`].
pub fn migrate(conn: &mut Connection) -> Result<(), StorageError> {
    ensure_supported_version(conn)?;
    MIGRATIONS.to_latest(conn)?;
    Ok(())
}

/// Liga `PRAGMA foreign_keys` na conexão e confere que ficou ligado. Vale por conexão e não
/// fica gravado no arquivo: toda conexão aberta fora de [`open`] (importação, backup) precisa
/// chamar isto.
pub fn enable_foreign_keys(conn: &Connection) -> Result<(), StorageError> {
    conn.pragma_update(None, "foreign_keys", true)?;
    let on: bool = conn.pragma_query_value(None, "foreign_keys", |row| row.get(0))?;
    if on {
        Ok(())
    } else {
        Err(StorageError::ForeignKeysUnavailable)
    }
}

/// `PRAGMA user_version` do banco (0 = sem migrations aplicadas).
pub fn schema_version(conn: &Connection) -> Result<u32, StorageError> {
    let raw: i64 = conn.pragma_query_value(None, "user_version", |row| row.get(0))?;
    u32::try_from(raw).map_err(|_| StorageError::InvalidUserVersion(raw))
}

fn ensure_supported_version(conn: &Connection) -> Result<(), StorageError> {
    let found = schema_version(conn)?;
    if found > SCHEMA_VERSION {
        return Err(StorageError::SchemaTooNew {
            found,
            supported: SCHEMA_VERSION,
        });
    }
    Ok(())
}

fn enable_wal(conn: &Connection) -> Result<(), StorageError> {
    let mode: String =
        conn.pragma_update_and_check(None, "journal_mode", "WAL", |row| row.get(0))?;
    if mode.eq_ignore_ascii_case("wal") {
        Ok(())
    } else {
        Err(StorageError::WalUnavailable(mode))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_migrations_are_valid() {
        MIGRATIONS
            .validate()
            .expect("as migrations embutidas devem aplicar em banco vazio");
    }

    #[test]
    fn schema_version_matches_number_of_migrations() {
        assert_eq!(SCHEMA_VERSION as usize, MIGRATION_LIST.len());
    }
}
