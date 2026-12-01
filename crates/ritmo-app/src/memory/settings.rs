//! `SettingsRepo` em memória. Começa vazio: os casos de uso aplicam o padrão
//! quando a chave não existe, igual ao que o código faz com o SQLite.

use std::collections::BTreeMap;

use super::MemoryStore;
use crate::error::AppResult;
use crate::ports::settings::SettingsRepo;

#[derive(Debug, Default)]
pub(super) struct SettingsData {
    values: BTreeMap<String, String>,
}

impl SettingsData {
    /// Apaga as chaves dadas (apagar todos os dados: `backup.last_at`, "Dia completo exibido").
    pub(super) fn remove_keys(&mut self, keys: &[&str]) {
        for key in keys {
            self.values.remove(*key);
        }
    }
}

impl SettingsRepo for MemoryStore {
    fn get_setting(&self, key: &str) -> AppResult<Option<String>> {
        Ok(self.data().settings.values.get(key).cloned())
    }

    fn set_setting(&self, key: &str, value: &str) -> AppResult<()> {
        self.data()
            .settings
            .values
            .insert(key.to_string(), value.to_string());
        Ok(())
    }

    fn set_settings(&self, entries: &[(&str, &str)]) -> AppResult<()> {
        let mut guard = self.data();
        for (key, value) in entries {
            guard
                .settings
                .values
                .insert((*key).to_string(), (*value).to_string());
        }
        Ok(())
    }
}
