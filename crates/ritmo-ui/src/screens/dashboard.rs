//! Dashboard (Início). Spec: docs/telas/dashboard.md.
//!
//! `refresh` lê a visão pronta de `usecases::dashboard::dashboard` e só traduz para o
//! `DashboardState` (textos pt-BR, modelos). Depois de qualquer ação (check, água) tudo é
//! recalculado e preenchido de novo na hora. Nenhuma regra de negócio mora aqui.

use chrono::{Datelike, NaiveTime, Timelike};
use ritmo_app::AppResult;
use ritmo_app::usecases::checkin::CheckinResult;
use ritmo_app::usecases::dashboard::{
    self as usecase, Dashboard, DashboardRow, MacroProgress, NutritionCard, WaterCard, WeekDay,
};
use ritmo_app::usecases::{day_complete, water};
use ritmo_domain::dashboard::{Greeting, HeatmapCell, HeatmapKind, WATER_CARD_QUICK_ML, greeting};
use ritmo_domain::habit::{HabitKind, Tracking};
use ritmo_domain::ids::HabitId;
use ritmo_domain::nutrition::Nutrient;
use ritmo_domain::state::HabitDayState;
use slint::{ComponentHandle, Model, ModelRc, VecModel};

use crate::ctx::UiCtx;
use crate::format;
use crate::{
    Category, DashboardDay, DashboardHabit, DashboardMacro, DashboardState, HeatCell, HeatKind,
    QuickAmount,
};

pub fn bind(ctx: &UiCtx) {
    let Some(ui) = ctx.ui.upgrade() else {
        return;
    };
    let state = ui.global::<DashboardState>();

    // Check da linha: o Rust decide a transição (P-D16) e se o "Dia completo" abre.
    let c = ctx.clone();
    state.on_toggle_habit(move |id| {
        let result = usecase::toggle_check(&c.app, habit_id(id));
        after_action(&c, result)
    });

    // `+250 ml` da linha e `+250`/`+500` do card Água. Sem snackbar (P-D13).
    let c = ctx.clone();
    state.on_add_water(move |ml| {
        let result = water::add_water(&c.app, i64::from(ml)).map(|added| added.result);
        after_action(&c, result)
    });
}

/// Fecha uma ação: recalcula a tela inteira e diz se o "Dia completo" deve abrir (a tela
/// chama `Nav.show-day-complete`). Erro de armazenamento não derruba o app: fica no log e a
/// tela volta a refletir o banco.
fn after_action(ctx: &UiCtx, result: AppResult<CheckinResult>) -> bool {
    let completed_now = match result {
        Ok(result) => result.completed_now,
        Err(error) => {
            eprintln!("ritmo: Dashboard: {error}");
            false
        }
    };
    refresh(ctx);
    usecase::claim_day_complete(&ctx.app, completed_now).unwrap_or_else(|error| {
        eprintln!("ritmo: Dashboard: {error}");
        false
    })
}

pub fn refresh(ctx: &UiCtx) {
    let Some(ui) = ctx.ui.upgrade() else {
        return;
    };
    let state = ui.global::<DashboardState>();
    // Sem nenhum hábito, a aba Início mostra o estado vazio no lugar do Dashboard.
    match day_complete::is_first_use(&ctx.app) {
        Ok(empty) => state.set_empty(empty),
        Err(error) => eprintln!("ritmo: Dashboard: {error}"),
    }
    match usecase::dashboard(&ctx.app) {
        Ok(view) => apply(&state, &view),
        Err(error) => eprintln!("ritmo: Dashboard: {error}"),
    }
}

fn habit_id(id: i32) -> HabitId {
    HabitId(i64::from(id))
}

