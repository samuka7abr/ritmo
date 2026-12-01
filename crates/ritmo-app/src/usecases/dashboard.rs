//! Casos de uso do Dashboard: a visão completa da tela (lista do dia, resumo,
//! sequência, faixa de 7 dias, cards de água e nutrição, heatmap de 16 semanas e Taxa
//! semanal), o toque no check da linha e a decisão de abrir o "Dia completo".
//!
//! As regras novas moram em `ritmo_domain::dashboard`. Os números do dia, a sequência e o
//! recorde vêm do mesmo motor de `today.rs` (`RangeData`), lido uma vez só para a janela
//! inteira. PROVISÓRIO (onda 2): sem tabela de agregados (banco.md, pendência 2), a
//! janela vai do hábito mais antigo até hoje, como em `today::streaks`.

use std::collections::HashSet;

use chrono::{NaiveDate, NaiveTime};
use ritmo_domain::dashboard::{
    HeatmapCell, PendingDependency, check_toggle_transition, first_in_list_order,
    goals_met_percent, heatmap_cells, heatmap_start, last_seven_days, week_rate,
};
use ritmo_domain::day::{DaySummary, Streaks, streaks as domain_streaks};
use ritmo_domain::habit::{Habit, HabitKind, HabitLog, HabitStatus};
use ritmo_domain::ids::HabitId;
use ritmo_domain::nutrition::Nutrient;
use ritmo_domain::state::{HabitDayState, Mechanism};
use ritmo_domain::subtasks::{DependencyEdge, pending_dependencies};
use ritmo_domain::water::inline_step_ml;

use super::checkin::{CheckinResult, capture, finish, toggle_checkbox};
use super::engine::RangeData;
use super::today::{TodayHabit, today_habits};
use super::{nutrition, settings, water};
use crate::app::App;
use crate::error::{AppError, AppResult, Entity};

/// Linha da lista "Hábitos de hoje".
#[derive(Debug, Clone, PartialEq)]
pub struct DashboardRow {
    pub habit: TodayHabit,
    /// Dependência pendente citada em `Depois de <hábito>`: a primeira na ordem da lista
    /// (horário, depois nome), e não a primeira aresta (PROVISÓRIO, P-D15). `None` = livre.
    pub blocked_by: Option<String>,
    /// Passo do botão inline (`+250 ml`). `Some` só na hidratação não concluída e não
    /// bloqueada (PROVISÓRIO, P-D15: bloqueado esconde o botão).
    pub quick_add_ml: Option<i64>,
}

/// Um dos 7 dias da faixa do topo e da Taxa semanal.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WeekDay {
    pub date: NaiveDate,
    /// % do dia. `None` = dia neutro (nenhum hábito programado, D8).
    pub percent: Option<f64>,
    pub is_today: bool,
}

/// Card Água.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WaterCard {
    pub total_ml: i64,
    pub ideal_ml: i64,
    /// Meta menos total, nunca negativo (PROVISÓRIO, P-D11).
    pub remaining_ml: i64,
    /// 0..=1 para a barra.
    pub fraction: f64,
}

/// Um macronutriente do card Nutrição. Só entra se foi informado no dia (§6.6).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MacroProgress {
    pub nutrient: Nutrient,
    pub grams: f64,
    /// Meta diária de `nutrition_goal`; `None` sem meta cadastrada.
    pub goal: Option<f64>,
}

impl MacroProgress {
    /// Quanto da barra enche, de 0 a 1 (passar da meta enche a barra). Sem meta, ou com meta
    /// que não é positiva, a barra fica vazia.
    pub fn fraction(&self) -> f64 {
        match self.goal {
            Some(goal) if goal > 0.0 => (self.grams / goal).clamp(0.0, 1.0),
            _ => 0.0,
        }
    }
}

