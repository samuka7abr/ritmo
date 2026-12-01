//! Detalhe do hábito: a leitura completa que a tela mostra de um hábito (docs/telas/detalhe-do-habito.md).
//!
//! Identidade, sequência, taxa, total e média, as barras dos últimos 14 dias, o mapa do mês, o
//! histórico e as ações disponíveis, tudo de uma vez. Estado do dia, programação e progresso vêm
//! do motor do dia (`engine::RangeData`) e as contas do hábito, de `ritmo_domain::habit_stats`:
//! nada de §6 é reimplementado aqui. A UI recebe dados prontos e só formata o texto.
//!
//! PROVISÓRIO (sessão C): P10 a P17 de docs/telas/detalhe-do-habito.md (Em aberto). O motor lê
//! os registros de `start_date` até hoje numa passada, como `today::streaks` (sem agregados).

use std::collections::HashMap;

use chrono::{Datelike, Days, NaiveDate, NaiveTime};
use ritmo_domain::calendar::{GoalsMetCount, last_day_of_month};
use ritmo_domain::day::Streaks;
use ritmo_domain::habit::Habit;
use ritmo_domain::habit_stats::{
    CHART_DAYS, DayMark, GoalComparison, HISTORY_LIMIT, HabitDay, MonthMark, Totals, bar_ratio,
    chart_scale, compare_with_goals, completion_percent, day_mark, habit_streaks, month_goals,
    month_mark, percent_delta, previous_month, recent_scheduled, totals,
};
use ritmo_domain::ids::HabitId;
use ritmo_domain::lifecycle::{LifecycleAction, available_actions, is_singleton_kind};
use ritmo_domain::rate::completion_rate;
use ritmo_domain::reminders::Reminder;
use ritmo_domain::state::{DayTiming, EffectiveGoals, Mechanism};

use super::engine::RangeData;
use super::habits::{HabitDetail, RATE_DAYS, get_habit};
use crate::app::App;
use crate::error::AppResult;

/// Uma barra do gráfico dos últimos dias.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ChartBar {
    pub date: NaiveDate,
    pub mark: DayMark,
    /// Progresso na unidade das metas (subtarefas feitas, ml, kcal, valor).
    pub value: f64,
    /// Altura relativa, 0..=1. Zero em dia sem barra (não programado ou pulado, P13).
    pub ratio: f64,
}

/// Barras dos últimos `CHART_DAYS` dias (do mais antigo a hoje) e as linhas de meta.
#[derive(Debug, Clone, PartialEq)]
pub struct Chart {
    pub bars: Vec<ChartBar>,
    /// Linha da meta ideal. Checkbox não tem linhas (P13).
    pub ideal: Option<f64>,
    pub ideal_ratio: Option<f64>,
    /// Linha da meta mínima. Fica de fora quando é igual à ideal (D3: uma meta só).
    pub minimum: Option<f64>,
    pub minimum_ratio: Option<f64>,
}

/// Uma célula do mapa do mês.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MonthCell {
    pub date: NaiveDate,
    pub mark: MonthMark,
}

/// Mapa do mês atual (P14): todos os dias, do 1 ao último, sem navegação.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MonthMap {
    /// Dia 1 do mês.
    pub month: NaiveDate,
    pub cells: Vec<MonthCell>,
    /// "N de M dias na meta" (P22, para este hábito).
    pub goals: GoalsMetCount,
}

/// Uma linha do histórico (P15).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HistoryRow {
    pub date: NaiveDate,
    pub timing: DayTiming,
    pub mark: DayMark,
    /// Progresso do dia na unidade das metas.
    pub value: f64,
    /// Hora do registro. `None` = sem registro naquele dia.
    pub recorded_at: Option<NaiveTime>,
}

/// Taxa de conclusão de `RATE_DAYS` dias e a comparação com o mês anterior (P11).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RateView {
    /// 0..=100. `None` = nenhum dia contável (a tela mostra "—").
    pub percent: Option<u8>,
    /// Taxa do mês calendário anterior inteiro. `None` = sem dados (a legenda some).
    pub previous_percent: Option<u8>,
    /// `percent - previous_percent`, em pontos percentuais.
    pub delta: Option<i32>,
    /// Dia 1 do mês anterior (o nome do mês vai na legenda).
    pub previous_month: NaiveDate,
}

