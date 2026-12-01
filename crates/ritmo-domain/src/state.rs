//! Progresso e estado de um hábito no dia (docs/dominio/estado-do-habito.md,
//! DESIGN.md §6.2, decisões D2, D3, D5 e D6).
//!
//! O estado é sempre calculado, nunca gravado. "Hoje" entra como `DayTiming`.

use std::cmp::Ordering;

use crate::habit::{Habit, HabitKind, HabitLog, Tracking};

/// Estado do hábito num dia.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum HabitDayState {
    Done,
    Partial,
    Pending,
    Missed,
    Unscheduled,
    Skipped,
}

/// Posição do dia em relação a "hoje" (D2: passado segue a mínima).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DayTiming {
    Past,
    Today,
    Future,
}

impl DayTiming {
    pub fn of(date: chrono::NaiveDate, today: chrono::NaiveDate) -> Self {
        match date.cmp(&today) {
            Ordering::Less => DayTiming::Past,
            Ordering::Equal => DayTiming::Today,
            Ordering::Greater => DayTiming::Future,
        }
    }
}

/// De onde vem o progresso. `kind` água/alimentação vence `tracking`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Mechanism {
    Checkbox,
    Subtasks,
    /// Contador, duração ou quantidade: `habit_log.value`.
    LoggedValue,
    Water,
    Food,
}

impl Mechanism {
    pub fn of(habit: &Habit) -> Self {
        match habit.kind {
            HabitKind::Water => Mechanism::Water,
            HabitKind::Food => Mechanism::Food,
            HabitKind::Generic
            | HabitKind::Workout
            | HabitKind::Reading
            | HabitKind::Study
            | HabitKind::Sleep => match habit.tracking {
                Tracking::Checkbox => Mechanism::Checkbox,
                Tracking::Subtasks => Mechanism::Subtasks,
                Tracking::Counter | Tracking::Duration | Tracking::Quantity => {
                    Mechanism::LoggedValue
                }
            },
        }
    }
}

/// Registros do dia já lidos pela camada de dados. Só o campo do mecanismo
/// do hábito é usado; os demais ficam no valor padrão.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct DayRecords<'a> {
    pub log: Option<&'a HabitLog>,
    pub subtasks_done: u32,
    pub subtasks_total: u32,
    /// Soma de `water_entry.ml` do dia.
    pub water_ml: i64,
    /// Soma de kcal das refeições do dia. `None` = nenhuma refeição informou kcal.
    pub food_kcal: Option<f64>,
}

/// Progresso no dia, na mesma unidade das metas (subtarefas contam subtarefas).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Progress {
    pub value: f64,
}

impl Progress {
    /// Fração 0..=1 para barra e anel. Referência: meta ideal, ou a mínima se
    /// não houver ideal. Sem nenhuma meta, qualquer progresso enche a barra.
    pub fn fraction(&self, goals: &EffectiveGoals) -> f64 {
        match goals.ideal.or(goals.min) {
            Some(reference) => (self.value / reference).clamp(0.0, 1.0),
            None if self.value > 0.0 => 1.0,
            None => 0.0,
        }
    }
}

/// Calcula o progresso do dia pelo mecanismo do hábito.
pub fn progress_of(habit: &Habit, records: &DayRecords<'_>) -> Progress {
    let logged = records.log.and_then(|log| log.value);
    let value = match Mechanism::of(habit) {
        Mechanism::Checkbox => {
            if logged.is_some_and(|v| v >= 1.0) {
                1.0
            } else {
                0.0
            }
        }
        Mechanism::Subtasks => f64::from(records.subtasks_done.min(records.subtasks_total)),
        Mechanism::LoggedValue => logged.unwrap_or(0.0),
        Mechanism::Water => records.water_ml as f64,
        Mechanism::Food => records.food_kcal.unwrap_or(0.0),
    };
    // `max` também descarta NaN.
    Progress {
        value: value.max(0.0),
    }
}

/// Metas já resolvidas (D3, D5). `None` = a meta não existe.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EffectiveGoals {
    /// Ausente: nunca conclui por meta (só conclusão manual).
    pub ideal: Option<f64>,
    /// Ausente: qualquer progresso maior que zero atinge a mínima.
    pub min: Option<f64>,
}

