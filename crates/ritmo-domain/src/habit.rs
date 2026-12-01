//! Tipos centrais do hábito. Espelham a tabela `habit` (docs/dados/banco.md) e
//! o glossário de docs/dominio/README.md. Contrato compartilhado por todas as
//! camadas: mudar com cuidado.

use chrono::{NaiveDate, NaiveTime};

use crate::ids::HabitId;

/// `habit.kind` e `habit.category` (mesmo conjunto de valores).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum HabitKind {
    Generic,
    Workout,
    Food,
    Water,
    Reading,
    Study,
    Sleep,
}

impl HabitKind {
    pub const ALL: [HabitKind; 7] = [
        HabitKind::Generic,
        HabitKind::Workout,
        HabitKind::Food,
        HabitKind::Water,
        HabitKind::Reading,
        HabitKind::Study,
        HabitKind::Sleep,
    ];

    /// Valor gravado no banco.
    pub fn as_str(self) -> &'static str {
        match self {
            HabitKind::Generic => "generic",
            HabitKind::Workout => "workout",
            HabitKind::Food => "food",
            HabitKind::Water => "water",
            HabitKind::Reading => "reading",
            HabitKind::Study => "study",
            HabitKind::Sleep => "sleep",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|k| k.as_str() == s)
    }
}

/// Categoria visual (cor e ícone). Mesmo conjunto de `HabitKind`, independente dele.
pub type Category = HabitKind;

/// `habit.tracking`: como o progresso é medido.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Tracking {
    Checkbox,
    Subtasks,
    Counter,
    Duration,
    Quantity,
}

impl Tracking {
    pub const ALL: [Tracking; 5] = [
        Tracking::Checkbox,
        Tracking::Subtasks,
        Tracking::Counter,
        Tracking::Duration,
        Tracking::Quantity,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            Tracking::Checkbox => "checkbox",
            Tracking::Subtasks => "subtasks",
            Tracking::Counter => "counter",
            Tracking::Duration => "duration",
            Tracking::Quantity => "quantity",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|t| t.as_str() == s)
    }
}

/// `habit.frequency`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Frequency {
    Daily,
    Weekly,
    Monthly,
}

impl Frequency {
    pub fn as_str(self) -> &'static str {
        match self {
            Frequency::Daily => "daily",
            Frequency::Weekly => "weekly",
            Frequency::Monthly => "monthly",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "daily" => Some(Frequency::Daily),
            "weekly" => Some(Frequency::Weekly),
            "monthly" => Some(Frequency::Monthly),
            _ => None,
        }
    }
}

/// `habit.status` e `habit_status_period.status` (decisão D1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum HabitStatus {
    Active,
    Paused,
    Archived,
}

impl HabitStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            HabitStatus::Active => "active",
            HabitStatus::Paused => "paused",
            HabitStatus::Archived => "archived",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "active" => Some(HabitStatus::Active),
            "paused" => Some(HabitStatus::Paused),
            "archived" => Some(HabitStatus::Archived),
            _ => None,
        }
    }
}

/// Bitmask de dias da semana: dom=1, seg=2, ter=4, qua=8, qui=16, sex=32, sáb=64.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Weekdays(pub u8);

impl Weekdays {
    pub const ALL: Weekdays = Weekdays(127);

    /// Bit do dia da semana (`chrono::Weekday`).
    pub fn bit(day: chrono::Weekday) -> u8 {
        1 << day.num_days_from_sunday()
    }

    pub fn contains(self, day: chrono::Weekday) -> bool {
        self.0 & Self::bit(day) != 0
    }
}

/// Uma linha de `habit_status_period` (decisão D1). `to` = `None` é o período aberto.
/// `from` e `to` são inclusivos.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StatusPeriod {
    pub status: HabitStatus,
    pub from: NaiveDate,
    pub to: Option<NaiveDate>,
}

/// Configuração de um hábito (tabela `habit`, sem timestamps de auditoria).
#[derive(Debug, Clone, PartialEq)]
pub struct Habit {
    pub id: HabitId,
    pub name: String,
    pub description: Option<String>,
    pub kind: HabitKind,
    pub category: Category,
    /// Nome do arquivo em `assets/icons`, sem `.svg`.
    pub icon: String,
    pub color_index: u8,
    pub tracking: Tracking,
    pub unit: Option<String>,
    pub step_value: Option<f64>,
    /// `None` = igual à ideal (decisão D3). Sempre `None` em `Food` (decisão D5).
    pub goal_min: Option<f64>,
    /// Sempre `None` em `Food`: a meta vem de `nutrition_goal` (decisão D5).
    pub goal_ideal: Option<f64>,
    pub frequency: Frequency,
    pub weekdays: Weekdays,
    /// Dias do mês para `Monthly` (`habit.month_days`, ex.: "1,15").
    pub month_days: Vec<u8>,
    pub time_of_day: Option<NaiveTime>,
    pub start_date: NaiveDate,
    pub end_date: Option<NaiveDate>,
    pub auto_complete: bool,
    /// Cache do período aberto (decisão D1).
    pub status: HabitStatus,
    pub sort_order: i64,
}

/// Uma linha de `habit_log` (no máximo uma por hábito por dia).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct HabitLog {
    /// Valor acumulado (contador, duração, quantidade). Checkbox feito = `Some(1.0)` (D6).
    pub value: Option<f64>,
    /// Tri-estado (decisão D6): `None` sem override, `Some(true)` concluído, `Some(false)` desmarcado.
    pub manual_done: Option<bool>,
    pub skipped: bool,
    pub note: Option<String>,
}