/// O que cada botão de ação pode fazer agora (P3, P17).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ActionsView {
    /// Água e alimentação não duplicam (D4).
    pub can_duplicate: bool,
    pub can_pause: bool,
    pub can_resume: bool,
    pub can_archive: bool,
    pub can_restore: bool,
}

/// Tudo que a tela Detalhe do hábito mostra.
#[derive(Debug, Clone, PartialEq)]
pub struct HabitDetailView {
    pub habit: Habit,
    pub mechanism: Mechanism,
    /// Metas efetivas (D3, D5): checkbox 1/1, alimentação de `nutrition_goal`.
    pub goals: EffectiveGoals,
    pub subtasks_total: u32,
    /// Nomes dos hábitos dos quais este depende.
    pub dependency_names: Vec<String>,
    pub reminders: Vec<Reminder>,
    pub today: NaiveDate,
    pub streaks: Streaks,
    pub rate: RateView,
    /// Total desde `start_date` e contagens de dias (P12).
    pub totals: Totals,
    /// Média diária contra as metas. `None` em checkbox e subtarefas (mostram %) e sem meta.
    pub average_vs_goals: Option<GoalComparison>,
    pub chart: Chart,
    pub month: MonthMap,
    pub history: Vec<HistoryRow>,
    pub actions: ActionsView,
}

fn days_before(date: NaiveDate, days: u64) -> NaiveDate {
    date.checked_sub_days(Days::new(days)).unwrap_or(date)
}

/// Lê o hábito e tudo que o Detalhe mostra, para `today`.
pub fn load(app: &App, id: HabitId, today: NaiveDate) -> AppResult<HabitDetailView> {
    let detail = get_habit(app, id)?;
    let habit = &detail.habit;

    // A leitura cobre o início do hábito, o mês anterior inteiro (comparação da taxa) e a janela
    // da taxa; os dias de antes do início saem como não programados.
    let (previous_first, previous_last) = previous_month(today);
    let rate_from = days_before(today, RATE_DAYS - 1);
    let from = habit.start_date.min(previous_first).min(rate_from);
    let data = RangeData::load(app, from, today)?;

    let mut days = Vec::new();
    let mut goals = EffectiveGoals {
        ideal: None,
        min: None,
    };
    let mut subtasks_total = 0;
    for date in from.iter_days().take_while(|date| *date <= today) {
        let eval = data.evaluate(habit, date, today);
        goals = eval.goals;
        subtasks_total = eval.subtasks_total;
        days.push(HabitDay {
            date,
            outcome: eval.outcome,
            progress: eval.progress.value,
        });
    }

    let mechanism = Mechanism::of(habit);
    let timed = |day: &HabitDay| (day.outcome.state, DayTiming::of(day.date, today));
    let current = completion_percent(completion_rate(
        days.iter().filter(|day| day.date >= rate_from).map(timed),
    ));
    let previous = completion_percent(completion_rate(
        days.iter()
            .filter(|day| day.date >= previous_first && day.date <= previous_last)
            .map(timed),
    ));
    let rate = RateView {
        percent: current,
        previous_percent: previous,
        delta: percent_delta(current, previous),
        previous_month: previous_first,
    };

    let since_start = days.partition_point(|day| day.date < habit.start_date);
    let sums = totals(&days[since_start..], today);
    let average_vs_goals = match mechanism {
        Mechanism::Checkbox | Mechanism::Subtasks => None,
        Mechanism::LoggedValue | Mechanism::Water | Mechanism::Food => sums
            .average()
            .and_then(|average| compare_with_goals(average, goals.ideal, goals.min)),
    };

    let history = history_rows(app, &detail, mechanism, &days, today)?;
    let dependency_names = detail
        .dependencies
        .iter()
        .filter_map(|dependency| data.habit(*dependency))
        .map(|dependency| dependency.name.clone())
        .collect();
    let actions = actions_of(habit);

    Ok(HabitDetailView {
        mechanism,
        goals,
        subtasks_total,
        dependency_names,
        reminders: detail.reminders.clone(),
        today,
        streaks: habit_streaks(&days, today),
        rate,
        totals: sums,
        average_vs_goals,
        chart: chart_of(&days, mechanism, goals),
        month: month_of(&days, from, today),
        history,
        actions,
        habit: detail.habit,
    })
}

