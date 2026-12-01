//! Erros da aplicação. Erros de domínio entram em `Validation`; erro de banco
//! ou de plataforma nunca derruba o app: sobe até a UI, que mostra mensagem.

use std::fmt;

use ritmo_domain::backup::BackupFileProblem;
use ritmo_domain::habit::HabitKind;
use ritmo_domain::lifecycle::LifecycleError;
use ritmo_domain::nutrition::{AmountError, FieldError};
use ritmo_domain::reminders::ReminderError;
use ritmo_domain::subtasks::{DependencyError, SubtaskConfigError};
use ritmo_domain::water::WaterError;
use thiserror::Error;

pub type AppResult<T> = Result<T, AppError>;

/// Entidade que um `NotFound` cita.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Entity {
    Habit,
    Subtask,
    WaterEntry,
    Meal,
    SavedMeal,
    Template,
}

impl fmt::Display for Entity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = match self {
            Entity::Habit => "hábito",
            Entity::Subtask => "subtarefa",
            Entity::WaterEntry => "registro de água",
            Entity::Meal => "refeição",
            Entity::SavedMeal => "refeição salva",
            Entity::Template => "template",
        };
        f.write_str(name)
    }
}

#[derive(Debug, Clone, PartialEq, Error)]
pub enum AppError {
    #[error("{entity} {id} não encontrado")]
    NotFound { entity: Entity, id: i64 },
    #[error(transparent)]
    Validation(#[from] ValidationError),
    /// "Registro rápido" de água ou refeição sem o hábito cadastrado (decisão
    /// D4): a UI abre a criação dele em vez de registrar.
    #[error("não existe hábito do tipo {0:?}")]
    MissingHabit(HabitKind),
    /// O armazenamento recusou por restrição (índice único, `CHECK`).
    #[error("conflito: {0}")]
    Conflict(String),
    #[error("erro de armazenamento: {0}")]
    Storage(String),
    #[error("erro de plataforma: {0}")]
    Platform(String),
}

impl AppError {
    pub fn not_found(entity: Entity, id: i64) -> Self {
        AppError::NotFound { entity, id }
    }
}

/// Regra violada antes de gravar. Nada é gravado quando um destes sai.
#[derive(Debug, Clone, PartialEq, Error)]
pub enum ValidationError {
    #[error("dê um nome")]
    EmptyName,
    #[error("escolha ao menos um dia da semana")]
    NoWeekdays,
    #[error("o mecanismo do hábito não aceita esta operação")]
    WrongMechanism,
    #[error("valor inválido")]
    InvalidValue,
    #[error("o tipo de um hábito de água ou alimentação não pode mudar")]
    KindChangeNotAllowed,
    #[error("template embutido não pode ser excluído")]
    BuiltinTemplate,
    #[error(transparent)]
    Water(#[from] WaterError),
    #[error(transparent)]
    Dependency(#[from] DependencyError),
    #[error(transparent)]
    Lifecycle(#[from] LifecycleError),
    #[error(transparent)]
    SubtaskConfig(#[from] SubtaskConfigError),
    #[error(transparent)]
    Reminder(#[from] ReminderError),
    #[error(transparent)]
    Nutrient(#[from] FieldError),
    #[error(transparent)]
    Amount(#[from] AmountError),
    /// Arquivo de backup que não pode ser importado (o banco atual fica intacto).
    #[error(transparent)]
    Backup(#[from] BackupFileProblem),
}

/// `?` direto sobre erros de domínio, que viram `Validation`.
macro_rules! validation_from {
    ($($error:ty),* $(,)?) => {
        $(
            impl From<$error> for AppError {
                fn from(error: $error) -> Self {
                    AppError::Validation(ValidationError::from(error))
                }
            }
        )*
    };
}

validation_from!(
    WaterError,
    DependencyError,
    LifecycleError,
    SubtaskConfigError,
    ReminderError,
    FieldError,
    AmountError,
    BackupFileProblem,
);
