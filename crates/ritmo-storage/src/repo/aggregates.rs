//! `AggregateRepo` sobre SQLite: `day_aggregate`, `habit_day_aggregate` (cache
//! de dias fechados, migration 0400) e a view `v_daily_nutrient`.
//!
//! Só linhas, sem regra: o cálculo é do caso de uso, com o domínio. A
//! invalidação não passa por aqui: triggers da migration 0400 apagam as linhas
//! quando um registro ou a configuração muda.

use chrono::NaiveDate;
use ritmo_app::ports::aggregates::{AggregateRepo, DayAggregate};
use ritmo_app::{AppError, AppResult};
use ritmo_domain::analytics::HabitDayFact;
use ritmo_domain::ids::HabitId;
use ritmo_domain::nutrition::Nutrient;
use ritmo_domain::state::HabitDayState;
use rusqlite::params;

use super::{Fail, date_text, get_date, get_parsed, query_all};
use crate::store::SqliteStore;

/// Texto gravado em `habit_day_aggregate.state`. Dia fechado só tem estes quatro.
fn state_text(state: HabitDayState) -> Option<&'static str> {
    match state {
        HabitDayState::Done => Some("done"),
        HabitDayState::Partial => Some("partial"),
        HabitDayState::Missed => Some("missed"),
        HabitDayState::Skipped => Some("skipped"),
        HabitDayState::Pending | HabitDayState::Unscheduled => None,
    }
}

fn parse_state(text: &str) -> Option<HabitDayState> {
    match text {
        "done" => Some(HabitDayState::Done),
        "partial" => Some(HabitDayState::Partial),
        "missed" => Some(HabitDayState::Missed),
        "skipped" => Some(HabitDayState::Skipped),
        _ => None,
    }
}

impl AggregateRepo for SqliteStore {
    fn day_aggregates_between(
        &self,
        from: NaiveDate,
        to: NaiveDate,
    ) -> AppResult<Vec<DayAggregate>> {
        self.read(|conn| {
            Ok(query_all(
                conn,
                "SELECT date, scheduled, done, min_reached, perfect, goals_met, neutral, percent \
                 FROM day_aggregate WHERE date BETWEEN ?1 AND ?2 ORDER BY date",
                params![date_text(from), date_text(to)],
                |row| {
                    Ok(DayAggregate {
                        date: get_date(row, 0)?,
                        scheduled: row.get(1)?,
                        done: row.get(2)?,
                        min_reached: row.get(3)?,
                        perfect: row.get(4)?,
                        goals_met: row.get(5)?,
                        neutral: row.get(6)?,
                        percent: row.get(7)?,
                    })
                },
            )?)
        })
    }

    fn habit_day_aggregates_between(
        &self,
        from: NaiveDate,
        to: NaiveDate,
    ) -> AppResult<Vec<HabitDayFact>> {
        self.read(|conn| {
            Ok(query_all(
                conn,
                "SELECT habit_id, date, state, min_reached, progress, goal_min, goal_ideal \
                 FROM habit_day_aggregate WHERE date BETWEEN ?1 AND ?2 ORDER BY date, habit_id",
                params![date_text(from), date_text(to)],
                |row| {
                    Ok(HabitDayFact {
                        habit_id: HabitId(row.get(0)?),
                        date: get_date(row, 1)?,
                        state: get_parsed(row, 2, "estado", parse_state)?,
                        min_reached: row.get(3)?,
                        progress: row.get(4)?,
                        goal_min: row.get(5)?,
                        goal_ideal: row.get(6)?,
                    })
                },
            )?)
        })
    }

    fn save_aggregates(&self, days: &[DayAggregate], habits: &[HabitDayFact]) -> AppResult<()> {
        self.write(|conn| {
            {
                let mut stmt = conn.prepare_cached(
                    "INSERT OR REPLACE INTO day_aggregate (date, scheduled, done, min_reached, \
                     perfect, goals_met, neutral, percent) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
                )?;
                for day in days {
                    stmt.execute(params![
                        date_text(day.date),
                        day.scheduled,
                        day.done,
                        day.min_reached,
                        day.perfect,
                        day.goals_met,
                        day.neutral,
                        day.percent,
                    ])?;
                }
            }
            {
                let mut stmt = conn.prepare_cached(
                    "INSERT OR REPLACE INTO habit_day_aggregate (habit_id, date, state, \
                     min_reached, progress, goal_min, goal_ideal) \
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                )?;
                for fact in habits {
                    let state = state_text(fact.state).ok_or_else(|| {
                        Fail::App(AppError::Storage(format!(
                            "estado {:?} não é gravável no agregado de um dia fechado",
                            fact.state
                        )))
                    })?;
                    stmt.execute(params![
                        fact.habit_id.0,
                        date_text(fact.date),
                        state,
                        fact.min_reached,
                        fact.progress,
                        fact.goal_min,
                        fact.goal_ideal,
                    ])?;
                }
            }
            Ok(())
        })
    }

    fn clear_aggregates(&self) -> AppResult<()> {
        self.write(|conn| {
            conn.execute("DELETE FROM day_aggregate", [])?;
            conn.execute("DELETE FROM habit_day_aggregate", [])?;
            Ok(())
        })
    }

    fn foreign_write_marker(&self) -> AppResult<Option<i64>> {
        self.read(|conn| {
            let version: i64 = conn.pragma_query_value(None, "data_version", |row| row.get(0))?;
            Ok(Some(version))
        })
    }

    fn nutrient_totals_between(
        &self,
        from: NaiveDate,
        to: NaiveDate,
    ) -> AppResult<Vec<(NaiveDate, Nutrient, f64)>> {
        self.read(|conn| {
            Ok(query_all(
                conn,
                "SELECT date, nutrient, total FROM v_daily_nutrient \
                 WHERE date BETWEEN ?1 AND ?2 ORDER BY date, nutrient",
                params![date_text(from), date_text(to)],
                |row| {
                    Ok((
                        get_date(row, 0)?,
                        get_parsed(row, 1, "nutriente", Nutrient::parse)?,
                        row.get(2)?,
                    ))
                },
            )?)
        })
    }
}