/// Barras dos últimos `CHART_DAYS` dias. Checkbox não tem linhas de meta (P13); mínima igual à
/// ideal (D3) é uma linha só.
fn chart_of(days: &[HabitDay], mechanism: Mechanism, goals: EffectiveGoals) -> Chart {
    let window = &days[days.len().saturating_sub(CHART_DAYS)..];
    let (ideal, minimum) = match mechanism {
        Mechanism::Checkbox => (None, None),
        Mechanism::Subtasks | Mechanism::LoggedValue | Mechanism::Water | Mechanism::Food => (
            goals.ideal,
            goals.min.filter(|min| Some(*min) != goals.ideal),
        ),
    };
    let values: Vec<f64> = window.iter().map(|day| day.progress).collect();
    let scale = chart_scale(&values, ideal, minimum);
    let bars = window
        .iter()
        .map(|day| {
            let mark = day_mark(day.outcome);
            let drawn = !matches!(mark, DayMark::Skipped | DayMark::Unscheduled);
            ChartBar {
                date: day.date,
                mark,
                value: day.progress,
                ratio: if drawn {
                    bar_ratio(day.progress, scale)
                } else {
                    0.0
                },
            }
        })
        .collect();
    Chart {
        bars,
        ideal,
        ideal_ratio: ideal.map(|value| bar_ratio(value, scale)),
        minimum,
        minimum_ratio: minimum.map(|value| bar_ratio(value, scale)),
    }
}

/// Mapa do mês de `today`. Dia depois de hoje é tracejado, sem consultar o motor (P14).
fn month_of(days: &[HabitDay], from: NaiveDate, today: NaiveDate) -> MonthMap {
    let first = today.with_day(1).unwrap_or(today);
    let last = last_day_of_month(today);
    let day_at = |date: NaiveDate| {
        usize::try_from((date - from).num_days())
            .ok()
            .and_then(|index| days.get(index))
    };
    let cells = first
        .iter_days()
        .take_while(|date| *date <= last)
        .map(|date| MonthCell {
            date,
            mark: day_at(date).map_or(MonthMark::Dashed, |day| {
                month_mark(date, today, day.outcome)
            }),
        })
        .collect();
    let of_month: Vec<HabitDay> = days
        .iter()
        .filter(|day| day.date >= first)
        .copied()
        .collect();
    MonthMap {
        month: first,
        cells,
        goals: month_goals(&of_month, today),
    }
}

/// Os últimos dias programados com a hora do registro de cada um (P15).
fn history_rows(
    app: &App,
    detail: &HabitDetail,
    mechanism: Mechanism,
    days: &[HabitDay],
    today: NaiveDate,
) -> AppResult<Vec<HistoryRow>> {
    let recent = recent_scheduled(days, today, HISTORY_LIMIT);
    let times = recorded_times(app, detail, mechanism, &recent, today)?;
    Ok(recent
        .iter()
        .map(|day| HistoryRow {
            date: day.date,
            timing: DayTiming::of(day.date, today),
            mark: day_mark(day.outcome),
            value: day.progress,
            recorded_at: times.get(&day.date).copied(),
        })
        .collect())
}

/// Hora do registro do dia, por mecanismo. PROVISÓRIO (sessão C): checkbox e valor usam o
/// `updated_at` da linha de `habit_log` (muda a cada atualização do dia); subtarefas, a última
/// marcação; água e alimentação, o último toque ou a última refeição do dia.
fn recorded_times(
    app: &App,
    detail: &HabitDetail,
    mechanism: Mechanism,
    recent: &[HabitDay],
    today: NaiveDate,
) -> AppResult<HashMap<NaiveDate, NaiveTime>> {
    let mut times: HashMap<NaiveDate, NaiveTime> = HashMap::new();
    let Some(oldest) = recent.last().map(|day| day.date) else {
        return Ok(times);
    };
    let store = app.store();
    let mut latest = |date: NaiveDate, time: NaiveTime| {
        times
            .entry(date)
            .and_modify(|current| *current = (*current).max(time))
            .or_insert(time);
    };
    match mechanism {
        Mechanism::Checkbox | Mechanism::LoggedValue => {
            for (date, stamp) in store.habit_log_times(detail.habit.id, oldest, today)? {
                latest(date, stamp.time());
            }
        }
        Mechanism::Subtasks => {
            for log in store.subtask_logs_between(oldest, today)? {
                if detail.subtasks.iter().any(|s| s.id == log.subtask_id) {
                    latest(log.date, log.done_at.time());
                }
            }
        }
        Mechanism::Water => {
            for day in recent.iter().filter(|day| day.progress > 0.0) {
                for entry in store.water_entries(day.date)? {
                    latest(day.date, entry.time);
                }
            }
        }
        Mechanism::Food => {
            for meal in store.meals_between(oldest, today)? {
                latest(meal.date, meal.time);
            }
        }
    }
    Ok(times)
}

