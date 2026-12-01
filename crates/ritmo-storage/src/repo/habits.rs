//! `HabitRepo` sobre SQLite: `habit`, `habit_status_period`, `subtask`,
//! `habit_dependency` e `reminder`.
//!
//! As validações que o `MemoryStore` faz antes de gravar (hábito existente,
//! dependência existente, tipo único de água e alimentação, `CHECK`s) são
//! repetidas aqui na mesma ordem, para o erro devolvido ser o mesmo; os
//! índices e `CHECK`s do banco ficam como rede de segurança.

use std::collections::HashSet;

use chrono::NaiveDateTime;
use ritmo_app::ports::habits::{
    HabitConfig, HabitRepo, HabitWrite, NewHabitRecord, ReminderDraft, Subtask,
};
use ritmo_app::{AppError, AppResult, Entity};
use ritmo_domain::habit::{
    Frequency, Habit, HabitKind, HabitStatus, StatusPeriod, Tracking, Weekdays,
};
use ritmo_domain::ids::{HabitId, ReminderId, SubtaskId};
use ritmo_domain::lifecycle::{RecordCounts, is_singleton_kind};
use ritmo_domain::reminders::{Reminder, ReminderSchedule};
use ritmo_domain::subtasks::DependencyEdge;
use rusqlite::{Connection, Row, params};

use super::{
    Res, date_text, exists, get_date, get_opt_date, get_opt_time, get_parsed, get_time, invalid,
    not_found, query_all, stamp_text, time_text,
};
use crate::store::SqliteStore;

/// Colunas lidas de `habit`, na ordem de `habit_from_row`.
macro_rules! habit_select {
    ($tail:literal) => {
        concat!(
            "SELECT id, name, description, kind, category, icon, color_index, tracking, unit, \
             step_value, goal_min, goal_ideal, frequency, weekdays_mask, month_days, \
             time_of_day, start_date, end_date, auto_complete, status, sort_order FROM habit",
            $tail
        )
    };
}

fn habit_from_row(row: &Row<'_>) -> rusqlite::Result<Habit> {
    Ok(Habit {
        id: HabitId(row.get(0)?),
        name: row.get(1)?,
        description: row.get(2)?,
        kind: get_parsed(row, 3, "tipo", HabitKind::parse)?,
        category: get_parsed(row, 4, "categoria", HabitKind::parse)?,
        icon: row.get(5)?,
        color_index: row.get(6)?,
        tracking: get_parsed(row, 7, "mecanismo", Tracking::parse)?,
        unit: row.get(8)?,
        step_value: row.get(9)?,
        goal_min: row.get(10)?,
        goal_ideal: row.get(11)?,
        frequency: get_parsed(row, 12, "frequência", Frequency::parse)?,
        weekdays: Weekdays(row.get(13)?),
        month_days: month_days_from(row, 14)?,
        time_of_day: get_opt_time(row, 15)?,
        start_date: get_date(row, 16)?,
        end_date: get_opt_date(row, 17)?,
        auto_complete: row.get(18)?,
        status: get_parsed(row, 19, "status", HabitStatus::parse)?,
        sort_order: row.get(20)?,
    })
}

/// `habit.month_days`: texto como `1,15`. Sem dias, `NULL`.
fn month_days_text(days: &[u8]) -> Option<String> {
    if days.is_empty() {
        None
    } else {
        let parts: Vec<String> = days.iter().map(ToString::to_string).collect();
        Some(parts.join(","))
    }
}

fn month_days_from(row: &Row<'_>, index: usize) -> rusqlite::Result<Vec<u8>> {
    let text: Option<String> = row.get(index)?;
    let Some(text) = text else {
        return Ok(Vec::new());
    };
    text.split(',')
        .map(str::trim)
        .filter(|part| !part.is_empty())
        .map(|part| {
            part.parse::<u8>()
                .map_err(|_| invalid(index, "dias do mês", &text))
        })
        .collect()
}

fn period_from_row(row: &Row<'_>, offset: usize) -> rusqlite::Result<StatusPeriod> {
    Ok(StatusPeriod {
        status: get_parsed(row, offset, "status", HabitStatus::parse)?,
        from: get_date(row, offset + 1)?,
        to: get_opt_date(row, offset + 2)?,
    })
}

fn subtask_from_row(row: &Row<'_>) -> rusqlite::Result<Subtask> {
    Ok(Subtask {
        id: SubtaskId(row.get(0)?),
        habit_id: HabitId(row.get(1)?),
        position: row.get(2)?,
        name: row.get(3)?,
        detail: row.get(4)?,
    })
}