/// Card Nutrição.
#[derive(Debug, Clone, PartialEq)]
pub struct NutritionCard {
    /// kcal do dia. `None` = nenhuma refeição informou kcal: a tela mostra `—`, nunca 0
    /// (PROVISÓRIO, P-D12).
    pub kcal: Option<f64>,
    /// Meta de kcal de `nutrition_goal` (D5). `None` sem meta.
    pub kcal_goal: Option<f64>,
    /// P, C e G informados no dia, nessa ordem. Fibras não aparecem neste card.
    pub macros: Vec<MacroProgress>,
}

/// Tudo que o Dashboard lê, numa leitura só.
#[derive(Debug, Clone, PartialEq)]
pub struct Dashboard {
    pub date: NaiveDate,
    /// Hora local, para a saudação.
    pub time: NaiveTime,
    /// Hábitos programados hoje, por horário. Pulados saem da lista (PROVISÓRIO, P-D14).
    pub habits: Vec<DashboardRow>,
    pub summary: DaySummary,
    pub streaks: Streaks,
    /// Os 7 dias que terminam em hoje, do mais antigo para hoje.
    pub week: Vec<WeekDay>,
    /// `% últimos 7 dias` (P-D4). `None` = `—`.
    pub week_average: Option<f64>,
    /// Variação em p.p. contra os 7 dias anteriores. `None` = a linha some.
    pub week_variation_pp: Option<i32>,
    /// 16 semanas por coluna (domingo a sábado), a última é a semana atual.
    pub heatmap: Vec<HeatmapCell>,
    /// `N% dos dias com metas cumpridas` (P-D7). `None` = `—`.
    pub goals_met_percent: Option<f64>,
    /// `None` se o hábito de água não existe ou não está ativo (P-D10).
    pub water: Option<WaterCard>,
    /// `None` se o hábito de alimentação não existe ou não está ativo (P-D10).
    pub nutrition: Option<NutritionCard>,
}

fn has_active(habits: &[Habit], kind: HabitKind) -> bool {
    habits
        .iter()
        .any(|habit| habit.kind == kind && habit.status == HabitStatus::Active)
}

fn water_card(app: &App, habits: &[Habit], today: NaiveDate) -> AppResult<Option<WaterCard>> {
    if !has_active(habits, HabitKind::Water) {
        return Ok(None);
    }
    match water::water_day(app, today) {
        Ok(day) => Ok(Some(WaterCard {
            total_ml: day.total_ml,
            ideal_ml: day.ideal_ml,
            remaining_ml: day.remaining_ml,
            fraction: (day.total_ml as f64 / day.ideal_ml as f64).clamp(0.0, 1.0),
        })),
        // Hábito de água sem meta ideal válida: o card não tem o que mostrar.
        Err(AppError::Validation(_)) => Ok(None),
        Err(error) => Err(error),
    }
}

fn nutrition_card(
    app: &App,
    habits: &[Habit],
    today: NaiveDate,
) -> AppResult<Option<NutritionCard>> {
    if !has_active(habits, HabitKind::Food) {
        return Ok(None);
    }
    let day = nutrition::day_nutrition(app, today)?;
    let macros = [Nutrient::Protein, Nutrient::Carbs, Nutrient::Fat]
        .into_iter()
        .filter_map(|nutrient| {
            day.summary.total(nutrient).map(|grams| MacroProgress {
                nutrient,
                grams,
                goal: day.goals.target(nutrient),
            })
        })
        .collect();
    Ok(Some(NutritionCard {
        kcal: day.summary.total(Nutrient::Kcal),
        kcal_goal: day.goals.target(Nutrient::Kcal),
        macros,
    }))
}