fn apply(state: &DashboardState<'_>, view: &Dashboard) {
    state.set_date_label(format::full_date(view.date).into());
    state.set_greeting(greeting_text(greeting(view.time)).into());

    // Resumo do dia. Dia neutro: anel com "—" e `0 de 0 hábitos` (P-D8).
    let summary = &view.summary;
    state.set_has_percent(summary.percent().is_some());
    state.set_percent(summary.percent().map_or(0, percent_int));
    state.set_done_count(count(summary.done));
    state.set_total_count(count(summary.scheduled));
    state.set_pending_count(count(summary.scheduled.saturating_sub(summary.done)));

    let (value, unit) = days_text(view.streaks.current);
    state.set_streak_value(value.into());
    state.set_streak_unit(unit.into());
    let (value, unit) = days_text(view.streaks.record);
    state.set_record_value(value.into());
    state.set_record_unit(unit.into());
    state.set_week_value(percent_text(view.week_average).into());

    let week: Vec<DashboardDay> = view.week.iter().map(day).collect();
    state.set_week(ModelRc::new(VecModel::from(week)));

    let nutrition = view.nutrition.as_ref();
    sync_habits(
        state,
        view.habits
            .iter()
            .map(|row| habit_row(row, nutrition))
            .collect(),
    );

    // Cards. Cada um só existe com o hábito ativo (P-D10).
    state.set_has_water(view.water.is_some());
    if let Some(card) = &view.water {
        let (value, caption) = water_texts(card);
        state.set_water_value(value.into());
        state.set_water_caption(caption.into());
        state.set_water_fraction(card.fraction as f32);
    }
    let amounts: Vec<QuickAmount> = WATER_CARD_QUICK_ML
        .iter()
        .map(|ml| QuickAmount {
            label: format!("+{ml}").into(),
            ml: i32::try_from(*ml).unwrap_or(0),
        })
        .collect();
    state.set_water_amounts(ModelRc::new(VecModel::from(amounts)));

    state.set_has_nutrition(nutrition.is_some());
    if let Some(card) = nutrition {
        let (value, caption) = nutrition_texts(card);
        state.set_kcal_value(value.into());
        state.set_kcal_caption(caption.into());
        let macros: Vec<DashboardMacro> = card.macros.iter().map(macro_row).collect();
        state.set_macros(ModelRc::new(VecModel::from(macros)));
    } else {
        state.set_macros(ModelRc::default());
    }

    let cells: Vec<HeatCell> = view.heatmap.iter().map(heat_cell).collect();
    state.set_heatmap(ModelRc::new(VecModel::from(cells)));
    state.set_goals_met_label(percent_text(view.goals_met_percent).into());

    let (variation, positive) = variation_text(view.week_variation_pp);
    state.set_week_variation(variation.into());
    state.set_week_variation_positive(positive);
}

/// Atualiza a lista de hábitos no lugar quando são os mesmos hábitos na mesma ordem, para
/// o check, a barra e o anel animarem. Troca o modelo inteiro se a lista mudou.
fn sync_habits(state: &DashboardState<'_>, rows: Vec<DashboardHabit>) {
    let current = state.get_habits();
    if let Some(model) = current.as_any().downcast_ref::<VecModel<DashboardHabit>>() {
        let same_habits = model.row_count() == rows.len()
            && rows
                .iter()
                .enumerate()
                .all(|(index, row)| model.row_data(index).is_some_and(|old| old.id == row.id));
        if same_habits {
            for (index, row) in rows.into_iter().enumerate() {
                if model.row_data(index).as_ref() != Some(&row) {
                    model.set_row_data(index, row);
                }
            }
            return;
        }
    }
    state.set_habits(ModelRc::new(VecModel::from(rows)));
}

fn count(value: u32) -> i32 {
    i32::try_from(value).unwrap_or(i32::MAX)
}

/// Percentual inteiro para a tela (arredondado, de 0 a 100).
fn percent_int(value: f64) -> i32 {
    value.round().clamp(0.0, 100.0) as i32
}

/// `78%` ou `—` quando não há dado (nunca 0%).
fn percent_text(value: Option<f64>) -> String {
    value.map_or_else(|| "—".to_owned(), |v| format!("{}%", percent_int(v)))
}

fn greeting_text(greeting: Greeting) -> &'static str {
    match greeting {
        Greeting::Morning => "Bom dia",
        Greeting::Afternoon => "Boa tarde",
        Greeting::Evening => "Boa noite",
    }
}

/// Valor e unidade de um tile de dias: `12` e `dias` (`1` e `dia`).
fn days_text(days: u32) -> (String, &'static str) {
    (days.to_string(), if days == 1 { "dia" } else { "dias" })
}

