//! Estatísticas de um hábito sozinho, para a tela Detalhe do hábito (docs/telas/detalhe-do-habito.md).
//!
//! PROVISÓRIO (sessão C): P10 (sequência e recorde do hábito), P11 (taxa e comparação com o mês
//! anterior), P12 (total, média e dias concluídos), P13 (escala do gráfico), P14 (mapa do mês) e
//! P15 (histórico). Nenhuma regra de estado é reimplementada: tudo parte do resultado do dia
//! (`HabitDayOutcome`) que o motor do dia já calculou. "Hoje" entra como parâmetro.

use chrono::{Datelike, NaiveDate};

use crate::calendar::{GoalsMetCount, goals_met_count, last_day_of_month};
use crate::day::{DaySummary, Streaks, streaks};
use crate::state::{HabitDayOutcome, HabitDayState};

/// Dias do gráfico de barras (P13), de hoje para trás.
pub const CHART_DAYS: usize = 14;

/// Linhas do histórico (P15): os últimos dias programados, contando hoje.
pub const HISTORY_LIMIT: usize = 10;

/// O que o motor do dia devolveu para o hábito num dia.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HabitDay {
    pub date: NaiveDate,
    pub outcome: HabitDayOutcome,
    /// Progresso na unidade das metas (subtarefas feitas, ml, kcal, valor). 0 sem registro.
    pub progress: f64,
}

impl HabitDay {
    /// O dia visto como um dia de um hábito só: é assim que a sequência e a contagem do mês do
    /// calendário passam a valer para um hábito (P10, P22).
    fn summary(&self) -> DaySummary {
        DaySummary::from_outcomes(self.date, [self.outcome])
    }
}

fn summaries(days: &[HabitDay]) -> Vec<DaySummary> {
    days.iter().map(HabitDay::summary).collect()
}

// ---------- Sequência e recorde (P10) ----------

/// Sequência atual e recorde do hábito, com as regras da sequência do dia (§6.3) aplicadas a um
/// hábito só: dia programado, não pulado e com a mínima atingida cumpre; programado sem a mínima
/// falha; não programado, pulado ou pausado é neutro. Hoje em andamento não quebra.
pub fn habit_streaks(days: &[HabitDay], today: NaiveDate) -> Streaks {
    streaks(&summaries(days), today)
}

// ---------- Marca do dia (selo do histórico, barras, mapa) ----------

/// Como o dia se classifica para o histórico e as barras.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DayMark {
    /// Meta ideal (ou conclusão manual).
    Ideal,
    /// Mínima atingida e abaixo da ideal.
    Minimum,
    /// Dia passado abaixo da mínima (inclui sem registro).
    NotMet,
    /// Hoje, sem a mínima ainda: sem progresso ou em andamento.
    Pending,
    Skipped,
    Unscheduled,
}

pub fn day_mark(outcome: HabitDayOutcome) -> DayMark {
    match outcome.state {
        HabitDayState::Done => DayMark::Ideal,
        HabitDayState::Partial if outcome.min_reached => DayMark::Minimum,
        HabitDayState::Partial | HabitDayState::Pending => DayMark::Pending,
        HabitDayState::Missed => DayMark::NotMet,
        HabitDayState::Skipped => DayMark::Skipped,
        HabitDayState::Unscheduled => DayMark::Unscheduled,
    }
}

/// Célula do mapa do mês (P14).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MonthMark {
    Ideal,
    Minimum,
    NotMet,
    /// Hoje sem a mínima: só a borda.
    TodayPending,
    /// Não programado, pulado ou futuro: tracejado.
    Dashed,
}

pub fn month_mark(date: NaiveDate, today: NaiveDate, outcome: HabitDayOutcome) -> MonthMark {
    match day_mark(outcome) {
        DayMark::Skipped | DayMark::Unscheduled => MonthMark::Dashed,
        _ if date > today => MonthMark::Dashed,
        DayMark::Ideal => MonthMark::Ideal,
        DayMark::Minimum => MonthMark::Minimum,
        DayMark::NotMet => MonthMark::NotMet,
        DayMark::Pending => MonthMark::TodayPending,
    }
}

