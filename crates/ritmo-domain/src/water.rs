//! Hidratação (§6.7): uma linha por toque, total do dia, restante, desfazer.
//! Regras em docs/dominio/hidratacao.md. O estado do hábito (concluído,
//! parcial...) é de `state.rs`; aqui ficam entradas, totais e metas.

use chrono::{NaiveDate, NaiveTime};
use thiserror::Error;

use crate::habit::{Habit, HabitKind};
use crate::ids::WaterEntryId;
use crate::units;

/// Meta ideal sugerida ao criar o hábito de água (decisão D4).
pub const DEFAULT_IDEAL_ML: i64 = 3000;
/// Adições rápidas da sheet de hidratação (§5.12): +100 ml, +250 ml, +500 ml, +1 L.
pub const QUICK_ADD_ML: [i64; 4] = [100, 250, 500, 1000];
/// Toque inline da linha do hábito quando `step_value` não está definido.
pub const DEFAULT_STEP_ML: i64 = 250;

/// Uma linha de `water_entry`. `date` e `time` são locais do aparelho.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WaterEntry {
    pub id: WaterEntryId,
    pub date: NaiveDate,
    pub time: NaiveTime,
    pub ml: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum WaterError {
    #[error("a quantidade de água deve ser maior que zero")]
    NonPositiveAmount,
    #[error("registro de água {0:?} não encontrado")]
    EntryNotFound(WaterEntryId),
    #[error("o hábito não é de hidratação")]
    NotWaterHabit,
    #[error("o hábito de hidratação não tem meta ideal")]
    MissingGoal,
    #[error("a meta mínima não pode passar da ideal")]
    MinAboveIdeal,
}

/// Valida a quantidade de um toque (`CHECK (ml > 0)`).
pub fn validate_ml(ml: i64) -> Result<i64, WaterError> {
    if ml > 0 {
        Ok(ml)
    } else {
        Err(WaterError::NonPositiveAmount)
    }
}

/// Converte oz digitado em ml inteiro e valida. 0,01 oz vira 0 ml e é rejeitado.
pub fn ml_from_oz(oz: f64) -> Result<i64, WaterError> {
    validate_ml(units::oz_to_ml(oz))
}

/// Passo do botão inline: `step_value` do hábito, ou 250 ml.
pub fn inline_step_ml(habit: &Habit) -> i64 {
    match habit.step_value {
        Some(step) if step.is_finite() && step.round() >= 1.0 => step.round() as i64,
        Some(_) | None => DEFAULT_STEP_ML,
    }
}

/// Registra um toque: uma nova linha, nunca soma numa existente.
pub fn add_entry(entries: &[WaterEntry], entry: WaterEntry) -> Result<Vec<WaterEntry>, WaterError> {
    validate_ml(entry.ml)?;
    let mut next = entries.to_vec();
    next.push(entry);
    Ok(next)
}

/// Desfazer: apaga exatamente a linha de `id`. Nunca grava linha negativa.
pub fn undo_entry(entries: &[WaterEntry], id: WaterEntryId) -> Result<Vec<WaterEntry>, WaterError> {
    let index = entries
        .iter()
        .position(|e| e.id == id)
        .ok_or(WaterError::EntryNotFound(id))?;
    let mut next = entries.to_vec();
    next.remove(index);
    Ok(next)
}

/// Total do dia: soma de `ml` das linhas com `date`. Um toque depois da
/// meia-noite já pertence ao dia seguinte, porque a data vem da linha.
pub fn day_total_ml(entries: &[WaterEntry], date: NaiveDate) -> i64 {
    entries
        .iter()
        .filter(|e| e.date == date)
        .fold(0i64, |sum, e| sum.saturating_add(e.ml))
}

/// "Registros de hoje": linhas do dia, mais recente no topo.
pub fn entries_newest_first(entries: &[WaterEntry], date: NaiveDate) -> Vec<WaterEntry> {
    let mut day: Vec<WaterEntry> = entries.iter().copied().filter(|e| e.date == date).collect();
    day.sort_by(|a, b| b.time.cmp(&a.time).then(b.id.cmp(&a.id)));
    day
}

/// Metas efetivas de hidratação (decisão D3: mínima nula vale a ideal).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WaterGoals {
    ideal_ml: i64,
    min_ml: i64,
}

