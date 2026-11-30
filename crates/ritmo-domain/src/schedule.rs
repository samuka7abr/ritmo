//! Programação: em quais dias um hábito ocorre (docs/dominio/programacao.md,
//! DESIGN.md §6.1, decisão D1).
//!
//! Estado, dia e sequência começam aqui: todos chamam `is_scheduled`.

use chrono::{Datelike, NaiveDate};

use crate::habit::{Frequency, Habit, HabitStatus, StatusPeriod};

/// Status do hábito em `date`, lido dos períodos (decisão D1). `None` = nenhum
/// período cobre o dia. Nunca olha `habit.status`, que é só cache do período aberto.
///
/// Se (dado inconsistente) mais de um período cobrir o dia, o não ativo vence:
/// é o caso que não cria dia "não cumprido".
pub fn status_on(periods: &[StatusPeriod], date: NaiveDate) -> Option<HabitStatus> {
    let mut found = None;
    for period in periods.iter().filter(|p| covers(p, date)) {
        match period.status {
            HabitStatus::Active => found = Some(HabitStatus::Active),
            HabitStatus::Paused | HabitStatus::Archived => return Some(period.status),
        }
    }
    found
}

/// `from` e `to` inclusivos; `to` nulo é o período aberto.
fn covers(period: &StatusPeriod, date: NaiveDate) -> bool {
    period.from <= date && period.to.is_none_or(|to| date <= to)
}

/// A recorrência aceita `date`? Ignora período, início e fim.
///
/// `Monthly` ignora `weekdays` e não ocorre em mês sem o dia (31 em novembro).
pub fn recurrence_accepts(habit: &Habit, date: NaiveDate) -> bool {
    match habit.frequency {
        Frequency::Daily | Frequency::Weekly => habit.weekdays.contains(date.weekday()),
        Frequency::Monthly => {
            u8::try_from(date.day()).is_ok_and(|day| habit.month_days.contains(&day))
        }
    }
}