fn actions_of(habit: &Habit) -> ActionsView {
    let actions = available_actions(habit.status);
    ActionsView {
        can_duplicate: !is_singleton_kind(habit.kind),
        can_pause: actions.contains(&LifecycleAction::Pause),
        can_resume: actions.contains(&LifecycleAction::Resume),
        can_archive: actions.contains(&LifecycleAction::Archive),
        can_restore: actions.contains(&LifecycleAction::Restore),
    }
}

#[cfg(test)]
mod tests {
    use ritmo_domain::habit::{Frequency, HabitStatus};

    use super::*;
    use crate::ports::habits::HabitWrite;
    use crate::testing::{
        TestEnv, at, checkbox, counter, date, food_habit, test_env, water_habit, workout,
    };
    use crate::usecases::checkin::{set_value, skip_habit, toggle_checkbox, toggle_subtask};
    use crate::usecases::habits::{
        archive_habit, create_habit, get_habit, pause_habit, resume_habit,
    };
    use crate::usecases::water::add_water;

    fn create(env: &TestEnv, write: HabitWrite) -> HabitId {
        create_habit(&env.app, write).expect("cria o hábito")
    }

    fn view(env: &TestEnv, id: HabitId) -> HabitDetailView {
        load(&env.app, id, env.app.today()).expect("lê o detalhe")
    }

    /// Leitura em páginas, mínima 10 e ideal 20, desde 1º de novembro.
    fn reading(env: &TestEnv) -> HabitId {
        create(env, counter("Leitura", Some(10.0), 20.0))
    }

    fn log(env: &TestEnv, id: HabitId, day: u32, value: f64) {
        set_value(&env.app, id, date(2026, 11, day), value).expect("registra");
    }

    // Quantidade com mínima e ideal: o exemplo do .dc.html.

    #[test]
    fn a_quantity_habit_reads_the_goals_streak_totals_and_history() {
        let env = test_env();
        let id = reading(&env);
        // 15 (mínima), 20 (ideal), 12 (mínima), 4 (abaixo), 20 e 24 (ideal), e hoje 20.
        for (day, value) in [
            (23, 15.0),
            (24, 20.0),
            (25, 12.0),
            (26, 4.0),
            (27, 20.0),
            (28, 24.0),
        ] {
            log(&env, id, day, value);
        }
        log(&env, id, 30, 20.0);

        let v = view(&env, id);
        assert_eq!(v.mechanism, Mechanism::LoggedValue);
        assert_eq!((v.goals.min, v.goals.ideal), (Some(10.0), Some(20.0)));
        // 23, 24 e 25 cumpridos (recorde 3); 26 e 29 abaixo da mínima quebram; hoje cumprido.
        assert_eq!(
            v.streaks,
            Streaks {
                current: 1,
                record: 3
            },
            "o dia 29 sem registro quebrou"
        );
        assert_eq!(v.totals.total, 115.0, "15 + 20 + 12 + 4 + 20 + 24 + 20");
        assert_eq!(v.totals.counted_days, 30, "1 a 30 de novembro, com hoje");
        assert_eq!(v.totals.done_days, 4);
        assert_eq!(v.totals.minimum_days, 6);
        assert_eq!(v.chart.ideal, Some(20.0));
        assert_eq!(v.chart.minimum, Some(10.0));
    }

    #[test]
    fn the_chart_has_fourteen_bars_ending_today_with_the_mark_of_each_day() {
        let env = test_env();
        let id = reading(&env);
        log(&env, id, 30, 20.0);
        log(&env, id, 29, 12.0);
        log(&env, id, 28, 4.0);

        let chart = view(&env, id).chart;
        assert_eq!(chart.bars.len(), CHART_DAYS);
        assert_eq!(chart.bars[0].date, date(2026, 11, 17));
        let last = chart.bars[13];
        assert_eq!((last.date, last.mark), (date(2026, 11, 30), DayMark::Ideal));
        assert_eq!(chart.bars[12].mark, DayMark::Minimum);
        assert_eq!(chart.bars[11].mark, DayMark::NotMet);
        assert_eq!(chart.bars[10].mark, DayMark::NotMet, "sem registro");
        // Escala: 20 * 1,1 = 22. A barra de hoje (20) fica em 20/22.
        assert!((last.ratio - 20.0 / 22.0).abs() < 1e-9);
        assert!((chart.ideal_ratio.expect("linha") - 20.0 / 22.0).abs() < 1e-9);
        assert!((chart.minimum_ratio.expect("linha") - 10.0 / 22.0).abs() < 1e-9);
    }

