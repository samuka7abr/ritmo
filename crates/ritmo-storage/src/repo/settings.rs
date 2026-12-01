//! `SettingsRepo` sobre SQLite: tabela `setting` (chave e valor em texto).
//!
//! A migration `0001` já insere os padrões (`INSERT OR IGNORE`), então
//! `get_setting` de uma chave padrão devolve o valor padrão; o `MemoryStore`
//! começa vazio e os casos de uso aplicam o padrão quando a chave não existe.
//! O resultado para a aplicação é o mesmo.

use ritmo_app::AppResult;
use ritmo_app::ports::settings::SettingsRepo;
use rusqlite::{Connection, OptionalExtension};

use crate::store::SqliteStore;

fn upsert(conn: &Connection, key: &str, value: &str) -> rusqlite::Result<()> {
    conn.prepare_cached(
        "INSERT INTO setting (key, value) VALUES (?1, ?2) \
         ON CONFLICT (key) DO UPDATE SET value = excluded.value",
    )?
    .execute([key, value])?;
    Ok(())
}

impl SettingsRepo for SqliteStore {
    fn get_setting(&self, key: &str) -> AppResult<Option<String>> {
        self.read(|conn| {
            let value = conn
                .prepare_cached("SELECT value FROM setting WHERE key = ?1")?
                .query_row([key], |row| row.get(0))
                .optional()?;
            Ok(value)
        })
    }

    fn set_setting(&self, key: &str, value: &str) -> AppResult<()> {
        self.write(|conn| Ok(upsert(conn, key, value)?))
    }

    fn set_settings(&self, entries: &[(&str, &str)]) -> AppResult<()> {
        self.write(|conn| {
            for (key, value) in entries {
                upsert(conn, key, value)?;
            }
            Ok(())
        })
    }
}