fn reminder_from_row(row: &Row<'_>) -> rusqlite::Result<(HabitId, Reminder)> {
    // id, habit_id, time, only_if_pending, enabled, interval_minutes, window_start, window_end
    let interval: Option<u32> = row.get(5)?;
    let schedule = match interval {
        Some(minutes) => ReminderSchedule::Interval {
            minutes,
            window_start: get_time(row, 6)?,
            window_end: get_time(row, 7)?,
        },
        None => ReminderSchedule::At(get_time(row, 2)?),
    };
    let reminder = Reminder {
        id: ReminderId(row.get(0)?),
        schedule,
        only_if_pending: row.get(3)?,
        enabled: row.get(4)?,
    };
    Ok((HabitId(row.get(1)?), reminder))
}

const REMINDER_SELECT: &str = "SELECT id, habit_id, time, only_if_pending, enabled, \
     interval_minutes, window_start, window_end FROM reminder";

// ------------------------------------------------------------------ validações

/// `CHECK (goal_min IS NULL OR goal_ideal IS NULL OR goal_min <= goal_ideal)`.
fn check_goals(config: &HabitConfig) -> Res<()> {
    match (config.goal_min, config.goal_ideal) {
        (Some(min), Some(ideal)) if min > ideal => {
            Err(AppError::Storage("CHECK goal_min <= goal_ideal".to_string()).into())
        }
        _ => Ok(()),
    }
}

fn kind_conflict(kind: HabitKind) -> AppError {
    AppError::Conflict(format!("já existe um hábito do tipo {kind:?}"))
}

fn kinds_in_use(conn: &Connection) -> Res<Vec<HabitKind>> {
    let kinds = query_all(conn, "SELECT DISTINCT kind FROM habit", [], |row| {
        get_parsed(row, 0, "tipo", HabitKind::parse)
    })?;
    Ok(kinds)
}

fn subtask_ids(conn: &Connection, habit_id: HabitId) -> Res<Vec<i64>> {
    let ids = query_all(
        conn,
        "SELECT id FROM subtask WHERE habit_id = ?1",
        [habit_id.0],
        |row| row.get(0),
    )?;
    Ok(ids)
}

// ------------------------------------------------------------------ escrita dos filhos

fn insert_habit(conn: &Connection, record: &NewHabitRecord, now: NaiveDateTime) -> Res<HabitId> {
    let write = &record.write;
    let config = &write.config;
    let now_text = stamp_text(now);
    conn.prepare_cached(
        "INSERT INTO habit (name, description, kind, category, icon, color_index, tracking, unit, \
         step_value, goal_min, goal_ideal, frequency, weekdays_mask, month_days, time_of_day, \
         start_date, end_date, auto_complete, status, status_changed_at, sort_order, created_at, \
         updated_at) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18, \
         ?19, NULL, ?20, ?21, ?21)",
    )?
    .execute(params![
        config.name,
        config.description,
        config.kind.as_str(),
        config.category.as_str(),
        config.icon,
        config.color_index,
        config.tracking.as_str(),
        config.unit,
        config.step_value,
        config.goal_min,
        config.goal_ideal,
        config.frequency.as_str(),
        config.weekdays.0,
        month_days_text(&config.month_days),
        config.time_of_day.map(time_text),
        date_text(config.start_date),
        config.end_date.map(date_text),
        config.auto_complete,
        record.initial_period.status.as_str(),
        record.sort_order,
        now_text,
    ])?;
    let id = HabitId(conn.last_insert_rowid());

    conn.prepare_cached(
        "INSERT INTO habit_status_period (habit_id, status, from_date, to_date) \
         VALUES (?1, ?2, ?3, NULL)",
    )?
    .execute(params![
        id.0,
        record.initial_period.status.as_str(),
        date_text(record.initial_period.from),
    ])?;

    replace_subtasks(conn, id, write, &[])?;
    replace_dependencies(conn, id, &write.dependencies)?;
    replace_reminders(conn, id, &write.reminders)?;
    Ok(id)
}

