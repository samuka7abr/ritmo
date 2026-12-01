//! `SqliteStore`: as portas de dados da aplicação sobre uma conexão SQLite.
//!
//! As traits de `ritmo-app` (`HabitRepo`, `LogRepo`, `WaterRepo`,
//! `NutritionRepo`, `SettingsRepo`, `TemplateRepo`) exigem `Send`. `Connection`
//! é `Send` mas não `Sync`, então fica atrás de um `Mutex`: uma operação por vez,
//! e cada método que escreve roda numa única transação.

use std::path::Path;
use std::sync::{Mutex, MutexGuard, PoisonError};

use chrono::NaiveDate;
use ritmo_app::AppResult;
use rusqlite::{Connection, Transaction, TransactionBehavior};

use crate::repo::{Res, storage_error};
use crate::{StorageError, db, seed};

/// Implementa `HabitRepo`, `LogRepo`, `WaterRepo`, `NutritionRepo`,
/// `SettingsRepo` e `TemplateRepo` (logo, `Store`) sobre SQLite.
#[derive(Debug)]
pub struct SqliteStore {
    conn: Mutex<Connection>,
}

impl SqliteStore {
    /// Abre (ou cria) o banco em arquivo: foreign keys, WAL e migrations
    /// pendentes (`db::open`).
    pub fn open(path: impl AsRef<Path>) -> Result<Self, StorageError> {
        Ok(Self::from_connection(db::open(path)?))
    }

    /// Banco em memória já migrado, para testes e ferramentas.
    pub fn open_in_memory() -> Result<Self, StorageError> {
        Ok(Self::from_connection(db::open_in_memory()?))
    }

    /// Usa uma conexão já aberta. Ela deve vir de `db::open` ou
    /// `db::open_in_memory` (ou ter passado por `db::enable_foreign_keys` e
    /// `db::migrate`): sem `foreign_keys = ON` o cascade não funciona.
    pub fn from_connection(conn: Connection) -> Self {
        SqliteStore {
            conn: Mutex::new(conn),
        }
    }

    /// Acesso direto à conexão (seed, backup, consultas de diagnóstico). Segura
    /// a trava durante `f`: não chame métodos das portas lá dentro.
    pub fn with_conn<R>(&self, f: impl FnOnce(&mut Connection) -> R) -> R {
        let mut guard = self.lock();
        let conn: &mut Connection = &mut guard;
        f(conn)
    }

    /// Carrega o seed de desenvolvimento (`docs/dados/seed.md`) com `today` como
    /// "hoje". Exige banco recém-migrado e sem hábitos (`seed::seed`).
    pub fn seed_reference(&self, today: NaiveDate) -> Result<(), StorageError> {
        self.with_conn(|conn| seed::seed(conn, today))
    }

    /// A trava ignora envenenamento: cada operação ou termina a transação ou a
    /// desfaz ao sair (a `Transaction` faz rollback no `drop`).
    fn lock(&self) -> MutexGuard<'_, Connection> {
        self.conn.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Leitura (ou escrita de um único comando) sem transação explícita.
    pub(crate) fn read<T>(&self, f: impl FnOnce(&Connection) -> Res<T>) -> AppResult<T> {
        let guard = self.lock();
        let conn: &Connection = &guard;
        Ok(f(conn)?)
    }

    /// Uma transação: confirma se `f` devolve `Ok`, desfaz tudo se devolve
    /// `Err`. `Immediate` pega a trava de escrita já no início, sem o risco de
    /// falhar ao promover uma leitura (`SQLITE_BUSY`) quando houver outra
    /// conexão no mesmo arquivo (backup).
    pub(crate) fn write<T>(&self, f: impl FnOnce(&Transaction<'_>) -> Res<T>) -> AppResult<T> {
        let mut guard = self.lock();
        let tx = guard
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|error| storage_error(&error))?;
        let value = f(&tx)?;
        tx.commit().map_err(|error| storage_error(&error))?;
        Ok(value)
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use ritmo_app::AppError;

    use super::*;
    use crate::repo::Fail;

    fn store() -> SqliteStore {
        SqliteStore::open_in_memory().expect("banco em memória")
    }

    fn settings_named_test(store: &SqliteStore) -> i64 {
        store
            .with_conn(|conn| {
                conn.query_row(
                    "SELECT COUNT(*) FROM setting WHERE key = 'teste'",
                    [],
                    |row| row.get(0),
                )
            })
            .expect("consulta")
    }

    #[test]
    fn a_failed_write_is_rolled_back_whole() {
        let store = store();
        let result: AppResult<()> = store.write(|conn| {
            conn.execute("INSERT INTO setting (key, value) VALUES ('teste', '1')", [])?;
            Err(Fail::App(AppError::Storage("falhou no meio".to_string())))
        });
        assert_eq!(result, Err(AppError::Storage("falhou no meio".to_string())));
        assert_eq!(settings_named_test(&store), 0);
    }

    #[test]
    fn a_sql_error_rolls_back_and_becomes_a_storage_error() {
        let store = store();
        let result: AppResult<()> = store.write(|conn| {
            conn.execute("INSERT INTO setting (key, value) VALUES ('teste', '1')", [])?;
            conn.execute("INSERT INTO tabela_que_nao_existe VALUES (1)", [])?;
            Ok(())
        });
        assert!(matches!(result, Err(AppError::Storage(_))), "{result:?}");
        assert_eq!(settings_named_test(&store), 0);
    }

    #[test]
    fn a_committed_write_is_visible_to_the_next_read() {
        let store = store();
        let result: AppResult<()> = store.write(|conn| {
            conn.execute("INSERT INTO setting (key, value) VALUES ('teste', '1')", [])?;
            Ok(())
        });
        assert_eq!(result, Ok(()));
        assert_eq!(settings_named_test(&store), 1);
    }

    #[test]
    fn a_panic_while_holding_the_lock_does_not_brick_the_store() {
        let store = Arc::new(store());
        let crashing = Arc::clone(&store);
        let joined = std::thread::spawn(move || {
            crashing.with_conn(|_| panic!("pânico com a conexão em uso"));
        })
        .join();
        assert!(joined.is_err());
        assert_eq!(settings_named_test(&store), 0);
    }
}
