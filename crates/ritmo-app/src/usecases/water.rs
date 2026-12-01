//! Hidratação: um toque é uma linha de `water_entry`; desfazer apaga a linha
//! (nunca grava negativo). O estado do hábito é derivado dos registros.

use chrono::NaiveDate;
use ritmo_domain::habit::HabitKind;
use ritmo_domain::ids::{HabitId, WaterEntryId};
use ritmo_domain::water::{
    WaterEntry, WaterError, WaterGoals, day_total_ml, entries_newest_first, ml_from_oz, validate_ml,
};

use super::checkin::{CheckinResult, capture, finish};
use super::engine::{find_habit_of_kind, minute_precision};
use crate::app::App;
use crate::error::AppResult;
use crate::ports::water::NewWaterEntry;

/// Resultado de um toque de água.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WaterAdded {
    /// Linha criada: é o que a snackbar "Desfazer" apaga.
    pub entry_id: WaterEntryId,
    /// Total do dia depois do toque.
    pub total_ml: i64,
    pub result: CheckinResult,
}

/// Tela de Hidratação para um dia.
#[derive(Debug, Clone, PartialEq)]
pub struct WaterDay {
    pub date: NaiveDate,
    pub habit_id: HabitId,
    pub total_ml: i64,
    pub ideal_ml: i64,
    pub min_ml: i64,
    /// Meta menos total, nunca negativo (só exibição).
    pub remaining_ml: i64,
    pub ideal_reached: bool,
    pub min_reached: bool,
    /// "Registros de hoje": mais recente no topo.
    pub entries: Vec<WaterEntry>,
}

/// Soma `ml` ao dia de hoje, na hora atual: uma linha nova por toque (dois
/// toques de 250 ml são duas linhas, nunca um `UPDATE`). Sem hábito de água
/// cadastrado, `AppError::MissingHabit(Water)` (decisão D4: a UI abre a
/// criação dele).
pub fn add_water(app: &App, ml: i64) -> AppResult<WaterAdded> {
    let ml = validate_ml(ml)?;
    let habit = find_habit_of_kind(app, HabitKind::Water)?;
    let now = app.clock().now();
    let date = now.date();

    let before = capture(app, habit.id, date)?;
    let entry_id = app.store().add_water_entry(
        habit.id,
        &NewWaterEntry {
            date,
            time: minute_precision(now.time()),
            ml,
        },
        now,
    )?;
    let result = finish(app, habit.id, date, &before)?;
    Ok(WaterAdded {
        entry_id,
        total_ml: water_total(app, date)?,
        result,
    })
}

/// Como `add_water`, com o valor digitado em oz (convertido para ml inteiro
/// na borda).
pub fn add_water_oz(app: &App, oz: f64) -> AppResult<WaterAdded> {
    add_water(app, ml_from_oz(oz)?)
}

/// Desfaz um toque: apaga exatamente a linha `entry_id`, de qualquer dia.
pub fn undo_water(app: &App, entry_id: WaterEntryId) -> AppResult<CheckinResult> {
    let entry = app
        .store()
        .water_entry(entry_id)?
        .ok_or(WaterError::EntryNotFound(entry_id))?;
    let habit = find_habit_of_kind(app, HabitKind::Water)?;

    let before = capture(app, habit.id, entry.date)?;
    if !app.store().delete_water_entry(entry_id)? {
        return Err(WaterError::EntryNotFound(entry_id).into());
    }
    finish(app, habit.id, entry.date, &before)
}

/// Total de ml do dia.
pub fn water_total(app: &App, date: NaiveDate) -> AppResult<i64> {
    Ok(day_total_ml(&app.store().water_entries(date)?, date))
}

/// Total, metas, restante e registros do dia (mais recente primeiro).
pub fn water_day(app: &App, date: NaiveDate) -> AppResult<WaterDay> {
    let habit = find_habit_of_kind(app, HabitKind::Water)?;
    let goals = WaterGoals::from_habit(&habit)?;
    let entries = app.store().water_entries(date)?;
    let total_ml = day_total_ml(&entries, date);
    Ok(WaterDay {
        date,
        habit_id: habit.id,
        total_ml,
        ideal_ml: goals.ideal_ml(),
        min_ml: goals.min_ml(),
        remaining_ml: goals.remaining_ml(total_ml),
        ideal_reached: goals.ideal_reached(total_ml),
        min_reached: goals.min_reached(total_ml),
        entries: entries_newest_first(&entries, date),
    })
}

#[cfg(test)]
mod tests {
    use chrono::TimeDelta;
    use ritmo_domain::state::HabitDayState;

    use super::*;
    use crate::error::{AppError, ValidationError};
    use crate::testing::{TestEnv, test_env, time, water_habit};
    use crate::usecases::habits::{create_habit, delete_habit};

    fn env_with_water() -> TestEnv {
        let env = test_env();
        create_habit(&env.app, water_habit()).expect("cria o hábito de água");
        env
    }

    #[test]
    fn two_taps_are_two_rows_and_the_total_sums_them() {
        let env = env_with_water();
        add_water(&env.app, 250).expect("toque");
        let second = add_water(&env.app, 250).expect("toque");
        assert_eq!(second.total_ml, 500);
        let rows = env.app.store().water_entries(env.app.today()).expect("lê");
        assert_eq!(rows.len(), 2, "duas linhas, nunca um UPDATE");
        assert!(rows.iter().all(|r| r.ml == 250));
        assert_eq!(rows[0].time, time(10, 0), "hora atual do relógio");
    }

