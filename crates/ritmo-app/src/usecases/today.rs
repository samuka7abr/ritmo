//! Visão do dia: hábitos programados com estado, progresso e bloqueio; resumo
//! do dia; sequência atual e recorde.
//!
//! Tudo calculado com o domínio a partir dos registros. PROVISÓRIO (onda 1):
//! sem tabela de agregados (banco.md, pendência 2). A sequência e o recorde
//! varrem os dias do início do hábito mais antigo até hoje (`RangeData`).

use std::collections::HashSet;

use chrono::{NaiveDate, NaiveTime};
use ritmo_domain::day::{DaySummary, Streaks, streaks as domain_streaks};
use ritmo_domain::habit::{Category, HabitKind, Tracking};
use ritmo_domain::ids::HabitId;
use ritmo_domain::state::HabitDayState;
use ritmo_domain::subtasks::first_blocking;

use super::engine::RangeData;
use crate::app::App;
use crate::error::AppResult;

/// Linha da lista "Hábitos de hoje" (ou de qualquer dia).
///
/// Sem texto formatado: a UI monta o subtítulo (`3/5 exercícios · 18:30`,
/// `12 / 20 páginas`, `1.480 / 2.400 kcal · 3 refeições`) com estes dados.
#[derive(Debug, Clone, PartialEq)]
pub struct TodayHabit {
    pub id: HabitId,
    pub name: String,
    pub kind: HabitKind,
    pub category: Category,
    pub icon: String,
    pub color_index: u8,
    pub tracking: Tracking,
    pub unit: Option<String>,
    pub time_of_day: Option<NaiveTime>,
    /// Passo do toque inline (`+250 ml`, contador).
    pub step_value: Option<f64>,
    pub state: HabitDayState,
    /// Meta mínima atingida (decisão D2).
    pub min_reached: bool,
    /// 0..=1 para a barra (domínio: ignora conclusão manual).
    pub fraction: f64,
    /// Progresso na unidade das metas (subtarefas feitas, ml, kcal, valor).
    pub progress_value: f64,
    /// Meta ideal efetiva. Alimentação: de `nutrition_goal` (D5).
    pub goal_ideal: Option<f64>,
    /// Meta mínima efetiva (D3).
    pub goal_min: Option<f64>,
    pub subtasks_done: u32,
    pub subtasks_total: u32,
    /// Refeições do dia, só no hábito de alimentação.
    pub meals_count: u32,
    pub manual_done: Option<bool>,
    pub note: Option<String>,
    /// Nome da primeira dependência pendente (`Depois de <hábito>`). Atributo
    /// do dia, independente do estado (domínio).
    pub blocked_by: Option<String>,
    pub blocked_by_id: Option<HabitId>,
}

/// Dashboard do dia numa leitura só.
#[derive(Debug, Clone, PartialEq)]
pub struct TodayView {
    pub date: NaiveDate,
    pub habits: Vec<TodayHabit>,
    pub summary: DaySummary,
    pub streaks: Streaks,
}

/// Hábitos programados em `date`, por horário (sem horário no fim), depois
/// pela ordem manual. Pulados aparecem com estado `Skipped`; pausados e
/// arquivados não aparecem.
pub fn today_habits(app: &App, date: NaiveDate) -> AppResult<Vec<TodayHabit>> {
    let data = RangeData::load(app, date, date)?;
    build_habits(app, &data, date)
}

fn build_habits(app: &App, data: &RangeData, date: NaiveDate) -> AppResult<Vec<TodayHabit>> {
    let mut evals = data.evaluate_day(date, app.today());
    evals.sort_by_key(|e| {
        (
            e.habit.time_of_day.is_none(),
            e.habit.time_of_day,
            e.habit.sort_order,
            e.habit.id,
        )
    });

    let done: HashSet<HabitId> = evals
        .iter()
        .filter(|e| e.outcome.state == HabitDayState::Done)
        .map(|e| e.habit.id)
        .collect();

    let meals_count = if evals.iter().any(|e| e.habit.kind == HabitKind::Food) {
        u32::try_from(app.store().meals_between(date, date)?.len()).unwrap_or(u32::MAX)
    } else {
        0
    };

    Ok(evals
        .iter()
        .map(|eval| {
            let habit = eval.habit;
            let blocking = first_blocking(habit.id, data.dependencies(), &done);
            TodayHabit {
                id: habit.id,
                name: habit.name.clone(),
                kind: habit.kind,
                category: habit.category,
                icon: habit.icon.clone(),
                color_index: habit.color_index,
                tracking: habit.tracking,
                unit: habit.unit.clone(),
                time_of_day: habit.time_of_day,
                step_value: habit.step_value,
                state: eval.outcome.state,
                min_reached: eval.outcome.min_reached,
                fraction: eval.fraction(),
                progress_value: eval.progress.value,
                goal_ideal: eval.goals.ideal,
                goal_min: eval.goals.min,
                subtasks_done: eval.subtasks_done,
                subtasks_total: eval.subtasks_total,
                meals_count: if habit.kind == HabitKind::Food {
                    meals_count
                } else {
                    0
                },
                manual_done: eval.log.and_then(|log| log.manual_done),
                note: eval.log.and_then(|log| log.note.clone()),
                blocked_by: blocking
                    .and_then(|id| data.habit(id))
                    .map(|dependency| dependency.name.clone()),
                blocked_by_id: blocking,
            }
        })
        .collect())
}

