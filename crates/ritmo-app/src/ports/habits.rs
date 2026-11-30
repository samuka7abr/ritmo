//! Porta `HabitRepo`: hábitos, períodos de status, subtarefas, dependências,
//! lembretes e ordem.
//!
//! Contratos para a implementação SQLite (cada método que escreve é UMA
//! transação):
//!
//! - `create_habits`: `habit` + `habit_status_period` inicial + `subtask` +
//!   `habit_dependency` + `reminder`, de todos os registros, ou nada.
//! - `update_habit`: atualiza `habit` e substitui subtarefas (por id; as que
//!   saem apagam `subtask_log` por cascade), dependências e lembretes.
//! - `save_status_periods`: substitui os períodos do hábito e atualiza o cache
//!   `habit.status` e `status_changed_at` (decisão D1).
//! - Lembrete por intervalo: `reminder.time = window_start` (PROVISÓRIO,
//!   banco.md, pendência 10).

use chrono::{NaiveDate, NaiveDateTime, NaiveTime};
use ritmo_domain::habit::{
    Category, Frequency, Habit, HabitKind, StatusPeriod, Tracking, Weekdays,
};
use ritmo_domain::ids::{HabitId, SubtaskId};
use ritmo_domain::lifecycle::{HabitSnapshot, NewHabit, RecordCounts};
use ritmo_domain::reminders::{Reminder, ReminderSchedule};
use ritmo_domain::subtasks::DependencyEdge;

use crate::error::AppResult;

/// Campos graváveis de `habit`. `status`, `sort_order` e os timestamps não
/// entram: status só muda por `save_status_periods`, ordem por `set_habit_order`.
#[derive(Debug, Clone, PartialEq)]
pub struct HabitConfig {
    pub name: String,
    pub description: Option<String>,
    pub kind: HabitKind,
    pub category: Category,
    pub icon: String,
    pub color_index: u8,
    pub tracking: Tracking,
    pub unit: Option<String>,
    pub step_value: Option<f64>,
    pub goal_min: Option<f64>,
    pub goal_ideal: Option<f64>,
    pub frequency: Frequency,
    pub weekdays: Weekdays,
    pub month_days: Vec<u8>,
    pub time_of_day: Option<NaiveTime>,
    pub start_date: NaiveDate,
    pub end_date: Option<NaiveDate>,
    pub auto_complete: bool,
}

impl HabitConfig {
    /// Hábito diário, todos os dias, sem metas, com o ícone da categoria.
    pub fn new(
        name: impl Into<String>,
        kind: HabitKind,
        tracking: Tracking,
        start_date: NaiveDate,
    ) -> Self {
        HabitConfig {
            name: name.into(),
            description: None,
            kind,
            category: kind,
            icon: format!("cat-{}", kind.as_str()),
            color_index: 0,
            tracking,
            unit: None,
            step_value: None,
            goal_min: None,
            goal_ideal: None,
            frequency: Frequency::Daily,
            weekdays: Weekdays::ALL,
            month_days: Vec::new(),
            time_of_day: None,
            start_date,
            end_date: None,
            auto_complete: true,
        }
    }

    pub fn from_habit(habit: &Habit) -> Self {
        HabitConfig {
            name: habit.name.clone(),
            description: habit.description.clone(),
            kind: habit.kind,
            category: habit.category,
            icon: habit.icon.clone(),
            color_index: habit.color_index,
            tracking: habit.tracking,
            unit: habit.unit.clone(),
            step_value: habit.step_value,
            goal_min: habit.goal_min,
            goal_ideal: habit.goal_ideal,
            frequency: habit.frequency,
            weekdays: habit.weekdays,
            month_days: habit.month_days.clone(),
            time_of_day: habit.time_of_day,
            start_date: habit.start_date,
            end_date: habit.end_date,
            auto_complete: habit.auto_complete,
        }
    }

    pub fn from_snapshot(
        snapshot: &HabitSnapshot,
        start_date: NaiveDate,
        end_date: Option<NaiveDate>,
    ) -> Self {
        HabitConfig {
            name: snapshot.name.clone(),
            description: snapshot.description.clone(),
            kind: snapshot.kind,
            category: snapshot.category,
            icon: snapshot.icon.clone(),
            color_index: snapshot.color_index,
            tracking: snapshot.tracking,
            unit: snapshot.unit.clone(),
            step_value: snapshot.step_value,
            goal_min: snapshot.goal_min,
            goal_ideal: snapshot.goal_ideal,
            frequency: snapshot.frequency,
            weekdays: snapshot.weekdays,
            month_days: snapshot.month_days.clone(),
            time_of_day: snapshot.time_of_day,
            start_date,
            end_date,
            auto_complete: snapshot.auto_complete,
        }
    }
}

/// Subtarefa do formulário. `id` presente mantém a subtarefa (e os registros
/// dela); ausente cria. A posição é o índice na lista.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SubtaskInput {
    pub id: Option<SubtaskId>,
    pub name: String,
    pub detail: Option<String>,
}

impl SubtaskInput {
    pub fn new(name: impl Into<String>) -> Self {
        SubtaskInput {
            id: None,
            name: name.into(),
            detail: None,
        }
    }
}

