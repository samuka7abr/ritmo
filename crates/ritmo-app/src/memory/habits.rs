//! `HabitRepo` em memória.

use std::collections::{BTreeMap, HashSet};

use chrono::NaiveDateTime;
use ritmo_domain::habit::{Habit, HabitKind, HabitStatus, StatusPeriod};
use ritmo_domain::ids::{HabitId, ReminderId, SubtaskId};
use ritmo_domain::lifecycle::{RecordCounts, is_singleton_kind};
use ritmo_domain::reminders::Reminder;
use ritmo_domain::subtasks::DependencyEdge;

use super::MemoryStore;
use crate::error::{AppError, AppResult, Entity};
use crate::ports::habits::{HabitConfig, HabitRepo, HabitWrite, NewHabitRecord, Subtask};

#[derive(Debug, Default)]
pub(super) struct HabitsData {
    last_habit: i64,
    last_subtask: i64,
    last_reminder: i64,
    habits: BTreeMap<HabitId, Habit>,
    periods: BTreeMap<HabitId, Vec<StatusPeriod>>,
    subtasks: Vec<Subtask>,
    dependencies: Vec<DependencyEdge>,
    reminders: Vec<(HabitId, Reminder)>,
}

impl HabitsData {
    pub(super) fn contains(&self, id: HabitId) -> bool {
        self.habits.contains_key(&id)
    }

    pub(super) fn has_subtask(&self, id: SubtaskId) -> bool {
        self.subtasks.iter().any(|s| s.id == id)
    }

    fn subtask_ids_of(&self, habit_id: HabitId) -> Vec<SubtaskId> {
        self.subtasks
            .iter()
            .filter(|s| s.habit_id == habit_id)
            .map(|s| s.id)
            .collect()
    }

    fn insert(&mut self, record: &NewHabitRecord) -> HabitId {
        self.last_habit += 1;
        let id = HabitId(self.last_habit);
        let write = &record.write;
        self.habits.insert(
            id,
            habit_from_config(
                id,
                &write.config,
                record.initial_period.status,
                record.sort_order,
            ),
        );
        self.periods.insert(id, vec![record.initial_period]);
        self.replace_subtasks(id, write);
        self.replace_dependencies(id, write);
        self.replace_reminders(id, write);
        id
    }

    /// Mantém as subtarefas com id, cria as novas e remove as que saíram.
    /// Devolve os ids removidos.
    fn replace_subtasks(&mut self, habit_id: HabitId, write: &HabitWrite) -> Vec<SubtaskId> {
        let kept: HashSet<SubtaskId> = write.subtasks.iter().filter_map(|s| s.id).collect();
        let removed: Vec<SubtaskId> = self
            .subtask_ids_of(habit_id)
            .into_iter()
            .filter(|id| !kept.contains(id))
            .collect();
        self.subtasks
            .retain(|s| s.habit_id != habit_id || kept.contains(&s.id));
        for (index, input) in write.subtasks.iter().enumerate() {
            let position = index as i64;
            match input.id {
                Some(id) => {
                    if let Some(existing) = self.subtasks.iter_mut().find(|s| s.id == id) {
                        existing.position = position;
                        existing.name = input.name.clone();
                        existing.detail = input.detail.clone();
                    }
                }
                None => {
                    self.last_subtask += 1;
                    self.subtasks.push(Subtask {
                        id: SubtaskId(self.last_subtask),
                        habit_id,
                        position,
                        name: input.name.clone(),
                        detail: input.detail.clone(),
                    });
                }
            }
        }
        removed
    }

    fn replace_dependencies(&mut self, habit_id: HabitId, write: &HabitWrite) {
        self.dependencies.retain(|e| e.habit != habit_id);
        for depends_on in &write.dependencies {
            let edge = DependencyEdge {
                habit: habit_id,
                depends_on: *depends_on,
            };
            if !self.dependencies.contains(&edge) {
                self.dependencies.push(edge);
            }
        }
    }

    fn replace_reminders(&mut self, habit_id: HabitId, write: &HabitWrite) {
        self.reminders.retain(|(owner, _)| *owner != habit_id);
        for draft in &write.reminders {
            self.last_reminder += 1;
            self.reminders.push((
                habit_id,
                Reminder {
                    id: ReminderId(self.last_reminder),
                    schedule: draft.schedule,
                    only_if_pending: draft.only_if_pending,
                    enabled: draft.enabled,
                },
            ));
        }
    }