/// Nome da dependência que `Depois de <hábito>` cita: dentre as pendentes, a primeira na ordem
/// da lista do dia (PROVISÓRIO, P-D15). `None` = o hábito não está bloqueado.
fn blocked_by(
    habit_id: HabitId,
    habits: &[Habit],
    edges: &[DependencyEdge],
    done: &HashSet<HabitId>,
) -> Option<String> {
    let pending: Vec<PendingDependency<'_>> = pending_dependencies(habit_id, edges, done)
        .into_iter()
        .filter_map(|id| habits.iter().find(|habit| habit.id == id))
        .map(|habit| PendingDependency {
            id: habit.id,
            time_of_day: habit.time_of_day,
            name: &habit.name,
        })
        .collect();
    let first = first_in_list_order(&pending)?;
    pending
        .iter()
        .find(|dependency| dependency.id == first)
        .map(|dependency| dependency.name.to_owned())
}

fn rows(app: &App, habits: &[Habit], today: NaiveDate) -> AppResult<Vec<DashboardRow>> {
    let all = today_habits(app, today)?;
    // Concluídos hoje, para saber quem ainda bloqueia (inclui a conclusão manual).
    let done: HashSet<HabitId> = all
        .iter()
        .filter(|habit| habit.state == HabitDayState::Done)
        .map(|habit| habit.id)
        .collect();
    let edges = app.store().all_dependencies()?;
    Ok(all
        .into_iter()
        .filter(|habit| habit.state != HabitDayState::Skipped)
        .map(|habit| {
            let blocked_by = blocked_by(habit.id, habits, &edges, &done);
            let quick_add_ml = (habit.kind == HabitKind::Water
                && habit.state != HabitDayState::Done
                && blocked_by.is_none())
            .then(|| habits.iter().find(|h| h.id == habit.id))
            .flatten()
            .map(inline_step_ml);
            DashboardRow {
                habit,
                blocked_by,
                quick_add_ml,
            }
        })
        .collect())
}

/// A visão do Dashboard de hoje. Recalcula tudo: a UI chama de novo depois de qualquer ação.
pub fn dashboard(app: &App) -> AppResult<Dashboard> {
    let now = app.clock().now();
    let today = app.today();
    let habits = app.store().habits()?;

    let window_start = heatmap_start(today);
    let range_start = habits
        .iter()
        .map(|habit| habit.start_date)
        .fold(window_start, |earliest, start| earliest.min(start));
    let data = RangeData::load(app, range_start, today)?;
    let summaries = data.summaries(range_start, today, today);

    let percent_of = |date: NaiveDate| {
        let index = usize::try_from((date - range_start).num_days()).ok()?;
        summaries.get(index).and_then(DaySummary::percent)
    };
    let week = last_seven_days(today)
        .into_iter()
        .map(|date| WeekDay {
            date,
            percent: percent_of(date),
            is_today: date == today,
        })
        .collect();
    let rate = week_rate(&summaries, today);

    Ok(Dashboard {
        date: today,
        time: now.time(),
        habits: rows(app, &habits, today)?,
        summary: data.summary(today, today),
        streaks: domain_streaks(&summaries, today),
        week,
        week_average: rate.average,
        week_variation_pp: rate.variation_pp,
        heatmap: heatmap_cells(today, &summaries),
        goals_met_percent: goals_met_percent(&summaries, window_start, today),
        water: water_card(app, &habits, today)?,
        nutrition: nutrition_card(app, &habits, today)?,
    })
}

/// Linha vazia some do banco (nada gravado para dia sem interação).
fn is_blank(log: &HabitLog) -> bool {
    log.value.is_none() && log.manual_done.is_none() && !log.skipped && log.note.is_none()
}

fn set_manual_done(
    app: &App,
    habit_id: HabitId,
    date: NaiveDate,
    manual_done: Option<bool>,
) -> AppResult<CheckinResult> {
    let before = capture(app, habit_id, date)?;
    let store = app.store();
    let mut log = store.habit_log(habit_id, date)?.unwrap_or_default();
    log.manual_done = manual_done;
    if is_blank(&log) {
        store.delete_habit_log(habit_id, date)?;
    } else {
        store.save_habit_log(habit_id, date, &log, app.clock().now())?;
    }
    finish(app, habit_id, date, &before)
}