/// Variação da Taxa semanal e se é positiva (accent). PROVISÓRIO (P-D5): negativo com o
/// sinal `−` e zero ficam em text-muted; positivo `+N p.p.` em accent. Sem base de
/// comparação a linha some (texto vazio).
fn variation_text(variation_pp: Option<i32>) -> (String, bool) {
    match variation_pp {
        None => (String::new(), false),
        Some(pp) if pp > 0 => (format!("+{pp} p.p. vs semana anterior"), true),
        Some(0) => ("0 p.p. vs semana anterior".to_owned(), false),
        Some(pp) => (
            format!("\u{2212}{} p.p. vs semana anterior", pp.unsigned_abs()),
            false,
        ),
    }
}

fn hhmm(time: NaiveTime) -> String {
    format!("{:02}:{:02}", time.hour(), time.minute())
}

/// Número sem casas quando é inteiro (`12`, `1.480`), senão com uma casa e vírgula.
fn amount(value: f64) -> String {
    if (value - value.round()).abs() < 0.05 {
        format::thousands(value.round() as i64)
    } else {
        format::decimal(value, 1)
    }
}

/// Litros com duas casas (`1,75`).
fn liters(ml: i64) -> String {
    format::decimal(ml as f64 / 1000.0, 2)
}

/// Litros sem zeros à direita: `3` (e não `3,00`), `2,5`.
fn liters_trimmed(ml: i64) -> String {
    let text = liters(ml);
    if text.contains(',') {
        text.trim_end_matches('0').trim_end_matches(',').to_owned()
    } else {
        text
    }
}

/// Valor e legenda do card Água: `1,75 L` e `de 3 L · restam 1,25 L`. Na meta ou acima,
/// `restam 0 L` (PROVISÓRIO, P-D11).
fn water_texts(card: &WaterCard) -> (String, String) {
    let left = if card.remaining_ml <= 0 {
        "0".to_owned()
    } else {
        liters(card.remaining_ml)
    };
    (
        format!("{} L", liters(card.total_ml)),
        format!("de {} L · restam {left} L", liters_trimmed(card.ideal_ml)),
    )
}

/// Valor e legenda do card Nutrição: `1.480` e `de 2.400 kcal`. Sem kcal informado o valor
/// é `—`, nunca 0 (PROVISÓRIO, P-D12); sem meta a legenda fica vazia.
fn nutrition_texts(card: &NutritionCard) -> (String, String) {
    let value = card
        .kcal
        .map_or_else(|| "—".to_owned(), |kcal| amount(kcal.round()));
    let caption = card
        .kcal_goal
        .map(|goal| format!("de {} kcal", amount(goal.round())))
        .unwrap_or_default();
    (value, caption)
}

fn macro_row(progress: &MacroProgress) -> DashboardMacro {
    let (key, letter) = match progress.nutrient {
        Nutrient::Protein => ("protein", "P"),
        Nutrient::Carbs => ("carbs", "C"),
        Nutrient::Fat => ("fat", "G"),
        Nutrient::Kcal | Nutrient::Fiber | Nutrient::Sodium | Nutrient::Sugar => ("", ""),
    };
    // Sem meta cadastrada: só o valor e a barra vazia (PROVISÓRIO).
    let (fraction, label) = match progress.goal {
        Some(goal) => (
            (progress.grams / goal).clamp(0.0, 1.0),
            format!("{}/{}g", amount(progress.grams), amount(goal)),
        ),
        None => (0.0, format!("{}g", amount(progress.grams))),
    };
    DashboardMacro {
        key: key.into(),
        letter: letter.into(),
        fraction: fraction as f32,
        label: label.into(),
    }
}

fn category(kind: HabitKind) -> Category {
    match kind {
        HabitKind::Generic => Category::Generic,
        HabitKind::Workout => Category::Workout,
        HabitKind::Food => Category::Food,
        HabitKind::Water => Category::Water,
        HabitKind::Reading => Category::Reading,
        HabitKind::Study => Category::Study,
        HabitKind::Sleep => Category::Sleep,
    }
}

fn refeicoes(count: u32) -> String {
    if count == 1 {
        "1 refeição".to_owned()
    } else {
        format!("{count} refeições")
    }
}

