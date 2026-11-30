//! Portas: traits definidas na aplicação e implementadas fora dela.
//!
//! Um arquivo por área de dados. `Store` junta todas; `Clock` e `Platform` são
//! as bordas de relógio e de plataforma.

pub mod clock;
pub mod habits;
pub mod logs;
pub mod nutrition;
pub mod platform;
pub mod settings;
pub mod templates;
pub mod water;

pub use clock::{Clock, FixedClock, SystemClock};
pub use habits::{
    HabitConfig, HabitRepo, HabitWrite, NewHabitRecord, ReminderDraft, Subtask, SubtaskInput,
};
pub use logs::{HabitLogRow, LogRepo};
pub use nutrition::{NutrientDef, NutritionRepo};
pub use platform::{NullPlatform, Platform};
pub use settings::SettingsRepo;
pub use templates::{NewTemplate, Template, TemplateRepo};
pub use water::{NewWaterEntry, WaterRepo};

/// Todas as portas de dados. Quem implementa as seis traits e é `Send` já é
/// um `Store`.
pub trait Store:
    HabitRepo + LogRepo + WaterRepo + NutritionRepo + SettingsRepo + TemplateRepo + Send
{
}

impl<T> Store for T where
    T: HabitRepo + LogRepo + WaterRepo + NutritionRepo + SettingsRepo + TemplateRepo + Send
{
}