/// Mantém as subtarefas com id, cria as novas e apaga as que saíram (o
/// `subtask_log` vai junto, por cascade). A posição é o índice na lista.
fn replace_subtasks(
    conn: &Connection,
    habit_id: HabitId,
    write: &HabitWrite,
    own: &[i64],
) -> Res<()> {
    let kept: HashSet<i64> = write
        .subtasks
        .iter()
        .filter_map(|s| s.id)
        .map(|id| id.0)
        .collect();
    for removed in own.iter().filter(|id| !kept.contains(id)) {
        conn.prepare_cached("DELETE FROM subtask WHERE id = ?1")?
            .execute([removed])?;
    }
    for (index, input) in write.subtasks.iter().enumerate() {
        let position = index as i64;
        match input.id {
            Some(id) => {
                conn.prepare_cached(
                    "UPDATE subtask SET position = ?1, name = ?2, detail = ?3 \
                     WHERE id = ?4 AND habit_id = ?5",
                )?
                .execute(params![
                    position,
                    input.name,
                    input.detail,
                    id.0,
                    habit_id.0
                ])?;
            }
            None => {
                conn.prepare_cached(
                    "INSERT INTO subtask (habit_id, position, name, detail) VALUES (?1, ?2, ?3, ?4)",
                )?
                .execute(params![habit_id.0, position, input.name, input.detail])?;
            }
        }
    }
    Ok(())
}

/// Substitui as arestas em que `habit_id` é o dependente. Repetida vale uma vez.
fn replace_dependencies(conn: &Connection, habit_id: HabitId, depends_on: &[HabitId]) -> Res<()> {
    conn.prepare_cached("DELETE FROM habit_dependency WHERE habit_id = ?1")?
        .execute([habit_id.0])?;
    let mut seen = HashSet::new();
    for dependency in depends_on {
        if seen.insert(dependency.0) {
            conn.prepare_cached(
                "INSERT INTO habit_dependency (habit_id, depends_on_id) VALUES (?1, ?2)",
            )?
            .execute([habit_id.0, dependency.0])?;
        }
    }
    Ok(())
}