/// "N de M dias na meta" do mês: a contagem do calendário (P22) para este hábito.
pub fn month_goals(days: &[HabitDay], today: NaiveDate) -> GoalsMetCount {
    goals_met_count(&summaries(days), today)
}

// ---------- Taxa de conclusão (P11) ----------

/// Fração 0..1 em pontos percentuais inteiros, 0..=100. `None` fica `None` (a tela mostra "—").
pub fn completion_percent(rate: Option<f64>) -> Option<u8> {
    // O `as u8` é seguro: o valor já foi limitado a 0..=100.
    rate.map(|rate| (rate * 100.0).round().clamp(0.0, 100.0) as u8)
}

/// Diferença em pontos percentuais entre as duas taxas já arredondadas, como a tela as mostra.
/// Sem uma das duas taxas, não há comparação.
pub fn percent_delta(current: Option<u8>, previous: Option<u8>) -> Option<i32> {
    Some(i32::from(current?) - i32::from(previous?))
}

/// Primeiro e último dia do mês calendário anterior ao de `today`.
pub fn previous_month(today: NaiveDate) -> (NaiveDate, NaiveDate) {
    let first_of_month = today.with_day(1).unwrap_or(today);
    let last = first_of_month.pred_opt().unwrap_or(first_of_month);
    let first = last.with_day(1).unwrap_or(last);
    (first, last_day_of_month(first))
}

// ---------- Total, média e dias concluídos (P12) ----------

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Totals {
    /// Soma do progresso diário desde o primeiro dia dado até hoje.
    pub total: f64,
    /// Dias programados e não pulados, já passados e hoje.
    pub counted_days: u32,
    /// Dias concluídos (meta ideal ou conclusão manual).
    pub done_days: u32,
    /// Dias com a mínima atingida, inclusive os concluídos.
    pub minimum_days: u32,
}

impl Totals {
    /// Total por dia contado. `None` sem nenhum dia contado.
    pub fn average(&self) -> Option<f64> {
        (self.counted_days > 0).then(|| self.total / f64::from(self.counted_days))
    }

    /// % dos dias contados com a mínima atingida. `None` sem nenhum dia contado.
    pub fn minimum_percent(&self) -> Option<u8> {
        completion_percent(
            (self.counted_days > 0)
                .then(|| f64::from(self.minimum_days) / f64::from(self.counted_days)),
        )
    }
}

/// Soma o progresso de todos os dias até hoje e conta os dias programados e não pulados (hoje
/// entra, como pede a P12). Dia futuro é ignorado.
pub fn totals(days: &[HabitDay], today: NaiveDate) -> Totals {
    let mut totals = Totals {
        total: 0.0,
        counted_days: 0,
        done_days: 0,
        minimum_days: 0,
    };
    for day in days.iter().filter(|day| day.date <= today) {
        totals.total += day.progress;
        match day.outcome.state {
            HabitDayState::Unscheduled | HabitDayState::Skipped => {}
            HabitDayState::Done => {
                totals.counted_days += 1;
                totals.done_days += 1;
                totals.minimum_days += 1;
            }
            HabitDayState::Partial => {
                totals.counted_days += 1;
                if day.outcome.min_reached {
                    totals.minimum_days += 1;
                }
            }
            HabitDayState::Pending | HabitDayState::Missed => totals.counted_days += 1,
        }
    }
    totals
}

/// Onde a média fica em relação às metas (legenda do tile "Média diária").
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GoalComparison {
    AboveIdeal,
    AtIdeal,
    BelowIdeal,
    BelowMinimum,
}