    /// Remove tudo que depende do hábito. Devolve as subtarefas removidas.
    fn remove_dependents(&mut self, habit_id: HabitId) -> Vec<SubtaskId> {
        let subtasks = self.subtask_ids_of(habit_id);
        self.subtasks.retain(|s| s.habit_id != habit_id);
        self.periods.remove(&habit_id);
        self.dependencies
            .retain(|e| e.habit != habit_id && e.depends_on != habit_id);
        self.reminders.retain(|(owner, _)| *owner != habit_id);
        subtasks
    }
}

fn habit_from_config(
    id: HabitId,
    config: &HabitConfig,
    status: HabitStatus,
    sort_order: i64,
) -> Habit {
    Habit {
        id,
        name: config.name.clone(),
        description: config.description.clone(),
        kind: config.kind,
        category: config.category,
        icon: config.icon.clone(),
        color_index: config.color_index,
        tracking: config.tracking,
        unit: config.unit.clone(),
        step_value: config.step_value,
        goal_min: config.goal_min,
        goal_ideal: config.goal_ideal,
        frequency: config.frequency,
        weekdays: config.weekdays,
        month_days: config.month_days.clone(),
        time_of_day: config.time_of_day,
        start_date: config.start_date,
        end_date: config.end_date,
        auto_complete: config.auto_complete,
        status,
        sort_order,
    }
}

/// `CHECK (goal_min IS NULL OR goal_ideal IS NULL OR goal_min <= goal_ideal)`.
fn check_goals(config: &HabitConfig) -> AppResult<()> {
    match (config.goal_min, config.goal_ideal) {
        (Some(min), Some(ideal)) if min > ideal => Err(AppError::Storage(
            "CHECK goal_min <= goal_ideal".to_string(),
        )),
        _ => Ok(()),
    }
}

fn kind_conflict(kind: HabitKind) -> AppError {
    AppError::Conflict(format!("já existe um hábito do tipo {kind:?}"))
}

impl HabitRepo for MemoryStore {
    fn create_habits(
        &self,
        records: &[NewHabitRecord],
        _now: NaiveDateTime,
    ) -> AppResult<Vec<HabitId>> {
        let mut guard = self.data();
        let habits = &mut guard.habits;

        // Valida tudo antes de gravar: tudo ou nada.
        let mut taken: Vec<HabitKind> = habits.habits.values().map(|h| h.kind).collect();
        for record in records {
            let config = &record.write.config;
            check_goals(config)?;
            if is_singleton_kind(config.kind) {
                if taken.contains(&config.kind) {
                    return Err(kind_conflict(config.kind));
                }
                taken.push(config.kind);
            }
            if record.initial_period.to.is_some() {
                return Err(AppError::Storage(
                    "o período inicial deve estar aberto".to_string(),
                ));
            }
            for depends_on in &record.write.dependencies {
                if !habits.contains(*depends_on) {
                    return Err(AppError::not_found(Entity::Habit, depends_on.0));
                }
            }
        }

        Ok(records.iter().map(|record| habits.insert(record)).collect())
    }

    fn update_habit(&self, id: HabitId, write: &HabitWrite, _now: NaiveDateTime) -> AppResult<()> {
        let mut guard = self.data();
        let data = &mut *guard;
        let habits = &mut data.habits;

        let Some(current) = habits.habits.get(&id) else {
            return Err(AppError::not_found(Entity::Habit, id.0));
        };
        let (status, sort_order) = (current.status, current.sort_order);

        check_goals(&write.config)?;
        if is_singleton_kind(write.config.kind)
            && habits
                .habits
                .values()
                .any(|h| h.id != id && h.kind == write.config.kind)
        {
            return Err(kind_conflict(write.config.kind));
        }
        for depends_on in &write.dependencies {
            if *depends_on == id {
                return Err(AppError::Storage(
                    "CHECK habit_id <> depends_on_id".to_string(),
                ));
            }
            if !habits.contains(*depends_on) {
                return Err(AppError::not_found(Entity::Habit, depends_on.0));
            }
        }
        let own = habits.subtask_ids_of(id);
        for input in &write.subtasks {
            if let Some(subtask_id) = input.id
                && !own.contains(&subtask_id)
            {
                return Err(AppError::not_found(Entity::Subtask, subtask_id.0));
            }
        }

        habits
            .habits
            .insert(id, habit_from_config(id, &write.config, status, sort_order));
        let removed = habits.replace_subtasks(id, write);
        habits.replace_dependencies(id, write);
        habits.replace_reminders(id, write);
        data.logs.remove_subtask_logs(&removed);
        Ok(())
    }