    #[test]
    fn the_month_map_marks_every_day_of_november_and_counts_the_days_on_goal() {
        let env = test_env();
        let id = reading(&env);
        log(&env, id, 28, 20.0);
        log(&env, id, 29, 12.0);

        let month = view(&env, id).month;
        assert_eq!(month.month, date(2026, 11, 1));
        assert_eq!(month.cells.len(), 30);
        assert_eq!(month.cells[0].date, date(2026, 11, 1));
        assert_eq!(month.cells[27].mark, MonthMark::Ideal);
        assert_eq!(month.cells[28].mark, MonthMark::Minimum);
        assert_eq!(month.cells[0].mark, MonthMark::NotMet);
        assert_eq!(
            month.cells[29].mark,
            MonthMark::TodayPending,
            "hoje sem registro"
        );
        // 28 dias fechados, 2 na meta; hoje pendente fica fora de N e de M.
        assert_eq!(month.goals, GoalsMetCount { met: 2, total: 29 });
    }

    #[test]
    fn the_month_map_has_the_future_days_dashed() {
        let env = test_env();
        let id = reading(&env);
        env.clock.set(at(date(2026, 11, 10), 9, 0));
        let month = load(&env.app, id, date(2026, 11, 10)).expect("lê").month;
        assert_eq!(month.cells.len(), 30);
        assert_eq!(month.cells[9].mark, MonthMark::TodayPending);
        assert!(
            month.cells[10..]
                .iter()
                .all(|cell| cell.mark == MonthMark::Dashed)
        );
    }

    // Sequência por hábito (P10).

    #[test]
    fn a_paused_day_in_the_middle_is_neutral_for_the_habit_streak() {
        let env = test_env();
        let id = create(&env, checkbox("Meditar"));
        for day in [20, 21, 22] {
            toggle_checkbox(&env.app, id, date(2026, 11, day)).expect("marca");
        }
        // Pausa do dia 23 ao 26 e retoma no 27: dias pausados não somam nem quebram.
        env.clock.set(at(date(2026, 11, 23), 9, 0));
        pause_habit(&env.app, id).expect("pausa");
        env.clock.set(at(date(2026, 11, 27), 9, 0));
        resume_habit(&env.app, id).expect("retoma");
        for day in [27, 28, 29] {
            toggle_checkbox(&env.app, id, date(2026, 11, day)).expect("marca");
        }
        env.clock.set(at(date(2026, 11, 30), 10, 0));

        let v = view(&env, id);
        // 27, 28 e 29 cumpridos, os dias pausados (neutros) e 20 a 22 cumpridos; hoje pendente.
        assert_eq!(v.streaks.current, 6);
        // Antes do dia 20 nenhum registro: o recorde é a mesma corrida.
        assert_eq!(v.streaks.record, 6);
    }

    #[test]
    fn without_the_pause_the_same_gap_would_break_the_streak() {
        let env = test_env();
        let id = create(&env, checkbox("Meditar"));
        for day in [20, 21, 22, 27, 28, 29] {
            toggle_checkbox(&env.app, id, date(2026, 11, day)).expect("marca");
        }
        let v = view(&env, id);
        assert_eq!(v.streaks.current, 3);
        assert_eq!(v.streaks.record, 3);
    }

    #[test]
    fn a_skipped_day_does_not_break_the_streak_and_a_done_today_adds_one() {
        let env = test_env();
        let id = create(&env, checkbox("Meditar"));
        toggle_checkbox(&env.app, id, date(2026, 11, 28)).expect("marca");
        skip_habit(&env.app, id, date(2026, 11, 29)).expect("pula");
        toggle_checkbox(&env.app, id, date(2026, 11, 30)).expect("marca");
        assert_eq!(view(&env, id).streaks.current, 2);
    }

    // Taxa e comparação com o mês anterior (P11).

