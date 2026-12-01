//! Calendário: semana, grade do mês e contagem de dias com metas cumpridas
//! (docs/telas/calendario.md, decisões D1 e D8).
//!
//! Só datas e contagens. Estado de hábito e de dia vêm de `state` e `day`;
//! "hoje" entra como parâmetro. PROVISÓRIO (sessão C): P22 (contagem do mês),
//! P24 (grade com dias dos meses vizinhos), P25 (navegação sem limite) e P29
//! (início da semana configurável).

use chrono::{Datelike, Days, Months, NaiveDate, Weekday};

use crate::day::DaySummary;

/// Primeiro dia da semana que contém `date`, dado o dia em que a semana começa.
pub fn week_start(date: NaiveDate, first: Weekday) -> NaiveDate {
    let back = (date.weekday().num_days_from_sunday() + 7 - first.num_days_from_sunday()) % 7;
    shift_days(date, -i64::from(back))
}

/// Os sete dias da semana que contém `date`, do primeiro ao último.
pub fn week_days(date: NaiveDate, first: Weekday) -> [NaiveDate; 7] {
    let start = week_start(date, first);
    std::array::from_fn(|offset| shift_days(start, offset as i64))
}

/// Último dia do mês de `date`.
pub fn last_day_of_month(date: NaiveDate) -> NaiveDate {
    let first_of_month = date.with_day(1).unwrap_or(date);
    first_of_month
        .checked_add_months(Months::new(1))
        .and_then(|next| next.pred_opt())
        .unwrap_or(first_of_month)
}

/// Grade do mês de `date`: semanas inteiras, da semana que contém o dia 1 até a
/// que contém o último dia. Inclui dias dos meses vizinhos (P24).
pub fn month_grid(date: NaiveDate, first: Weekday) -> Vec<NaiveDate> {
    let first_of_month = date.with_day(1).unwrap_or(date);
    let start = week_start(first_of_month, first);
    let end = shift_days(week_start(last_day_of_month(date), first), 6);
    start.iter_days().take_while(|day| *day <= end).collect()
}

/// `date` deslocada em `delta` meses. O dia é limitado ao último do mês de
/// destino (31 de janeiro + 1 mês = 28 de fevereiro).
pub fn shift_months(date: NaiveDate, delta: i32) -> NaiveDate {
    let months = Months::new(delta.unsigned_abs());
    let shifted = if delta >= 0 {
        date.checked_add_months(months)
    } else {
        date.checked_sub_months(months)
    };
    shifted.unwrap_or(date)
}

/// `date` deslocada em `delta` dias.
pub fn shift_days(date: NaiveDate, delta: i64) -> NaiveDate {
    let days = Days::new(delta.unsigned_abs());
    let shifted = if delta >= 0 {
        date.checked_add_days(days)
    } else {
        date.checked_sub_days(days)
    };
    shifted.unwrap_or(date)
}

/// "N de M dias com metas cumpridas" (P22).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GoalsMetCount {
    /// Dias com metas cumpridas (todos os hábitos do dia na mínima).
    pub met: u32,
    /// Dias que entram na conta: fechados e com hábito programado.
    pub total: u32,
}