/// Subtítulo da linha por tipo (DESIGN.md §5.1). Bloqueado: `Depois de <hábito>`.
///
/// PROVISÓRIO: checkbox mostra o horário e, sem horário, a nota do dia; o termo das
/// subtarefas é `exercícios` no treino e `subtarefas` nos demais. Concluído continua
/// mostrando o progresso (`20 / 20 páginas`). Bloqueio só vale para hábito não concluído.
fn subtitle(row: &DashboardRow, nutrition: Option<&NutritionCard>) -> String {
    let habit = &row.habit;
    if habit.state != HabitDayState::Done
        && let Some(dependency) = row.blocked_by.as_deref()
    {
        return format!("Depois de {dependency}");
    }
    let unit = habit.unit.as_deref().unwrap_or("");
    let with_unit = |text: String| {
        if unit.is_empty() {
            text
        } else {
            format!("{text} {unit}")
        }
    };
    match habit.kind {
        HabitKind::Water => {
            let done = amount(habit.progress_value);
            match habit.goal_ideal {
                Some(goal) => format!("{done} / {} ml", amount(goal)),
                None => format!("{done} ml"),
            }
        }
        HabitKind::Food => {
            // kcal vem do card: ausente é `—`, nunca 0.
            let eaten = nutrition
                .and_then(|card| card.kcal)
                .map_or_else(|| "—".to_owned(), |kcal| amount(kcal.round()));
            let meals = refeicoes(habit.meals_count);
            match habit.goal_ideal {
                Some(goal) => format!("{eaten} / {} kcal · {meals}", amount(goal.round())),
                None => format!("{eaten} kcal · {meals}"),
            }
        }
        HabitKind::Generic
        | HabitKind::Workout
        | HabitKind::Reading
        | HabitKind::Study
        | HabitKind::Sleep => match habit.tracking {
            Tracking::Checkbox => habit
                .time_of_day
                .map(hhmm)
                .or_else(|| habit.note.clone())
                .unwrap_or_default(),
            Tracking::Subtasks => {
                let noun = if habit.kind == HabitKind::Workout {
                    "exercícios"
                } else {
                    "subtarefas"
                };
                let progress = format!("{}/{} {noun}", habit.subtasks_done, habit.subtasks_total);
                match habit.time_of_day {
                    Some(time) => format!("{progress} · {}", hhmm(time)),
                    None => progress,
                }
            }
            Tracking::Counter | Tracking::Duration | Tracking::Quantity => {
                let done = amount(habit.progress_value);
                match habit.goal_ideal {
                    Some(goal) => with_unit(format!("{done} / {}", amount(goal))),
                    None => with_unit(done),
                }
            }
        },
    }
}

fn habit_row(row: &DashboardRow, nutrition: Option<&NutritionCard>) -> DashboardHabit {
    let habit = &row.habit;
    let done = habit.state == HabitDayState::Done;
    let checkbox = habit.tracking == Tracking::Checkbox
        && !matches!(habit.kind, HabitKind::Water | HabitKind::Food);
    DashboardHabit {
        id: i32::try_from(habit.id.0).unwrap_or(0),
        name: habit.name.as_str().into(),
        subtitle: subtitle(row, nutrition).into(),
        kind: category(habit.kind),
        category: category(habit.category),
        icon: habit.icon.as_str().into(),
        progress: if checkbox { 0.0 } else { habit.fraction as f32 },
        done,
        locked: row.blocked_by.is_some() && !done,
        quick_add_ml: row
            .quick_add_ml
            .map_or(0, |ml| i32::try_from(ml).unwrap_or(0)),
        quick_add_label: row
            .quick_add_ml
            .map(|ml| format!("+{ml} ml"))
            .unwrap_or_default()
            .into(),
    }
}

/// Dia da faixa e da Taxa semanal.
fn day(day: &WeekDay) -> DashboardDay {
    let date = day.date;
    let when = format!("{} de {}", date.day(), format::month_name(date.month()));
    let description = match day.percent {
        Some(percent) => format!("{when}, {}% concluído", percent_int(percent)),
        None => format!("{when}, sem hábitos programados"),
    };
    DashboardDay {
        iso: date.to_string().into(),
        initial: format::weekday_initial(date.weekday()).to_string().into(),
        number: date.day().to_string().into(),
        percent_label: percent_text(day.percent).into(),
        fraction: (day.percent.unwrap_or(0.0) / 100.0).clamp(0.0, 1.0) as f32,
        neutral: day.percent.is_none(),
        today: day.is_today,
        description: if day.is_today {
            format!("Hoje, {description}").into()
        } else {
            description.into()
        },
    }
}

