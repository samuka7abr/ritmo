//! Porta `SettingsRepo`: tabela `setting` (chave e valor em texto).
//!
//! Sem linha = sem valor; os casos de uso aplicam o padrão (banco.md).

use crate::error::AppResult;

pub trait SettingsRepo {
    fn get_setting(&self, key: &str) -> AppResult<Option<String>>;

    /// Upsert de uma chave.
    fn set_setting(&self, key: &str, value: &str) -> AppResult<()>;

    /// Upsert de várias chaves numa transação.
    fn set_settings(&self, entries: &[(&str, &str)]) -> AppResult<()>;
}