impl EffectiveGoals {
    /// Resolve as metas do hábito.
    ///
    /// - checkbox: ideal e mínima = 1.
    /// - alimentação: ideal = meta de kcal de `nutrition_goal`; mínima = 80% (D3, D5).
    /// - subtarefas: ideal = `goal_ideal`, ou o total se `auto_complete`.
    /// - demais: `goal_ideal`; mínima = `goal_min`, ou a ideal quando nulo (D3).
    ///
    /// Metas não positivas ou não finitas contam como ausentes. A mínima nunca
    /// passa da ideal.
    pub fn resolve(habit: &Habit, subtasks_total: u32, nutrition_kcal_goal: Option<f64>) -> Self {
        let mechanism = Mechanism::of(habit);
        let ideal = match mechanism {
            Mechanism::Checkbox => Some(1.0),
            Mechanism::Subtasks => subtasks_ideal(habit, subtasks_total),
            Mechanism::LoggedValue | Mechanism::Water => positive(habit.goal_ideal),
            Mechanism::Food => positive(nutrition_kcal_goal),
        };
        let min = match mechanism {
            Mechanism::Checkbox => Some(1.0),
            // `x * 4 / 5` dá 1920 exato para 2400 (`x * 0.8` não garante).
            Mechanism::Food => ideal.map(|i| i * 4.0 / 5.0),
            Mechanism::Subtasks | Mechanism::LoggedValue | Mechanism::Water => {
                positive(habit.goal_min).or(ideal)
            }
        };
        let min = match (min, ideal) {
            (Some(m), Some(i)) => Some(m.min(i)),
            (m, _) => m,
        };
        EffectiveGoals { ideal, min }
    }

    /// `progresso >= ideal`. Sem ideal, nunca.
    pub fn reached_ideal(&self, progress: f64) -> bool {
        self.ideal.is_some_and(|ideal| progress >= ideal)
    }

    /// `progresso >= mínima`. Sem mínima, qualquer progresso maior que zero.
    pub fn reached_min(&self, progress: f64) -> bool {
        match self.min {
            Some(min) => progress >= min,
            None => progress > 0.0,
        }
    }
}

fn positive(goal: Option<f64>) -> Option<f64> {
    goal.filter(|g| g.is_finite() && *g > 0.0)
}

fn subtasks_ideal(habit: &Habit, total: u32) -> Option<f64> {
    let total = f64::from(total);
    match positive(habit.goal_ideal) {
        Some(ideal) => Some(ideal.min(total)).filter(|i| *i > 0.0),
        None if habit.auto_complete && total > 0.0 => Some(total),
        None => None,
    }
}

/// Entrada da regra de precedência para um hábito num dia.
#[derive(Debug, Clone, Copy)]
pub struct DayInput<'a> {
    /// Resultado de `schedule::is_scheduled` para o dia.
    pub scheduled: bool,
    pub timing: DayTiming,
    pub log: Option<&'a HabitLog>,
    pub progress: Progress,
    pub goals: EffectiveGoals,
}

/// Estado do hábito no dia e o indicador "meta mínima atingida".
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HabitDayOutcome {
    pub state: HabitDayState,
    /// Concluído: sempre. Parcial: dia passado sempre; hoje só se `progresso >= mínima`.
    /// Pendente, não cumprido, pulado e não programado: `false` (os dois últimos
    /// não se aplicam, o hábito sai do cálculo do dia).
    pub min_reached: bool,
}

fn outcome(state: HabitDayState, min_reached: bool) -> HabitDayOutcome {
    HabitDayOutcome { state, min_reached }
}

/// Regra de precedência do §6.2 com a decisão D2. Avalia de cima para baixo.
pub fn evaluate_day(input: &DayInput<'_>) -> HabitDayOutcome {
    if !input.scheduled {
        return outcome(HabitDayState::Unscheduled, false);
    }
    let manual_done = input.log.and_then(|log| log.manual_done);
    if manual_done == Some(true) {
        return outcome(HabitDayState::Done, true);
    }
    if input.log.is_some_and(|log| log.skipped) {
        return outcome(HabitDayState::Skipped, false);
    }
    let value = input.progress.value;
    // `manual_done = 0` desliga só a conclusão automática, não o progresso.
    if manual_done != Some(false) && input.goals.reached_ideal(value) {
        return outcome(HabitDayState::Done, true);
    }
    let min_reached = input.goals.reached_min(value);
    match input.timing {
        DayTiming::Past if min_reached => outcome(HabitDayState::Partial, true),
        DayTiming::Past => outcome(HabitDayState::Missed, false),
        DayTiming::Today | DayTiming::Future if value > 0.0 => {
            outcome(HabitDayState::Partial, min_reached)
        }
        DayTiming::Today | DayTiming::Future => outcome(HabitDayState::Pending, false),
    }
}

