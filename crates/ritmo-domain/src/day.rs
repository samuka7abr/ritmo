//! Dia, sequência e recorde (docs/dominio/dia-e-sequencia.md, DESIGN.md §6.3,
//! decisões D2, D7 e D8).
//!
//! Nada é armazenado: tudo sai de `DaySummary`, o resumo diário de
//! docs/arquitetura/performance.md.

use std::collections::BTreeMap;

use chrono::NaiveDate;

use crate::state::{HabitDayOutcome, HabitDayState};

/// Estado agregado do dia no calendário (§3 com D8).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DayState {
    /// Todos os hábitos do dia concluídos (dia perfeito).
    Done,
    Partial,
    /// Hoje ou futuro, sem progresso em nenhum hábito.
    Pending,
    /// Todos os hábitos do dia não cumpridos.
    Missed,
    /// Nenhum hábito entra no dia (D8): visual de não programado.
    Neutral,
}

/// Resultado do dia para a sequência.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum StreakResult {
    /// Dia com metas cumpridas.
    Met,
    /// Há hábito no dia e as metas não foram cumpridas.
    Failed,
    /// Dia neutro: não soma e não quebra.
    Neutral,
}

/// Resumo de um dia: contagens sobre `P(d)`, os hábitos programados e não
/// pulados. Pulados e não programados não entram em nenhum campo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DaySummary {
    pub date: NaiveDate,
    /// `|P(d)|`.
    pub scheduled: u32,
    /// Concluídos (meta ideal ou conclusão manual).
    pub done: u32,
    /// Com meta mínima atingida, inclusive os concluídos.
    pub min_reached: u32,
    /// Programados, hoje ou futuro, sem progresso.
    pub pending: u32,
    /// Não cumpridos (dia passado abaixo da mínima).
    pub missed: u32,
}

impl DaySummary {
    /// Soma os resultados dos hábitos do dia. Pulado e não programado são ignorados.
    pub fn from_outcomes(
        date: NaiveDate,
        outcomes: impl IntoIterator<Item = HabitDayOutcome>,
    ) -> Self {
        let mut summary = DaySummary {
            date,
            scheduled: 0,
            done: 0,
            min_reached: 0,
            pending: 0,
            missed: 0,
        };
        for outcome in outcomes {
            match outcome.state {
                HabitDayState::Skipped | HabitDayState::Unscheduled => continue,
                HabitDayState::Done => {
                    summary.done += 1;
                    summary.min_reached += 1;
                }
                HabitDayState::Partial => {
                    if outcome.min_reached {
                        summary.min_reached += 1;
                    }
                }
                HabitDayState::Pending => summary.pending += 1,
                HabitDayState::Missed => summary.missed += 1,
            }
            summary.scheduled += 1;
        }
        summary
    }

    /// Dia neutro (D8): `P(d)` vazio.
    pub fn is_neutral(&self) -> bool {
        self.scheduled == 0
    }

    /// Dia perfeito: `P(d)` não vazio e todos concluídos.
    pub fn is_perfect(&self) -> bool {
        self.scheduled > 0 && self.done >= self.scheduled
    }

    /// Dia com metas cumpridas: `P(d)` não vazio e todos na mínima (ou concluídos).
    pub fn goals_met(&self) -> bool {
        self.scheduled > 0 && self.min_reached >= self.scheduled
    }

    /// % do dia, de 0 a 100: concluídos sobre programados. Parcial vale 0.
    /// `None` no dia neutro: a tela mostra "—", nunca 0%.
    pub fn percent(&self) -> Option<f64> {
        if self.scheduled == 0 {
            return None;
        }
        Some(f64::from(self.done) * 100.0 / f64::from(self.scheduled))
    }

    /// Estado agregado do calendário. A primeira regra que vale define o estado.
    pub fn state(&self) -> DayState {
        if self.is_neutral() {
            DayState::Neutral
        } else if self.is_perfect() {
            DayState::Done
        } else if self.missed >= self.scheduled {
            DayState::Missed
        } else if self.pending >= self.scheduled {
            DayState::Pending
        } else {
            DayState::Partial
        }
    }