impl WaterGoals {
    /// Seed: ideal 3.000 ml, mínima 2.400 ml.
    pub const SEED: WaterGoals = WaterGoals {
        ideal_ml: 3000,
        min_ml: 2400,
    };

    pub fn new(ideal_ml: i64, min_ml: Option<i64>) -> Result<Self, WaterError> {
        validate_ml(ideal_ml)?;
        let min_ml = match min_ml {
            Some(min) => validate_ml(min)?,
            None => ideal_ml,
        };
        if min_ml > ideal_ml {
            return Err(WaterError::MinAboveIdeal);
        }
        Ok(WaterGoals { ideal_ml, min_ml })
    }

    /// Lê as metas do hábito `kind = water`.
    pub fn from_habit(habit: &Habit) -> Result<Self, WaterError> {
        match habit.kind {
            HabitKind::Water => {}
            HabitKind::Generic
            | HabitKind::Workout
            | HabitKind::Food
            | HabitKind::Reading
            | HabitKind::Study
            | HabitKind::Sleep => return Err(WaterError::NotWaterHabit),
        }
        let ideal = habit.goal_ideal.ok_or(WaterError::MissingGoal)?;
        let min = habit.goal_min.map(|m| m.round() as i64);
        Self::new(ideal.round() as i64, min)
    }

    pub fn ideal_ml(self) -> i64 {
        self.ideal_ml
    }

    pub fn min_ml(self) -> i64 {
        self.min_ml
    }

    /// Meta ideal atingida (igualdade conta, sem teto).
    pub fn ideal_reached(self, total_ml: i64) -> bool {
        total_ml >= self.ideal_ml
    }

    /// Meta mínima atingida (igualdade conta).
    pub fn min_reached(self, total_ml: i64) -> bool {
        total_ml >= self.min_ml
    }