/// Compara um valor com as metas. Sem meta ideal não há o que comparar.
pub fn compare_with_goals(
    value: f64,
    ideal: Option<f64>,
    minimum: Option<f64>,
) -> Option<GoalComparison> {
    // Tolerância para a média de somas decimais não errar a igualdade por arredondamento.
    const EPSILON: f64 = 1e-9;
    let ideal = ideal?;
    Some(if (value - ideal).abs() < EPSILON {
        GoalComparison::AtIdeal
    } else if value > ideal {
        GoalComparison::AboveIdeal
    } else if minimum.is_some_and(|minimum| value < minimum - EPSILON) {
        GoalComparison::BelowMinimum
    } else {
        GoalComparison::BelowIdeal
    })
}

// ---------- Gráfico de barras (P13) ----------

/// Valor que corresponde à altura total do gráfico: o maior entre as barras e as metas, com 10%
/// de folga quando há linhas de meta (o rótulo da linha cabe acima dela). Nunca é zero.
pub fn chart_scale(values: &[f64], ideal: Option<f64>, minimum: Option<f64>) -> f64 {
    let goals = [ideal, minimum].into_iter().flatten();
    let has_goal_lines = ideal.is_some() || minimum.is_some();
    let tallest = values
        .iter()
        .copied()
        .chain(goals)
        .filter(|value| value.is_finite())
        .fold(0.0_f64, f64::max);
    if tallest <= 0.0 {
        1.0
    } else if has_goal_lines {
        tallest * 1.1
    } else {
        tallest
    }
}

/// Altura relativa (0..=1) de um valor na escala.
pub fn bar_ratio(value: f64, scale: f64) -> f64 {
    if scale > 0.0 {
        (value / scale).clamp(0.0, 1.0)
    } else {
        0.0
    }
}

// ---------- Histórico (P15) ----------

/// Os últimos `limit` dias programados até hoje (pulados e sem registro incluídos), do mais
/// novo para o mais antigo. Dia não programado e dia futuro ficam de fora.
pub fn recent_scheduled(days: &[HabitDay], today: NaiveDate, limit: usize) -> Vec<HabitDay> {
    let mut scheduled: Vec<HabitDay> = days
        .iter()
        .filter(|day| day.date <= today && day.outcome.state != HabitDayState::Unscheduled)
        .copied()
        .collect();
    scheduled.sort_by_key(|day| std::cmp::Reverse(day.date));
    scheduled.truncate(limit);
    scheduled
}

#[cfg(test)]
mod tests {
    use chrono::Days;

    use super::*;
    use crate::state::HabitDayState;

    const TODAY: NaiveDate = match NaiveDate::from_ymd_opt(2026, 11, 30) {
        Some(d) => d,
        None => panic!("data válida nos testes"),
    };