/// Só o estado de `evaluate_day`.
pub fn habit_day_state(input: &DayInput<'_>) -> HabitDayState {
    evaluate_day(input).state
}

/// Do hábito e dos registros ao resultado do dia: progresso, metas e precedência.
///
/// `nutrition_kcal_goal` é a meta de kcal de `nutrition_goal`; só pesa em alimentação.
pub fn evaluate_habit(
    habit: &Habit,
    records: &DayRecords<'_>,
    scheduled: bool,
    timing: DayTiming,
    nutrition_kcal_goal: Option<f64>,
) -> HabitDayOutcome {
    evaluate_day(&DayInput {
        scheduled,
        timing,
        log: records.log,
        progress: progress_of(habit, records),
        goals: EffectiveGoals::resolve(habit, records.subtasks_total, nutrition_kcal_goal),
    })
}

#[cfg(test)]
mod tests {
    use chrono::{NaiveDate, Weekday};

    use super::*;
    use crate::habit::{Frequency, HabitStatus, Weekdays};
    use crate::ids::HabitId;

    use HabitDayState::{Done, Missed, Partial, Pending, Skipped, Unscheduled};

    const HOJE: DayTiming = DayTiming::Today;
    const PASSADO: DayTiming = DayTiming::Past;
    const FUTURO: DayTiming = DayTiming::Future;