    fn delete_habit(&self, id: HabitId) -> AppResult<bool> {
        let mut guard = self.data();
        let data = &mut *guard;
        if data.habits.habits.remove(&id).is_none() {
            return Ok(false);
        }
        let subtasks = data.habits.remove_dependents(id);
        data.logs.remove_habit(id, &subtasks);
        data.water.remove_habit(id);
        data.nutrition.remove_habit(id);
        Ok(true)
    }

    fn habit(&self, id: HabitId) -> AppResult<Option<Habit>> {
        Ok(self.data().habits.habits.get(&id).cloned())
    }

    fn habits(&self) -> AppResult<Vec<Habit>> {
        let mut habits: Vec<Habit> = self.data().habits.habits.values().cloned().collect();
        habits.sort_by_key(|h| (h.sort_order, h.id));
        Ok(habits)
    }

    fn save_status_periods(
        &self,
        id: HabitId,
        periods: &[StatusPeriod],
        _now: NaiveDateTime,
    ) -> AppResult<()> {
        let mut guard = self.data();
        let habits = &mut guard.habits;
        if !habits.contains(id) {
            return Err(AppError::not_found(Entity::Habit, id.0));
        }
        let mut open = periods.iter().filter(|p| p.to.is_none());
        let (Some(open_period), None) = (open.next(), open.next()) else {
            return Err(AppError::Conflict(
                "o hábito deve ter exatamente um período aberto".to_string(),
            ));
        };
        let status = open_period.status;
        habits.periods.insert(id, periods.to_vec());
        if let Some(habit) = habits.habits.get_mut(&id) {
            habit.status = status;
        }
        Ok(())
    }

    fn status_periods(&self, id: HabitId) -> AppResult<Vec<StatusPeriod>> {
        let mut periods = self
            .data()
            .habits
            .periods
            .get(&id)
            .cloned()
            .unwrap_or_default();
        periods.sort_by_key(|p| p.from);
        Ok(periods)
    }

    fn all_status_periods(&self) -> AppResult<Vec<(HabitId, StatusPeriod)>> {
        let guard = self.data();
        Ok(guard
            .habits
            .periods
            .iter()
            .flat_map(|(id, periods)| periods.iter().map(|p| (*id, *p)))
            .collect())
    }

    fn subtasks(&self, habit_id: HabitId) -> AppResult<Vec<Subtask>> {
        let mut subtasks: Vec<Subtask> = self
            .data()
            .habits
            .subtasks
            .iter()
            .filter(|s| s.habit_id == habit_id)
            .cloned()
            .collect();
        subtasks.sort_by_key(|s| (s.position, s.id));
        Ok(subtasks)
    }

    fn all_subtasks(&self) -> AppResult<Vec<Subtask>> {
        Ok(self.data().habits.subtasks.clone())
    }

    fn subtask(&self, id: SubtaskId) -> AppResult<Option<Subtask>> {
        Ok(self
            .data()
            .habits
            .subtasks
            .iter()
            .find(|s| s.id == id)
            .cloned())
    }

    fn dependencies(&self, habit_id: HabitId) -> AppResult<Vec<DependencyEdge>> {
        Ok(self
            .data()
            .habits
            .dependencies
            .iter()
            .filter(|e| e.habit == habit_id)
            .copied()
            .collect())
    }

    fn all_dependencies(&self) -> AppResult<Vec<DependencyEdge>> {
        Ok(self.data().habits.dependencies.clone())
    }

    fn reminders(&self, habit_id: HabitId) -> AppResult<Vec<Reminder>> {
        Ok(self
            .data()
            .habits
            .reminders
            .iter()
            .filter(|(owner, _)| *owner == habit_id)
            .map(|(_, reminder)| *reminder)
            .collect())
    }

    fn all_reminders(&self) -> AppResult<Vec<(HabitId, Reminder)>> {
        Ok(self.data().habits.reminders.clone())
    }

    fn set_habit_order(&self, order: &[HabitId]) -> AppResult<()> {
        let mut guard = self.data();
        let habits = &mut guard.habits;
        if let Some(missing) = order.iter().find(|id| !habits.contains(**id)) {
            return Err(AppError::not_found(Entity::Habit, missing.0));
        }
        for (index, id) in order.iter().enumerate() {
            if let Some(habit) = habits.habits.get_mut(id) {
                habit.sort_order = index as i64;
            }
        }
        Ok(())
    }

    fn record_counts(&self, id: HabitId) -> AppResult<RecordCounts> {
        let guard = self.data();
        Ok(RecordCounts {
            habit_logs: guard.logs.habit_log_count(id),
            subtask_logs: guard
                .logs
                .subtask_log_count(&guard.habits.subtask_ids_of(id)),
            water_entries: guard.water.entry_count(id),
            meals: guard.nutrition.meal_count(id),
        })
    }
}