/// Substitui os lembretes. Por intervalo, `time = window_start` (PROVISÓRIO,
/// banco.md, pendência 10).
fn replace_reminders(conn: &Connection, habit_id: HabitId, drafts: &[ReminderDraft]) -> Res<()> {
    conn.prepare_cached("DELETE FROM reminder WHERE habit_id = ?1")?
        .execute([habit_id.0])?;
    for draft in drafts {
        let (time, interval, start, end) = match draft.schedule {
            ReminderSchedule::At(time) => (time_text(time), None, None, None),
            ReminderSchedule::Interval {
                minutes,
                window_start,
                window_end,
            } => (
                time_text(window_start),
                Some(minutes),
                Some(time_text(window_start)),
                Some(time_text(window_end)),
            ),
        };
        conn.prepare_cached(
            "INSERT INTO reminder (habit_id, time, only_if_pending, enabled, interval_minutes, \
             window_start, window_end) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        )?
        .execute(params![
            habit_id.0,
            time,
            draft.only_if_pending,
            draft.enabled,
            interval,
            start,
            end,
        ])?;
    }
    Ok(())
}

impl HabitRepo for SqliteStore {
    fn create_habits(
        &self,
        records: &[NewHabitRecord],
        now: NaiveDateTime,
    ) -> AppResult<Vec<HabitId>> {
        self.write(|conn| {
            // Valida tudo antes de gravar, como o MemoryStore: as dependências
            // valem só para hábitos que já existem (nunca para um do mesmo lote).
            let mut taken = kinds_in_use(conn)?;
            for record in records {
                let config = &record.write.config;
                check_goals(config)?;
                if is_singleton_kind(config.kind) {
                    if taken.contains(&config.kind) {
                        return Err(kind_conflict(config.kind).into());
                    }
                    taken.push(config.kind);
                }
                if record.initial_period.to.is_some() {
                    return Err(AppError::Storage(
                        "o período inicial deve estar aberto".to_string(),
                    )
                    .into());
                }
                for depends_on in &record.write.dependencies {
                    if !exists(conn, "habit", depends_on.0)? {
                        return Err(not_found(Entity::Habit, depends_on.0));
                    }
                }
            }
            records
                .iter()
                .map(|record| insert_habit(conn, record, now))
                .collect()
        })
    }

    fn update_habit(&self, id: HabitId, write: &HabitWrite, now: NaiveDateTime) -> AppResult<()> {
        self.write(|conn| {
            if !exists(conn, "habit", id.0)? {
                return Err(not_found(Entity::Habit, id.0));
            }
            let config = &write.config;
            check_goals(config)?;
            if is_singleton_kind(config.kind)
                && conn
                    .prepare_cached("SELECT 1 FROM habit WHERE kind = ?1 AND id <> ?2")?
                    .exists(params![config.kind.as_str(), id.0])?
            {
                return Err(kind_conflict(config.kind).into());
            }
            for depends_on in &write.dependencies {
                if *depends_on == id {
                    return Err(
                        AppError::Storage("CHECK habit_id <> depends_on_id".to_string()).into(),
                    );
                }
                if !exists(conn, "habit", depends_on.0)? {
                    return Err(not_found(Entity::Habit, depends_on.0));
                }
            }
            let own = subtask_ids(conn, id)?;
            for input in &write.subtasks {
                if let Some(subtask_id) = input.id
                    && !own.contains(&subtask_id.0)
                {
                    return Err(not_found(Entity::Subtask, subtask_id.0));
                }
            }

            // `status`, `status_changed_at` e `sort_order` não entram: o status
            // só muda por `save_status_periods` e a ordem por `set_habit_order`.
            conn.prepare_cached(
                "UPDATE habit SET name = ?1, description = ?2, kind = ?3, category = ?4, \
                 icon = ?5, color_index = ?6, tracking = ?7, unit = ?8, step_value = ?9, \
                 goal_min = ?10, goal_ideal = ?11, frequency = ?12, weekdays_mask = ?13, \
                 month_days = ?14, time_of_day = ?15, start_date = ?16, end_date = ?17, \
                 auto_complete = ?18, updated_at = ?19 WHERE id = ?20",
            )?
            .execute(params![
                config.name,
                config.description,
                config.kind.as_str(),
                config.category.as_str(),
                config.icon,
                config.color_index,
                config.tracking.as_str(),
                config.unit,
                config.step_value,
                config.goal_min,
                config.goal_ideal,
                config.frequency.as_str(),
                config.weekdays.0,
                month_days_text(&config.month_days),
                config.time_of_day.map(time_text),
                date_text(config.start_date),
                config.end_date.map(date_text),
                config.auto_complete,
                stamp_text(now),
                id.0,
            ])?;
            replace_subtasks(conn, id, write, &own)?;
            replace_dependencies(conn, id, &write.dependencies)?;
            replace_reminders(conn, id, &write.reminders)?;
            Ok(())
        })
    }

    fn delete_habit(&self, id: HabitId) -> AppResult<bool> {
        self.write(|conn| {
            let deleted = conn
                .prepare_cached("DELETE FROM habit WHERE id = ?1")?
                .execute([id.0])?;
            Ok(deleted > 0)
        })
    }

    fn habit(&self, id: HabitId) -> AppResult<Option<Habit>> {
        self.read(|conn| {
            let mut rows = query_all(
                conn,
                habit_select!(" WHERE id = ?1"),
                [id.0],
                habit_from_row,
            )?;
            Ok(rows.pop())
        })
    }

    fn habits(&self) -> AppResult<Vec<Habit>> {
        self.read(|conn| {
            Ok(query_all(
                conn,
                habit_select!(" ORDER BY sort_order, id"),
                [],
                habit_from_row,
            )?)
        })
    }

    fn save_status_periods(
        &self,
        id: HabitId,
        periods: &[StatusPeriod],
        now: NaiveDateTime,
    ) -> AppResult<()> {
        self.write(|conn| {
            if !exists(conn, "habit", id.0)? {
                return Err(not_found(Entity::Habit, id.0));
            }
            let mut open = periods.iter().filter(|p| p.to.is_none());
            let (Some(open_period), None) = (open.next(), open.next()) else {
                return Err(AppError::Conflict(
                    "o hábito deve ter exatamente um período aberto".to_string(),
                )
                .into());
            };

            conn.prepare_cached("DELETE FROM habit_status_period WHERE habit_id = ?1")?
                .execute([id.0])?;
            for period in periods {
                conn.prepare_cached(
                    "INSERT INTO habit_status_period (habit_id, status, from_date, to_date) \
                     VALUES (?1, ?2, ?3, ?4)",
                )?
                .execute(params![
                    id.0,
                    period.status.as_str(),
                    date_text(period.from),
                    period.to.map(date_text),
                ])?;
            }
            // Cache do período aberto (D1), na mesma transação.
            let now_text = stamp_text(now);
            conn.prepare_cached(
                "UPDATE habit SET status = ?1, status_changed_at = ?2, updated_at = ?2 \
                 WHERE id = ?3",
            )?
            .execute(params![open_period.status.as_str(), now_text, id.0])?;
            Ok(())
        })
    }

    fn status_periods(&self, id: HabitId) -> AppResult<Vec<StatusPeriod>> {
        self.read(|conn| {
            Ok(query_all(
                conn,
                "SELECT status, from_date, to_date FROM habit_status_period \
                 WHERE habit_id = ?1 ORDER BY from_date, id",
                [id.0],
                |row| period_from_row(row, 0),
            )?)
        })
    }

    fn all_status_periods(&self) -> AppResult<Vec<(HabitId, StatusPeriod)>> {
        self.read(|conn| {
            Ok(query_all(
                conn,
                "SELECT habit_id, status, from_date, to_date FROM habit_status_period \
                 ORDER BY habit_id, from_date, id",
                [],
                |row| Ok((HabitId(row.get(0)?), period_from_row(row, 1)?)),
            )?)
        })
    }

    fn subtasks(&self, habit_id: HabitId) -> AppResult<Vec<Subtask>> {
        self.read(|conn| {
            Ok(query_all(
                conn,
                "SELECT id, habit_id, position, name, detail FROM subtask \
                 WHERE habit_id = ?1 ORDER BY position, id",
                [habit_id.0],
                subtask_from_row,
            )?)
        })
    }

    fn all_subtasks(&self) -> AppResult<Vec<Subtask>> {
        self.read(|conn| {
            Ok(query_all(
                conn,
                "SELECT id, habit_id, position, name, detail FROM subtask ORDER BY id",
                [],
                subtask_from_row,
            )?)
        })
    }

    fn subtask(&self, id: SubtaskId) -> AppResult<Option<Subtask>> {
        self.read(|conn| {
            let mut rows = query_all(
                conn,
                "SELECT id, habit_id, position, name, detail FROM subtask WHERE id = ?1",
                [id.0],
                subtask_from_row,
            )?;
            Ok(rows.pop())
        })
    }

    fn dependencies(&self, habit_id: HabitId) -> AppResult<Vec<DependencyEdge>> {
        self.read(|conn| {
            Ok(query_all(
                conn,
                "SELECT habit_id, depends_on_id FROM habit_dependency \
                 WHERE habit_id = ?1 ORDER BY rowid",
                [habit_id.0],
                edge_from_row,
            )?)
        })
    }

    fn all_dependencies(&self) -> AppResult<Vec<DependencyEdge>> {
        self.read(|conn| {
            Ok(query_all(
                conn,
                "SELECT habit_id, depends_on_id FROM habit_dependency ORDER BY rowid",
                [],
                edge_from_row,
            )?)
        })
    }

    fn reminders(&self, habit_id: HabitId) -> AppResult<Vec<Reminder>> {
        self.read(|conn| {
            let rows = query_all(
                conn,
                &format!("{REMINDER_SELECT} WHERE habit_id = ?1 ORDER BY id"),
                [habit_id.0],
                reminder_from_row,
            )?;
            Ok(rows.into_iter().map(|(_, reminder)| reminder).collect())
        })
    }

    fn all_reminders(&self) -> AppResult<Vec<(HabitId, Reminder)>> {
        self.read(|conn| {
            Ok(query_all(
                conn,
                &format!("{REMINDER_SELECT} ORDER BY id"),
                [],
                reminder_from_row,
            )?)
        })
    }

    fn set_habit_order(&self, order: &[HabitId]) -> AppResult<()> {
        self.write(|conn| {
            for id in order {
                if !exists(conn, "habit", id.0)? {
                    return Err(not_found(Entity::Habit, id.0));
                }
            }
            for (index, id) in order.iter().enumerate() {
                conn.prepare_cached("UPDATE habit SET sort_order = ?1 WHERE id = ?2")?
                    .execute(params![index as i64, id.0])?;
            }
            Ok(())
        })
    }

    fn record_counts(&self, id: HabitId) -> AppResult<RecordCounts> {
        self.read(|conn| {
            let counts = conn.query_row(
                "SELECT \
                 (SELECT COUNT(*) FROM habit_log WHERE habit_id = ?1), \
                 (SELECT COUNT(*) FROM subtask_log \
                    WHERE subtask_id IN (SELECT id FROM subtask WHERE habit_id = ?1)), \
                 (SELECT COUNT(*) FROM water_entry WHERE habit_id = ?1), \
                 (SELECT COUNT(*) FROM meal WHERE habit_id = ?1)",
                [id.0],
                |row| {
                    Ok(RecordCounts {
                        habit_logs: count_from(row, 0)?,
                        subtask_logs: count_from(row, 1)?,
                        water_entries: count_from(row, 2)?,
                        meals: count_from(row, 3)?,
                    })
                },
            )?;
            Ok(counts)
        })
    }
}

fn count_from(row: &Row<'_>, index: usize) -> rusqlite::Result<usize> {
    let value: i64 = row.get(index)?;
    usize::try_from(value).map_err(|_| invalid(index, "contagem", &value.to_string()))
}

fn edge_from_row(row: &Row<'_>) -> rusqlite::Result<DependencyEdge> {
    Ok(DependencyEdge {
        habit: HabitId(row.get(0)?),
        depends_on: HabitId(row.get(1)?),
    })
}