    fn date(y: i32, m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, d).expect("data válida nos testes")
    }

    fn habit(
        kind: HabitKind,
        tracking: Tracking,
        goal_min: Option<f64>,
        goal_ideal: Option<f64>,
    ) -> Habit {
        Habit {
            id: HabitId(1),
            name: "Hábito".to_string(),
            description: None,
            kind,
            category: kind,
            icon: "cat-generic".to_string(),
            color_index: 0,
            tracking,
            unit: None,
            step_value: None,
            goal_min,
            goal_ideal,
            frequency: Frequency::Daily,
            weekdays: Weekdays::ALL,
            month_days: Vec::new(),
            time_of_day: None,
            start_date: date(2026, 8, 16),
            end_date: None,
            auto_complete: true,
            status: HabitStatus::Active,
            sort_order: 0,
        }
    }

    /// A: checkbox.
    fn habit_a() -> Habit {
        habit(HabitKind::Generic, Tracking::Checkbox, None, None)
    }

    /// L: quantidade em páginas, mínima 10, ideal 20.
    fn habit_l() -> Habit {
        habit(
            HabitKind::Reading,
            Tracking::Quantity,
            Some(10.0),
            Some(20.0),
        )
    }

    /// S: 5 subtarefas, mínima 4, `auto_complete`.
    fn habit_s() -> Habit {
        habit(HabitKind::Workout, Tracking::Subtasks, Some(4.0), None)
    }

    /// W: hidratação, ideal 3000, mínima 2400.
    fn habit_w() -> Habit {
        habit(
            HabitKind::Water,
            Tracking::Counter,
            Some(2400.0),
            Some(3000.0),
        )
    }

    /// F: alimentação, metas do hábito nulas (D5).
    fn habit_f() -> Habit {
        habit(HabitKind::Food, Tracking::Quantity, None, None)
    }

    /// Z: duração em horas, mínima 7, ideal 8.
    fn habit_z() -> Habit {
        habit(HabitKind::Sleep, Tracking::Duration, Some(7.0), Some(8.0))
    }

    /// E: duração em minutos, ideal 45, mínima nula.
    fn habit_e() -> Habit {
        habit(HabitKind::Study, Tracking::Duration, None, Some(45.0))
    }

    fn value_log(value: f64) -> HabitLog {
        HabitLog {
            value: Some(value),
            ..HabitLog::default()
        }
    }

    fn manual_log(manual_done: bool, value: Option<f64>) -> HabitLog {
        HabitLog {
            value,
            manual_done: Some(manual_done),
            ..HabitLog::default()
        }
    }

    fn skipped_log(value: Option<f64>) -> HabitLog {
        HabitLog {
            value,
            skipped: true,
            ..HabitLog::default()
        }
    }

    fn with_log(log: &HabitLog) -> DayRecords<'_> {
        DayRecords {
            log: Some(log),
            ..DayRecords::default()
        }
    }

    fn subtasks(done: u32) -> DayRecords<'static> {
        DayRecords {
            subtasks_done: done,
            subtasks_total: 5,
            ..DayRecords::default()
        }
    }

    fn water(ml: i64) -> DayRecords<'static> {
        DayRecords {
            water_ml: ml,
            ..DayRecords::default()
        }
    }

    fn food(kcal: Option<f64>) -> DayRecords<'static> {
        DayRecords {
            food_kcal: kcal,
            ..DayRecords::default()
        }
    }

    fn run(habit: &Habit, records: DayRecords<'_>, timing: DayTiming) -> HabitDayOutcome {
        evaluate_habit(habit, &records, true, timing, Some(2400.0))
    }

    fn check(got: HabitDayOutcome, state: HabitDayState, min_reached: bool) {
        assert_eq!(
            got,
            HabitDayOutcome { state, min_reached },
            "estado e meta mínima atingida"
        );
    }

    // Tabela principal (casos 1 a 32).

    #[test]
    fn checkbox_with_value_one_is_done_today() {
        let log = value_log(1.0);
        check(run(&habit_a(), with_log(&log), HOJE), Done, true);
    }

    #[test]
    fn checkbox_without_log_is_pending_today() {
        check(run(&habit_a(), DayRecords::default(), HOJE), Pending, false);
    }

    #[test]
    fn missed_when_past_checkbox_has_no_log() {
        check(
            run(&habit_a(), DayRecords::default(), PASSADO),
            Missed,
            false,
        );
    }

    #[test]
    fn checkbox_without_log_is_pending_in_the_future() {
        check(
            run(&habit_a(), DayRecords::default(), FUTURO),
            Pending,
            false,
        );
    }

    #[test]
    fn checkbox_with_value_one_is_done_in_the_past() {
        let log = value_log(1.0);
        check(run(&habit_a(), with_log(&log), PASSADO), Done, true);
    }

    #[test]
    fn quantity_at_ideal_is_done_today() {
        let log = value_log(20.0);
        check(run(&habit_l(), with_log(&log), HOJE), Done, true);
    }

    #[test]
    fn quantity_between_min_and_ideal_is_partial_with_min_today() {
        let log = value_log(12.0);
        check(run(&habit_l(), with_log(&log), HOJE), Partial, true);
    }

    #[test]
    fn quantity_below_min_is_partial_without_min_today() {
        let log = value_log(5.0);
        check(run(&habit_l(), with_log(&log), HOJE), Partial, false);
    }

    #[test]
    fn missed_when_past_quantity_is_below_min() {
        let log = value_log(5.0);
        check(run(&habit_l(), with_log(&log), PASSADO), Missed, false);
    }

    #[test]
    fn missed_when_past_quantity_has_no_log() {
        check(
            run(&habit_l(), DayRecords::default(), PASSADO),
            Missed,
            false,
        );
    }

    #[test]
    fn quantity_equal_to_min_reaches_min_today() {
        let log = value_log(10.0);
        check(run(&habit_l(), with_log(&log), HOJE), Partial, true);
    }

    #[test]
    fn manual_done_is_done_without_value() {
        let log = manual_log(true, None);
        check(run(&habit_l(), with_log(&log), HOJE), Done, true);
    }

    #[test]
    fn manual_done_beats_skipped() {
        let log = HabitLog {
            manual_done: Some(true),
            skipped: true,
            ..HabitLog::default()
        };
        check(run(&habit_l(), with_log(&log), HOJE), Done, true);
    }

    #[test]
    fn manual_undone_ignores_automatic_completion_today() {
        let log = manual_log(false, Some(20.0));
        check(run(&habit_l(), with_log(&log), HOJE), Partial, true);
    }

    #[test]
    fn manual_undone_without_progress_is_pending_today() {
        let log = manual_log(false, None);
        check(run(&habit_l(), with_log(&log), HOJE), Pending, false);
    }

    #[test]
    fn manual_undone_without_progress_is_missed_in_the_past() {
        let log = manual_log(false, None);
        check(run(&habit_l(), with_log(&log), PASSADO), Missed, false);
    }

    #[test]
    fn skipped_without_progress_is_skipped() {
        let log = skipped_log(None);
        check(run(&habit_l(), with_log(&log), HOJE), Skipped, false);
    }

    #[test]
    fn skipped_beats_reached_ideal() {
        let log = skipped_log(Some(20.0));
        check(run(&habit_l(), with_log(&log), HOJE), Skipped, false);
    }

    #[test]
    fn skipped_beats_manual_undone() {
        let log = HabitLog {
            manual_done: Some(false),
            skipped: true,
            ..HabitLog::default()
        };
        check(run(&habit_l(), with_log(&log), HOJE), Skipped, false);
    }

    #[test]
    fn subtasks_three_of_five_is_partial_without_min_today() {
        check(run(&habit_s(), subtasks(3), HOJE), Partial, false);
    }

    #[test]
    fn subtasks_four_of_five_is_partial_with_min_today() {
        check(run(&habit_s(), subtasks(4), HOJE), Partial, true);
    }

    #[test]
    fn subtasks_all_done_with_auto_complete_is_done_today() {
        check(run(&habit_s(), subtasks(5), HOJE), Done, true);
    }

    #[test]
    fn manual_undone_makes_all_subtasks_done_partial() {
        let log = manual_log(false, None);
        let records = DayRecords {
            log: Some(&log),
            ..subtasks(5)
        };
        check(run(&habit_s(), records, HOJE), Partial, true);
    }

    #[test]
    fn manual_done_completes_subtasks_habit_and_keeps_progress() {
        let log = manual_log(true, None);
        let records = DayRecords {
            log: Some(&log),
            ..subtasks(3)
        };
        let habit = habit_s();
        check(run(&habit, records, HOJE), Done, true);
        assert_eq!(progress_of(&habit, &records).value, 3.0);
    }

    #[test]
    fn water_below_ideal_is_partial_without_min_today() {
        check(run(&habit_w(), water(1750), HOJE), Partial, false);
    }

    #[test]
    fn water_at_ideal_is_done_today() {
        check(run(&habit_w(), water(3000), HOJE), Done, true);
    }

    #[test]
    fn missed_when_past_water_has_no_entries() {
        check(run(&habit_w(), water(0), PASSADO), Missed, false);
    }

    #[test]
    fn food_below_min_is_partial_without_min_today() {
        check(run(&habit_f(), food(Some(1480.0)), HOJE), Partial, false);
    }

    #[test]
    fn food_meal_without_kcal_is_pending_today() {
        check(run(&habit_f(), food(None), HOJE), Pending, false);
    }

    #[test]
    fn sleep_above_min_and_below_ideal_is_partial_with_min_today() {
        let log = value_log(7.0833);
        check(run(&habit_z(), with_log(&log), HOJE), Partial, true);
    }

    #[test]
    fn single_goal_duration_at_ideal_is_done_today() {
        let log = value_log(45.0);
        check(run(&habit_e(), with_log(&log), HOJE), Done, true);
    }

    #[test]
    fn single_goal_duration_below_ideal_has_min_equal_to_ideal() {
        let log = value_log(44.0);
        check(run(&habit_e(), with_log(&log), HOJE), Partial, false);
    }

    #[test]
    fn unscheduled_habit_is_unscheduled_whatever_the_log() {
        let habit = habit_l();
        let records = DayRecords::default();
        let got = evaluate_habit(&habit, &records, false, DayTiming::Future, Some(2400.0));
        check(got, Unscheduled, false);
    }

    // Dia passado com a meta mínima (casos 33 a 50).

    #[test]
    fn quantity_at_ideal_is_done_in_the_past() {
        let log = value_log(20.0);
        check(run(&habit_l(), with_log(&log), PASSADO), Done, true);
    }

    #[test]
    fn quantity_between_min_and_ideal_is_partial_in_the_past() {
        let log = value_log(12.0);
        check(run(&habit_l(), with_log(&log), PASSADO), Partial, true);
    }

    #[test]
    fn quantity_equal_to_min_is_partial_in_the_past() {
        let log = value_log(10.0);
        check(run(&habit_l(), with_log(&log), PASSADO), Partial, true);
    }

    #[test]
    fn missed_when_past_quantity_is_one_below_min() {
        let log = value_log(9.0);
        check(run(&habit_l(), with_log(&log), PASSADO), Missed, false);
    }

    #[test]
    fn manual_undone_with_ideal_is_partial_with_min_in_the_past() {
        let log = manual_log(false, Some(20.0));
        check(run(&habit_l(), with_log(&log), PASSADO), Partial, true);
    }

    #[test]
    fn missed_when_past_subtasks_are_below_min() {
        check(run(&habit_s(), subtasks(3), PASSADO), Missed, false);
    }

    #[test]
    fn subtasks_at_min_are_partial_in_the_past() {
        check(run(&habit_s(), subtasks(4), PASSADO), Partial, true);
    }

    #[test]
    fn subtasks_all_done_are_done_in_the_past() {
        check(run(&habit_s(), subtasks(5), PASSADO), Done, true);
    }

    #[test]
    fn missed_when_past_water_is_below_min() {
        check(run(&habit_w(), water(1750), PASSADO), Missed, false);
    }

    #[test]
    fn water_at_min_is_partial_in_the_past() {
        check(run(&habit_w(), water(2400), PASSADO), Partial, true);
    }

    #[test]
    fn water_at_min_is_partial_with_min_today() {
        check(run(&habit_w(), water(2400), HOJE), Partial, true);
    }

    #[test]
    fn missed_when_past_food_is_below_min() {
        check(run(&habit_f(), food(Some(1480.0)), PASSADO), Missed, false);
    }

    #[test]
    fn food_at_eighty_percent_is_partial_in_the_past() {
        check(run(&habit_f(), food(Some(1920.0)), PASSADO), Partial, true);
    }

    #[test]
    fn food_at_goal_is_done_today() {
        check(run(&habit_f(), food(Some(2400.0)), HOJE), Done, true);
    }

    #[test]
    fn missed_when_past_sleep_is_below_min() {
        let log = value_log(6.5);
        check(run(&habit_z(), with_log(&log), PASSADO), Missed, false);
    }

    #[test]
    fn sleep_above_min_is_partial_in_the_past() {
        let log = value_log(7.0833);
        check(run(&habit_z(), with_log(&log), PASSADO), Partial, true);
    }

    #[test]
    fn missed_when_past_single_goal_duration_is_below_ideal() {
        let log = value_log(44.0);
        check(run(&habit_e(), with_log(&log), PASSADO), Missed, false);
    }

    #[test]
    fn single_goal_duration_at_ideal_is_done_in_the_past() {
        let log = value_log(45.0);
        check(run(&habit_e(), with_log(&log), PASSADO), Done, true);
    }

    // Checkbox e `manual_done` (casos 51 a 54).

    #[test]
    fn unchecked_checkbox_is_pending_today() {
        // Desmarcar apaga a linha: equivale a nenhum registro.
        check(run(&habit_a(), DayRecords::default(), HOJE), Pending, false);
    }

    #[test]
    fn unchecked_checkbox_is_missed_in_the_past() {
        check(
            run(&habit_a(), DayRecords::default(), PASSADO),
            Missed,
            false,
        );
    }

    #[test]
    fn undoing_manual_done_returns_to_partial_today() {
        let log = HabitLog {
            value: Some(5.0),
            manual_done: None,
            ..HabitLog::default()
        };
        check(run(&habit_l(), with_log(&log), HOJE), Partial, false);
    }

    #[test]
    fn undoing_manual_done_without_progress_is_missed_in_the_past() {
        let log = HabitLog::default();
        check(run(&habit_l(), with_log(&log), PASSADO), Missed, false);
    }

    // Progresso, metas e fração.

    #[test]
    fn mechanism_follows_kind_before_tracking() {
        assert_eq!(Mechanism::of(&habit_w()), Mechanism::Water);
        assert_eq!(Mechanism::of(&habit_f()), Mechanism::Food);
        assert_eq!(Mechanism::of(&habit_a()), Mechanism::Checkbox);
        assert_eq!(Mechanism::of(&habit_s()), Mechanism::Subtasks);
        assert_eq!(Mechanism::of(&habit_l()), Mechanism::LoggedValue);
        assert_eq!(Mechanism::of(&habit_z()), Mechanism::LoggedValue);
    }

    #[test]
    fn water_progress_ignores_the_habit_log_value() {
        let log = value_log(9999.0);
        let records = DayRecords {
            log: Some(&log),
            ..water(1750)
        };
        assert_eq!(progress_of(&habit_w(), &records).value, 1750.0);
    }

    #[test]
    fn food_progress_ignores_the_habit_log_value() {
        let log = value_log(9999.0);
        let records = DayRecords {
            log: Some(&log),
            ..food(Some(1480.0))
        };
        assert_eq!(progress_of(&habit_f(), &records).value, 1480.0);
    }

    #[test]
    fn checkbox_progress_is_zero_or_one() {
        let checked = value_log(1.0);
        assert_eq!(progress_of(&habit_a(), &with_log(&checked)).value, 1.0);
        assert_eq!(progress_of(&habit_a(), &DayRecords::default()).value, 0.0);
    }

    #[test]
    fn subtasks_progress_never_exceeds_total() {
        assert_eq!(
            progress_of(
                &habit_s(),
                &DayRecords {
                    subtasks_done: 7,
                    subtasks_total: 5,
                    ..DayRecords::default()
                }
            )
            .value,
            5.0
        );
    }

    #[test]
    fn negative_value_counts_as_zero_progress() {
        let log = value_log(-3.0);
        assert_eq!(progress_of(&habit_l(), &with_log(&log)).value, 0.0);
    }

    #[test]
    fn log_row_without_value_equals_no_row() {
        let log = HabitLog::default();
        check(run(&habit_l(), with_log(&log), HOJE), Pending, false);
    }

    #[test]
    fn missing_min_equals_ideal() {
        let goals = EffectiveGoals::resolve(&habit_e(), 0, None);
        assert_eq!(goals.ideal, Some(45.0));
        assert_eq!(goals.min, Some(45.0));
    }

    #[test]
    fn food_goals_come_from_nutrition_goal_with_eighty_percent_min() {
        let goals = EffectiveGoals::resolve(&habit_f(), 0, Some(2400.0));
        assert_eq!(goals.ideal, Some(2400.0));
        assert_eq!(goals.min, Some(1920.0));
    }

    #[test]
    fn food_ignores_goals_stored_on_the_habit() {
        let mut habit = habit_f();
        habit.goal_ideal = Some(1000.0);
        habit.goal_min = Some(500.0);
        let goals = EffectiveGoals::resolve(&habit, 0, Some(2400.0));
        assert_eq!(goals.ideal, Some(2400.0));
        assert_eq!(goals.min, Some(1920.0));
    }

    #[test]
    fn food_without_nutrition_goal_never_completes_by_goal() {
        let habit = habit_f();
        let records = food(Some(5000.0));
        let got = evaluate_habit(&habit, &records, true, DayTiming::Today, None);
        check(got, Partial, true);
    }

    #[test]
    fn checkbox_goals_are_one() {
        let goals = EffectiveGoals::resolve(&habit_a(), 0, None);
        assert_eq!((goals.ideal, goals.min), (Some(1.0), Some(1.0)));
    }

    #[test]
    fn subtasks_ideal_is_the_total_when_auto_complete() {
        let goals = EffectiveGoals::resolve(&habit_s(), 5, None);
        assert_eq!(goals.ideal, Some(5.0));
        assert_eq!(goals.min, Some(4.0));
    }

    #[test]
    fn subtasks_without_auto_complete_and_without_ideal_never_complete_by_goal() {
        let mut habit = habit_s();
        habit.auto_complete = false;
        check(run(&habit, subtasks(5), HOJE), Partial, true);
        let goals = EffectiveGoals::resolve(&habit, 5, None);
        assert_eq!(goals.ideal, None);
    }

    #[test]
    fn subtasks_habit_without_subtasks_stays_pending() {
        let habit = habit(HabitKind::Workout, Tracking::Subtasks, None, None);
        let records = DayRecords::default();
        let got = evaluate_habit(&habit, &records, true, DayTiming::Today, None);
        check(got, Pending, false);
    }

    #[test]
    fn explicit_subtasks_ideal_is_capped_at_the_total() {
        let mut habit = habit_s();
        habit.goal_ideal = Some(9.0);
        let goals = EffectiveGoals::resolve(&habit, 5, None);
        assert_eq!(goals.ideal, Some(5.0));
    }

    #[test]
    fn missing_ideal_never_completes_by_goal() {
        let habit = habit(HabitKind::Generic, Tracking::Counter, None, None);
        let log = value_log(100.0);
        check(run(&habit, with_log(&log), HOJE), Partial, true);
    }

    #[test]
    fn missing_goals_make_any_progress_reach_min_in_the_past() {
        let habit = habit(HabitKind::Generic, Tracking::Counter, None, None);
        let with_progress = value_log(1.0);
        check(
            run(&habit, with_log(&with_progress), PASSADO),
            Partial,
            true,
        );
        check(run(&habit, DayRecords::default(), PASSADO), Missed, false);
    }

    #[test]
    fn non_positive_goals_are_ignored() {
        let habit = habit(HabitKind::Generic, Tracking::Counter, Some(0.0), Some(-5.0));
        let goals = EffectiveGoals::resolve(&habit, 0, None);
        assert_eq!((goals.ideal, goals.min), (None, None));
    }

    #[test]
    fn min_is_capped_at_the_ideal() {
        let habit = habit(
            HabitKind::Generic,
            Tracking::Counter,
            Some(30.0),
            Some(20.0),
        );
        let goals = EffectiveGoals::resolve(&habit, 0, None);
        assert_eq!(goals.min, Some(20.0));
    }

    #[test]
    fn reached_ideal_and_reached_min_use_greater_or_equal() {
        let goals = EffectiveGoals::resolve(&habit_l(), 0, None);
        assert!(!goals.reached_min(9.0));
        assert!(goals.reached_min(10.0));
        assert!(!goals.reached_ideal(19.0));
        assert!(goals.reached_ideal(20.0));
    }

    #[test]
    fn fraction_is_progress_over_ideal_clamped_to_one() {
        let goals = EffectiveGoals::resolve(&habit_w(), 0, None);
        assert_eq!(Progress { value: 1500.0 }.fraction(&goals), 0.5);
        assert_eq!(Progress { value: 0.0 }.fraction(&goals), 0.0);
        assert_eq!(Progress { value: 4500.0 }.fraction(&goals), 1.0);
    }

    #[test]
    fn fraction_of_subtasks_is_done_over_total() {
        let habit = habit_s();
        let goals = EffectiveGoals::resolve(&habit, 5, None);
        let progress = progress_of(&habit, &subtasks(3));
        assert_eq!(progress.fraction(&goals), 0.6);
    }

    #[test]
    fn fraction_without_goals_is_full_only_with_progress() {
        let goals = EffectiveGoals {
            ideal: None,
            min: None,
        };
        assert_eq!(Progress { value: 0.0 }.fraction(&goals), 0.0);
        assert_eq!(Progress { value: 2.0 }.fraction(&goals), 1.0);
    }

    #[test]
    fn fraction_ignores_manual_done() {
        let habit = habit_s();
        let goals = EffectiveGoals::resolve(&habit, 5, None);
        let log = manual_log(true, None);
        let records = DayRecords {
            log: Some(&log),
            ..subtasks(3)
        };
        assert_eq!(progress_of(&habit, &records).fraction(&goals), 0.6);
    }

    #[test]
    fn habit_day_state_returns_only_the_state() {
        let input = DayInput {
            scheduled: true,
            timing: PASSADO,
            log: None,
            progress: Progress { value: 0.0 },
            goals: EffectiveGoals::resolve(&habit_l(), 0, None),
        };
        assert_eq!(habit_day_state(&input), Missed);
    }

    #[test]
    fn day_timing_compares_date_with_today() {
        let today = date(2026, 11, 30);
        assert_eq!(DayTiming::of(date(2026, 11, 27), today), PASSADO);
        assert_eq!(DayTiming::of(today, today), HOJE);
        assert_eq!(DayTiming::of(date(2026, 12, 2), today), FUTURO);
    }

    #[test]
    fn future_day_with_progress_is_partial() {
        let log = value_log(5.0);
        check(run(&habit_l(), with_log(&log), FUTURO), Partial, false);
    }

    // Decisão provisória: o dia não programado vence o registro (Em aberto 3).

    #[test]
    fn unscheduled_beats_manual_done() {
        let habit = habit_l();
        let log = manual_log(true, None);
        let got = evaluate_habit(&habit, &with_log(&log), false, DayTiming::Today, None);
        check(got, Unscheduled, false);
    }

    #[test]
    fn weekday_helper_is_consistent_with_the_fixture_monday() {
        // 2026-11-30 (hoje do seed) é segunda-feira.
        use chrono::Datelike;
        assert_eq!(date(2026, 11, 30).weekday(), Weekday::Mon);
    }
}