/// Resumo do dia: contagens, % (`percent()`), estado agregado e metas
/// cumpridas, tudo pelo domínio. Dia sem hábito programado é neutro (D8).
pub fn day_summary(app: &App, date: NaiveDate) -> AppResult<DaySummary> {
    let data = RangeData::load(app, date, date)?;
    Ok(data.summary(date, app.today()))
}

/// Resumo de cada dia de `from` a `to`, inclusive (faixa de 7 dias, heatmap,
/// calendário). Intervalo invertido devolve lista vazia.
pub fn day_summaries(app: &App, from: NaiveDate, to: NaiveDate) -> AppResult<Vec<DaySummary>> {
    if from > to {
        return Ok(Vec::new());
    }
    let data = RangeData::load(app, from, to)?;
    Ok(data.summaries(from, to, app.today()))
}

/// Sequência atual e recorde (PROVISÓRIO: varredura, sem agregados). A atual
/// inclui hoje se hoje já cumpriu; hoje em andamento não quebra; dia neutro
/// não soma nem quebra.
pub fn streaks(app: &App, today: NaiveDate) -> AppResult<Streaks> {
    let habits = app.store().habits()?;
    let Some(from) = habits.iter().map(|h| h.start_date).min() else {
        return Ok(Streaks {
            current: 0,
            record: 0,
        });
    };
    if from > today {
        return Ok(Streaks {
            current: 0,
            record: 0,
        });
    }
    let data = RangeData::load(app, from, today)?;
    let summaries = data.summaries(from, today, today);
    Ok(domain_streaks(&summaries, today))
}

/// Tudo que o Dashboard lê para hoje: lista, resumo e sequência.
pub fn today_view(app: &App) -> AppResult<TodayView> {
    let date = app.today();
    let data = RangeData::load(app, date, date)?;
    Ok(TodayView {
        date,
        habits: build_habits(app, &data, date)?,
        summary: data.summary(date, date),
        streaks: streaks(app, date)?,
    })
}

#[cfg(test)]
mod tests {
    use ritmo_domain::day::DayState;

    use super::*;
    use crate::testing::{
        TestEnv, checkbox, counter, date, food_habit, test_env, time, water_habit, workout,
    };
    use crate::usecases::checkin::{
        add_value, complete_manually, skip_habit, toggle_checkbox, toggle_subtask,
    };
    use crate::usecases::habits::{create_habit, pause_habit, update_habit};
    use crate::usecases::nutrition::{MealInput, add_meal};
    use crate::usecases::water::add_water;

    fn create(env: &TestEnv, write: crate::ports::habits::HabitWrite) -> HabitId {
        create_habit(&env.app, write).expect("cria o hábito")
    }

    fn row(rows: &[TodayHabit], id: HabitId) -> &TodayHabit {
        rows.iter().find(|r| r.id == id).expect("hábito na lista")
    }