fn heat_cell(cell: &HeatmapCell) -> HeatCell {
    let (kind, level) = match cell.kind {
        HeatmapKind::Level(level) => (HeatKind::Level, i32::from(level)),
        HeatmapKind::Future => (HeatKind::Future, 0),
        HeatmapKind::Neutral => (HeatKind::Neutral, 0),
    };
    HeatCell {
        kind,
        level,
        today: cell.is_today,
    }
}

#[cfg(test)]
mod tests {
    use chrono::NaiveDate;
    use ritmo_app::usecases::today::TodayHabit;

    use super::*;

    fn time(h: u32, m: u32) -> NaiveTime {
        NaiveTime::from_hms_opt(h, m, 0).expect("hora válida nos testes")
    }

    fn today_habit(kind: HabitKind, tracking: Tracking) -> TodayHabit {
        TodayHabit {
            id: HabitId(1),
            name: "Hábito".to_owned(),
            kind,
            category: kind,
            icon: "cat-generic".to_owned(),
            color_index: 0,
            tracking,
            unit: None,
            time_of_day: None,
            step_value: None,
            state: HabitDayState::Pending,
            min_reached: false,
            fraction: 0.0,
            progress_value: 0.0,
            goal_ideal: None,
            goal_min: None,
            subtasks_done: 0,
            subtasks_total: 0,
            meals_count: 0,
            manual_done: None,
            note: None,
            blocked_by: None,
            blocked_by_id: None,
        }
    }

    fn row(habit: TodayHabit) -> DashboardRow {
        DashboardRow {
            habit,
            blocked_by: None,
            quick_add_ml: None,
        }
    }

    fn card(kcal: Option<f64>, goal: Option<f64>) -> NutritionCard {
        NutritionCard {
            kcal,
            kcal_goal: goal,
            macros: Vec::new(),
        }
    }

    #[test]
    fn greeting_texts_follow_the_period() {
        assert_eq!(greeting_text(greeting(time(7, 0))), "Bom dia");
        assert_eq!(greeting_text(greeting(time(13, 0))), "Boa tarde");
        assert_eq!(greeting_text(greeting(time(22, 0))), "Boa noite");
    }

    #[test]
    fn percent_shows_a_dash_instead_of_zero_when_there_is_no_data() {
        assert_eq!(percent_text(None), "—");
        assert_eq!(percent_text(Some(0.0)), "0%");
        assert_eq!(percent_text(Some(77.6)), "78%");
        assert_eq!(percent_text(Some(100.0)), "100%");
    }

    #[test]
    fn days_use_the_singular_for_one() {
        assert_eq!(days_text(12), ("12".to_owned(), "dias"));
        assert_eq!(days_text(1), ("1".to_owned(), "dia"));
        assert_eq!(days_text(0), ("0".to_owned(), "dias"));
    }

    #[test]
    fn variation_uses_a_plus_sign_a_real_minus_and_hides_without_a_base() {
        assert_eq!(
            variation_text(Some(4)),
            ("+4 p.p. vs semana anterior".to_owned(), true)
        );
        assert_eq!(
            variation_text(Some(0)),
            ("0 p.p. vs semana anterior".to_owned(), false)
        );
        assert_eq!(
            variation_text(Some(-3)),
            ("\u{2212}3 p.p. vs semana anterior".to_owned(), false)
        );
        assert_eq!(variation_text(None), (String::new(), false));
    }

    #[test]
    fn water_card_texts_match_the_design() {
        let card = WaterCard {
            total_ml: 1750,
            ideal_ml: 3000,
            remaining_ml: 1250,
            fraction: 0.58,
        };
        assert_eq!(
            water_texts(&card),
            ("1,75 L".to_owned(), "de 3 L · restam 1,25 L".to_owned())
        );
    }

    #[test]
    fn water_card_at_or_above_the_goal_has_nothing_left() {
        let card = WaterCard {
            total_ml: 3250,
            ideal_ml: 3000,
            remaining_ml: 0,
            fraction: 1.0,
        };
        assert_eq!(
            water_texts(&card),
            ("3,25 L".to_owned(), "de 3 L · restam 0 L".to_owned())
        );
        assert_eq!(liters_trimmed(2500), "2,5");
        assert_eq!(liters_trimmed(3000), "3");
        assert_eq!(liters_trimmed(10_000), "10");
    }