    fn date(y: i32, m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, d).expect("data válida nos testes")
    }

    fn outcome(state: HabitDayState, min_reached: bool) -> HabitDayOutcome {
        HabitDayOutcome { state, min_reached }
    }

    fn done() -> HabitDayOutcome {
        outcome(HabitDayState::Done, true)
    }

    fn partial_with_min() -> HabitDayOutcome {
        outcome(HabitDayState::Partial, true)
    }

    fn partial_below_min() -> HabitDayOutcome {
        outcome(HabitDayState::Partial, false)
    }

    fn missed() -> HabitDayOutcome {
        outcome(HabitDayState::Missed, false)
    }

    fn pending() -> HabitDayOutcome {
        outcome(HabitDayState::Pending, false)
    }

    fn skipped() -> HabitDayOutcome {
        outcome(HabitDayState::Skipped, false)
    }

    fn unscheduled() -> HabitDayOutcome {
        outcome(HabitDayState::Unscheduled, false)
    }

    fn day(date: NaiveDate, outcome: HabitDayOutcome, progress: f64) -> HabitDay {
        HabitDay {
            date,
            outcome,
            progress,
        }
    }

    /// `history`: do dia mais antigo até ontem (D concluído, P parcial com mínima, F não
    /// cumprido, N pausado ou não programado, S pulado). `today`: o resultado de hoje.
    fn series(history: &str, today: HabitDayOutcome) -> Vec<HabitDay> {
        let count = history.chars().count() as u64;
        let mut days: Vec<HabitDay> = history
            .chars()
            .enumerate()
            .map(|(index, kind)| {
                let date = TODAY - Days::new(count - index as u64);
                let outcome = match kind {
                    'D' => done(),
                    'P' => partial_with_min(),
                    'F' => missed(),
                    'N' => unscheduled(),
                    'S' => skipped(),
                    other => panic!("símbolo inválido: {other}"),
                };
                day(date, outcome, 0.0)
            })
            .collect();
        days.push(day(TODAY, today, 0.0));
        days
    }

    fn streak_of(history: &str, today: HabitDayOutcome) -> Streaks {
        habit_streaks(&series(history, today), TODAY)
    }

    // Sequência e recorde (P10).

    #[test]
    fn streak_counts_consecutive_days_with_the_minimum_met_until_yesterday() {
        let got = streak_of("FDDD", pending());
        assert_eq!(
            got,
            Streaks {
                current: 3,
                record: 3
            }
        );
    }

    #[test]
    fn a_done_today_adds_one_to_the_streak() {
        assert_eq!(streak_of("DDD", done()).current, 4);
    }

    #[test]
    fn a_pending_today_does_not_break_the_streak() {
        assert_eq!(streak_of("DDD", pending()).current, 3);
    }

    #[test]
    fn a_partial_today_below_the_minimum_does_not_break_the_streak() {
        assert_eq!(streak_of("DDD", partial_below_min()).current, 3);
    }

    #[test]
    fn a_missed_day_resets_the_current_streak_and_the_record_keeps_the_best_run() {
        let got = streak_of("DDDDDFDD", pending());
        assert_eq!(
            got,
            Streaks {
                current: 2,
                record: 5
            }
        );
        assert_eq!(streak_of("DDF", pending()).current, 0);
    }

    #[test]
    fn a_paused_day_in_the_middle_is_neutral_and_does_not_break_the_streak() {
        // Dia pausado (não programado) entre dois dias cumpridos: não soma, não quebra.
        let got = streak_of("DDNNDD", done());
        assert_eq!(
            got,
            Streaks {
                current: 5,
                record: 5
            }
        );
    }

    #[test]
    fn a_skipped_day_is_neutral() {
        assert_eq!(streak_of("DSD", pending()).current, 2);
    }

    #[test]
    fn a_partial_day_with_the_minimum_met_keeps_the_streak() {
        assert_eq!(streak_of("DPD", pending()).current, 3);
    }

    #[test]
    fn a_habit_without_days_has_no_streak() {
        assert_eq!(
            habit_streaks(&[], TODAY),
            Streaks {
                current: 0,
                record: 0
            }
        );
        assert_eq!(
            streak_of("NNN", unscheduled()),
            Streaks {
                current: 0,
                record: 0
            }
        );
    }

    #[test]
    fn the_record_is_never_below_the_current_streak() {
        for history in ["", "D", "DDF", "FDD", "DND", "DFDDD"] {
            for today in [done(), pending(), unscheduled()] {
                let got = streak_of(history, today);
                assert!(got.record >= got.current, "{history}");
            }
        }
    }

    // Marca do dia.

    #[test]
    fn a_done_day_is_ideal() {
        assert_eq!(day_mark(done()), DayMark::Ideal);
    }

    #[test]
    fn a_partial_day_with_the_minimum_met_is_minimum() {
        assert_eq!(day_mark(partial_with_min()), DayMark::Minimum);
    }

    #[test]
    fn a_missed_day_is_not_met() {
        assert_eq!(day_mark(missed()), DayMark::NotMet);
    }

    #[test]
    fn pending_and_partial_below_the_minimum_are_both_pending() {
        assert_eq!(day_mark(pending()), DayMark::Pending);
        assert_eq!(day_mark(partial_below_min()), DayMark::Pending);
    }

    #[test]
    fn skipped_and_unscheduled_days_keep_their_own_mark() {
        assert_eq!(day_mark(skipped()), DayMark::Skipped);
        assert_eq!(day_mark(unscheduled()), DayMark::Unscheduled);
    }

    // Mapa do mês (P14).

    #[test]
    fn closed_days_and_today_follow_the_mark_in_the_month_map() {
        let past = date(2026, 11, 20);
        assert_eq!(month_mark(past, TODAY, done()), MonthMark::Ideal);
        assert_eq!(
            month_mark(past, TODAY, partial_with_min()),
            MonthMark::Minimum
        );
        assert_eq!(month_mark(past, TODAY, missed()), MonthMark::NotMet);
        assert_eq!(month_mark(TODAY, TODAY, done()), MonthMark::Ideal);
    }

    #[test]
    fn today_without_the_minimum_is_border_only() {
        assert_eq!(month_mark(TODAY, TODAY, pending()), MonthMark::TodayPending);
        assert_eq!(
            month_mark(TODAY, TODAY, partial_below_min()),
            MonthMark::TodayPending
        );
    }

    #[test]
    fn future_unscheduled_and_skipped_days_are_dashed() {
        let future = date(2026, 12, 1);
        assert_eq!(month_mark(future, TODAY, pending()), MonthMark::Dashed);
        assert_eq!(
            month_mark(date(2026, 11, 10), TODAY, unscheduled()),
            MonthMark::Dashed
        );
        assert_eq!(
            month_mark(date(2026, 11, 10), TODAY, skipped()),
            MonthMark::Dashed
        );
    }

    #[test]
    fn month_goals_count_closed_days_and_today_only_when_met() {
        let mut days = series("DPFD", pending());
        assert_eq!(
            month_goals(&days, TODAY),
            GoalsMetCount { met: 3, total: 4 },
            "hoje em andamento fica fora"
        );
        days.pop();
        days.push(day(TODAY, done(), 1.0));
        assert_eq!(
            month_goals(&days, TODAY),
            GoalsMetCount { met: 4, total: 5 }
        );
    }

    #[test]
    fn month_goals_leave_unscheduled_skipped_and_future_days_out() {
        let mut days = series("DNSF", pending());
        days.push(day(TODAY + Days::new(1), pending(), 0.0));
        assert_eq!(
            month_goals(&days, TODAY),
            GoalsMetCount { met: 1, total: 2 }
        );
    }

    // Taxa (P11).

    #[test]
    fn completion_percent_rounds_to_whole_points_and_keeps_the_absence() {
        assert_eq!(completion_percent(Some(0.0)), Some(0));
        assert_eq!(completion_percent(Some(0.874)), Some(87));
        assert_eq!(completion_percent(Some(0.875)), Some(88));
        assert_eq!(completion_percent(Some(1.0)), Some(100));
        assert_eq!(completion_percent(None), None);
    }

    #[test]
    fn completion_percent_is_clamped_to_the_scale() {
        assert_eq!(completion_percent(Some(1.4)), Some(100));
        assert_eq!(completion_percent(Some(-0.2)), Some(0));
    }

    #[test]
    fn the_delta_is_the_difference_of_the_shown_percentages() {
        assert_eq!(percent_delta(Some(87), Some(82)), Some(5));
        assert_eq!(percent_delta(Some(70), Some(82)), Some(-12));
        assert_eq!(percent_delta(Some(50), Some(50)), Some(0));
    }

    #[test]
    fn the_delta_disappears_without_data_in_either_window() {
        assert_eq!(percent_delta(None, Some(80)), None);
        assert_eq!(percent_delta(Some(80), None), None);
        assert_eq!(percent_delta(None, None), None);
    }

    #[test]
    fn previous_month_is_the_whole_calendar_month_before_today() {
        assert_eq!(
            previous_month(date(2026, 11, 30)),
            (date(2026, 10, 1), date(2026, 10, 31))
        );
        assert_eq!(
            previous_month(date(2027, 1, 3)),
            (date(2026, 12, 1), date(2026, 12, 31))
        );
        assert_eq!(
            previous_month(date(2028, 3, 15)),
            (date(2028, 2, 1), date(2028, 2, 29))
        );
    }

    // Total, média e dias concluídos (P12).

    fn leitura() -> Vec<HabitDay> {
        vec![
            day(date(2026, 11, 26), done(), 20.0),
            day(date(2026, 11, 27), partial_with_min(), 12.0),
            day(date(2026, 11, 28), missed(), 4.0),
            day(date(2026, 11, 29), unscheduled(), 0.0),
            day(TODAY, partial_below_min(), 6.0),
        ]
    }

    #[test]
    fn the_total_sums_the_progress_of_every_day_up_to_today() {
        assert_eq!(totals(&leitura(), TODAY).total, 42.0);
    }

    #[test]
    fn the_average_divides_by_the_scheduled_unskipped_days_counting_today() {
        let t = totals(&leitura(), TODAY);
        assert_eq!(t.counted_days, 4, "o dia 29 não é programado");
        assert_eq!(t.average(), Some(10.5));
    }

    #[test]
    fn done_days_and_the_minimum_share_follow_the_outcomes() {
        let t = totals(&leitura(), TODAY);
        assert_eq!(t.done_days, 1);
        assert_eq!(t.minimum_days, 2);
        assert_eq!(t.minimum_percent(), Some(50));
    }

    #[test]
    fn skipped_days_stay_out_of_the_denominator() {
        let days = vec![
            day(date(2026, 11, 28), done(), 1.0),
            day(date(2026, 11, 29), skipped(), 0.0),
        ];
        let t = totals(&days, TODAY);
        assert_eq!(t.counted_days, 1);
        assert_eq!(t.minimum_percent(), Some(100));
    }

    #[test]
    fn days_after_today_are_ignored() {
        let mut days = leitura();
        days.push(day(TODAY + Days::new(1), pending(), 99.0));
        assert_eq!(totals(&days, TODAY), totals(&leitura(), TODAY));
    }

    #[test]
    fn a_habit_without_records_has_a_zero_total_and_zero_percent() {
        let days = series("FFF", pending());
        let t = totals(&days, TODAY);
        assert_eq!(t.total, 0.0);
        assert_eq!(t.average(), Some(0.0));
        assert_eq!(t.done_days, 0);
        assert_eq!(t.minimum_percent(), Some(0));
    }

    #[test]
    fn a_habit_without_counted_days_has_no_average_and_no_percent() {
        let days = series("NN", unscheduled());
        let t = totals(&days, TODAY);
        assert_eq!(t.counted_days, 0);
        assert_eq!(t.average(), None);
        assert_eq!(t.minimum_percent(), None);
        assert_eq!(totals(&[], TODAY).average(), None);
    }

    // Comparação da média com as metas.

    #[test]
    fn the_average_is_compared_with_the_ideal_and_the_minimum() {
        let cmp = |value| compare_with_goals(value, Some(20.0), Some(10.0));
        assert_eq!(cmp(21.4), Some(GoalComparison::AboveIdeal));
        assert_eq!(cmp(20.0), Some(GoalComparison::AtIdeal));
        assert_eq!(cmp(15.0), Some(GoalComparison::BelowIdeal));
        assert_eq!(cmp(10.0), Some(GoalComparison::BelowIdeal));
        assert_eq!(cmp(9.9), Some(GoalComparison::BelowMinimum));
    }

    #[test]
    fn without_a_minimum_anything_below_the_ideal_is_below_the_ideal() {
        assert_eq!(
            compare_with_goals(5.0, Some(20.0), None),
            Some(GoalComparison::BelowIdeal)
        );
    }

    #[test]
    fn without_an_ideal_there_is_nothing_to_compare() {
        assert_eq!(compare_with_goals(5.0, None, Some(3.0)), None);
        assert_eq!(compare_with_goals(5.0, None, None), None);
    }

    // Gráfico (P13).

    #[test]
    fn the_scale_has_ten_percent_of_headroom_above_the_tallest_when_there_are_goal_lines() {
        let scale = chart_scale(&[22.0, 30.0, 8.0], Some(20.0), Some(10.0));
        assert!((scale - 33.0).abs() < 1e-9);
    }

    #[test]
    fn a_goal_above_every_bar_sets_the_scale() {
        let scale = chart_scale(&[2.0, 3.0], Some(20.0), None);
        assert!((scale - 22.0).abs() < 1e-9);
    }

    #[test]
    fn without_goal_lines_the_tallest_bar_fills_the_chart() {
        assert_eq!(chart_scale(&[0.0, 1.0, 1.0], None, None), 1.0);
        assert_eq!(chart_scale(&[3.0, 5.0], None, None), 5.0);
    }

    #[test]
    fn an_empty_or_all_zero_chart_still_has_a_usable_scale() {
        assert_eq!(chart_scale(&[], None, None), 1.0);
        assert_eq!(chart_scale(&[0.0, 0.0], None, None), 1.0);
    }

    #[test]
    fn bar_ratio_is_the_value_over_the_scale_within_zero_and_one() {
        assert_eq!(bar_ratio(15.0, 30.0), 0.5);
        assert_eq!(bar_ratio(0.0, 30.0), 0.0);
        assert_eq!(bar_ratio(40.0, 30.0), 1.0);
        assert_eq!(bar_ratio(-1.0, 30.0), 0.0);
        assert_eq!(bar_ratio(5.0, 0.0), 0.0);
    }

    // Histórico (P15).

    #[test]
    fn history_is_the_last_scheduled_days_newest_first_and_starts_with_today() {
        let days = series("DDDDDDDDDDDD", pending());
        let rows = recent_scheduled(&days, TODAY, HISTORY_LIMIT);
        assert_eq!(rows.len(), HISTORY_LIMIT);
        assert_eq!(rows[0].date, TODAY);
        assert_eq!(rows[1].date, date(2026, 11, 29));
        assert_eq!(rows[9].date, date(2026, 11, 21));
    }

    #[test]
    fn history_skips_unscheduled_days_but_keeps_skipped_and_unrecorded_ones() {
        let days = series("DFNSD", pending());
        let rows = recent_scheduled(&days, TODAY, HISTORY_LIMIT);
        let marks: Vec<DayMark> = rows.iter().map(|r| day_mark(r.outcome)).collect();
        assert_eq!(
            marks,
            vec![
                DayMark::Pending,
                DayMark::Ideal,
                DayMark::Skipped,
                DayMark::NotMet,
                DayMark::Ideal
            ]
        );
    }

    #[test]
    fn history_ignores_future_days_and_works_with_fewer_days_than_the_limit() {
        let mut days = series("D", pending());
        days.push(day(TODAY + Days::new(2), pending(), 0.0));
        let rows = recent_scheduled(&days, TODAY, HISTORY_LIMIT);
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].date, TODAY);
    }

    #[test]
    fn history_comes_out_newest_first_even_from_unordered_days() {
        let mut days = series("DFD", done());
        days.reverse();
        let rows = recent_scheduled(&days, TODAY, 2);
        assert_eq!(
            rows.iter().map(|r| r.date).collect::<Vec<_>>(),
            vec![TODAY, date(2026, 11, 29)]
        );
    }
}