    /// Resultado para a sequência. Hoje em andamento também dá `Failed` aqui;
    /// quem trata "hoje não quebra" é `current_streak`.
    pub fn streak_result(&self) -> StreakResult {
        if self.is_neutral() {
            StreakResult::Neutral
        } else if self.goals_met() {
            StreakResult::Met
        } else {
            StreakResult::Failed
        }
    }
}

/// Sequência atual e recorde, calculados juntos.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Streaks {
    pub current: u32,
    pub record: u32,
}

/// Resultados por data, sem datas depois de hoje. Data repetida: o último resumo vence.
fn results_until(days: &[DaySummary], today: NaiveDate) -> BTreeMap<NaiveDate, StreakResult> {
    days.iter()
        .filter(|day| day.date <= today)
        .map(|day| (day.date, day.streak_result()))
        .collect()
}

/// Sequência atual: dias consecutivos com metas cumpridas até ontem, mais hoje
/// se hoje já cumpriu. Dia neutro ou sem resumo não soma nem quebra. Hoje em
/// andamento não quebra. Para no primeiro dia que falhou e no mais antigo com resumo.
///
/// `days` pode vir em qualquer ordem.
pub fn current_streak(days: &[DaySummary], today: NaiveDate) -> u32 {
    current_from(&results_until(days, today), today)
}

fn current_from(results: &BTreeMap<NaiveDate, StreakResult>, today: NaiveDate) -> u32 {
    let mut streak = 0;
    for result in results.range(..today).rev().map(|(_, r)| r) {
        match result {
            StreakResult::Met => streak += 1,
            StreakResult::Neutral => {}
            StreakResult::Failed => break,
        }
    }
    if results.get(&today) == Some(&StreakResult::Met) {
        streak += 1;
    }
    streak
}

/// Recorde: a maior corrida de dias cumpridos em todo o histórico. Mesma regra
/// da sequência atual, por isso nunca é menor que ela.
pub fn record_streak(days: &[DaySummary], today: NaiveDate) -> u32 {
    record_from(&results_until(days, today))
}

fn record_from(results: &BTreeMap<NaiveDate, StreakResult>) -> u32 {
    let mut run = 0;
    let mut best = 0;
    for result in results.values() {
        match result {
            StreakResult::Met => {
                run += 1;
                best = best.max(run);
            }
            StreakResult::Neutral => {}
            StreakResult::Failed => run = 0,
        }
    }
    best
}

/// Sequência atual e recorde numa passada pelo resumo.
pub fn streaks(days: &[DaySummary], today: NaiveDate) -> Streaks {
    let results = results_until(days, today);
    Streaks {
        current: current_from(&results, today),
        record: record_from(&results),
    }
}

#[cfg(test)]
mod tests {
    use chrono::Days;

    use super::*;
    use crate::habit::{
        Frequency, Habit, HabitKind, HabitLog, HabitStatus, StatusPeriod, Tracking, Weekdays,
    };
    use crate::ids::HabitId;
    use crate::schedule::is_scheduled;
    use crate::state::{DayRecords, DayTiming, evaluate_habit};

    const TODAY: NaiveDate = match NaiveDate::from_ymd_opt(2026, 11, 30) {
        Some(d) => d,
        None => panic!("data válida nos testes"),
    };