    #[test]
    fn day_view_has_state_fraction_and_percent_for_a_mix_of_habits() {
        let env = test_env();
        let today = env.app.today();
        let meditate = create(&env, checkbox("Meditar"));
        let read = create(&env, counter("Leitura", Some(10.0), 20.0));
        let train = create(&env, workout("Treino", &["A", "B", "C", "D"]));
        let water = create(&env, water_habit());
        let walk = create(&env, checkbox("Caminhar"));

        toggle_checkbox(&env.app, meditate, today).expect("marca");
        add_value(&env.app, read, today, 12.0).expect("soma");
        let subtasks = crate::ports::HabitRepo::subtasks(env.app.store(), train).expect("lê");
        toggle_subtask(&env.app, subtasks[0].id, today).expect("marca");
        toggle_subtask(&env.app, subtasks[1].id, today).expect("marca");
        add_water(&env.app, 1500).expect("água");

        let rows = today_habits(&env.app, today).expect("lê");
        assert_eq!(rows.len(), 5);

        let meditate = row(&rows, meditate);
        assert_eq!(meditate.state, HabitDayState::Done);
        assert_eq!(meditate.fraction, 1.0);

        let read = row(&rows, read);
        assert_eq!(read.state, HabitDayState::Partial);
        assert!(read.min_reached, "12 >= mínima 10");
        assert_eq!(read.progress_value, 12.0);
        assert_eq!(read.fraction, 0.6);
        assert_eq!(read.goal_ideal, Some(20.0));
        assert_eq!(read.goal_min, Some(10.0));

        let train = row(&rows, train);
        assert_eq!(train.state, HabitDayState::Partial);
        assert_eq!((train.subtasks_done, train.subtasks_total), (2, 4));
        assert_eq!(train.fraction, 0.5);

        let water = row(&rows, water);
        assert_eq!(water.state, HabitDayState::Partial);
        assert!(!water.min_reached, "1500 < mínima 2400");
        assert_eq!(water.progress_value, 1500.0);
        assert_eq!(water.fraction, 0.5);

        assert_eq!(row(&rows, walk).state, HabitDayState::Pending);

        let summary = day_summary(&env.app, today).expect("resumo");
        assert_eq!(summary.scheduled, 5);
        assert_eq!(summary.done, 1);
        assert_eq!(summary.percent(), Some(20.0));
        assert_eq!(summary.state(), DayState::Partial);
        assert!(!summary.goals_met());
    }

    #[test]
    fn day_view_orders_by_time_with_no_time_last() {
        let env = test_env();
        let mut late = checkbox("Tarde");
        late.config.time_of_day = Some(time(18, 0));
        let mut early = checkbox("Cedo");
        early.config.time_of_day = Some(time(7, 0));
        let none_first = create(&env, checkbox("Sem horário"));
        let late = create(&env, late);
        let early = create(&env, early);

        let order: Vec<HabitId> = today_habits(&env.app, env.app.today())
            .expect("lê")
            .iter()
            .map(|h| h.id)
            .collect();
        assert_eq!(order, vec![early, late, none_first]);
    }

    #[test]
    fn day_view_marks_the_habit_blocked_by_an_unfinished_dependency() {
        let env = test_env();
        let today = env.app.today();
        let first = create(&env, checkbox("Almoço"));
        let mut second = checkbox("Escovar os dentes");
        second.dependencies.push(first);
        let second = create(&env, second);

        let rows = today_habits(&env.app, today).expect("lê");
        assert_eq!(row(&rows, second).blocked_by.as_deref(), Some("Almoço"));
        assert_eq!(row(&rows, second).blocked_by_id, Some(first));
        assert_eq!(row(&rows, first).blocked_by, None);

        toggle_checkbox(&env.app, first, today).expect("marca");
        let rows = today_habits(&env.app, today).expect("lê");
        assert_eq!(row(&rows, second).blocked_by, None, "desbloqueado");

        toggle_checkbox(&env.app, first, today).expect("desmarca");
        let rows = today_habits(&env.app, today).expect("lê");
        assert_eq!(row(&rows, second).blocked_by.as_deref(), Some("Almoço"));
    }

    #[test]
    fn manual_completion_unblocks_dependents() {
        let env = test_env();
        let today = env.app.today();
        let first = create(&env, counter("Água de manhã", None, 5.0));
        let mut second = checkbox("Depois");
        second.dependencies.push(first);
        let second = create(&env, second);
        complete_manually(&env.app, first, today).expect("conclui");
        let rows = today_habits(&env.app, today).expect("lê");
        assert_eq!(row(&rows, second).blocked_by, None);
    }