    #[test]
    fn the_rate_has_no_legend_when_the_previous_month_has_no_countable_day() {
        let env = test_env();
        let id = reading(&env);
        log(&env, id, 30, 20.0);
        let rate = view(&env, id).rate;
        // Janela de 30 dias (1 a 30 de nov): só hoje concluído, os outros 29 sem registro.
        assert_eq!(rate.percent, Some(3));
        assert_eq!(rate.previous_percent, None, "outubro antes do início");
        assert_eq!(rate.delta, None);
        assert_eq!(rate.previous_month, date(2026, 10, 1));
    }

    #[test]
    fn the_rate_compares_with_the_whole_previous_calendar_month() {
        let env = test_env();
        let mut write = checkbox("Meditar");
        write.config.start_date = date(2026, 10, 1);
        let id = create(&env, write);
        // Outubro: 31 dias, 20 feitos (65%). Novembro (janela 1 a 30, hoje pendente fora):
        // 27 de 29 dias fechados (93%).
        for day in 1..=20 {
            toggle_checkbox(&env.app, id, date(2026, 10, day)).expect("marca");
        }
        for day in 1..=27 {
            toggle_checkbox(&env.app, id, date(2026, 11, day)).expect("marca");
        }
        let rate = view(&env, id).rate;
        assert_eq!(rate.previous_percent, Some(65));
        assert_eq!(rate.percent, Some(93));
        assert_eq!(rate.delta, Some(28));
    }

    // Total, média e dias concluídos (P12).

    #[test]
    fn the_average_divides_the_total_by_the_scheduled_days_and_compares_with_the_goals() {
        let env = test_env();
        let id = reading(&env);
        for day in 1..=29 {
            log(&env, id, day, 22.0);
        }
        let v = view(&env, id);
        assert_eq!(v.totals.total, 22.0 * 29.0);
        // 29 dias fechados + hoje (sem registro) = 30 dias contados (P12).
        assert_eq!(v.totals.counted_days, 30);
        let average = v.totals.average().expect("média");
        assert!((average - 22.0 * 29.0 / 30.0).abs() < 1e-9);
        assert_eq!(v.average_vs_goals, Some(GoalComparison::AboveIdeal));
    }

    #[test]
    fn a_checkbox_habit_counts_done_days_and_the_share_on_the_minimum() {
        let env = test_env();
        let id = create(&env, checkbox("Meditar"));
        for day in [1, 2, 3, 29] {
            toggle_checkbox(&env.app, id, date(2026, 11, day)).expect("marca");
        }
        let v = view(&env, id);
        assert_eq!(v.mechanism, Mechanism::Checkbox);
        assert_eq!(v.totals.done_days, 4);
        assert_eq!(v.totals.counted_days, 30);
        assert_eq!(v.totals.minimum_percent(), Some(13));
        assert_eq!(v.average_vs_goals, None, "checkbox mostra %, não média");
        assert_eq!(v.chart.ideal, None, "sem linhas de meta");
        assert_eq!(v.chart.minimum, None);
        assert_eq!(v.chart.bars[13].mark, DayMark::Pending, "hoje sem marcar");
        assert_eq!(v.chart.bars[12].mark, DayMark::Ideal);
        assert_eq!(v.chart.bars[12].ratio, 1.0, "a barra cheia ocupa a altura");
        assert_eq!(v.chart.bars[11].ratio, 0.0);
        assert_eq!(v.chart.bars[11].mark, DayMark::NotMet);
    }

    // Histórico (P15).

    #[test]
    fn the_history_lists_the_last_ten_scheduled_days_with_the_unrecorded_ones() {
        let env = test_env();
        let id = reading(&env);
        // Registros às 21:48, 22:10 e 23:40; o dia 28 fica sem registro.
        env.clock.set(at(date(2026, 11, 30), 21, 48));
        log(&env, id, 30, 20.0);
        env.clock.set(at(date(2026, 11, 29), 22, 10));
        log(&env, id, 29, 20.0);
        env.clock.set(at(date(2026, 11, 27), 23, 40));
        log(&env, id, 27, 8.0);
        env.clock.set(at(date(2026, 11, 30), 10, 0));

        let rows = view(&env, id).history;
        assert_eq!(rows.len(), HISTORY_LIMIT);
        assert_eq!(rows[0].date, date(2026, 11, 30));
        assert_eq!(rows[0].timing, DayTiming::Today);
        assert_eq!(rows[0].mark, DayMark::Ideal);
        assert_eq!(rows[0].value, 20.0);
        assert_eq!(
            rows[0].recorded_at,
            NaiveTime::from_hms_opt(21, 48, 0),
            "hora da gravação"
        );
        assert_eq!(rows[1].recorded_at, NaiveTime::from_hms_opt(22, 10, 0));

        // 28: sem registro. 27: abaixo da mínima, com registro.
        assert_eq!(rows[2].date, date(2026, 11, 28));
        assert_eq!(rows[2].mark, DayMark::NotMet);
        assert_eq!(rows[2].recorded_at, None, "sem registro");
        assert_eq!(rows[2].value, 0.0);
        assert_eq!(rows[3].mark, DayMark::NotMet);
        assert_eq!(rows[3].value, 8.0);
        assert_eq!(rows[3].recorded_at, NaiveTime::from_hms_opt(23, 40, 0));
        assert_eq!(rows[9].date, date(2026, 11, 21));
    }

