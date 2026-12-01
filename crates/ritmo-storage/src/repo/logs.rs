//! `LogRepo` sobre SQLite: `habit_log` e `subtask_log`. Só linhas, sem regra.

use chrono::{NaiveDate, NaiveDateTime};
use ritmo_app::ports::logs::{HabitLogRow, LogRepo};
use ritmo_app::{AppResult, Entity};
use ritmo_domain::habit::HabitLog;
use ritmo_domain::ids::{HabitId, SubtaskId};
use ritmo_domain::subtasks::SubtaskLog;
use rusqlite::{Row, params};

use super::{date_text, exists, get_date, get_stamp, not_found, query_all, stamp_text};
use crate::store::SqliteStore;

/// `value, manual_done, skipped, note` a partir de `offset`.
fn log_from_row(row: &Row<'_>, offset: usize) -> rusqlite::Result<HabitLog> {
    Ok(HabitLog {
        value: row.get(offset)?,
        manual_done: row.get(offset + 1)?,
        skipped: row.get(offset + 2)?,
        note: row.get(offset + 3)?,
    })
}

impl LogRepo for SqliteStore {
    fn habit_log(&self, habit_id: HabitId, date: NaiveDate) -> AppResult<Option<HabitLog>> {
        self.read(|conn| {
            let mut rows = query_all(
                conn,
                "SELECT value, manual_done, skipped, note FROM habit_log \
                 WHERE habit_id = ?1 AND date = ?2",
                params![habit_id.0, date_text(date)],
                |row| log_from_row(row, 0),
            )?;
            Ok(rows.pop())
        })
    }

    fn habit_logs_between(&self, from: NaiveDate, to: NaiveDate) -> AppResult<Vec<HabitLogRow>> {
        self.read(|conn| {
            Ok(query_all(
                conn,
                "SELECT habit_id, date, value, manual_done, skipped, note FROM habit_log \
                 WHERE date BETWEEN ?1 AND ?2 ORDER BY date, habit_id",
                params![date_text(from), date_text(to)],
                |row| {
                    Ok(HabitLogRow {
                        habit_id: HabitId(row.get(0)?),
                        date: get_date(row, 1)?,
                        log: log_from_row(row, 2)?,
                    })
                },
            )?)
        })
    }

    fn save_habit_log(
        &self,
        habit_id: HabitId,
        date: NaiveDate,
        log: &HabitLog,
        now: NaiveDateTime,
    ) -> AppResult<()> {
        self.write(|conn| {
            if !exists(conn, "habit", habit_id.0)? {
                return Err(not_found(Entity::Habit, habit_id.0));
            }
            conn.prepare_cached(
                "INSERT INTO habit_log (habit_id, date, value, manual_done, skipped, note, \
                 updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7) \
                 ON CONFLICT (habit_id, date) DO UPDATE SET value = excluded.value, \
                 manual_done = excluded.manual_done, skipped = excluded.skipped, \
                 note = excluded.note, updated_at = excluded.updated_at",
            )?
            .execute(params![
                habit_id.0,
                date_text(date),
                log.value,
                log.manual_done,
                log.skipped,
                log.note,
                stamp_text(now),
            ])?;
            Ok(())
        })
    }

    fn delete_habit_log(&self, habit_id: HabitId, date: NaiveDate) -> AppResult<()> {
        self.write(|conn| {
            conn.prepare_cached("DELETE FROM habit_log WHERE habit_id = ?1 AND date = ?2")?
                .execute(params![habit_id.0, date_text(date)])?;
            Ok(())
        })
    }

    fn habit_log_times(
        &self,
        habit_id: HabitId,
        from: NaiveDate,
        to: NaiveDate,
    ) -> AppResult<Vec<(NaiveDate, NaiveDateTime)>> {
        self.read(|conn| {
            Ok(query_all(
                conn,
                "SELECT date, updated_at FROM habit_log \
                 WHERE habit_id = ?1 AND date BETWEEN ?2 AND ?3 ORDER BY date",
                params![habit_id.0, date_text(from), date_text(to)],
                |row| Ok((get_date(row, 0)?, get_stamp(row, 1)?)),
            )?)
        })
    }

    fn subtask_logs_between(&self, from: NaiveDate, to: NaiveDate) -> AppResult<Vec<SubtaskLog>> {
        self.read(|conn| {
            Ok(query_all(
                conn,
                "SELECT subtask_id, date, done_at FROM subtask_log \
                 WHERE date BETWEEN ?1 AND ?2 ORDER BY date, done_at, subtask_id",
                params![date_text(from), date_text(to)],
                |row| {
                    Ok(SubtaskLog {
                        subtask_id: SubtaskId(row.get(0)?),
                        date: get_date(row, 1)?,
                        done_at: get_stamp(row, 2)?,
                    })
                },
            )?)
        })
    }

    fn mark_subtask(
        &self,
        subtask_id: SubtaskId,
        date: NaiveDate,
        done_at: NaiveDateTime,
    ) -> AppResult<()> {
        self.write(|conn| {
            if !exists(conn, "subtask", subtask_id.0)? {
                return Err(not_found(Entity::Subtask, subtask_id.0));
            }
            conn.prepare_cached(
                "INSERT OR REPLACE INTO subtask_log (subtask_id, date, done_at) \
                 VALUES (?1, ?2, ?3)",
            )?
            .execute(params![subtask_id.0, date_text(date), stamp_text(done_at)])?;
            Ok(())
        })
    }

    fn unmark_subtask(&self, subtask_id: SubtaskId, date: NaiveDate) -> AppResult<()> {
        self.write(|conn| {
            conn.prepare_cached("DELETE FROM subtask_log WHERE subtask_id = ?1 AND date = ?2")?
                .execute(params![subtask_id.0, date_text(date)])?;
            Ok(())
        })
    }
}
