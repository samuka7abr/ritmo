//! `WaterRepo` sobre SQLite: `water_entry` e a view `v_daily_water`.

use chrono::{NaiveDate, NaiveDateTime};
use ritmo_app::ports::water::{NewWaterEntry, WaterRepo};
use ritmo_app::{AppResult, Entity};
use ritmo_domain::ids::{HabitId, WaterEntryId};
use ritmo_domain::water::WaterEntry;
use rusqlite::{Row, params};

use super::{date_text, exists, get_date, get_time, not_found, query_all, stamp_text, time_text};
use crate::store::SqliteStore;

const ENTRY_SELECT: &str = "SELECT id, date, time, ml FROM water_entry";

fn entry_from_row(row: &Row<'_>) -> rusqlite::Result<WaterEntry> {
    Ok(WaterEntry {
        id: WaterEntryId(row.get(0)?),
        date: get_date(row, 1)?,
        time: get_time(row, 2)?,
        ml: row.get(3)?,
    })
}

impl WaterRepo for SqliteStore {
    fn add_water_entry(
        &self,
        habit_id: HabitId,
        entry: &NewWaterEntry,
        created_at: NaiveDateTime,
    ) -> AppResult<WaterEntryId> {
        self.write(|conn| {
            if !exists(conn, "habit", habit_id.0)? {
                return Err(not_found(Entity::Habit, habit_id.0));
            }
            // `ml <= 0` é recusado pelo CHECK da tabela (vira `Storage`).
            conn.prepare_cached(
                "INSERT INTO water_entry (habit_id, date, time, ml, created_at) \
                 VALUES (?1, ?2, ?3, ?4, ?5)",
            )?
            .execute(params![
                habit_id.0,
                date_text(entry.date),
                time_text(entry.time),
                entry.ml,
                stamp_text(created_at),
            ])?;
            Ok(WaterEntryId(conn.last_insert_rowid()))
        })
    }

    fn water_entry(&self, id: WaterEntryId) -> AppResult<Option<WaterEntry>> {
        self.read(|conn| {
            let mut rows = query_all(
                conn,
                &format!("{ENTRY_SELECT} WHERE id = ?1"),
                [id.0],
                entry_from_row,
            )?;
            Ok(rows.pop())
        })
    }

    fn delete_water_entry(&self, id: WaterEntryId) -> AppResult<bool> {
        self.write(|conn| {
            let deleted = conn
                .prepare_cached("DELETE FROM water_entry WHERE id = ?1")?
                .execute([id.0])?;
            Ok(deleted > 0)
        })
    }

    fn water_entries(&self, date: NaiveDate) -> AppResult<Vec<WaterEntry>> {
        self.read(|conn| {
            Ok(query_all(
                conn,
                &format!("{ENTRY_SELECT} WHERE date = ?1 ORDER BY id"),
                [date_text(date)],
                entry_from_row,
            )?)
        })
    }

    fn water_totals_between(
        &self,
        from: NaiveDate,
        to: NaiveDate,
    ) -> AppResult<Vec<(NaiveDate, i64)>> {
        self.read(|conn| {
            Ok(query_all(
                conn,
                "SELECT date, total_ml FROM v_daily_water \
                 WHERE date BETWEEN ?1 AND ?2 ORDER BY date",
                params![date_text(from), date_text(to)],
                |row| Ok((get_date(row, 0)?, row.get(1)?)),
            )?)
        })
    }
}