    #[test]
    fn the_history_skips_the_days_the_habit_was_paused() {
        let env = test_env();
        let id = create(&env, checkbox("Meditar"));
        env.clock.set(at(date(2026, 11, 25), 9, 0));
        pause_habit(&env.app, id).expect("pausa");
        env.clock.set(at(date(2026, 11, 28), 9, 0));
        resume_habit(&env.app, id).expect("retoma");
        env.clock.set(at(date(2026, 11, 30), 10, 0));

        let dates: Vec<NaiveDate> = view(&env, id).history.iter().map(|r| r.date).collect();
        assert!(dates.contains(&date(2026, 11, 28)));
        assert!(dates.contains(&date(2026, 11, 24)));
        for paused in 25..=27 {
            assert!(!dates.contains(&date(2026, 11, paused)), "dia {paused}");
        }
    }

    #[test]
    fn a_skipped_day_shows_up_in_the_history_as_skipped() {
        let env = test_env();
        let id = create(&env, checkbox("Meditar"));
        skip_habit(&env.app, id, date(2026, 11, 29)).expect("pula");
        let rows = view(&env, id).history;
        assert_eq!(rows[1].date, date(2026, 11, 29));
        assert_eq!(rows[1].mark, DayMark::Skipped);
    }

    #[test]
    fn a_checkbox_history_row_has_the_hour_of_the_check() {
        let env = test_env();
        let id = create(&env, checkbox("Meditar"));
        env.clock.set(at(date(2026, 11, 30), 7, 5));
        toggle_checkbox(&env.app, id, date(2026, 11, 30)).expect("marca");
        let rows = view(&env, id).history;
        assert_eq!(rows[0].mark, DayMark::Ideal);
        assert_eq!(rows[0].recorded_at, NaiveTime::from_hms_opt(7, 5, 0));
    }

    #[test]
    fn a_subtasks_history_row_has_the_hour_of_the_last_subtask() {
        let env = test_env();
        let id = create(&env, workout("Upper Body", &["Supino", "Remada"]));
        let subtasks = get_habit(&env.app, id).expect("lê").subtasks;
        env.clock.set(at(date(2026, 11, 30), 18, 30));
        toggle_subtask(&env.app, subtasks[0].id, date(2026, 11, 30)).expect("marca");
        env.clock.set(at(date(2026, 11, 30), 19, 10));
        toggle_subtask(&env.app, subtasks[1].id, date(2026, 11, 30)).expect("marca");

        let v = view(&env, id);
        assert_eq!(v.mechanism, Mechanism::Subtasks);
        assert_eq!(v.subtasks_total, 2);
        assert_eq!(v.history[0].mark, DayMark::Ideal);
        assert_eq!(v.history[0].value, 2.0);
        assert_eq!(v.history[0].recorded_at, NaiveTime::from_hms_opt(19, 10, 0));
    }

    #[test]
    fn a_water_habit_reads_the_entries_of_the_day_and_cannot_be_duplicated() {
        let env = test_env();
        let id = create(&env, water_habit());
        env.clock.set(at(date(2026, 11, 30), 8, 15));
        add_water(&env.app, 250).expect("toque");
        env.clock.set(at(date(2026, 11, 30), 9, 40));
        add_water(&env.app, 500).expect("toque");

        let v = view(&env, id);
        assert_eq!(v.mechanism, Mechanism::Water);
        assert_eq!((v.goals.min, v.goals.ideal), (Some(2400.0), Some(3000.0)));
        assert_eq!(v.history[0].value, 750.0);
        assert_eq!(v.history[0].recorded_at, NaiveTime::from_hms_opt(9, 40, 0));
        assert!(!v.actions.can_duplicate, "D4");
    }

