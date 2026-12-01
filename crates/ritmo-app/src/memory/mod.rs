//! `MemoryStore`: as portas de dados em memória, para testes e prévia de UI.
//!
//! Um arquivo por área, como em `ports`. Os dados ficam num único `Mutex`,
//! então operações que cruzam áreas (cascade na exclusão de hábito) são
//! atômicas, como as transações do SQLite. Imita também as restrições do
//! banco que a aplicação deve respeitar (índices únicos de água e alimentação,
//! `CHECK`s), devolvendo `AppError::Conflict` ou `AppError::Storage`.

mod aggregates;
mod backup;
mod habits;
mod logs;
mod nutrition;
mod settings;
mod templates;
mod water;

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};

use crate::lock::lock;

#[derive(Debug, Default)]
struct Data {
    habits: habits::HabitsData,
    logs: logs::LogsData,
    water: water::WaterData,
    nutrition: nutrition::NutritionData,
    settings: settings::SettingsData,
    templates: templates::TemplatesData,
}

/// Implementa `HabitRepo`, `LogRepo`, `WaterRepo`, `NutritionRepo`,
/// `SettingsRepo`, `TemplateRepo` e `BackupRepo` (logo, `Store`).
#[derive(Debug, Default)]
pub struct MemoryStore {
    data: Mutex<Data>,
    /// Teste: `clear_aggregates` falha enquanto ligado.
    clear_aggregates_fails: Arc<AtomicBool>,
}

impl MemoryStore {
    pub fn new() -> Self {
        Self::default()
    }

    /// Chave que faz `clear_aggregates` devolver erro de armazenamento, para testar quem o
    /// chama. Pegue antes de entregar a store ao `App`.
    pub fn clear_aggregates_failure(&self) -> Arc<AtomicBool> {
        Arc::clone(&self.clear_aggregates_fails)
    }

    fn clear_aggregates_fails(&self) -> bool {
        self.clear_aggregates_fails.load(Ordering::Relaxed)
    }

    fn data(&self) -> MutexGuard<'_, Data> {
        lock(&self.data)
    }
}
