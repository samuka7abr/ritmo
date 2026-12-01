//! `LogRepo` em memória.

use std::collections::BTreeMap;

use chrono::{NaiveDate, NaiveDateTime};
use ritmo_domain::habit::HabitLog;
use ritmo_domain::ids::{HabitId, SubtaskId};
use ritmo_domain::subtasks::SubtaskLog;

use super::MemoryStore;
use crate::error::{AppError, AppResult, Entity};
use crate::ports::logs::{HabitLogRow, LogRepo};

#[derive(Debug, Default)]
pub(super) struct LogsData {
    habit_logs: BTreeMap<(HabitId, NaiveDate), HabitLog>,
    /// `updated_at` de cada linha de `habit_logs`.
    habit_log_stamps: BTreeMap<(HabitId, NaiveDate), NaiveDateTime>,
    subtask_logs: BTreeMap<(SubtaskId, NaiveDate), NaiveDateTime>,
}

impl LogsData {
    /// Cascade da exclusão do hábito e das subtarefas dele.
    pub(super) fn remove_habit(&mut self, habit_id: HabitId, subtasks: &[SubtaskId]) {
        self.habit_logs.retain(|(id, _), _| *id != habit_id);
        self.habit_log_stamps.retain(|(id, _), _| *id != habit_id);
        self.remove_subtask_logs(subtasks);
    }

    pub(super) fn remove_subtask_logs(&mut self, subtasks: &[SubtaskId]) {
        self.subtask_logs
            .retain(|(id, _), _| !subtasks.contains(id));
    }

    pub(super) fn habit_log_count(&self, habit_id: HabitId) -> usize {
        self.habit_logs
            .keys()
            .filter(|(id, _)| *id == habit_id)
            .count()
    }

    pub(super) fn subtask_log_count(&self, subtasks: &[SubtaskId]) -> usize {
        self.subtask_logs
            .keys()
            .filter(|(id, _)| subtasks.contains(id))
            .count()
    }
}

impl LogRepo for MemoryStore {
    fn habit_log(&self, habit_id: HabitId, date: NaiveDate) -> AppResult<Option<HabitLog>> {
        Ok(self.data().logs.habit_logs.get(&(habit_id, date)).cloned())
    }

    fn habit_logs_between(&self, from: NaiveDate, to: NaiveDate) -> AppResult<Vec<HabitLogRow>> {
        let guard = self.data();
        let mut rows: Vec<HabitLogRow> = guard
            .logs
            .habit_logs
            .iter()
            .filter(|((_, date), _)| *date >= from && *date <= to)
            .map(|((habit_id, date), log)| HabitLogRow {
                habit_id: *habit_id,
                date: *date,
                log: log.clone(),
            })
            .collect();
        rows.sort_by_key(|row| (row.date, row.habit_id));
        Ok(rows)
    }

    fn save_habit_log(
        &self,
        habit_id: HabitId,
        date: NaiveDate,
        log: &HabitLog,
        now: NaiveDateTime,
    ) -> AppResult<()> {
        let mut guard = self.data();
        if !guard.habits.contains(habit_id) {
            return Err(AppError::not_found(Entity::Habit, habit_id.0));
        }
        guard.logs.habit_logs.insert((habit_id, date), log.clone());
        guard.logs.habit_log_stamps.insert((habit_id, date), now);
        Ok(())
    }

    fn delete_habit_log(&self, habit_id: HabitId, date: NaiveDate) -> AppResult<()> {
        let mut guard = self.data();
        guard.logs.habit_logs.remove(&(habit_id, date));
        guard.logs.habit_log_stamps.remove(&(habit_id, date));
        Ok(())
    }

    fn habit_log_times(
        &self,
        habit_id: HabitId,
        from: NaiveDate,
        to: NaiveDate,
    ) -> AppResult<Vec<(NaiveDate, NaiveDateTime)>> {
        let guard = self.data();
        Ok(guard
            .logs
            .habit_log_stamps
            .range((habit_id, from)..=(habit_id, to))
            .map(|((_, date), stamp)| (*date, *stamp))
            .collect())
    }

    fn subtask_logs_between(&self, from: NaiveDate, to: NaiveDate) -> AppResult<Vec<SubtaskLog>> {
        let guard = self.data();
        let mut logs: Vec<SubtaskLog> = guard
            .logs
            .subtask_logs
            .iter()
            .filter(|((_, date), _)| *date >= from && *date <= to)
            .map(|((subtask_id, date), done_at)| SubtaskLog {
                subtask_id: *subtask_id,
                date: *date,
                done_at: *done_at,
            })
            .collect();
        logs.sort_by_key(|log| (log.date, log.done_at, log.subtask_id));
        Ok(logs)
    }

    fn mark_subtask(
        &self,
        subtask_id: SubtaskId,
        date: NaiveDate,
        done_at: NaiveDateTime,
    ) -> AppResult<()> {
        let mut guard = self.data();
        if !guard.habits.has_subtask(subtask_id) {
            return Err(AppError::not_found(Entity::Subtask, subtask_id.0));
        }
        guard.logs.subtask_logs.insert((subtask_id, date), done_at);
        Ok(())
    }

    fn unmark_subtask(&self, subtask_id: SubtaskId, date: NaiveDate) -> AppResult<()> {
        self.data().logs.subtask_logs.remove(&(subtask_id, date));
        Ok(())
    }
}