    #[test]
    fn a_food_habit_takes_its_goals_from_the_nutrition_goal() {
        let env = test_env();
        let id = create(&env, food_habit());
        crate::usecases::nutrition::set_nutrition_goal(
            &env.app,
            ritmo_domain::nutrition::Nutrient::Kcal,
            Some(2400.0),
        )
        .expect("meta");
        let v = view(&env, id);
        assert_eq!(v.mechanism, Mechanism::Food);
        assert_eq!((v.goals.min, v.goals.ideal), (Some(1920.0), Some(2400.0)));
        assert!(!v.actions.can_duplicate);
    }

    // Sem registros.

    #[test]
    fn a_habit_without_records_works_with_zeros_and_dashes() {
        let env = test_env();
        let id = reading(&env);
        let v = view(&env, id);
        assert_eq!(
            v.streaks,
            Streaks {
                current: 0,
                record: 0
            }
        );
        assert_eq!(v.totals.total, 0.0);
        assert_eq!(v.rate.percent, Some(0), "29 dias contados, nenhum cumprido");
        assert_eq!(v.chart.bars.len(), CHART_DAYS);
        assert!(v.chart.bars.iter().all(|bar| bar.ratio == 0.0));
        assert_eq!(v.history.len(), HISTORY_LIMIT);
        assert!(v.history.iter().all(|row| row.recorded_at.is_none()));
        assert_eq!(v.month.cells.len(), 30);
        assert!(v.dependency_names.is_empty() && v.reminders.is_empty());
    }

    #[test]
    fn a_habit_that_starts_in_the_future_has_no_days_to_count() {
        let env = test_env();
        let mut write = checkbox("Futuro");
        write.config.start_date = date(2026, 12, 15);
        let id = create(&env, write);
        let v = view(&env, id);
        assert_eq!(v.rate.percent, None);
        assert_eq!(v.totals.counted_days, 0);
        assert_eq!(v.totals.average(), None);
        assert_eq!(v.totals.minimum_percent(), None);
        assert!(v.history.is_empty());
        assert!(
            v.month
                .cells
                .iter()
                .all(|cell| cell.mark == MonthMark::Dashed)
        );
        assert_eq!(v.month.goals, GoalsMetCount { met: 0, total: 0 });
    }

    // Dependências, lembretes e ações.

    #[test]
    fn dependencies_come_by_name() {
        let env = test_env();
        let first = create(&env, checkbox("Estudos"));
        let mut write = checkbox("Leitura");
        write.dependencies.push(first);
        let second = create(&env, write);
        assert_eq!(view(&env, second).dependency_names, vec!["Estudos"]);
    }

    #[test]
    fn the_actions_follow_the_status_of_the_habit() {
        let env = test_env();
        let id = create(&env, checkbox("Meditar"));
        let active = view(&env, id).actions;
        assert!(active.can_duplicate && active.can_pause && active.can_archive);
        assert!(!active.can_resume && !active.can_restore);

        pause_habit(&env.app, id).expect("pausa");
        let paused = view(&env, id).actions;
        assert!(paused.can_resume && paused.can_archive);
        assert!(
            !paused.can_pause && !paused.can_restore,
            "P2: arquivar vale"
        );

        archive_habit(&env.app, id).expect("arquiva");
        let archived = view(&env, id).actions;
        assert!(archived.can_restore);
        assert!(!archived.can_pause && !archived.can_archive && !archived.can_resume);
        assert_eq!(view(&env, id).habit.status, HabitStatus::Archived);
    }

    #[test]
    fn a_weekly_habit_only_counts_its_scheduled_days() {
        let env = test_env();
        let mut write = checkbox("Terça");
        write.config.frequency = Frequency::Weekly;
        write.config.weekdays = ritmo_domain::habit::Weekdays(4);
        let id = create(&env, write);
        let v = view(&env, id);
        // Terças de novembro até hoje: 3, 10, 17 e 24.
        assert_eq!(v.totals.counted_days, 4);
        assert!(
            v.history
                .iter()
                .all(|row| row.date.weekday() == chrono::Weekday::Tue)
        );
    }

    #[test]
    fn an_unknown_habit_is_not_found() {
        let env = test_env();
        assert!(load(&env.app, HabitId(42), env.app.today()).is_err());
    }
}
