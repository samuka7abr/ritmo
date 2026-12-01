//! `BackupRepo` em memória: só para testes e prévia de UI.
//!
//! Não há arquivo SQLite aqui. `export_to` grava um arquivo marcador e `import_from` só confere
//! o marcador (não troca os dados). Quem testa o formato de verdade é o `SqliteStore`
//! (`ritmo-storage/tests/backup.rs`). `wipe_user_data` apaga de verdade, como o SQLite.

use std::path::Path;

use chrono::NaiveDate;
use ritmo_domain::backup::BackupFileProblem;

use super::MemoryStore;
use super::habits::HabitsData;
use super::logs::LogsData;
use super::nutrition::NutritionData;
use super::water::WaterData;
use crate::error::{AppError, AppResult};
use crate::ports::backup::{BackupRepo, BackupStats};
use crate::ports::logs::LogRepo;
use crate::ports::nutrition::NutritionRepo;

/// Conteúdo do arquivo que `export_to` grava e `import_from` reconhece.
const MARKER: &[u8] = b"ritmo-memory-backup\n";

/// Chaves de `setting` que "apagar todos os dados" remove (as demais ficam, PROVISÓRIO).
const WIPED_SETTINGS: [&str; 2] = ["backup.last_at", "ui.day_complete_shown_on"];

impl BackupRepo for MemoryStore {
    fn export_to(&self, path: &Path) -> AppResult<()> {
        std::fs::write(path, MARKER)
            .map_err(|error| AppError::Storage(format!("não gravou o backup: {error}")))
    }

    fn import_from(&self, path: &Path) -> AppResult<()> {
        let bytes = std::fs::read(path)
            .map_err(|error| AppError::Storage(format!("não leu o backup: {error}")))?;
        if bytes == MARKER {
            Ok(())
        } else {
            Err(BackupFileProblem::NotADatabase.into())
        }
    }

    fn wipe_user_data(&self) -> AppResult<()> {
        let mut guard = self.data();
        guard.habits = HabitsData::default();
        guard.logs = LogsData::default();
        guard.water = WaterData::default();
        // Recria o catálogo de nutrientes, que é o mesmo da migration.
        guard.nutrition = NutritionData::default();
        guard.templates.remove_user_templates();
        guard.settings.remove_keys(&WIPED_SETTINGS);
        Ok(())
    }

    fn stats(&self) -> AppResult<BackupStats> {
        let habit_logs = self
            .habit_logs_between(NaiveDate::MIN, NaiveDate::MAX)?
            .len();
        let subtask_logs = self
            .subtask_logs_between(NaiveDate::MIN, NaiveDate::MAX)?
            .len();
        let meals = self.meals_between(NaiveDate::MIN, NaiveDate::MAX)?.len();
        let water = self.data().water.entry_total();
        Ok(BackupStats {
            size_bytes: 0,
            record_count: (habit_logs + subtask_logs + meals + water) as u64,
        })
    }
}