/// Conta os dias com metas cumpridas e os dias que entram no denominador.
///
/// Dia neutro (D8) e dia futuro ficam fora de N e de M. Hoje entra nos dois só
/// se já cumpriu; hoje em andamento não conta. Os demais dias passados com
/// hábito programado entram em M, e em N quando `goals_met`.
pub fn goals_met_count(days: &[DaySummary], today: NaiveDate) -> GoalsMetCount {
    let mut count = GoalsMetCount { met: 0, total: 0 };
    for day in days {
        if day.is_neutral() || day.date > today {
            continue;
        }
        let met = day.goals_met();
        if day.date == today && !met {
            continue;
        }
        count.total += 1;
        if met {
            count.met += 1;
        }
    }
    count
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::{HabitDayOutcome, HabitDayState};

    fn date(y: i32, m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, d).expect("data válida nos testes")
    }

    // Semana.

    #[test]
    fn week_starts_on_sunday_by_default_layout() {
        // 2026-11-30 é segunda.
        assert_eq!(
            week_start(date(2026, 11, 30), Weekday::Sun),
            date(2026, 11, 29)
        );
        assert_eq!(
            week_start(date(2026, 11, 29), Weekday::Sun),
            date(2026, 11, 29)
        );
        assert_eq!(
            week_start(date(2026, 12, 5), Weekday::Sun),
            date(2026, 11, 29)
        );
    }

    #[test]
    fn week_start_follows_the_configured_first_day() {
        assert_eq!(
            week_start(date(2026, 11, 30), Weekday::Mon),
            date(2026, 11, 30)
        );
        assert_eq!(
            week_start(date(2026, 11, 29), Weekday::Mon),
            date(2026, 11, 23)
        );
        assert_eq!(
            week_start(date(2026, 11, 30), Weekday::Sat),
            date(2026, 11, 28)
        );
    }

    #[test]
    fn week_days_are_seven_consecutive_days_from_the_start() {
        let days = week_days(date(2026, 11, 30), Weekday::Sun);
        assert_eq!(days[0], date(2026, 11, 29));
        assert_eq!(days[1], date(2026, 11, 30));
        assert_eq!(days[6], date(2026, 12, 5));
        let monday = week_days(date(2026, 11, 30), Weekday::Mon);
        assert_eq!(monday[0], date(2026, 11, 30));
        assert_eq!(monday[6], date(2026, 12, 6));
    }

    // Mês.

    #[test]
    fn last_day_of_month_handles_lengths_and_leap_years() {
        assert_eq!(last_day_of_month(date(2026, 11, 3)), date(2026, 11, 30));
        assert_eq!(last_day_of_month(date(2026, 12, 31)), date(2026, 12, 31));
        assert_eq!(last_day_of_month(date(2026, 2, 10)), date(2026, 2, 28));
        assert_eq!(last_day_of_month(date(2028, 2, 10)), date(2028, 2, 29));
    }

    #[test]
    fn november_2026_grid_from_sunday_has_five_weeks_and_spills_into_december() {
        let grid = month_grid(date(2026, 11, 30), Weekday::Sun);
        assert_eq!(grid.len(), 35);
        assert_eq!(grid[0], date(2026, 11, 1));
        assert_eq!(grid[34], date(2026, 12, 5));
    }

    #[test]
    fn november_2026_grid_from_monday_has_six_weeks_with_both_neighbours() {
        let grid = month_grid(date(2026, 11, 15), Weekday::Mon);
        assert_eq!(grid.len(), 42);
        assert_eq!(grid[0], date(2026, 10, 26));
        assert_eq!(grid[6], date(2026, 11, 1));
        assert_eq!(grid[41], date(2026, 12, 6));
    }

    #[test]
    fn grid_of_a_month_that_fits_exactly_four_weeks_has_no_neighbours() {
        // Fevereiro de 2026 começa no domingo e tem 28 dias.
        let grid = month_grid(date(2026, 2, 14), Weekday::Sun);
        assert_eq!(grid.len(), 28);
        assert_eq!(grid[0], date(2026, 2, 1));
        assert_eq!(grid[27], date(2026, 2, 28));
        let monday = month_grid(date(2026, 2, 14), Weekday::Mon);
        assert_eq!(monday.len(), 35);
        assert_eq!(monday[0], date(2026, 1, 26));
        assert_eq!(monday[34], date(2026, 3, 1));
    }

    #[test]
    fn grid_is_always_whole_weeks_in_order() {
        for month in 1..=12 {
            for first in [Weekday::Sun, Weekday::Mon, Weekday::Sat] {
                let grid = month_grid(date(2026, month, 10), first);
                assert_eq!(grid.len() % 7, 0, "mês {month}");
                assert_eq!(grid[0].weekday(), first, "mês {month}");
                assert!(grid.windows(2).all(|w| w[1] == w[0] + Days::new(1)));
            }
        }
    }

    #[test]
    fn shift_months_keeps_the_day_and_clamps_to_the_end_of_the_month() {
        assert_eq!(shift_months(date(2026, 11, 30), 1), date(2026, 12, 30));
        assert_eq!(shift_months(date(2026, 12, 15), 1), date(2027, 1, 15));
        assert_eq!(shift_months(date(2026, 1, 15), -1), date(2025, 12, 15));
        assert_eq!(shift_months(date(2026, 1, 31), 1), date(2026, 2, 28));
        assert_eq!(shift_months(date(2026, 3, 31), -1), date(2026, 2, 28));
        assert_eq!(shift_months(date(2026, 11, 30), 0), date(2026, 11, 30));
    }

    #[test]
    fn shift_days_moves_forward_and_back() {
        assert_eq!(shift_days(date(2026, 11, 30), 1), date(2026, 12, 1));
        assert_eq!(shift_days(date(2026, 11, 30), -7), date(2026, 11, 23));
        assert_eq!(shift_days(date(2026, 11, 30), 0), date(2026, 11, 30));
    }

    // N de M dias com metas cumpridas.

    const TODAY: NaiveDate = match NaiveDate::from_ymd_opt(2026, 11, 30) {
        Some(d) => d,
        None => panic!("data válida nos testes"),
    };

    fn outcome(state: HabitDayState, min_reached: bool) -> HabitDayOutcome {
        HabitDayOutcome { state, min_reached }
    }

    /// Dia `d` de novembro de 2026 (31 = 1º de dezembro, para o dia futuro).
    fn day(d: u32, outcomes: &[HabitDayOutcome]) -> DaySummary {
        let when = date(2026, 11, 1) + Days::new(u64::from(d) - 1);
        DaySummary::from_outcomes(when, outcomes.iter().copied())
    }

    fn done() -> HabitDayOutcome {
        outcome(HabitDayState::Done, true)
    }

    fn partial_min() -> HabitDayOutcome {
        outcome(HabitDayState::Partial, true)
    }

    fn missed() -> HabitDayOutcome {
        outcome(HabitDayState::Missed, false)
    }

    fn pending() -> HabitDayOutcome {
        outcome(HabitDayState::Pending, false)
    }

    #[test]
    fn counts_met_days_over_closed_days_with_habits() {
        let days = [
            day(27, &[done(), partial_min()]), // cumprido (mínima)
            day(28, &[done(), missed()]),      // falhou
            day(29, &[done()]),                // cumprido
        ];
        assert_eq!(
            goals_met_count(&days, TODAY),
            GoalsMetCount { met: 2, total: 3 }
        );
    }

    #[test]
    fn neutral_days_stay_out_of_both_numbers() {
        let days = [day(26, &[]), day(27, &[done()]), day(28, &[])];
        assert_eq!(
            goals_met_count(&days, TODAY),
            GoalsMetCount { met: 1, total: 1 }
        );
    }

    #[test]
    fn today_counts_only_once_it_is_met() {
        let in_progress = [day(29, &[done()]), day(30, &[done(), pending()])];
        assert_eq!(
            goals_met_count(&in_progress, TODAY),
            GoalsMetCount { met: 1, total: 1 }
        );
        let met = [day(29, &[done()]), day(30, &[done(), partial_min()])];
        assert_eq!(
            goals_met_count(&met, TODAY),
            GoalsMetCount { met: 2, total: 2 }
        );
    }

    #[test]
    fn neutral_today_and_future_days_never_count() {
        let days = [day(29, &[missed()]), day(30, &[]), day(31, &[done()])];
        assert_eq!(
            goals_met_count(&days, TODAY),
            GoalsMetCount { met: 0, total: 1 }
        );
    }

    #[test]
    fn empty_input_counts_nothing() {
        assert_eq!(
            goals_met_count(&[], TODAY),
            GoalsMetCount { met: 0, total: 0 }
        );
    }
}