    #[test]
    fn nutrition_card_texts_show_a_dash_without_kcal() {
        assert_eq!(
            nutrition_texts(&card(Some(1480.0), Some(2400.0))),
            ("1.480".to_owned(), "de 2.400 kcal".to_owned())
        );
        assert_eq!(
            nutrition_texts(&card(None, Some(2400.0))),
            ("—".to_owned(), "de 2.400 kcal".to_owned())
        );
        assert_eq!(
            nutrition_texts(&card(Some(0.0), None)),
            ("0".to_owned(), String::new()),
            "zero digitado é um valor válido"
        );
    }

    #[test]
    fn macro_rows_show_value_over_goal_and_keep_the_letter() {
        let protein = macro_row(&MacroProgress {
            nutrient: Nutrient::Protein,
            grams: 98.0,
            goal: Some(160.0),
        });
        assert_eq!(protein.letter, "P");
        assert_eq!(protein.key, "protein");
        assert_eq!(protein.label, "98/160g");
        assert!((protein.fraction - 0.6125).abs() < 1e-6);

        let fat = macro_row(&MacroProgress {
            nutrient: Nutrient::Fat,
            grams: 44.5,
            goal: None,
        });
        assert_eq!(fat.letter, "G");
        assert_eq!(fat.label, "44,5g");
        assert_eq!(fat.fraction, 0.0);

        let over = macro_row(&MacroProgress {
            nutrient: Nutrient::Carbs,
            grams: 300.0,
            goal: Some(270.0),
        });
        assert_eq!(over.fraction, 1.0, "a barra não passa de 100%");
    }

    #[test]
    fn checkbox_subtitle_is_the_time_then_the_note() {
        let mut habit = today_habit(HabitKind::Generic, Tracking::Checkbox);
        assert_eq!(subtitle(&row(habit.clone()), None), "");
        habit.note = Some("Após o almoço".to_owned());
        assert_eq!(subtitle(&row(habit.clone()), None), "Após o almoço");
        habit.time_of_day = Some(time(7, 0));
        assert_eq!(subtitle(&row(habit), None), "07:00");
    }

    #[test]
    fn subtasks_subtitle_counts_exercises_and_appends_the_time() {
        let mut habit = today_habit(HabitKind::Workout, Tracking::Subtasks);
        habit.subtasks_done = 3;
        habit.subtasks_total = 5;
        assert_eq!(subtitle(&row(habit.clone()), None), "3/5 exercícios");
        habit.time_of_day = Some(time(18, 30));
        assert_eq!(
            subtitle(&row(habit.clone()), None),
            "3/5 exercícios · 18:30"
        );
        habit.kind = HabitKind::Generic;
        assert_eq!(subtitle(&row(habit), None), "3/5 subtarefas · 18:30");
    }

    #[test]
    fn value_habits_show_progress_over_goal_with_the_unit() {
        let mut habit = today_habit(HabitKind::Reading, Tracking::Quantity);
        habit.unit = Some("páginas".to_owned());
        habit.goal_ideal = Some(20.0);
        habit.progress_value = 12.0;
        assert_eq!(subtitle(&row(habit.clone()), None), "12 / 20 páginas");

        habit.kind = HabitKind::Study;
        habit.tracking = Tracking::Duration;
        habit.unit = Some("min".to_owned());
        habit.goal_ideal = Some(45.0);
        habit.progress_value = 45.0;
        assert_eq!(subtitle(&row(habit.clone()), None), "45 / 45 min");

        habit.goal_ideal = None;
        habit.progress_value = 30.0;
        assert_eq!(subtitle(&row(habit), None), "30 min");
    }

    #[test]
    fn water_row_subtitle_uses_thousands_separators() {
        let mut habit = today_habit(HabitKind::Water, Tracking::Counter);
        habit.progress_value = 1750.0;
        habit.goal_ideal = Some(3000.0);
        assert_eq!(subtitle(&row(habit), None), "1.750 / 3.000 ml");
    }