/// O hábito está programado em `date`? (§6.1 com a decisão D1.)
///
/// Vale quando o período que cobre `date` é `active`, `start_date <= date`,
/// `end_date` é nulo ou `date <= end_date`, e a recorrência aceita o dia.
pub fn is_scheduled(habit: &Habit, periods: &[StatusPeriod], date: NaiveDate) -> bool {
    status_on(periods, date) == Some(HabitStatus::Active)
        && habit.start_date <= date
        && habit.end_date.is_none_or(|end| date <= end)
        && recurrence_accepts(habit, date)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::habit::{HabitKind, Tracking, Weekdays};
    use crate::ids::HabitId;

    fn date(y: i32, m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, d).expect("data válida nos testes")
    }

    fn habit(frequency: Frequency, mask: u8, month_days: &[u8]) -> Habit {
        Habit {
            id: HabitId(1),
            name: "Hábito".to_string(),
            description: None,
            kind: HabitKind::Generic,
            category: HabitKind::Generic,
            icon: "cat-generic".to_string(),
            color_index: 0,
            tracking: Tracking::Checkbox,
            unit: None,
            step_value: None,
            goal_min: None,
            goal_ideal: None,
            frequency,
            weekdays: Weekdays(mask),
            month_days: month_days.to_vec(),
            time_of_day: None,
            start_date: date(2026, 11, 1),
            end_date: None,
            auto_complete: true,
            status: HabitStatus::Active,
            sort_order: 0,
        }
    }

    fn daily() -> Habit {
        habit(Frequency::Daily, 127, &[])
    }

    fn weekly(mask: u8) -> Habit {
        habit(Frequency::Weekly, mask, &[])
    }

    fn monthly(days: &[u8]) -> Habit {
        habit(Frequency::Monthly, 127, days)
    }

    fn period(status: HabitStatus, from: NaiveDate, to: Option<NaiveDate>) -> StatusPeriod {
        StatusPeriod { status, from, to }
    }

    /// Um único período `active`, aberto, que cobre todos os dias testados.
    fn always_active() -> Vec<StatusPeriod> {
        vec![period(HabitStatus::Active, date(2026, 1, 1), None)]
    }

    fn scheduled(habit: &Habit, d: NaiveDate) -> bool {
        is_scheduled(habit, &always_active(), d)
    }

    // Recorrência, início e fim (casos 1 a 17).

    #[test]
    fn daily_is_scheduled_on_a_regular_day() {
        assert!(scheduled(&daily(), date(2026, 11, 30)));
    }

    #[test]
    fn habit_is_not_scheduled_before_start_date() {
        assert!(!scheduled(&daily(), date(2026, 10, 31)));
    }

    #[test]
    fn habit_is_scheduled_on_start_date() {
        assert!(scheduled(&daily(), date(2026, 11, 1)));
    }

    #[test]
    fn habit_is_scheduled_on_end_date() {
        let mut h = daily();
        h.end_date = Some(date(2026, 11, 30));
        assert!(scheduled(&h, date(2026, 11, 30)));
    }

    #[test]
    fn habit_is_not_scheduled_after_end_date() {
        let mut h = daily();
        h.end_date = Some(date(2026, 11, 30));
        assert!(!scheduled(&h, date(2026, 12, 1)));
    }

    #[test]
    fn habit_without_end_date_is_scheduled_far_in_the_future() {
        assert!(scheduled(&daily(), date(2027, 6, 1)));
    }

    #[test]
    fn weekly_monday_is_scheduled_on_monday() {
        assert!(scheduled(&weekly(2), date(2026, 11, 30)));
    }

    #[test]
    fn weekly_monday_is_not_scheduled_on_tuesday() {
        assert!(!scheduled(&weekly(2), date(2026, 12, 1)));
    }

    #[test]
    fn weekly_monday_to_friday_is_not_scheduled_on_saturday() {
        assert!(!scheduled(&weekly(62), date(2026, 11, 28)));
    }

    #[test]
    fn weekly_monday_to_friday_is_scheduled_on_friday() {
        assert!(scheduled(&weekly(62), date(2026, 11, 27)));
    }

    #[test]
    fn daily_all_days_is_scheduled_on_sunday() {
        assert!(scheduled(&daily(), date(2026, 11, 29)));
    }

    #[test]
    fn weekly_sunday_bit_is_scheduled_on_sunday() {
        assert!(scheduled(&weekly(1), date(2026, 11, 29)));
    }

    #[test]
    fn weekly_saturday_bit_is_scheduled_on_saturday() {
        assert!(scheduled(&weekly(64), date(2026, 11, 28)));
    }

    #[test]
    fn monthly_is_scheduled_on_a_listed_day() {
        assert!(scheduled(&monthly(&[1, 15]), date(2026, 12, 15)));
    }

    #[test]
    fn monthly_is_scheduled_on_the_first_listed_day() {
        assert!(scheduled(&monthly(&[1, 15]), date(2026, 12, 1)));
    }

    #[test]
    fn monthly_is_not_scheduled_on_an_unlisted_day() {
        assert!(!scheduled(&monthly(&[1, 15]), date(2026, 11, 30)));
    }

    #[test]
    fn monthly_ignores_weekdays_mask() {
        // 2026-12-15 é terça e a máscara só liga segunda.
        let mut h = monthly(&[1, 15]);
        h.weekdays = Weekdays(2);
        assert!(scheduled(&h, date(2026, 12, 15)));
    }

    // Períodos de status abertos (casos 18 e 19).

    #[test]
    fn habit_in_open_paused_period_is_not_scheduled() {
        let periods = [period(HabitStatus::Paused, date(2026, 11, 30), None)];
        assert!(!is_scheduled(&daily(), &periods, date(2026, 11, 30)));
    }

    #[test]
    fn habit_in_open_archived_period_is_not_scheduled() {
        let periods = [period(HabitStatus::Archived, date(2026, 11, 30), None)];
        assert!(!is_scheduled(&daily(), &periods, date(2026, 11, 30)));
    }

    // Histórico de pausa (casos 20 a 25).

    fn paused_in_the_middle() -> Vec<StatusPeriod> {
        vec![
            period(
                HabitStatus::Active,
                date(2026, 11, 1),
                Some(date(2026, 11, 9)),
            ),
            period(
                HabitStatus::Paused,
                date(2026, 11, 10),
                Some(date(2026, 11, 19)),
            ),
            period(HabitStatus::Active, date(2026, 11, 20), None),
        ]
    }

    #[test]
    fn last_active_day_before_pause_is_scheduled() {
        assert!(is_scheduled(
            &daily(),
            &paused_in_the_middle(),
            date(2026, 11, 9)
        ));
    }

    #[test]
    fn first_day_of_pause_is_not_scheduled() {
        assert!(!is_scheduled(
            &daily(),
            &paused_in_the_middle(),
            date(2026, 11, 10)
        ));
    }

    #[test]
    fn day_inside_closed_pause_stays_unscheduled_after_resume() {
        assert!(!is_scheduled(
            &daily(),
            &paused_in_the_middle(),
            date(2026, 11, 15)
        ));
    }

    #[test]
    fn last_day_of_pause_is_not_scheduled() {
        assert!(!is_scheduled(
            &daily(),
            &paused_in_the_middle(),
            date(2026, 11, 19)
        ));
    }

    #[test]
    fn resume_day_is_scheduled() {
        assert!(is_scheduled(
            &daily(),
            &paused_in_the_middle(),
            date(2026, 11, 20)
        ));
    }

    #[test]
    fn day_after_resume_is_scheduled() {
        assert!(is_scheduled(
            &daily(),
            &paused_in_the_middle(),
            date(2026, 11, 30)
        ));
    }

    // Histórico de arquivamento (casos 26 a 28).

    fn archived_midway() -> Vec<StatusPeriod> {
        vec![
            period(
                HabitStatus::Active,
                date(2026, 11, 1),
                Some(date(2026, 11, 14)),
            ),
            period(HabitStatus::Archived, date(2026, 11, 15), None),
        ]
    }

    #[test]
    fn day_before_archiving_is_scheduled() {
        assert!(is_scheduled(
            &daily(),
            &archived_midway(),
            date(2026, 11, 14)
        ));
    }

    #[test]
    fn first_archived_day_is_not_scheduled() {
        assert!(!is_scheduled(
            &daily(),
            &archived_midway(),
            date(2026, 11, 15)
        ));
    }

    #[test]
    fn later_archived_day_is_not_scheduled() {
        assert!(!is_scheduled(
            &daily(),
            &archived_midway(),
            date(2026, 11, 30)
        ));
    }

    // Período x recorrência (casos 29 a 31).

    #[test]
    fn weekly_monday_inside_pause_is_not_scheduled() {
        assert!(!is_scheduled(
            &weekly(2),
            &paused_in_the_middle(),
            date(2026, 11, 16)
        ));
    }

    #[test]
    fn weekly_monday_after_resume_is_scheduled() {
        assert!(is_scheduled(
            &weekly(2),
            &paused_in_the_middle(),
            date(2026, 11, 23)
        ));
    }

    #[test]
    fn weekly_tuesday_after_resume_is_not_scheduled_by_recurrence() {
        assert!(!is_scheduled(
            &weekly(2),
            &paused_in_the_middle(),
            date(2026, 11, 24)
        ));
    }

    // Decisões provisórias e bordas.

    #[test]
    fn monthly_day_31_does_not_occur_in_a_30_day_month() {
        assert!(!scheduled(&monthly(&[31]), date(2026, 11, 30)));
    }

    #[test]
    fn monthly_day_31_occurs_in_a_31_day_month() {
        assert!(scheduled(&monthly(&[31]), date(2026, 12, 31)));
    }

    #[test]
    fn monthly_days_29_to_31_do_not_occur_in_a_common_february() {
        let h = monthly(&[29, 30, 31]);
        assert!(!scheduled(&h, date(2027, 2, 28)));
        assert!(!scheduled(&h, date(2027, 3, 1)));
    }

    #[test]
    fn monthly_day_29_occurs_in_a_leap_february() {
        assert!(scheduled(&monthly(&[29]), date(2028, 2, 29)));
    }

    #[test]
    fn monthly_without_days_is_never_scheduled() {
        assert!(!scheduled(&monthly(&[]), date(2026, 12, 1)));
    }

    #[test]
    fn monthly_ignores_values_outside_1_to_31() {
        let h = monthly(&[0, 32, 200]);
        assert!(!scheduled(&h, date(2026, 12, 1)));
        assert!(!scheduled(&h, date(2026, 12, 31)));
    }

    #[test]
    fn weekly_with_empty_mask_is_never_scheduled() {
        assert!(!scheduled(&weekly(0), date(2026, 11, 30)));
    }

    #[test]
    fn habit_without_covering_period_is_not_scheduled() {
        assert!(!is_scheduled(&daily(), &[], date(2026, 11, 30)));
    }

    #[test]
    fn period_does_not_cover_days_before_its_first_day() {
        // start_date 2026-11-01, mas o primeiro período só começa em 2026-11-10:
        // os dias retroativos não são programados (nem viram "não cumprido").
        let periods = [period(HabitStatus::Active, date(2026, 11, 10), None)];
        assert!(!is_scheduled(&daily(), &periods, date(2026, 11, 9)));
        assert!(is_scheduled(&daily(), &periods, date(2026, 11, 10)));
    }

    #[test]
    fn status_cache_on_habit_is_ignored() {
        let mut h = daily();
        h.status = HabitStatus::Paused;
        assert!(scheduled(&h, date(2026, 11, 30)));
    }

    #[test]
    fn non_active_period_wins_when_periods_overlap() {
        let periods = [
            period(HabitStatus::Active, date(2026, 11, 1), None),
            period(HabitStatus::Paused, date(2026, 11, 10), None),
        ];
        assert!(!is_scheduled(&daily(), &periods, date(2026, 11, 30)));
    }

    #[test]
    fn status_on_reports_the_covering_period_status() {
        let periods = paused_in_the_middle();
        assert_eq!(
            status_on(&periods, date(2026, 11, 15)),
            Some(HabitStatus::Paused)
        );
        assert_eq!(
            status_on(&periods, date(2026, 11, 30)),
            Some(HabitStatus::Active)
        );
        assert_eq!(status_on(&periods, date(2026, 10, 31)), None);
    }
}