    /// Restante até a ideal, só para exibição. Nunca negativo.
    pub fn remaining_ml(self, total_ml: i64) -> i64 {
        (self.ideal_ml - total_ml).max(0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::habit::{Frequency, HabitStatus, Tracking, Weekdays};
    use crate::ids::HabitId;

    fn d(y: i32, m: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, day).unwrap()
    }

    fn t(h: u32, m: u32) -> NaiveTime {
        NaiveTime::from_hms_opt(h, m, 0).unwrap()
    }

    fn today() -> NaiveDate {
        d(2026, 11, 30)
    }

    fn entry(id: i64, date: NaiveDate, time: NaiveTime, ml: i64) -> WaterEntry {
        WaterEntry {
            id: WaterEntryId(id),
            date,
            time,
            ml,
        }
    }

    /// Entradas de hoje do seed (§7): 500, 250, 500, 250, 250.
    fn seed_entries() -> Vec<WaterEntry> {
        vec![
            entry(1, today(), t(7, 30), 500),
            entry(2, today(), t(9, 45), 250),
            entry(3, today(), t(12, 40), 500),
            entry(4, today(), t(15, 10), 250),
            entry(5, today(), t(16, 20), 250),
        ]
    }

    fn water_habit() -> Habit {
        Habit {
            id: HabitId(9),
            name: "Hidratação".to_string(),
            description: None,
            kind: HabitKind::Water,
            category: HabitKind::Water,
            icon: "cat-water".to_string(),
            color_index: 3,
            tracking: Tracking::Counter,
            unit: Some("ml".to_string()),
            step_value: Some(250.0),
            goal_min: Some(2400.0),
            goal_ideal: Some(3000.0),
            frequency: Frequency::Daily,
            weekdays: Weekdays::ALL,
            month_days: Vec::new(),
            time_of_day: None,
            start_date: d(2026, 8, 16),
            end_date: None,
            auto_complete: true,
            status: HabitStatus::Active,
            sort_order: 8,
        }
    }

    #[test]
    fn seed_entries_total_1750_and_stay_below_both_goals() {
        let total = day_total_ml(&seed_entries(), today());
        let goals = WaterGoals::SEED;
        assert_eq!(total, 1750);
        assert!(!goals.min_reached(total));
        assert!(!goals.ideal_reached(total));
    }

    #[test]
    fn adding_one_liter_reaches_2750_still_below_ideal() {
        let entries = add_entry(&seed_entries(), entry(6, today(), t(16, 30), 1000)).unwrap();
        let total = day_total_ml(&entries, today());
        assert_eq!(total, 2750);
        assert!(WaterGoals::SEED.min_reached(total));
        assert!(!WaterGoals::SEED.ideal_reached(total));
    }

    #[test]
    fn total_of_exactly_3000_reaches_ideal_equality_counts() {
        let entries = add_entry(&seed_entries(), entry(6, today(), t(16, 30), 1000)).unwrap();
        let entries = add_entry(&entries, entry(7, today(), t(16, 35), 250)).unwrap();
        let total = day_total_ml(&entries, today());
        assert_eq!(total, 3000);
        assert!(WaterGoals::SEED.ideal_reached(total));
    }

    #[test]
    fn undoing_the_last_250_drops_back_below_ideal_with_no_other_write() {
        let entries = add_entry(&seed_entries(), entry(6, today(), t(16, 30), 1000)).unwrap();
        let entries = add_entry(&entries, entry(7, today(), t(16, 35), 250)).unwrap();
        let entries = undo_entry(&entries, WaterEntryId(7)).unwrap();
        let total = day_total_ml(&entries, today());
        assert_eq!(total, 2750);
        assert!(!WaterGoals::SEED.ideal_reached(total));
    }

    #[test]
    fn two_taps_of_250_make_two_rows_not_one_of_500() {
        let entries = add_entry(&[], entry(1, today(), t(9, 0), 250)).unwrap();
        let entries = add_entry(&entries, entry(2, today(), t(9, 5), 250)).unwrap();
        assert_eq!(entries.len(), 2);
        assert!(entries.iter().all(|e| e.ml == 250));
        assert_eq!(day_total_ml(&entries, today()), 500);
    }

    #[test]
    fn undo_removes_only_the_row_with_that_id() {
        let entries = vec![
            entry(1, today(), t(7, 30), 500),
            entry(2, today(), t(9, 45), 250),
            entry(3, today(), t(12, 40), 250),
        ];
        let entries = undo_entry(&entries, WaterEntryId(2)).unwrap();
        assert_eq!(day_total_ml(&entries, today()), 750);
        let ids: Vec<i64> = entries.iter().map(|e| e.id.0).collect();
        assert_eq!(ids, vec![1, 3]);
        assert!(!WaterGoals::SEED.min_reached(750));
    }

    #[test]
    fn undo_of_unknown_id_is_an_error_and_changes_nothing() {
        let entries = seed_entries();
        assert_eq!(
            undo_entry(&entries, WaterEntryId(99)),
            Err(WaterError::EntryNotFound(WaterEntryId(99)))
        );
        assert_eq!(day_total_ml(&entries, today()), 1750);
    }

    #[test]
    fn day_without_entries_totals_zero_and_misses_both_goals() {
        let total = day_total_ml(&[], today());
        assert_eq!(total, 0);
        assert!(!WaterGoals::SEED.min_reached(total));
        assert!(!WaterGoals::SEED.ideal_reached(total));
    }

    #[test]
    fn total_above_goal_has_no_ceiling() {
        let goals = WaterGoals::SEED;
        assert!(goals.ideal_reached(3500));
        assert_eq!(goals.remaining_ml(3500), 0);
    }

    #[test]
    fn zero_and_negative_amounts_are_rejected() {
        assert_eq!(validate_ml(0), Err(WaterError::NonPositiveAmount));
        assert_eq!(validate_ml(-100), Err(WaterError::NonPositiveAmount));
        assert_eq!(validate_ml(1), Ok(1));
        let rejected = add_entry(&[], entry(1, today(), t(9, 0), 0));
        assert_eq!(rejected, Err(WaterError::NonPositiveAmount));
        let rejected = add_entry(&[], entry(1, today(), t(9, 0), -100));
        assert_eq!(rejected, Err(WaterError::NonPositiveAmount));
    }

    #[test]
    fn minimum_reached_at_2400_today_and_in_the_past_alike() {
        let goals = WaterGoals::SEED;
        assert!(goals.min_reached(2400));
        assert!(!goals.ideal_reached(2400));
    }

    #[test]
    fn total_1750_misses_the_minimum() {
        assert!(!WaterGoals::SEED.min_reached(1750));
    }

    #[test]
    fn total_3000_reaches_ideal_and_minimum() {
        assert!(WaterGoals::SEED.ideal_reached(3000));
        assert!(WaterGoals::SEED.min_reached(3000));
    }

    #[test]
    fn missing_minimum_equals_ideal() {
        let goals = WaterGoals::new(3000, None).unwrap();
        assert_eq!(goals.min_ml(), 3000);
        assert!(!goals.min_reached(2999));
        assert!(goals.min_reached(3000));
    }

    #[test]
    fn minimum_above_ideal_is_rejected() {
        assert_eq!(
            WaterGoals::new(3000, Some(3500)),
            Err(WaterError::MinAboveIdeal)
        );
        assert_eq!(WaterGoals::new(0, None), Err(WaterError::NonPositiveAmount));
    }

    #[test]
    fn remaining_is_goal_minus_total_for_display() {
        assert_eq!(WaterGoals::SEED.remaining_ml(1750), 1250);
        assert_eq!(WaterGoals::SEED.remaining_ml(3000), 0);
    }

    #[test]
    fn goals_come_from_the_water_habit() {
        let goals = WaterGoals::from_habit(&water_habit()).unwrap();
        assert_eq!(goals, WaterGoals::SEED);
    }

    #[test]
    fn goals_from_habit_without_minimum_use_the_ideal() {
        let mut habit = water_habit();
        habit.goal_min = None;
        let goals = WaterGoals::from_habit(&habit).unwrap();
        assert_eq!(goals.min_ml(), 3000);
        assert!(!goals.min_reached(2999));
    }

    #[test]
    fn goals_from_habit_reject_other_kinds_and_missing_ideal() {
        let mut habit = water_habit();
        habit.kind = HabitKind::Generic;
        assert_eq!(
            WaterGoals::from_habit(&habit),
            Err(WaterError::NotWaterHabit)
        );
        let mut habit = water_habit();
        habit.goal_ideal = None;
        assert_eq!(WaterGoals::from_habit(&habit), Err(WaterError::MissingGoal));
    }

    #[test]
    fn entry_after_midnight_belongs_to_the_next_day() {
        let entries = vec![
            entry(1, today(), t(23, 59), 250),
            entry(2, d(2026, 12, 1), t(0, 1), 250),
        ];
        assert_eq!(day_total_ml(&entries, today()), 250);
        assert_eq!(day_total_ml(&entries, d(2026, 12, 1)), 250);
    }

    #[test]
    fn today_list_shows_newest_first() {
        let listed = entries_newest_first(&seed_entries(), today());
        let ids: Vec<i64> = listed.iter().map(|e| e.id.0).collect();
        assert_eq!(ids, vec![5, 4, 3, 2, 1]);
    }

    #[test]
    fn today_list_leaves_out_other_days() {
        let mut entries = seed_entries();
        entries.push(entry(6, d(2026, 11, 29), t(20, 0), 500));
        assert_eq!(entries_newest_first(&entries, today()).len(), 5);
    }

    #[test]
    fn oz_input_is_converted_to_whole_ml_before_saving() {
        assert_eq!(ml_from_oz(8.0), Ok(237));
        assert_eq!(ml_from_oz(0.0), Err(WaterError::NonPositiveAmount));
        assert_eq!(ml_from_oz(-8.0), Err(WaterError::NonPositiveAmount));
        assert_eq!(ml_from_oz(0.01), Err(WaterError::NonPositiveAmount));
    }

    #[test]
    fn stored_amount_stays_in_ml_when_displayed_in_oz() {
        let entries = add_entry(&[], entry(1, today(), t(9, 0), 250)).unwrap();
        assert_eq!(entries[0].ml, 250);
        assert!((units::ml_to_oz(250.0) - 8.45).abs() < 0.005);
    }

    #[test]
    fn quick_adds_are_100_250_500_and_one_liter() {
        assert_eq!(QUICK_ADD_ML, [100, 250, 500, 1000]);
    }

    #[test]
    fn inline_step_uses_step_value_or_250() {
        let mut habit = water_habit();
        habit.step_value = Some(200.0);
        assert_eq!(inline_step_ml(&habit), 200);
        habit.step_value = None;
        assert_eq!(inline_step_ml(&habit), 250);
        habit.step_value = Some(0.0);
        assert_eq!(inline_step_ml(&habit), 250);
    }
}