    #[test]
    fn food_row_subtitle_uses_the_card_kcal_and_never_shows_zero_for_missing() {
        let mut habit = today_habit(HabitKind::Food, Tracking::Quantity);
        habit.goal_ideal = Some(2400.0);
        habit.meals_count = 3;
        habit.progress_value = 1480.0;
        let with_kcal = card(Some(1480.0), Some(2400.0));
        assert_eq!(
            subtitle(&row(habit.clone()), Some(&with_kcal)),
            "1.480 / 2.400 kcal · 3 refeições"
        );
        let without = card(None, Some(2400.0));
        habit.progress_value = 0.0;
        habit.meals_count = 1;
        assert_eq!(
            subtitle(&row(habit), Some(&without)),
            "— / 2.400 kcal · 1 refeição"
        );
    }

    #[test]
    fn blocked_rows_say_after_which_habit_and_done_rows_keep_their_progress() {
        let mut blocked_row = row(today_habit(HabitKind::Generic, Tracking::Checkbox));
        blocked_row.blocked_by = Some("Almoço".to_owned());
        assert_eq!(subtitle(&blocked_row, None), "Depois de Almoço");
        let blocked = habit_row(&blocked_row, None);
        assert!(blocked.locked);
        assert!(!blocked.done);

        blocked_row.habit.state = HabitDayState::Done;
        let done = habit_row(&blocked_row, None);
        assert!(!done.locked, "concluído continua desmarcável");
        assert!(done.done);
    }

    #[test]
    fn row_progress_is_only_for_habits_with_a_goal_and_quick_add_follows_the_usecase() {
        let mut habit = today_habit(HabitKind::Water, Tracking::Counter);
        habit.fraction = 0.5833;
        habit.goal_ideal = Some(3000.0);
        let mut water_row = row(habit);
        water_row.quick_add_ml = Some(250);
        let shown = habit_row(&water_row, None);
        assert!((shown.progress - 0.5833).abs() < 1e-4);
        assert_eq!(shown.quick_add_ml, 250);
        assert_eq!(shown.quick_add_label, "+250 ml");
        assert_eq!(shown.kind, Category::Water);

        water_row.quick_add_ml = None;
        let hidden = habit_row(&water_row, None);
        assert_eq!(hidden.quick_add_ml, 0);
        assert_eq!(hidden.quick_add_label, "");

        let mut check = today_habit(HabitKind::Generic, Tracking::Checkbox);
        check.fraction = 1.0;
        assert_eq!(
            habit_row(&row(check), None).progress,
            0.0,
            "checkbox sem barra"
        );
    }

    #[test]
    fn week_day_carries_the_iso_date_the_initial_and_a_readable_description() {
        let monday = NaiveDate::from_ymd_opt(2026, 11, 30).expect("data válida");
        let today = day(&WeekDay {
            date: monday,
            percent: Some(50.0),
            is_today: true,
        });
        assert_eq!(today.iso, "2026-11-30");
        assert_eq!(today.initial, "S");
        assert_eq!(today.number, "30");
        assert_eq!(today.percent_label, "50%");
        assert!(today.today);
        assert!(!today.neutral);
        assert_eq!(today.description, "Hoje, 30 de novembro, 50% concluído");

        let sunday = NaiveDate::from_ymd_opt(2026, 11, 29).expect("data válida");
        let neutral = day(&WeekDay {
            date: sunday,
            percent: None,
            is_today: false,
        });
        assert_eq!(neutral.initial, "D");
        assert_eq!(neutral.percent_label, "—");
        assert!(neutral.neutral);
        assert_eq!(neutral.fraction, 0.0);
        assert_eq!(
            neutral.description,
            "29 de novembro, sem hábitos programados"
        );
    }

    #[test]
    fn heat_cells_keep_level_future_and_neutral_apart() {
        let date = NaiveDate::from_ymd_opt(2026, 11, 30).expect("data válida");
        let cell = |kind, is_today| HeatmapCell {
            date,
            kind,
            is_today,
        };
        let level = heat_cell(&cell(HeatmapKind::Level(3), true));
        assert_eq!(
            (level.kind, level.level, level.today),
            (HeatKind::Level, 3, true)
        );
        assert_eq!(
            heat_cell(&cell(HeatmapKind::Future, false)).kind,
            HeatKind::Future
        );
        assert_eq!(
            heat_cell(&cell(HeatmapKind::Neutral, false)).kind,
            HeatKind::Neutral
        );
    }
}