    fn date(y: i32, m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, d).expect("data válida nos testes")
    }

    // Resultados de hábito.

    fn conc() -> HabitDayOutcome {
        HabitDayOutcome {
            state: HabitDayState::Done,
            min_reached: true,
        }
    }

    fn parc_min() -> HabitDayOutcome {
        HabitDayOutcome {
            state: HabitDayState::Partial,
            min_reached: true,
        }
    }

    fn parc_sem_min() -> HabitDayOutcome {
        HabitDayOutcome {
            state: HabitDayState::Partial,
            min_reached: false,
        }
    }

    fn nc() -> HabitDayOutcome {
        HabitDayOutcome {
            state: HabitDayState::Missed,
            min_reached: false,
        }
    }

    fn pend() -> HabitDayOutcome {
        HabitDayOutcome {
            state: HabitDayState::Pending,
            min_reached: false,
        }
    }

    fn pulado() -> HabitDayOutcome {
        HabitDayOutcome {
            state: HabitDayState::Skipped,
            min_reached: false,
        }
    }

    fn summary(outcomes: &[HabitDayOutcome]) -> DaySummary {
        DaySummary::from_outcomes(TODAY, outcomes.iter().copied())
    }

    fn assert_day(
        outcomes: &[HabitDayOutcome],
        percent: Option<f64>,
        goals_met: bool,
        perfect: bool,
        state: DayState,
    ) {
        let day = summary(outcomes);
        assert_eq!(day.percent(), percent, "% do dia");
        assert_eq!(day.goals_met(), goals_met, "metas cumpridas");
        assert_eq!(day.is_perfect(), perfect, "dia perfeito");
        assert_eq!(day.state(), state, "estado agregado");
    }

    // Resultado do dia (casos 1 a 16).

    #[test]
    fn two_done_habits_make_a_perfect_done_day() {
        assert_day(&[conc(), conc()], Some(100.0), true, true, DayState::Done);
    }

    #[test]
    fn done_and_min_partial_keep_goals_but_day_is_partial() {
        assert_day(
            &[conc(), parc_min()],
            Some(50.0),
            true,
            false,
            DayState::Partial,
        );
    }

    #[test]
    fn past_day_with_done_and_missed_is_partial_without_goals() {
        assert_day(&[conc(), nc()], Some(50.0), false, false, DayState::Partial);
    }

    #[test]
    fn past_day_with_all_missed_is_missed() {
        assert_day(&[nc(), nc()], Some(0.0), false, false, DayState::Missed);
    }

    #[test]
    fn past_day_with_missed_and_min_partial_is_partial() {
        assert_day(
            &[nc(), parc_min()],
            Some(0.0),
            false,
            false,
            DayState::Partial,
        );
    }

    #[test]
    fn future_day_with_all_pending_is_pending() {
        assert_day(
            &[pend(), pend()],
            Some(0.0),
            false,
            false,
            DayState::Pending,
        );
    }

    #[test]
    fn today_with_done_and_pending_is_partial() {
        assert_day(
            &[conc(), pend()],
            Some(50.0),
            false,
            false,
            DayState::Partial,
        );
    }

    #[test]
    fn today_with_all_pending_is_pending_by_d8() {
        assert_day(
            &[pend(), pend()],
            Some(0.0),
            false,
            false,
            DayState::Pending,
        );
    }

    #[test]
    fn today_with_one_min_partial_has_goals_met_and_is_partial() {
        assert_day(&[parc_min()], Some(0.0), true, false, DayState::Partial);
    }

    #[test]
    fn today_with_one_partial_below_min_is_partial_without_goals() {
        assert_day(
            &[parc_sem_min()],
            Some(0.0),
            false,
            false,
            DayState::Partial,
        );
    }

    #[test]
    fn today_with_done_and_partial_below_min_is_partial() {
        assert_day(
            &[conc(), parc_sem_min()],
            Some(50.0),
            false,
            false,
            DayState::Partial,
        );
    }

    #[test]
    fn skipped_habit_is_left_out_of_the_day() {
        assert_day(&[conc(), pulado()], Some(100.0), true, true, DayState::Done);
    }

    #[test]
    fn manual_done_below_min_counts_as_done_for_the_day() {
        let habit = habit(
            HabitKind::Reading,
            Tracking::Quantity,
            Some(10.0),
            Some(20.0),
        );
        let log = HabitLog {
            value: Some(3.0),
            manual_done: Some(true),
            ..HabitLog::default()
        };
        let records = DayRecords {
            log: Some(&log),
            ..DayRecords::default()
        };
        let outcome = evaluate_habit(&habit, &records, true, DayTiming::Past, None);
        assert_day(&[outcome], Some(100.0), true, true, DayState::Done);
    }

    #[test]
    fn past_day_with_all_habits_skipped_is_neutral() {
        assert_day(&[pulado(), pulado()], None, false, false, DayState::Neutral);
    }

    #[test]
    fn day_without_scheduled_habits_is_neutral() {
        assert_day(&[], None, false, false, DayState::Neutral);
    }

    #[test]
    fn today_with_all_habits_skipped_is_neutral() {
        assert_day(&[pulado(), pulado()], None, false, false, DayState::Neutral);
    }

    #[test]
    fn unscheduled_habits_are_left_out_of_the_day() {
        let unscheduled = HabitDayOutcome {
            state: HabitDayState::Unscheduled,
            min_reached: false,
        };
        let day = summary(&[unscheduled, conc()]);
        assert_eq!(day.scheduled, 1);
        assert_eq!(day.percent(), Some(100.0));
    }

    #[test]
    fn seed_monday_is_half_done_partial_and_without_goals() {
        // Meditação, Estudos, Creatina e Leitura concluídos; Sono na mínima;
        // Upper Body, Alimentação e Hidratação parciais abaixo da mínima.
        let day = summary(&[
            conc(),
            parc_min(),
            conc(),
            conc(),
            parc_sem_min(),
            parc_sem_min(),
            parc_sem_min(),
            conc(),
        ]);
        assert_eq!(day.scheduled, 8);
        assert_eq!(day.done, 4);
        assert_eq!(day.percent(), Some(50.0));
        assert!(!day.goals_met());
        assert!(!day.is_perfect());
        assert_eq!(day.state(), DayState::Partial);
    }

    #[test]
    fn every_perfect_day_has_goals_met() {
        let day = summary(&[conc(), conc(), conc()]);
        assert!(day.is_perfect() && day.goals_met());
    }

    // Sequência: construção de séries.

    fn met_day(date: NaiveDate) -> DaySummary {
        DaySummary::from_outcomes(date, [conc(), parc_min()])
    }

    fn failed_day(date: NaiveDate) -> DaySummary {
        DaySummary::from_outcomes(date, [conc(), nc()])
    }

    fn neutral_day(date: NaiveDate) -> DaySummary {
        DaySummary::from_outcomes(date, [])
    }

    fn in_progress_day(date: NaiveDate) -> DaySummary {
        DaySummary::from_outcomes(date, [conc(), pend()])
    }

    /// `history`: do dia mais antigo até ontem (C cumprido, F falhou, N neutro).
    /// `today_kind`: C já cumpriu, A em andamento, N neutro. `None` = sem resumo.
    fn series(history: &str, today_kind: Option<char>) -> Vec<DaySummary> {
        let count = u64::try_from(history.chars().count()).expect("tamanho cabe em u64");
        let mut days = Vec::new();
        for (index, kind) in history.chars().enumerate() {
            let offset = count - u64::try_from(index).expect("índice cabe em u64");
            let day = TODAY - Days::new(offset);
            days.push(match kind {
                'C' => met_day(day),
                'F' => failed_day(day),
                'N' => neutral_day(day),
                other => panic!("símbolo inválido: {other}"),
            });
        }
        match today_kind {
            Some('C') => days.push(met_day(TODAY)),
            Some('A') => days.push(in_progress_day(TODAY)),
            Some('N') => days.push(neutral_day(TODAY)),
            Some(other) => panic!("símbolo inválido para hoje: {other}"),
            None => {}
        }
        days
    }

    fn current(history: &str, today_kind: char) -> u32 {
        current_streak(&series(history, Some(today_kind)), TODAY)
    }

    // Sequência atual (casos 1 a 13).

    #[test]
    fn streak_counts_until_yesterday_when_today_is_in_progress() {
        assert_eq!(current("CCC", 'A'), 3);
    }

    #[test]
    fn streak_adds_today_when_today_is_met() {
        assert_eq!(current("CCC", 'C'), 4);
    }

    #[test]
    fn streak_is_zero_when_yesterday_failed_and_today_is_in_progress() {
        assert_eq!(current("CCF", 'A'), 0);
    }

    #[test]
    fn streak_restarts_at_today_after_a_failure() {
        assert_eq!(current("CCF", 'C'), 1);
    }

    #[test]
    fn streak_stops_at_the_failure_before_the_run() {
        assert_eq!(current("FCC", 'A'), 2);
    }

    #[test]
    fn neutral_day_in_the_middle_does_not_break_the_streak() {
        assert_eq!(current("CNC", 'A'), 2);
    }

    #[test]
    fn neutral_today_does_not_add_to_the_streak() {
        assert_eq!(current("CC", 'N'), 2);
    }

    #[test]
    fn neutral_days_do_not_add_to_the_streak() {
        assert_eq!(current("CNNN", 'C'), 2);
    }

    #[test]
    fn neutral_history_with_met_today_is_one() {
        assert_eq!(current("NN", 'C'), 1);
    }

    #[test]
    fn all_neutral_days_give_zero() {
        assert_eq!(current("NNN", 'N'), 0);
    }

    #[test]
    fn single_failed_day_and_today_in_progress_give_zero() {
        assert_eq!(current("F", 'A'), 0);
    }

    #[test]
    fn no_history_and_met_today_is_one() {
        assert_eq!(current("", 'C'), 1);
    }

    #[test]
    fn unchecking_a_habit_today_drops_the_streak_by_one() {
        let mut days = series("CCC", Some('C'));
        assert_eq!(current_streak(&days, TODAY), 4);
        days.pop();
        days.push(in_progress_day(TODAY));
        assert_eq!(current_streak(&days, TODAY), 3);
    }

    // Como um dia vira C, F ou N (casos 14 a 22).

    fn result(outcomes: &[HabitDayOutcome]) -> StreakResult {
        summary(outcomes).streak_result()
    }

    #[test]
    fn day_with_one_habit_at_min_only_is_met() {
        assert_eq!(result(&[conc(), conc(), parc_min()]), StreakResult::Met);
    }

    #[test]
    fn past_day_with_habit_below_min_fails() {
        // Progresso > 0 abaixo da mínima em dia passado é "não cumprido" (D2).
        let habit = habit(
            HabitKind::Reading,
            Tracking::Quantity,
            Some(10.0),
            Some(20.0),
        );
        let log = HabitLog {
            value: Some(5.0),
            ..HabitLog::default()
        };
        let records = DayRecords {
            log: Some(&log),
            ..DayRecords::default()
        };
        let below = evaluate_habit(&habit, &records, true, DayTiming::Past, None);
        assert_eq!(below.state, HabitDayState::Missed);
        assert_eq!(result(&[conc(), below]), StreakResult::Failed);
    }

    #[test]
    fn past_day_with_habit_without_progress_fails() {
        assert_eq!(result(&[conc(), conc(), nc()]), StreakResult::Failed);
    }

    #[test]
    fn day_with_skipped_habit_and_the_rest_done_is_met() {
        assert_eq!(result(&[conc(), pulado()]), StreakResult::Met);
    }

    #[test]
    fn day_with_all_habits_skipped_is_neutral_for_the_streak() {
        assert_eq!(result(&[pulado(), pulado()]), StreakResult::Neutral);
    }

    #[test]
    fn habit_in_paused_or_archived_period_makes_the_day_neutral() {
        let habit = habit(HabitKind::Generic, Tracking::Checkbox, None, None);
        for status in [HabitStatus::Paused, HabitStatus::Archived] {
            let periods = [StatusPeriod {
                status,
                from: date(2026, 11, 1),
                to: None,
            }];
            let scheduled = is_scheduled(&habit, &periods, date(2026, 11, 20));
            let outcome = evaluate_habit(
                &habit,
                &DayRecords::default(),
                scheduled,
                DayTiming::Past,
                None,
            );
            assert_eq!(outcome.state, HabitDayState::Unscheduled);
            assert_eq!(result(&[outcome]), StreakResult::Neutral);
        }
    }

    #[test]
    fn blocked_habit_that_was_not_done_still_fails_the_day() {
        // Bloqueio por dependência é atributo do dia, não entra na conta:
        // o hábito é "não cumprido" como qualquer outro.
        assert_eq!(result(&[conc(), nc()]), StreakResult::Failed);
    }

    #[test]
    fn manual_done_below_min_keeps_the_day_met() {
        assert_eq!(result(&[conc()]), StreakResult::Met);
    }

    #[test]
    fn past_day_with_single_goal_habit_one_below_ideal_fails() {
        let habit = habit(HabitKind::Study, Tracking::Duration, None, Some(45.0));
        let log = HabitLog {
            value: Some(44.0),
            ..HabitLog::default()
        };
        let records = DayRecords {
            log: Some(&log),
            ..DayRecords::default()
        };
        let study = evaluate_habit(&habit, &records, true, DayTiming::Past, None);
        assert_eq!(result(&[conc(), study]), StreakResult::Failed);
    }

    // Recorde (casos 1 a 5).

    fn long_history() -> String {
        format!("{}F{}", "C".repeat(34), "C".repeat(12))
    }

    #[test]
    fn record_keeps_the_longest_run_when_current_is_shorter() {
        let days = series(&long_history(), Some('A'));
        assert_eq!(
            streaks(&days, TODAY),
            Streaks {
                current: 12,
                record: 34
            }
        );
    }

    #[test]
    fn record_follows_the_current_streak_when_it_surpasses_the_old_record() {
        let history = format!("{}F{}", "C".repeat(34), "C".repeat(40));
        let days = series(&history, Some('A'));
        assert_eq!(
            streaks(&days, TODAY),
            Streaks {
                current: 40,
                record: 40
            }
        );
    }

    #[test]
    fn record_is_the_longest_of_two_runs() {
        let days = series("CCCCCFCCC", Some('A'));
        assert_eq!(
            streaks(&days, TODAY),
            Streaks {
                current: 3,
                record: 5
            }
        );
    }

    #[test]
    fn record_counts_a_met_today_with_no_history() {
        let days = series("", Some('C'));
        assert_eq!(
            streaks(&days, TODAY),
            Streaks {
                current: 1,
                record: 1
            }
        );
    }

    #[test]
    fn record_is_zero_without_any_scheduled_day() {
        assert_eq!(
            streaks(&series("NNN", Some('N')), TODAY),
            Streaks {
                current: 0,
                record: 0
            }
        );
        assert_eq!(
            streaks(&[], TODAY),
            Streaks {
                current: 0,
                record: 0
            }
        );
    }

    #[test]
    fn record_is_never_below_the_current_streak() {
        for history in ["", "C", "CC", "CCF", "FCC", "CNC", "CFCCC", "NNCC"] {
            for today_kind in ['C', 'A', 'N'] {
                let days = series(history, Some(today_kind));
                let both = streaks(&days, TODAY);
                assert!(both.record >= both.current, "{history} | {today_kind}");
            }
        }
    }

    #[test]
    fn neutral_days_do_not_end_a_record_run() {
        let days = series("CCNCC", Some('A'));
        assert_eq!(record_streak(&days, TODAY), 4);
    }

    #[test]
    fn current_streak_and_record_match_the_combined_function() {
        let days = series(&long_history(), Some('C'));
        let both = streaks(&days, TODAY);
        assert_eq!(both.current, current_streak(&days, TODAY));
        assert_eq!(both.record, record_streak(&days, TODAY));
        assert_eq!(
            both,
            Streaks {
                current: 13,
                record: 34
            }
        );
    }

    // Provisório: bordas da série.

    #[test]
    fn missing_summary_between_days_counts_as_neutral() {
        let mut days = series("CCC", Some('A'));
        days.remove(1);
        assert_eq!(current_streak(&days, TODAY), 2);
    }

    #[test]
    fn summaries_after_today_are_ignored() {
        let mut days = series("CC", Some('A'));
        days.push(met_day(TODAY + Days::new(1)));
        days.push(failed_day(TODAY + Days::new(2)));
        assert_eq!(
            streaks(&days, TODAY),
            Streaks {
                current: 2,
                record: 2
            }
        );
    }

    #[test]
    fn unordered_input_gives_the_same_result() {
        // CC, falha, CC e hoje cumprido: a corrida atual (3) também é o recorde.
        let mut days = series("CCFCC", Some('C'));
        days.reverse();
        assert_eq!(
            streaks(&days, TODAY),
            Streaks {
                current: 3,
                record: 3
            }
        );
    }

    #[test]
    fn duplicated_date_keeps_the_last_summary() {
        let yesterday = TODAY - Days::new(1);
        let days = [failed_day(yesterday), met_day(yesterday)];
        assert_eq!(current_streak(&days, TODAY), 1);
    }

    // Auxiliar dos testes.

    fn habit(kind: HabitKind, tracking: Tracking, min: Option<f64>, ideal: Option<f64>) -> Habit {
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
            goal_min: min,
            goal_ideal: ideal,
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
}
