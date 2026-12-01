//! Taxa de conclusão de um hábito numa janela de dias (PROVISÓRIO sessão C, P11).
//!
//! Concluídos / programados não pulados. Hoje só entra se já está concluído.
//! A taxa usa só `Done`: parcial (mínima atingida) mantém a sequência, mas não
//! conta como dia concluído.

use crate::state::{DayTiming, HabitDayState};

/// Fração 0..=1 de dias concluídos entre os dias programados e não pulados.
///
/// - não programado e pulado ficam fora do denominador;
/// - dia passado programado entra no denominador; entra no numerador se `Done`;
/// - hoje entra (nos dois) só se `Done`: dia em andamento não derruba a taxa;
/// - dia futuro nunca entra.
///
/// `None` quando não há nenhum dia contável (o chamador mostra "—").
pub fn completion_rate(days: impl IntoIterator<Item = (HabitDayState, DayTiming)>) -> Option<f64> {
    let mut counted = 0_u32;
    let mut done = 0_u32;
    for (state, timing) in days {
        match (state, timing) {
            (HabitDayState::Unscheduled | HabitDayState::Skipped, _) => {}
            (_, DayTiming::Future) => {}
            (HabitDayState::Done, _) => {
                counted += 1;
                done += 1;
            }
            (
                HabitDayState::Partial | HabitDayState::Pending | HabitDayState::Missed,
                DayTiming::Past,
            ) => counted += 1,
            (
                HabitDayState::Partial | HabitDayState::Pending | HabitDayState::Missed,
                DayTiming::Today,
            ) => {}
        }
    }
    (counted > 0).then(|| f64::from(done) / f64::from(counted))
}

#[cfg(test)]
mod tests {
    use super::*;
    use DayTiming::{Future, Past, Today};
    use HabitDayState::{Done, Missed, Partial, Pending, Skipped, Unscheduled};

    #[test]
    fn no_countable_day_has_no_rate() {
        assert_eq!(completion_rate([]), None);
        assert_eq!(
            completion_rate([(Unscheduled, Past), (Skipped, Past), (Pending, Today)]),
            None
        );
    }

    #[test]
    fn past_days_count_done_over_scheduled() {
        let days = [(Done, Past), (Done, Past), (Missed, Past), (Done, Past)];
        assert_eq!(completion_rate(days), Some(0.75));
    }

    #[test]
    fn partial_past_day_counts_in_the_denominator_only() {
        // Parcial (mínima atingida) mantém a sequência, mas não é dia concluído.
        let days = [(Done, Past), (Partial, Past)];
        assert_eq!(completion_rate(days), Some(0.5));
    }

    #[test]
    fn skipped_and_unscheduled_days_leave_the_rate_untouched() {
        let days = [
            (Done, Past),
            (Skipped, Past),
            (Unscheduled, Past),
            (Missed, Past),
        ];
        assert_eq!(completion_rate(days), Some(0.5));
    }

    #[test]
    fn today_counts_only_when_done() {
        let base = [(Done, Past), (Missed, Past)];
        let pending_today = base.into_iter().chain([(Pending, Today)]);
        assert_eq!(completion_rate(pending_today), Some(0.5));
        let partial_today = base.into_iter().chain([(Partial, Today)]);
        assert_eq!(completion_rate(partial_today), Some(0.5));
        let done_today = base.into_iter().chain([(Done, Today)]);
        assert_eq!(completion_rate(done_today), Some(2.0 / 3.0));
    }

    #[test]
    fn future_days_never_count() {
        let days = [(Done, Past), (Done, Future), (Pending, Future)];
        assert_eq!(completion_rate(days), Some(1.0));
    }

    #[test]
    fn a_window_with_only_a_done_today_is_one_hundred_percent() {
        assert_eq!(completion_rate([(Done, Today)]), Some(1.0));
    }
}