/// O toque no check da linha, hoje. Checkbox: marca e desmarca (D6). Demais
/// mecanismos: a transição de `manual_done` é `check_toggle_transition` do domínio
/// (PROVISÓRIO, P-D16).
pub fn toggle_check(app: &App, habit_id: HabitId) -> AppResult<CheckinResult> {
    let today = app.today();
    let data = RangeData::load(app, today, today)?;
    let habit = data
        .habit(habit_id)
        .ok_or_else(|| AppError::not_found(Entity::Habit, habit_id.0))?;
    if Mechanism::of(habit) == Mechanism::Checkbox {
        return toggle_checkbox(app, habit_id, today);
    }
    let eval = data.evaluate(habit, today, today);
    let auto_completes = eval.goals.reached_ideal(eval.progress.value);
    let manual_done = eval.log.and_then(|log| log.manual_done);
    set_manual_done(
        app,
        habit_id,
        today,
        check_toggle_transition(manual_done, auto_completes),
    )
}

/// Depois de uma ação: o "Dia completo" deve abrir agora? Sim quando a ação concluiu um
/// hábito (`completed_now`) e `settings::day_complete_should_show` vale (todos concluídos e
/// ainda não exibida hoje). Já grava que a tela foi exibida hoje, para não reabrir se o
/// usuário desmarcar e concluir de novo (quem navega é a tela).
pub fn claim_day_complete(app: &App, completed_now: bool) -> AppResult<bool> {
    if !completed_now || !settings::day_complete_should_show(app)? {
        return Ok(false);
    }
    settings::mark_day_complete_shown(app)?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use ritmo_domain::dashboard::HeatmapKind;
    use ritmo_domain::day::DayState;
    use ritmo_domain::ids::HabitId;
    use ritmo_domain::nutrition::NutrientAmounts;

    use super::*;
    use crate::ports::habits::HabitWrite;
    use crate::testing::{
        TestEnv, checkbox, counter, date, food_habit, test_env, time, water_habit,
    };
    use crate::usecases::checkin::{add_value, skip_habit, toggle_checkbox};
    use crate::usecases::habits::{create_habit, pause_habit};
    use crate::usecases::nutrition::{MealInput, add_meal, set_nutrition_goal};
    use crate::usecases::water::add_water;

    fn create(env: &TestEnv, write: HabitWrite) -> HabitId {
        create_habit(&env.app, write).expect("cria o hábito")
    }

    #[test]
    fn macro_fraction_fills_up_to_the_goal_and_is_empty_without_one() {
        let progress = |grams, goal| MacroProgress {
            nutrient: Nutrient::Protein,
            grams,
            goal,
        };
        assert_eq!(progress(80.0, Some(160.0)).fraction(), 0.5);
        assert_eq!(
            progress(200.0, Some(160.0)).fraction(),
            1.0,
            "passou da meta"
        );
        assert_eq!(progress(0.0, Some(160.0)).fraction(), 0.0);
        assert_eq!(progress(80.0, None).fraction(), 0.0, "sem meta");
        assert_eq!(progress(80.0, Some(0.0)).fraction(), 0.0, "meta zero");
    }

    fn manual_done_of(env: &TestEnv, habit: HabitId) -> Option<bool> {
        env.app
            .store()
            .habit_log(habit, env.app.today())
            .expect("lê a linha")
            .and_then(|log| log.manual_done)
    }

    fn row(view: &Dashboard, id: HabitId) -> &DashboardRow {
        view.habits
            .iter()
            .find(|row| row.habit.id == id)
            .expect("hábito na lista")
    }

    #[test]
    fn empty_app_renders_a_neutral_dashboard_without_cards() {
        let env = test_env();
        let view = dashboard(&env.app).expect("lê");
        assert!(view.habits.is_empty());
        assert!(view.summary.is_neutral());
        assert_eq!(view.summary.percent(), None);
        assert_eq!((view.streaks.current, view.streaks.record), (0, 0));
        assert_eq!(view.week.len(), 7);
        assert_eq!(view.week[6].date, env.app.today());
        assert!(view.week[6].is_today);
        assert!(view.week.iter().all(|day| day.percent.is_none()));
        assert_eq!(view.week_average, None);
        assert_eq!(view.week_variation_pp, None);
        assert_eq!(view.heatmap.len(), 112);
        assert_eq!(view.goals_met_percent, None);
        assert_eq!(view.water, None);
        assert_eq!(view.nutrition, None);
    }

    #[test]
    fn rows_leave_out_skipped_habits_and_the_summary_ignores_them() {
        let env = test_env();
        let today = env.app.today();
        let done = create(&env, checkbox("Meditar"));
        let skipped = create(&env, checkbox("Correr"));
        create(&env, checkbox("Ler"));
        toggle_checkbox(&env.app, done, today).expect("marca");
        skip_habit(&env.app, skipped, today).expect("pula");

        let view = dashboard(&env.app).expect("lê");
        assert_eq!(view.habits.len(), 2);
        assert!(view.habits.iter().all(|row| row.habit.id != skipped));
        assert_eq!(view.summary.scheduled, 2);
        assert_eq!(view.summary.done, 1);
    }

    #[test]
    fn quick_add_is_only_for_an_unfinished_unblocked_water_row() {
        let env = test_env();
        let before = create(&env, checkbox("Acordar"));
        let mut write = water_habit();
        write.dependencies.push(before);
        let water = create(&env, write);

        let view = dashboard(&env.app).expect("lê");
        assert_eq!(row(&view, water).quick_add_ml, None, "bloqueado");
        assert_eq!(row(&view, before).quick_add_ml, None, "não é água");
        assert_eq!(row(&view, water).blocked_by.as_deref(), Some("Acordar"));
        assert_eq!(row(&view, before).blocked_by, None);

        toggle_checkbox(&env.app, before, env.app.today()).expect("marca");
        let view = dashboard(&env.app).expect("lê");
        assert_eq!(row(&view, water).quick_add_ml, Some(250), "passo do hábito");

        add_water(&env.app, 3000).expect("água");
        let view = dashboard(&env.app).expect("lê");
        assert_eq!(row(&view, water).quick_add_ml, None, "concluído");
    }

    #[test]
    fn blocked_row_cites_the_first_pending_dependency_in_list_order() {
        let env = test_env();
        let today = env.app.today();
        // A aresta chega primeiro para "Zeta" (sem horário), mas "Beta" (07:00) vem antes na lista.
        let zeta = create(&env, checkbox("Zeta"));
        let mut beta = checkbox("Beta");
        beta.config.time_of_day = Some(time(7, 0));
        let beta = create(&env, beta);
        let mut after = checkbox("Depois");
        after.dependencies.push(zeta);
        after.dependencies.push(beta);
        let after = create(&env, after);

        let view = dashboard(&env.app).expect("lê");
        assert_eq!(row(&view, after).blocked_by.as_deref(), Some("Beta"));

        toggle_checkbox(&env.app, beta, today).expect("marca");
        let view = dashboard(&env.app).expect("lê");
        assert_eq!(row(&view, after).blocked_by.as_deref(), Some("Zeta"));

        toggle_checkbox(&env.app, zeta, today).expect("marca");
        let view = dashboard(&env.app).expect("lê");
        assert_eq!(row(&view, after).blocked_by, None, "desbloqueado");

        toggle_checkbox(&env.app, beta, today).expect("desmarca");
        let view = dashboard(&env.app).expect("lê");
        assert_eq!(row(&view, after).blocked_by.as_deref(), Some("Beta"));
    }

    #[test]
    fn water_card_follows_the_habit_and_never_goes_negative() {
        let env = test_env();
        assert_eq!(dashboard(&env.app).expect("lê").water, None, "sem hábito");

        let habit = create(&env, water_habit());
        let card = dashboard(&env.app).expect("lê").water.expect("card");
        assert_eq!(
            (card.total_ml, card.ideal_ml, card.remaining_ml),
            (0, 3000, 3000)
        );

        add_water(&env.app, 1750).expect("água");
        let card = dashboard(&env.app).expect("lê").water.expect("card");
        assert_eq!((card.total_ml, card.remaining_ml), (1750, 1250));
        assert!((card.fraction - 1750.0 / 3000.0).abs() < 1e-9);

        add_water(&env.app, 2000).expect("água");
        let card = dashboard(&env.app).expect("lê").water.expect("card");
        assert_eq!(card.remaining_ml, 0, "P-D11: nunca negativo");
        assert_eq!(card.fraction, 1.0);

        pause_habit(&env.app, habit).expect("pausa");
        assert_eq!(dashboard(&env.app).expect("lê").water, None, "pausado");
    }

    #[test]
    fn nutrition_card_shows_only_what_was_informed() {
        let env = test_env();
        let today = env.app.today();
        assert_eq!(dashboard(&env.app).expect("lê").nutrition, None);

        create(&env, food_habit());
        set_nutrition_goal(&env.app, Nutrient::Kcal, Some(2400.0)).expect("meta");
        set_nutrition_goal(&env.app, Nutrient::Protein, Some(160.0)).expect("meta");
        let card = dashboard(&env.app).expect("lê").nutrition.expect("card");
        assert_eq!(card.kcal, None, "sem refeição não é 0");
        assert_eq!(card.kcal_goal, Some(2400.0));
        assert!(card.macros.is_empty());

        // Refeição só com proteína: kcal continua ausente.
        let protein = NutrientAmounts::from_pairs(&[(Nutrient::Protein, 98.0)]).expect("valores");
        add_meal(
            &env.app,
            today,
            MealInput::new("Lanche", time(16, 0), protein),
        )
        .expect("grava");
        let card = dashboard(&env.app).expect("lê").nutrition.expect("card");
        assert_eq!(card.kcal, None);
        assert_eq!(
            card.macros,
            vec![MacroProgress {
                nutrient: Nutrient::Protein,
                grams: 98.0,
                goal: Some(160.0),
            }]
        );

        let all = NutrientAmounts::from_pairs(&[
            (Nutrient::Kcal, 1480.0),
            (Nutrient::Carbs, 165.0),
            (Nutrient::Fat, 44.0),
        ])
        .expect("valores");
        add_meal(&env.app, today, MealInput::new("Almoço", time(12, 30), all)).expect("grava");
        let card = dashboard(&env.app).expect("lê").nutrition.expect("card");
        assert_eq!(card.kcal, Some(1480.0));
        let order: Vec<Nutrient> = card.macros.iter().map(|m| m.nutrient).collect();
        assert_eq!(
            order,
            vec![Nutrient::Protein, Nutrient::Carbs, Nutrient::Fat]
        );
        assert_eq!(card.macros[1].goal, None, "sem meta de carboidrato");
    }

    #[test]
    fn week_strip_and_heatmap_read_the_daily_percent() {
        let env = test_env();
        let today = env.app.today();
        let mut write = checkbox("Meditar");
        write.config.start_date = date(2026, 11, 27);
        let habit = create(&env, write);
        for day in [28, 29] {
            toggle_checkbox(&env.app, habit, date(2026, 11, day)).expect("marca");
        }

        let view = dashboard(&env.app).expect("lê");
        let percents: Vec<Option<f64>> = view.week.iter().map(|d| d.percent).collect();
        // 24, 25 e 26 antes do início (neutros), 27 não cumprido, 28 e 29 feitos, hoje pendente.
        assert_eq!(
            percents,
            vec![
                None,
                None,
                None,
                Some(0.0),
                Some(100.0),
                Some(100.0),
                Some(0.0)
            ]
        );
        assert_eq!(view.week[0].date, date(2026, 11, 24));
        assert_eq!(view.week[6].date, today);

        let kind = |d: NaiveDate| {
            view.heatmap
                .iter()
                .find(|cell| cell.date == d)
                .map(|cell| cell.kind)
                .expect("dia na janela")
        };
        assert_eq!(kind(date(2026, 11, 29)), HeatmapKind::Level(4));
        assert_eq!(kind(date(2026, 11, 27)), HeatmapKind::Level(0));
        assert_eq!(kind(date(2026, 11, 20)), HeatmapKind::Neutral);
        assert_eq!(kind(date(2026, 12, 3)), HeatmapKind::Future);
        assert_eq!(kind(today), HeatmapKind::Level(0));

        // Dias com metas cumpridas: 28 e 29 de 3 dias passados em atividade (27, 28, 29).
        let met = view.goals_met_percent.expect("há dias");
        assert!((met - 200.0 / 3.0).abs() < 1e-9);
    }

    #[test]
    fn streaks_and_week_rate_come_from_the_same_window() {
        let env = test_env();
        let mut write = checkbox("Meditar");
        write.config.start_date = date(2026, 11, 10);
        let habit = create(&env, write);
        // Janela anterior (23 a 17) e atual (24 a 30): tudo feito até 29, hoje pendente.
        for day in 17..=29 {
            toggle_checkbox(&env.app, habit, date(2026, 11, day)).expect("marca");
        }

        let view = dashboard(&env.app).expect("lê");
        assert_eq!(view.streaks.current, 13);
        assert_eq!(view.streaks.record, 13);
        // 6 dias a 100% e hoje a 0%: 85,7%. Os 7 dias anteriores: 100%.
        let average = view.week_average.expect("média");
        assert!((average - 600.0 / 7.0).abs() < 1e-9);
        assert_eq!(view.week_variation_pp, Some(-14));

        toggle_checkbox(&env.app, habit, env.app.today()).expect("marca hoje");
        let view = dashboard(&env.app).expect("lê");
        assert_eq!(view.streaks.current, 14);
        assert_eq!(view.week_average, Some(100.0));
        assert_eq!(view.week_variation_pp, Some(0));
        assert_eq!(view.summary.state(), DayState::Done);
    }

    #[test]
    fn dashboard_matches_the_streaks_of_today_view() {
        let env = test_env();
        let mut write = checkbox("Meditar");
        write.config.start_date = date(2026, 11, 20);
        let habit = create(&env, write);
        for day in [20, 21, 22, 24, 25, 26, 27, 28, 29] {
            toggle_checkbox(&env.app, habit, date(2026, 11, day)).expect("marca");
        }
        let view = dashboard(&env.app).expect("lê");
        let today = crate::usecases::today::today_view(&env.app).expect("lê");
        assert_eq!(view.streaks, today.streaks);
        assert_eq!(view.summary, today.summary);
    }

    #[test]
    fn check_on_a_checkbox_habit_is_the_d6_toggle() {
        let env = test_env();
        let habit = create(&env, checkbox("Meditar"));
        let marked = toggle_check(&env.app, habit).expect("toca");
        assert_eq!(marked.state, HabitDayState::Done);
        assert!(marked.completed_now);
        let unmarked = toggle_check(&env.app, habit).expect("toca");
        assert_eq!(unmarked.state, HabitDayState::Pending);
        assert_eq!(manual_done_of(&env, habit), None);
    }

    #[test]
    fn check_on_a_habit_without_enough_progress_completes_then_returns_to_null() {
        let env = test_env();
        let habit = create(&env, counter("Leitura", Some(10.0), 20.0));
        add_value(&env.app, habit, env.app.today(), 5.0).expect("soma");

        let done = toggle_check(&env.app, habit).expect("toca");
        assert_eq!(done.state, HabitDayState::Done);
        assert_eq!(manual_done_of(&env, habit), Some(true));

        let undone = toggle_check(&env.app, habit).expect("toca");
        assert_eq!(
            undone.state,
            HabitDayState::Partial,
            "volta a seguir o progresso"
        );
        assert_eq!(manual_done_of(&env, habit), None, "P-D16: NULL, não 0");

        // Como o override saiu, a meta atingida depois volta a concluir sozinha.
        let auto = add_value(&env.app, habit, env.app.today(), 15.0).expect("soma");
        assert_eq!(auto.state, HabitDayState::Done);
    }

    #[test]
    fn check_on_an_automatically_done_habit_unchecks_it_and_a_second_tap_completes_manually() {
        let env = test_env();
        let habit = create(&env, counter("Leitura", Some(10.0), 20.0));
        add_value(&env.app, habit, env.app.today(), 20.0).expect("soma");

        let unchecked = toggle_check(&env.app, habit).expect("toca");
        assert_eq!(unchecked.state, HabitDayState::Partial);
        assert_eq!(manual_done_of(&env, habit), Some(false));

        let checked = toggle_check(&env.app, habit).expect("toca");
        assert_eq!(checked.state, HabitDayState::Done);
        assert_eq!(manual_done_of(&env, habit), Some(true));
    }

    #[test]
    fn check_on_a_manually_done_habit_whose_progress_reached_the_goal_unchecks_it() {
        let env = test_env();
        let habit = create(&env, counter("Leitura", Some(10.0), 20.0));
        toggle_check(&env.app, habit).expect("conclui à mão");
        add_value(&env.app, habit, env.app.today(), 20.0).expect("soma");
        assert_eq!(manual_done_of(&env, habit), Some(true));

        let result = toggle_check(&env.app, habit).expect("toca");
        assert_eq!(result.state, HabitDayState::Partial);
        assert_eq!(manual_done_of(&env, habit), Some(false));
    }

    #[test]
    fn check_on_an_unknown_habit_is_not_found() {
        let env = test_env();
        assert_eq!(
            toggle_check(&env.app, HabitId(42)).expect_err("rejeita"),
            AppError::not_found(Entity::Habit, 42)
        );
    }

    #[test]
    fn day_complete_opens_once_when_the_last_pending_habit_is_done() {
        let env = test_env();
        let first = create(&env, checkbox("Meditar"));
        let second = create(&env, checkbox("Ler"));

        let result = toggle_check(&env.app, first).expect("toca");
        assert!(!claim_day_complete(&env.app, result.completed_now).expect("lê"));

        let result = toggle_check(&env.app, second).expect("toca");
        assert!(result.completed_now);
        assert!(claim_day_complete(&env.app, result.completed_now).expect("lê"));

        // Desmarcar e concluir de novo no mesmo dia não reabre.
        toggle_check(&env.app, second).expect("toca");
        let again = toggle_check(&env.app, second).expect("toca");
        assert!(!claim_day_complete(&env.app, again.completed_now).expect("lê"));
    }

    #[test]
    fn day_complete_never_opens_when_nothing_was_completed_by_the_action() {
        let env = test_env();
        let habit = create(&env, checkbox("Meditar"));
        toggle_checkbox(&env.app, habit, env.app.today()).expect("marca");
        assert!(!claim_day_complete(&env.app, false).expect("lê"));
        assert!(claim_day_complete(&env.app, true).expect("lê"));
    }

    #[test]
    fn water_tap_that_completes_the_day_can_open_day_complete() {
        let env = test_env();
        create(&env, water_habit());
        let added = add_water(&env.app, 3000).expect("água");
        assert!(added.result.completed_now);
        assert!(claim_day_complete(&env.app, added.result.completed_now).expect("lê"));
    }
}