/// Lembrete do formulário (sem id: a lista é substituída por inteiro).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReminderDraft {
    pub schedule: ReminderSchedule,
    pub only_if_pending: bool,
    pub enabled: bool,
}

impl ReminderDraft {
    pub fn at(time: NaiveTime) -> Self {
        ReminderDraft {
            schedule: ReminderSchedule::At(time),
            only_if_pending: false,
            enabled: true,
        }
    }
}

impl From<&Reminder> for ReminderDraft {
    fn from(reminder: &Reminder) -> Self {
        ReminderDraft {
            schedule: reminder.schedule,
            only_if_pending: reminder.only_if_pending,
            enabled: reminder.enabled,
        }
    }
}

/// Tudo que o formulário de hábito grava.
#[derive(Debug, Clone, PartialEq)]
pub struct HabitWrite {
    pub config: HabitConfig,
    pub subtasks: Vec<SubtaskInput>,
    /// Hábitos dos quais este depende (`habit_dependency.depends_on_id`).
    pub dependencies: Vec<HabitId>,
    pub reminders: Vec<ReminderDraft>,
}

impl HabitWrite {
    pub fn new(config: HabitConfig) -> Self {
        HabitWrite {
            config,
            subtasks: Vec::new(),
            dependencies: Vec::new(),
            reminders: Vec::new(),
        }
    }

    /// Hábito vindo de duplicação ou template: sem lembretes nem dependências.
    pub fn from_new_habit(new: &NewHabit) -> Self {
        HabitWrite {
            config: HabitConfig::from_snapshot(&new.config, new.start_date, new.end_date),
            subtasks: new
                .config
                .subtasks
                .iter()
                .map(|s| SubtaskInput {
                    id: None,
                    name: s.name.clone(),
                    detail: s.detail.clone(),
                })
                .collect(),
            dependencies: Vec::new(),
            reminders: Vec::new(),
        }
    }
}

/// Um hábito a criar, com a ordem e o período inicial (`active` a partir de
/// `start_date`, PROVISÓRIO).
#[derive(Debug, Clone, PartialEq)]
pub struct NewHabitRecord {
    pub write: HabitWrite,
    pub sort_order: i64,
    pub initial_period: StatusPeriod,
}

/// Uma linha de `subtask`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Subtask {
    pub id: SubtaskId,
    pub habit_id: HabitId,
    pub position: i64,
    pub name: String,
    pub detail: Option<String>,
}

pub trait HabitRepo {
    /// Cria os hábitos na ordem dada, tudo ou nada. Devolve os ids na mesma
    /// ordem. Índice único de água/alimentação violado: `AppError::Conflict`.
    fn create_habits(
        &self,
        records: &[NewHabitRecord],
        now: NaiveDateTime,
    ) -> AppResult<Vec<HabitId>>;

    /// `AppError::NotFound` se o hábito não existe.
    fn update_habit(&self, id: HabitId, write: &HabitWrite, now: NaiveDateTime) -> AppResult<()>;

    /// Exclui com cascade (registros, subtarefas, lembretes, períodos, água,
    /// refeições). `false` se o hábito não existia.
    fn delete_habit(&self, id: HabitId) -> AppResult<bool>;

    fn habit(&self, id: HabitId) -> AppResult<Option<Habit>>;

    /// Todos os hábitos não excluídos (ativos, pausados e arquivados), por
    /// `sort_order` e depois `id`.
    fn habits(&self) -> AppResult<Vec<Habit>>;

    /// Substitui os períodos de status do hábito. Exige exatamente um período
    /// aberto. Atualiza `habit.status` e `status_changed_at`.
    fn save_status_periods(
        &self,
        id: HabitId,
        periods: &[StatusPeriod],
        now: NaiveDateTime,
    ) -> AppResult<()>;

    /// Períodos do hábito, por `from`.
    fn status_periods(&self, id: HabitId) -> AppResult<Vec<StatusPeriod>>;

    /// Períodos de todos os hábitos (linhas planas).
    fn all_status_periods(&self) -> AppResult<Vec<(HabitId, StatusPeriod)>>;

    /// Subtarefas do hábito, por `position`.
    fn subtasks(&self, habit_id: HabitId) -> AppResult<Vec<Subtask>>;

    fn all_subtasks(&self) -> AppResult<Vec<Subtask>>;

    fn subtask(&self, id: SubtaskId) -> AppResult<Option<Subtask>>;

    /// Arestas em que `habit_id` é o dependente.
    fn dependencies(&self, habit_id: HabitId) -> AppResult<Vec<DependencyEdge>>;

    fn all_dependencies(&self) -> AppResult<Vec<DependencyEdge>>;

    fn reminders(&self, habit_id: HabitId) -> AppResult<Vec<Reminder>>;

    fn all_reminders(&self) -> AppResult<Vec<(HabitId, Reminder)>>;

    /// `sort_order = índice` para cada id da lista, numa transação.
    fn set_habit_order(&self, order: &[HabitId]) -> AppResult<()>;

    /// Contagem de linhas que a exclusão apagaria (diálogo de exclusão).
    fn record_counts(&self, id: HabitId) -> AppResult<RecordCounts>;
}