    #[test]
    fn undo_deletes_exactly_the_row_that_was_tapped() {
        let env = env_with_water();
        let first = add_water(&env.app, 500).expect("toque");
        let middle = add_water(&env.app, 250).expect("toque");
        let last = add_water(&env.app, 250).expect("toque");
        assert_eq!(last.total_ml, 1000);

        let result = undo_water(&env.app, middle.entry_id).expect("desfaz");
        assert_eq!(result.progress_value, 750.0);
        assert_eq!(water_total(&env.app, env.app.today()).expect("lê"), 750);
        let ids: Vec<WaterEntryId> = env
            .app
            .store()
            .water_entries(env.app.today())
            .expect("lê")
            .iter()
            .map(|e| e.id)
            .collect();
        assert_eq!(ids, vec![first.entry_id, last.entry_id]);
    }

    #[test]
    fn undo_of_an_unknown_entry_is_an_error() {
        let env = env_with_water();
        let error = undo_water(&env.app, WaterEntryId(99)).expect_err("rejeita");
        assert_eq!(
            error,
            AppError::Validation(ValidationError::Water(WaterError::EntryNotFound(
                WaterEntryId(99)
            )))
        );
    }

    #[test]
    fn reaching_the_goal_completes_the_habit_and_undo_takes_it_back() {
        let env = env_with_water();
        let today = env.app.today();
        add_water(&env.app, 1750).expect("toque");
        let partial = water_day(&env.app, today).expect("lê");
        assert_eq!(partial.remaining_ml, 1250);
        assert!(!partial.ideal_reached);

        let done = add_water(&env.app, 1250).expect("toque");
        assert_eq!(done.total_ml, 3000);
        assert_eq!(done.result.state, HabitDayState::Done, "igualdade conta");
        assert!(done.result.completed_now);
        assert_eq!(env.platform.vibrations(), 1);

        let undone = undo_water(&env.app, done.entry_id).expect("desfaz");
        assert_eq!(undone.state, HabitDayState::Partial);
        assert_eq!(undone.state_before, HabitDayState::Done);
        assert!(!undone.completed_now);
    }

    #[test]
    fn water_above_the_goal_stays_done_and_remaining_never_goes_negative() {
        let env = env_with_water();
        add_water(&env.app, 3500).expect("toque");
        let day = water_day(&env.app, env.app.today()).expect("lê");
        assert!(day.ideal_reached);
        assert_eq!(day.remaining_ml, 0);
    }

    #[test]
    fn non_positive_amounts_are_rejected_and_nothing_is_written() {
        let env = env_with_water();
        for ml in [0, -100] {
            assert_eq!(
                add_water(&env.app, ml).expect_err("rejeita"),
                AppError::Validation(ValidationError::Water(WaterError::NonPositiveAmount))
            );
        }
        assert!(
            env.app
                .store()
                .water_entries(env.app.today())
                .expect("lê")
                .is_empty()
        );
    }

    #[test]
    fn adding_water_without_the_habit_asks_for_its_creation() {
        let env = test_env();
        assert_eq!(
            add_water(&env.app, 250).expect_err("rejeita"),
            AppError::MissingHabit(HabitKind::Water)
        );
    }

    #[test]
    fn oz_is_converted_to_whole_ml_at_the_edge() {
        let env = env_with_water();
        let added = add_water_oz(&env.app, 8.0).expect("toque");
        assert_eq!(added.total_ml, 237, "8 oz = 237 ml");
        assert!(add_water_oz(&env.app, 0.01).is_err(), "0,01 oz vira 0 ml");
    }

    #[test]
    fn water_day_lists_entries_newest_first_with_goals() {
        let env = env_with_water();
        let first = add_water(&env.app, 500).expect("toque");
        env.clock.advance(TimeDelta::minutes(30));
        let second = add_water(&env.app, 250).expect("toque");
        let day = water_day(&env.app, env.app.today()).expect("lê");
        let ids: Vec<WaterEntryId> = day.entries.iter().map(|e| e.id).collect();
        assert_eq!(ids, vec![second.entry_id, first.entry_id]);
        assert_eq!((day.ideal_ml, day.min_ml), (3000, 2400));
        assert_eq!(day.total_ml, 750);
        assert!(!day.min_reached);
    }

    #[test]
    fn a_tap_after_midnight_belongs_to_the_new_day() {
        let env = env_with_water();
        add_water(&env.app, 250).expect("toque");
        env.clock.advance(TimeDelta::hours(14)); // 2026-12-01 00:00
        let next = add_water(&env.app, 500).expect("toque");
        assert_eq!(next.total_ml, 500);
        assert_eq!(next.result.date, env.app.today());
        assert_eq!(
            water_total(&env.app, env.app.today().pred_opt().expect("ontem")).expect("lê"),
            250
        );
    }

    #[test]
    fn deleting_the_water_habit_deletes_its_entries() {
        let env = test_env();
        let habit = create_habit(&env.app, water_habit()).expect("cria");
        add_water(&env.app, 250).expect("toque");
        add_water(&env.app, 250).expect("toque");
        delete_habit(&env.app, habit).expect("exclui");
        assert!(
            env.app
                .store()
                .water_entries(env.app.today())
                .expect("lê")
                .is_empty()
        );
        assert!(env.app.store().habits().expect("lê").is_empty());
    }
}