    #[test]
    fn paused_habit_is_gone_today_but_stays_in_the_days_before_the_pause() {
        let env = test_env();
        let habit = create(&env, checkbox("Ler"));
        pause_habit(&env.app, habit).expect("pausa");
        let today = env.app.today();
        assert!(today_habits(&env.app, today).expect("lê").is_empty());
        let yesterday = date(2026, 11, 29);
        let rows = today_habits(&env.app, yesterday).expect("lê");
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].state, HabitDayState::Missed, "dia passado ativo");
    }

    #[test]
    fn skipped_habit_is_listed_as_skipped_and_leaves_the_summary() {
        let env = test_env();
        let today = env.app.today();
        let done = create(&env, checkbox("Meditar"));
        let skipped = create(&env, checkbox("Correr"));
        toggle_checkbox(&env.app, done, today).expect("marca");
        skip_habit(&env.app, skipped, today).expect("pula");

        let rows = today_habits(&env.app, today).expect("lê");
        assert_eq!(row(&rows, skipped).state, HabitDayState::Skipped);
        let summary = day_summary(&env.app, today).expect("resumo");
        assert_eq!(summary.scheduled, 1);
        assert!(summary.is_perfect());
        assert_eq!(summary.percent(), Some(100.0));
    }

    #[test]
    fn day_without_scheduled_habits_is_neutral_with_no_percent() {
        let env = test_env();
        let summary = day_summary(&env.app, env.app.today()).expect("resumo");
        assert!(summary.is_neutral());
        assert_eq!(summary.percent(), None);
        assert_eq!(summary.state(), DayState::Neutral);

        // Hábito semanal que só ocorre na terça: hoje (segunda) é neutro.
        let mut tuesday = checkbox("Terça");
        tuesday.config.frequency = ritmo_domain::habit::Frequency::Weekly;
        tuesday.config.weekdays = ritmo_domain::habit::Weekdays(4);
        create(&env, tuesday);
        let summary = day_summary(&env.app, env.app.today()).expect("resumo");
        assert!(summary.is_neutral());
    }

    #[test]
    fn past_days_follow_the_minimum_goal_rule() {
        let env = test_env();
        let read = create(&env, counter("Leitura", Some(10.0), 20.0));
        let day = date(2026, 11, 28);
        add_value(&env.app, read, day, 12.0).expect("soma");
        let rows = today_habits(&env.app, day).expect("lê");
        assert_eq!(rows[0].state, HabitDayState::Partial, "mínima atingida");
        let other_day = date(2026, 11, 27);
        add_value(&env.app, read, other_day, 5.0).expect("soma");
        let rows = today_habits(&env.app, other_day).expect("lê");
        assert_eq!(rows[0].state, HabitDayState::Missed, "abaixo da mínima");
    }

    #[test]
    fn food_row_uses_the_kcal_goal_from_nutrition_goal_and_counts_meals() {
        let env = test_env();
        let today = env.app.today();
        let food = create(&env, food_habit());
        crate::usecases::nutrition::set_nutrition_goal(
            &env.app,
            ritmo_domain::nutrition::Nutrient::Kcal,
            Some(2400.0),
        )
        .expect("meta");
        let nutrients = ritmo_domain::nutrition::NutrientAmounts::from_pairs(&[(
            ritmo_domain::nutrition::Nutrient::Kcal,
            1480.0,
        )])
        .expect("valores");
        add_meal(
            &env.app,
            today,
            MealInput::new("Almoço", time(12, 30), nutrients),
        )
        .expect("refeição");

        let rows = today_habits(&env.app, today).expect("lê");
        let food = row(&rows, food);
        assert_eq!(food.state, HabitDayState::Partial);
        assert_eq!(food.goal_ideal, Some(2400.0));
        assert_eq!(food.goal_min, Some(1920.0));
        assert_eq!(food.progress_value, 1480.0);
        assert_eq!(food.meals_count, 1);
    }

    #[test]
    fn editing_goals_changes_the_state_of_past_days() {
        // Pendência 1 do banco: o histórico é recalculado com a configuração atual.
        let env = test_env();
        let read = create(&env, counter("Leitura", Some(10.0), 20.0));
        let day = date(2026, 11, 28);
        add_value(&env.app, read, day, 12.0).expect("soma");
        assert_eq!(
            today_habits(&env.app, day).expect("lê")[0].state,
            HabitDayState::Partial
        );

        update_habit(&env.app, read, counter("Leitura", Some(15.0), 20.0)).expect("edita");
        assert_eq!(
            today_habits(&env.app, day).expect("lê")[0].state,
            HabitDayState::Missed
        );
    }

    /// Hábito diário desde 2026-11-20 e dias passados marcados.
    fn streak_env(done_days: &[u32]) -> (TestEnv, HabitId) {
        let env = test_env();
        let mut write = checkbox("Meditar");
        write.config.start_date = date(2026, 11, 20);
        let habit = create(&env, write);
        for day in done_days {
            toggle_checkbox(&env.app, habit, date(2026, 11, *day)).expect("marca");
        }
        (env, habit)
    }

    #[test]
    fn streak_counts_consecutive_days_before_today_and_today_in_progress_does_not_break() {
        // 20, 21, 22 feitos; 23 falhou; 24..=29 feitos; hoje (30) pendente.
        let (env, _) = streak_env(&[20, 21, 22, 24, 25, 26, 27, 28, 29]);
        let result = streaks(&env.app, env.app.today()).expect("lê");
        assert_eq!(result.current, 6);
        assert_eq!(result.record, 6);
    }

    #[test]
    fn streak_includes_today_once_it_is_done() {
        let (env, habit) = streak_env(&[24, 25, 26, 27, 28, 29]);
        toggle_checkbox(&env.app, habit, env.app.today()).expect("marca");
        let result = streaks(&env.app, env.app.today()).expect("lê");
        assert_eq!(result.current, 7);
        assert_eq!(result.record, 7);
    }

    #[test]
    fn record_survives_a_broken_current_streak() {
        // 20..=25 feitos (6 dias), 26 falhou, 27..=29 feitos (3 dias).
        let (env, _) = streak_env(&[20, 21, 22, 23, 24, 25, 27, 28, 29]);
        let result = streaks(&env.app, env.app.today()).expect("lê");
        assert_eq!(result.current, 3);
        assert_eq!(result.record, 6);
    }

    #[test]
    fn missed_yesterday_resets_the_current_streak() {
        let (env, _) = streak_env(&[20, 21, 22]);
        let result = streaks(&env.app, env.app.today()).expect("lê");
        assert_eq!(result.current, 0);
        assert_eq!(result.record, 3);
    }

    #[test]
    fn minimum_goal_days_keep_the_streak() {
        let env = test_env();
        let mut write = counter("Leitura", Some(10.0), 20.0);
        write.config.start_date = date(2026, 11, 27);
        let read = create(&env, write);
        for day in [27, 28, 29] {
            add_value(&env.app, read, date(2026, 11, day), 10.0).expect("soma");
        }
        let result = streaks(&env.app, env.app.today()).expect("lê");
        assert_eq!(result.current, 3, "parcial com a mínima mantém a sequência");
    }

    #[test]
    fn paused_days_and_neutral_days_do_not_break_the_streak() {
        let env = test_env();
        let mut write = checkbox("Meditar");
        write.config.start_date = date(2026, 11, 20);
        let habit = create(&env, write);
        for day in [20, 21, 22] {
            toggle_checkbox(&env.app, habit, date(2026, 11, day)).expect("marca");
        }
        // Pausa a partir de 23 e retoma em 27 (o relógio anda para a ação).
        env.clock.set(crate::testing::at(date(2026, 11, 23), 9, 0));
        pause_habit(&env.app, habit).expect("pausa");
        env.clock.set(crate::testing::at(date(2026, 11, 27), 9, 0));
        crate::usecases::habits::resume_habit(&env.app, habit).expect("retoma");
        env.clock.set(crate::testing::at(date(2026, 11, 30), 10, 0));
        for day in [27, 28, 29] {
            toggle_checkbox(&env.app, habit, date(2026, 11, day)).expect("marca");
        }
        let result = streaks(&env.app, env.app.today()).expect("lê");
        // 23 a 26 são neutros (pausa): 20..=22 e 27..=29 formam uma só sequência de 6.
        assert_eq!(result.current, 6);
        assert_eq!(result.record, 6);
    }

    #[test]
    fn streaks_are_zero_without_habits() {
        let env = test_env();
        let result = streaks(&env.app, env.app.today()).expect("lê");
        assert_eq!((result.current, result.record), (0, 0));
    }

    #[test]
    fn today_view_gathers_list_summary_and_streaks() {
        let env = test_env();
        let habit = create(&env, checkbox("Meditar"));
        toggle_checkbox(&env.app, habit, env.app.today()).expect("marca");
        let view = today_view(&env.app).expect("lê");
        assert_eq!(view.date, env.app.today());
        assert_eq!(view.habits.len(), 1);
        assert_eq!(view.summary.done, 1);
        assert_eq!(view.streaks.current, 1);
    }

    #[test]
    fn day_summaries_cover_the_range_and_reject_an_inverted_one() {
        let (env, _) = streak_env(&[28, 29]);
        let summaries =
            day_summaries(&env.app, date(2026, 11, 27), date(2026, 11, 30)).expect("lê");
        let states: Vec<DayState> = summaries.iter().map(DaySummary::state).collect();
        assert_eq!(
            states,
            vec![
                DayState::Missed,
                DayState::Done,
                DayState::Done,
                DayState::Pending
            ]
        );
        assert!(
            day_summaries(&env.app, date(2026, 11, 30), date(2026, 11, 27))
                .expect("lê")
                .is_empty()
        );
    }
}
