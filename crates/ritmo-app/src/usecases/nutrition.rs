//! Alimentação: refeições, refeições salvas, metas e resumo do dia.
//!
//! Regra central: nutriente não informado é ausência de linha, nunca 0. O
//! `NutrientAmounts` do domínio só guarda o informado, e a edição usa
//! `diff_amounts` (campo esvaziado apaga a linha). Zero digitado grava 0.
//!
//! PROVISÓRIO (onda 1): o nome da refeição é obrigatório (o design não define
//! a validação da sheet).

use chrono::{NaiveDate, NaiveTime};
use ritmo_domain::habit::HabitKind;
use ritmo_domain::ids::{MealId, SavedMealId};
use ritmo_domain::nutrition::{
    DaySummary as NutritionSummary, KcalGoals, MacroDistribution, Meal, MealDraft, Nutrient,
    NutrientAmounts, NutritionGoals, SavedMeal, diff_amounts, macro_distribution, summarize_day,
};

use super::checkin::{CheckinResult, capture, finish};
use super::engine::{find_habit_of_kind, minute_precision};
use crate::app::App;
use crate::error::{AppError, AppResult, Entity, ValidationError};

/// Formulário de refeição já normalizado (`normalize_input` do domínio).
#[derive(Debug, Clone, PartialEq)]
pub struct MealInput {
    pub name: String,
    pub time: NaiveTime,
    pub nutrients: NutrientAmounts,
    /// Refeição salva de origem (só informativo, sem vínculo vivo).
    pub saved_meal_id: Option<SavedMealId>,
}

impl MealInput {
    pub fn new(name: impl Into<String>, time: NaiveTime, nutrients: NutrientAmounts) -> Self {
        MealInput {
            name: name.into(),
            time,
            nutrients,
            saved_meal_id: None,
        }
    }
}

/// Refeição gravada e o estado do hábito de alimentação no dia dela.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MealAdded {
    pub meal_id: MealId,
    pub result: CheckinResult,
}

/// Resumo do dia da tela de Alimentação.
#[derive(Debug, Clone, PartialEq)]
pub struct NutritionDay {
    pub date: NaiveDate,
    /// Por horário.
    pub meals: Vec<Meal>,
    /// Totais só do informado, com a nota "Informadas em X de Y refeições".
    pub summary: NutritionSummary,
    /// `None` se nenhum macro foi informado.
    pub macros: Option<MacroDistribution>,
    pub goals: NutritionGoals,
    /// Meta de kcal e a mínima (80%). `None` sem meta de kcal (pendência 9).
    pub kcal_goals: Option<KcalGoals>,
}

fn clean_name(name: &str) -> AppResult<String> {
    let name = name.trim();
    if name.is_empty() {
        Err(ValidationError::EmptyName.into())
    } else {
        Ok(name.to_string())
    }
}

/// Grava uma refeição em `date`. Só os nutrientes informados viram linha.
/// Sem hábito de alimentação, `AppError::MissingHabit(Food)` (decisão D4).
pub fn add_meal(app: &App, date: NaiveDate, input: MealInput) -> AppResult<MealAdded> {
    let name = clean_name(&input.name)?;
    let habit = find_habit_of_kind(app, HabitKind::Food)?;
    let draft = MealDraft {
        saved_meal_id: input.saved_meal_id,
        name,
        time: minute_precision(input.time),
        nutrients: input.nutrients,
    };
    let before = capture(app, habit.id, date)?;
    let meal_id = app
        .store()
        .add_meal(habit.id, date, &draft, app.clock().now())?;
    let result = finish(app, habit.id, date, &before)?;
    Ok(MealAdded { meal_id, result })
}

/// Edita nome, hora e nutrientes. Campo esvaziado apaga a linha do nutriente
/// (nunca vira 0); campo novo ou alterado grava.
pub fn update_meal(
    app: &App,
    meal_id: MealId,
    name: &str,
    time: NaiveTime,
    nutrients: &NutrientAmounts,
) -> AppResult<CheckinResult> {
    let name = clean_name(name)?;
    let existing = app
        .store()
        .meal(meal_id)?
        .ok_or_else(|| AppError::not_found(Entity::Meal, meal_id.0))?;
    let habit = find_habit_of_kind(app, HabitKind::Food)?;

    let changes = diff_amounts(&existing.nutrients, nutrients);
    let before = capture(app, habit.id, existing.date)?;
    app.store()
        .update_meal(meal_id, &name, minute_precision(time), &changes)?;
    finish(app, habit.id, existing.date, &before)
}

/// Exclui a refeição (os nutrientes vão por cascade).
pub fn delete_meal(app: &App, meal_id: MealId) -> AppResult<CheckinResult> {
    let existing = app
        .store()
        .meal(meal_id)?
        .ok_or_else(|| AppError::not_found(Entity::Meal, meal_id.0))?;
    let habit = find_habit_of_kind(app, HabitKind::Food)?;

    let before = capture(app, habit.id, existing.date)?;
    if !app.store().delete_meal(meal_id)? {
        return Err(AppError::not_found(Entity::Meal, meal_id.0));
    }
    finish(app, habit.id, existing.date, &before)
}

/// Usa uma refeição salva com um toque: copia nome e nutrientes (ausente
/// continua ausente) com a hora atual. A cópia é editável e não tem vínculo
/// vivo com a salva.
pub fn use_saved_meal(app: &App, saved_id: SavedMealId, date: NaiveDate) -> AppResult<MealAdded> {
    let saved = app
        .store()
        .saved_meal(saved_id)?
        .ok_or_else(|| AppError::not_found(Entity::SavedMeal, saved_id.0))?;
    let draft = MealDraft::from_saved(&saved, app.clock().now().time());
    add_meal(
        app,
        date,
        MealInput {
            name: draft.name,
            time: draft.time,
            nutrients: draft.nutrients,
            saved_meal_id: draft.saved_meal_id,
        },
    )
}

/// "Salvar como refeição reutilizável": só os nutrientes informados viram linha.
pub fn save_reusable_meal(
    app: &App,
    name: &str,
    nutrients: &NutrientAmounts,
) -> AppResult<SavedMealId> {
    let name = clean_name(name)?;
    app.store()
        .add_saved_meal(&name, nutrients, app.clock().now())
}

pub fn saved_meals(app: &App) -> AppResult<Vec<SavedMeal>> {
    app.store().saved_meals()
}

/// Apaga a refeição salva. As refeições já registradas permanecem.
pub fn delete_saved_meal(app: &App, saved_id: SavedMealId) -> AppResult<()> {
    if app.store().delete_saved_meal(saved_id)? {
        Ok(())
    } else {
        Err(AppError::not_found(Entity::SavedMeal, saved_id.0))
    }
}

/// Metas diárias (`nutrition_goal`), fonte única da meta de kcal (D5).
pub fn nutrition_goals(app: &App) -> AppResult<NutritionGoals> {
    app.store().nutrition_goals()
}

/// Define a meta diária de um nutriente; `None` apaga a meta. Meta não
/// positiva ou não finita é rejeitada. Mudar a meta de kcal recalcula o estado
/// do hábito de alimentação (é derivado), então reagenda os alarmes.
pub fn set_nutrition_goal(app: &App, nutrient: Nutrient, target: Option<f64>) -> AppResult<()> {
    if target.is_some_and(|t| !t.is_finite() || t <= 0.0) {
        return Err(ValidationError::InvalidValue.into());
    }
    app.store().set_nutrition_goal(nutrient, target)?;
    super::reminders::refresh(app);
    Ok(())
}

/// Refeições, totais, macros e metas de `date`.
pub fn day_nutrition(app: &App, date: NaiveDate) -> AppResult<NutritionDay> {
    let meals = app.store().meals_between(date, date)?;
    let summary = summarize_day(&meals, date);
    let goals = app.store().nutrition_goals()?;
    Ok(NutritionDay {
        date,
        macros: macro_distribution(&summary),
        kcal_goals: goals.kcal_goals(),
        meals,
        summary,
        goals,
    })
}

// --- Tela Alimentação ---

use std::collections::BTreeMap;

use chrono::Days;
use ritmo_domain::nutrition::{
    HISTORY_DAYS, HistoryDay, KcalWeek, WEEK_DAYS, kcal_week, meal_history,
};

/// Tudo que a tela de Alimentação mostra de um dia (hoje), de uma vez.
#[derive(Debug, Clone, PartialEq)]
pub struct NutritionOverview {
    /// Refeições do dia (por horário), totais, macros e metas.
    pub day: NutritionDay,
    /// Descrição de uma linha, só das refeições do dia que a têm preenchida.
    pub descriptions: BTreeMap<MealId, String>,
    pub saved: Vec<SavedMeal>,
    /// Últimos 7 dias, terminando em `day.date`.
    pub week: KcalWeek,
    /// Dias anteriores a `day.date` com refeição, do mais recente ao mais antigo.
    pub history: Vec<HistoryDay>,
}

/// Leitura única da tela de Alimentação para `date` (hoje). Só lê.
pub fn nutrition_overview(app: &App, date: NaiveDate) -> AppResult<NutritionOverview> {
    let day = day_nutrition(app, date)?;
    let descriptions = app
        .store()
        .meal_descriptions(date, date)?
        .into_iter()
        .filter_map(|(id, text)| {
            let text = text.trim();
            (!text.is_empty()).then(|| (id, text.to_owned()))
        })
        .collect();
    let saved = saved_meals(app)?;

    let week_start = date
        .checked_sub_days(Days::new(WEEK_DAYS.saturating_sub(1)))
        .unwrap_or(date);
    let totals = app.store().kcal_totals_between(week_start, date)?;
    let week = kcal_week(&totals, date, day.kcal_goals);

    let history_start = date
        .checked_sub_days(Days::new(HISTORY_DAYS))
        .unwrap_or(date);
    let previous = app.store().meals_between(history_start, date)?;
    let history = meal_history(&previous, date);

    Ok(NutritionOverview {
        day,
        descriptions,
        saved,
        week,
        history,
    })
}

// --- Sheet Nova refeição ---

/// Tudo que o sheet Nova refeição precisa para abrir, de uma vez.
#[derive(Debug, Clone, PartialEq)]
pub struct MealSheetData {
    /// Data da refeição: hoje na criação (PROVISÓRIO, S3) e a própria na edição.
    pub date: NaiveDate,
    /// A refeição em edição; `None` = nova.
    pub meal: Option<Meal>,
    pub saved_meals: Vec<SavedMeal>,
    /// Catálogo `nutrient_def`: rótulo e unidade de cada campo, por `sort_order`.
    pub defs: Vec<crate::ports::nutrition::NutrientDef>,
    /// `unit.energy`: só muda o rótulo e a digitação de calorias (a base segue em kcal).
    pub energy_unit: ritmo_domain::units::EnergyUnit,
    /// Total de kcal do dia sem a refeição em edição (0 sem nenhuma kcal informada): a base
    /// da prévia, que não conta a refeição editada em dobro (PROVISÓRIO, S5).
    pub kcal_before: f64,
    /// Meta de kcal (D5); `None` sem meta, e a prévia mostra só o total (PROVISÓRIO, S10).
    pub kcal_goals: Option<KcalGoals>,
}

/// Lê o que o sheet mostra. `editing` com uma refeição que não existe: `NotFound`.
pub fn meal_sheet_data(app: &App, editing: Option<MealId>) -> AppResult<MealSheetData> {
    let meal = match editing {
        Some(id) => Some(
            app.store()
                .meal(id)?
                .ok_or_else(|| AppError::not_found(Entity::Meal, id.0))?,
        ),
        None => None,
    };
    let date = meal.as_ref().map_or_else(|| app.today(), |meal| meal.date);
    let day = day_nutrition(app, date)?;
    let kcal_before = ritmo_domain::nutrition::kcal_without_meal(
        day.summary.total(Nutrient::Kcal),
        meal.as_ref()
            .and_then(|meal| meal.nutrients.get(Nutrient::Kcal)),
    );
    Ok(MealSheetData {
        date,
        meal,
        saved_meals: saved_meals(app)?,
        defs: app.store().nutrient_defs()?,
        energy_unit: super::settings::load_settings(app)?.energy_unit,
        kcal_before,
        kcal_goals: day.kcal_goals,
    })
}

/// Refeição gravada pelo sheet.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MealSubmitted {
    pub meal_id: MealId,
    /// A refeição salva criada por "Salvar como refeição reutilizável".
    pub saved_meal_id: Option<SavedMealId>,
    pub result: CheckinResult,
}

/// Grava o que o sheet validou: cria a refeição de hoje (`editing` = `None`) ou edita
/// a existente (a data e a origem `saved_meal_id` não mudam). `save_reusable` guarda
/// também uma refeição salva, sempre nova, mesmo com nome repetido (PROVISÓRIO, S4).
/// A refeição vai primeiro: sem o hábito de alimentação (D4) nada fica gravado.
pub fn submit_meal(
    app: &App,
    editing: Option<MealId>,
    input: MealInput,
    save_reusable: bool,
) -> AppResult<MealSubmitted> {
    let (meal_id, result) = match editing {
        Some(id) => (
            id,
            update_meal(app, id, &input.name, input.time, &input.nutrients)?,
        ),
        None => {
            let added = add_meal(app, app.today(), input.clone())?;
            (added.meal_id, added.result)
        }
    };
    let saved_meal_id = if save_reusable {
        Some(save_reusable_meal(app, &input.name, &input.nutrients)?)
    } else {
        None
    };
    Ok(MealSubmitted {
        meal_id,
        saved_meal_id,
        result,
    })
}

#[cfg(test)]
mod tests {
    use ritmo_domain::state::HabitDayState;

    use super::*;
    use crate::testing::{TestEnv, food_habit, test_env, time};
    use crate::usecases::habits::{create_habit, delete_habit};
    use crate::usecases::today::today_habits;

    fn env_with_food() -> TestEnv {
        let env = test_env();
        create_habit(&env.app, food_habit()).expect("cria o hábito de alimentação");
        env
    }

    fn amounts(pairs: &[(Nutrient, f64)]) -> NutrientAmounts {
        NutrientAmounts::from_pairs(pairs).expect("valores válidos")
    }

    fn meal_of(env: &TestEnv, id: MealId) -> Meal {
        env.app
            .store()
            .meal(id)
            .expect("lê")
            .expect("refeição existe")
    }

    #[test]
    fn meal_without_nutrients_writes_no_nutrient_row() {
        let env = env_with_food();
        let today = env.app.today();
        let added = add_meal(
            &env.app,
            today,
            MealInput::new("Lanche", time(16, 0), NutrientAmounts::new()),
        )
        .expect("grava");
        let meal = meal_of(&env, added.meal_id);
        assert!(meal.nutrients.is_empty(), "ausência não vira linha");
        assert_eq!(meal.nutrients.get(Nutrient::Kcal), None);
        assert!(
            env.app
                .store()
                .kcal_totals_between(today, today)
                .expect("lê")
                .is_empty(),
            "sem kcal informada o total não existe"
        );
        let day = day_nutrition(&env.app, today).expect("lê");
        assert_eq!(day.summary.meals_in_day, 1);
        assert_eq!(day.summary.total(Nutrient::Kcal), None);
    }

    #[test]
    fn typed_zero_writes_a_row_and_counts_as_informed() {
        let env = env_with_food();
        let today = env.app.today();
        let added = add_meal(
            &env.app,
            today,
            MealInput::new("Café preto", time(8, 0), amounts(&[(Nutrient::Kcal, 0.0)])),
        )
        .expect("grava");
        let meal = meal_of(&env, added.meal_id);
        assert_eq!(meal.nutrients.get(Nutrient::Kcal), Some(0.0));
        assert_eq!(meal.nutrients.len(), 1);
        let day = day_nutrition(&env.app, today).expect("lê");
        assert_eq!(day.summary.total(Nutrient::Kcal), Some(0.0));
        assert_eq!(
            env.app
                .store()
                .kcal_totals_between(today, today)
                .expect("lê"),
            vec![(today, 0.0)]
        );
    }

    #[test]
    fn name_is_required_and_trimmed() {
        let env = env_with_food();
        let today = env.app.today();
        assert_eq!(
            add_meal(
                &env.app,
                today,
                MealInput::new("   ", time(8, 0), NutrientAmounts::new())
            )
            .expect_err("rejeita"),
            AppError::Validation(ValidationError::EmptyName)
        );
        let added = add_meal(
            &env.app,
            today,
            MealInput::new("  Almoço  ", time(12, 30), NutrientAmounts::new()),
        )
        .expect("grava");
        assert_eq!(meal_of(&env, added.meal_id).name, "Almoço");
    }

    #[test]
    fn editing_a_meal_deletes_emptied_fields_and_never_writes_zero() {
        let env = env_with_food();
        let today = env.app.today();
        let added = add_meal(
            &env.app,
            today,
            MealInput::new(
                "Almoço",
                time(12, 30),
                amounts(&[(Nutrient::Kcal, 720.0), (Nutrient::Fiber, 13.0)]),
            ),
        )
        .expect("grava");

        // Fibras esvaziado, proteína nova, kcal alterado.
        update_meal(
            &env.app,
            added.meal_id,
            "Almoço leve",
            time(13, 0),
            &amounts(&[(Nutrient::Kcal, 600.0), (Nutrient::Protein, 40.0)]),
        )
        .expect("edita");
        let meal = meal_of(&env, added.meal_id);
        assert_eq!(meal.name, "Almoço leve");
        assert_eq!(meal.time, time(13, 0));
        assert_eq!(meal.nutrients.get(Nutrient::Kcal), Some(600.0));
        assert_eq!(meal.nutrients.get(Nutrient::Protein), Some(40.0));
        assert_eq!(
            meal.nutrients.get(Nutrient::Fiber),
            None,
            "linha apagada, não 0"
        );
    }

    #[test]
    fn editing_an_unknown_meal_is_not_found() {
        let env = env_with_food();
        let error = update_meal(
            &env.app,
            MealId(77),
            "X",
            time(8, 0),
            &NutrientAmounts::new(),
        )
        .expect_err("rejeita");
        assert_eq!(error, AppError::not_found(Entity::Meal, 77));
    }

    #[test]
    fn day_summary_reports_coverage_when_a_meal_leaves_a_nutrient_out() {
        let env = env_with_food();
        let today = env.app.today();
        let full =
            |kcal: f64, fiber: f64| amounts(&[(Nutrient::Kcal, kcal), (Nutrient::Fiber, fiber)]);
        add_meal(
            &env.app,
            today,
            MealInput::new("Café", time(7, 40), full(420.0, 5.0)),
        )
        .expect("grava");
        add_meal(
            &env.app,
            today,
            MealInput::new("Almoço", time(12, 30), full(720.0, 13.0)),
        )
        .expect("grava");
        add_meal(
            &env.app,
            today,
            MealInput::new("Lanche", time(16, 0), amounts(&[(Nutrient::Kcal, 340.0)])),
        )
        .expect("grava");

        let day = day_nutrition(&env.app, today).expect("lê");
        assert_eq!(day.meals.len(), 3);
        assert_eq!(day.summary.total(Nutrient::Kcal), Some(1480.0));
        let fiber = day
            .summary
            .nutrient(Nutrient::Fiber)
            .expect("fibras informadas");
        assert_eq!(fiber.total, 18.0, "o lanche não entra como 0");
        let note = fiber.coverage_note().expect("há nota");
        assert_eq!((note.informed, note.in_day), (2, 3));
        assert!(
            day.summary.nutrient(Nutrient::Fat).is_none(),
            "ninguém informou gorduras"
        );
    }

    #[test]
    fn using_a_saved_meal_copies_name_and_nutrients_and_keeps_absence() {
        let env = env_with_food();
        let today = env.app.today();
        let saved = save_reusable_meal(
            &env.app,
            "Omelete",
            &amounts(&[(Nutrient::Kcal, 300.0), (Nutrient::Protein, 22.0)]),
        )
        .expect("salva");

        let added = use_saved_meal(&env.app, saved, today).expect("usa");
        let meal = meal_of(&env, added.meal_id);
        assert_eq!(meal.name, "Omelete");
        assert_eq!(meal.nutrients.get(Nutrient::Kcal), Some(300.0));
        assert_eq!(meal.nutrients.get(Nutrient::Protein), Some(22.0));
        assert_eq!(
            meal.nutrients.get(Nutrient::Fat),
            None,
            "ausente continua ausente"
        );
        assert_eq!(meal.time, time(10, 0), "hora atual");

        // Sem vínculo vivo: editar a refeição não muda a salva.
        update_meal(
            &env.app,
            added.meal_id,
            "Omelete",
            time(10, 0),
            &NutrientAmounts::new(),
        )
        .expect("edita");
        let still = env
            .app
            .store()
            .saved_meal(saved)
            .expect("lê")
            .expect("existe");
        assert_eq!(still.nutrients.get(Nutrient::Kcal), Some(300.0));
    }

    #[test]
    fn deleting_a_saved_meal_keeps_the_meals_already_registered() {
        let env = env_with_food();
        let today = env.app.today();
        let saved = save_reusable_meal(&env.app, "Omelete", &amounts(&[(Nutrient::Kcal, 300.0)]))
            .expect("salva");
        let added = use_saved_meal(&env.app, saved, today).expect("usa");
        delete_saved_meal(&env.app, saved).expect("apaga");
        assert!(saved_meals(&env.app).expect("lê").is_empty());
        assert_eq!(meal_of(&env, added.meal_id).name, "Omelete");
        assert_eq!(
            delete_saved_meal(&env.app, saved).expect_err("já apagada"),
            AppError::not_found(Entity::SavedMeal, saved.0)
        );
    }

    #[test]
    fn saved_meal_stores_only_informed_nutrients() {
        let env = env_with_food();
        let saved = save_reusable_meal(&env.app, "Fruta", &amounts(&[(Nutrient::Fiber, 0.0)]))
            .expect("salva");
        let meal = env
            .app
            .store()
            .saved_meal(saved)
            .expect("lê")
            .expect("existe");
        assert_eq!(meal.nutrients.len(), 1);
        assert_eq!(meal.nutrients.get(Nutrient::Fiber), Some(0.0));
        assert_eq!(meal.nutrients.get(Nutrient::Kcal), None);
    }

    #[test]
    fn food_habit_follows_the_kcal_goal_and_the_eighty_percent_minimum() {
        let env = env_with_food();
        let today = env.app.today();
        set_nutrition_goal(&env.app, Nutrient::Kcal, Some(2400.0)).expect("meta");
        let state_after = |env: &TestEnv| today_habits(&env.app, today).expect("lê")[0].clone();

        assert_eq!(state_after(&env).state, HabitDayState::Pending);
        let low = add_meal(
            &env.app,
            today,
            MealInput::new("Café", time(8, 0), amounts(&[(Nutrient::Kcal, 1480.0)])),
        )
        .expect("grava");
        assert_eq!(low.result.state, HabitDayState::Partial);
        assert!(!low.result.min_reached);

        let mid = add_meal(
            &env.app,
            today,
            MealInput::new("Lanche", time(16, 0), amounts(&[(Nutrient::Kcal, 440.0)])),
        )
        .expect("grava");
        assert_eq!(mid.result.progress_value, 1920.0);
        assert!(mid.result.min_reached, "1920 é 80% de 2400");
        assert_eq!(mid.result.state, HabitDayState::Partial);

        let full = add_meal(
            &env.app,
            today,
            MealInput::new("Jantar", time(20, 0), amounts(&[(Nutrient::Kcal, 480.0)])),
        )
        .expect("grava");
        assert_eq!(full.result.state, HabitDayState::Done);
        assert!(full.result.completed_now);

        let after_delete = delete_meal(&env.app, full.meal_id).expect("apaga");
        assert_eq!(after_delete.state, HabitDayState::Partial);
    }

    #[test]
    fn meal_without_kcal_leaves_the_food_habit_pending() {
        let env = env_with_food();
        set_nutrition_goal(&env.app, Nutrient::Kcal, Some(2400.0)).expect("meta");
        let added = add_meal(
            &env.app,
            env.app.today(),
            MealInput::new(
                "Água de coco",
                time(9, 0),
                amounts(&[(Nutrient::Fiber, 1.0)]),
            ),
        )
        .expect("grava");
        assert_eq!(added.result.state, HabitDayState::Pending);
    }

    #[test]
    fn adding_a_meal_without_the_food_habit_asks_for_its_creation() {
        let env = test_env();
        assert_eq!(
            add_meal(
                &env.app,
                env.app.today(),
                MealInput::new("Almoço", time(12, 0), NutrientAmounts::new())
            )
            .expect_err("rejeita"),
            AppError::MissingHabit(HabitKind::Food)
        );
    }

    #[test]
    fn goals_must_be_positive_and_none_removes_them() {
        let env = test_env();
        assert_eq!(
            set_nutrition_goal(&env.app, Nutrient::Kcal, Some(0.0)).expect_err("rejeita"),
            AppError::Validation(ValidationError::InvalidValue)
        );
        set_nutrition_goal(&env.app, Nutrient::Protein, Some(160.0)).expect("meta");
        assert_eq!(
            nutrition_goals(&env.app)
                .expect("lê")
                .target(Nutrient::Protein),
            Some(160.0)
        );
        set_nutrition_goal(&env.app, Nutrient::Protein, None).expect("apaga");
        assert_eq!(
            nutrition_goals(&env.app)
                .expect("lê")
                .target(Nutrient::Protein),
            None
        );
    }

    #[test]
    fn day_nutrition_has_macros_and_kcal_goals() {
        let env = env_with_food();
        let today = env.app.today();
        set_nutrition_goal(&env.app, Nutrient::Kcal, Some(2400.0)).expect("meta");
        add_meal(
            &env.app,
            today,
            MealInput::new(
                "Almoço",
                time(12, 30),
                amounts(&[
                    (Nutrient::Protein, 98.0),
                    (Nutrient::Carbs, 165.0),
                    (Nutrient::Fat, 44.0),
                ]),
            ),
        )
        .expect("grava");
        let day = day_nutrition(&env.app, today).expect("lê");
        let macros = day.macros.expect("há macros");
        assert!(!macros.is_partial());
        assert_eq!(macros.total_kcal, 98.0 * 4.0 + 165.0 * 4.0 + 44.0 * 9.0);
        assert_eq!(day.kcal_goals.expect("meta").min(), 1920.0);
    }

    #[test]
    fn deleting_the_food_habit_deletes_meals_but_keeps_saved_meals_and_goals() {
        let env = test_env();
        let habit = create_habit(&env.app, food_habit()).expect("cria");
        let today = env.app.today();
        set_nutrition_goal(&env.app, Nutrient::Kcal, Some(2400.0)).expect("meta");
        let saved = save_reusable_meal(&env.app, "Omelete", &amounts(&[(Nutrient::Kcal, 300.0)]))
            .expect("salva");
        use_saved_meal(&env.app, saved, today).expect("usa");
        delete_habit(&env.app, habit).expect("exclui");
        assert!(
            env.app
                .store()
                .meals_between(today, today)
                .expect("lê")
                .is_empty()
        );
        assert_eq!(saved_meals(&env.app).expect("lê").len(), 1);
        assert_eq!(
            nutrition_goals(&env.app)
                .expect("lê")
                .target(Nutrient::Kcal),
            Some(2400.0)
        );
        assert!(env.app.store().habits().expect("lê").is_empty());
    }

    // --- Tela Alimentação ---

    fn add_on(
        env: &TestEnv,
        date: NaiveDate,
        name: &str,
        at: NaiveTime,
        pairs: &[(Nutrient, f64)],
    ) {
        add_meal(&env.app, date, MealInput::new(name, at, amounts(pairs))).expect("grava");
    }

    #[test]
    fn overview_of_the_seed_day_has_the_numbers_of_the_screen() {
        use Nutrient::{Carbs, Fat, Fiber, Kcal, Protein};
        let env = env_with_food();
        let today = env.app.today();
        set_nutrition_goal(&env.app, Kcal, Some(2400.0)).expect("meta");
        add_on(
            &env,
            today,
            "Café da manhã",
            time(7, 40),
            &[
                (Kcal, 420.0),
                (Protein, 26.0),
                (Carbs, 38.0),
                (Fat, 18.0),
                (Fiber, 5.0),
            ],
        );
        add_on(
            &env,
            today,
            "Almoço",
            time(12, 30),
            &[
                (Kcal, 720.0),
                (Protein, 52.0),
                (Carbs, 88.0),
                (Fat, 16.0),
                (Fiber, 13.0),
            ],
        );
        add_on(
            &env,
            today,
            "Lanche",
            time(16, 0),
            &[(Kcal, 340.0), (Protein, 20.0), (Carbs, 39.0), (Fat, 10.0)],
        );

        let overview = nutrition_overview(&env.app, today).expect("lê");
        assert_eq!(overview.day.meals.len(), 3);
        assert_eq!(overview.day.summary.total(Kcal), Some(1480.0));
        assert_eq!(overview.day.kcal_goals.expect("meta").ideal(), 2400.0);
        assert!(overview.day.macros.is_some());
        assert_eq!(overview.week.days.len(), 7);
        let last = overview.week.days.last().expect("hoje");
        assert!(last.is_today);
        assert_eq!(last.kcal, Some(1480.0));
        assert_eq!(
            overview.week.average, None,
            "só hoje tem kcal e hoje não entra"
        );
        assert!(overview.history.is_empty());
        assert!(overview.saved.is_empty());
        assert!(
            overview.descriptions.is_empty(),
            "em memória não há descrição"
        );
    }

    #[test]
    fn overview_week_and_history_cover_the_previous_days_only_within_their_windows() {
        use Nutrient::{Carbs, Fat, Kcal, Protein};
        let env = env_with_food();
        let today = env.app.today();
        set_nutrition_goal(&env.app, Kcal, Some(2400.0)).expect("meta");
        add_on(
            &env,
            crate::testing::date(2026, 11, 29),
            "Almoço",
            time(12, 0),
            &[(Kcal, 2110.0), (Protein, 138.0), (Carbs, 240.0)],
        );
        add_on(
            &env,
            crate::testing::date(2026, 11, 28),
            "Almoço",
            time(12, 0),
            &[(Kcal, 2620.0), (Protein, 151.0), (Fat, 92.0)],
        );
        add_on(
            &env,
            crate::testing::date(2026, 11, 20),
            "Almoço",
            time(12, 0),
            &[(Kcal, 1000.0)],
        );

        let overview = nutrition_overview(&env.app, today).expect("lê");
        let kcal: Vec<Option<f64>> = overview.week.days.iter().map(|day| day.kcal).collect();
        assert_eq!(
            kcal,
            [None, None, None, None, Some(2620.0), Some(2110.0), None]
        );
        assert_eq!(overview.week.average, Some((2620.0 + 2110.0) / 2.0));

        let dates: Vec<NaiveDate> = overview.history.iter().map(|day| day.date).collect();
        assert_eq!(
            dates,
            [
                crate::testing::date(2026, 11, 29),
                crate::testing::date(2026, 11, 28)
            ]
        );
        assert_eq!(
            overview.history[0].highlights,
            [(Protein, 138.0), (Carbs, 240.0)]
        );
        assert_eq!(
            overview.history[1].highlights,
            [(Protein, 151.0), (Fat, 92.0)]
        );
    }

    #[test]
    fn overview_lists_the_saved_meals_and_works_for_an_empty_day() {
        let env = env_with_food();
        save_reusable_meal(
            &env.app,
            "Pós-treino",
            &amounts(&[(Nutrient::Kcal, 380.0), (Nutrient::Protein, 35.0)]),
        )
        .expect("salva");
        let overview = nutrition_overview(&env.app, env.app.today()).expect("lê");
        assert_eq!(overview.saved.len(), 1);
        assert_eq!(overview.saved[0].name, "Pós-treino");
        assert!(overview.day.meals.is_empty());
        assert_eq!(overview.day.summary.total(Nutrient::Kcal), None);
        assert!(overview.day.kcal_goals.is_none(), "sem meta cadastrada");
        assert!(overview.week.days.iter().all(|day| day.kcal.is_none()));
    }

    // --- Sheet Nova refeição ---

    mod sheet {
        use ritmo_domain::units::EnergyUnit;

        use super::*;
        use crate::usecases::settings::update_settings;

        fn food_env() -> TestEnv {
            let env = test_env();
            create_habit(&env.app, food_habit()).expect("cria o hábito de alimentação");
            env
        }

        fn kcal_and(pairs: &[(Nutrient, f64)]) -> NutrientAmounts {
            NutrientAmounts::from_pairs(pairs).expect("valores válidos")
        }

        fn stored(env: &TestEnv, id: MealId) -> Meal {
            env.app
                .store()
                .meal(id)
                .expect("lê")
                .expect("refeição existe")
        }

        fn new_meal(name: &str, pairs: &[(Nutrient, f64)]) -> MealInput {
            MealInput::new(name, time(12, 30), kcal_and(pairs))
        }

        #[test]
        fn creating_with_every_field_empty_writes_no_nutrient_row_and_uses_today() {
            let env = food_env();
            let done = submit_meal(&env.app, None, new_meal("Lanche", &[]), false).expect("grava");
            let meal = stored(&env, done.meal_id);
            assert!(meal.nutrients.is_empty(), "vazio é ausência, não 0");
            assert_eq!(meal.date, env.app.today());
            assert_eq!(done.saved_meal_id, None);
            assert!(saved_meals(&env.app).expect("lê").is_empty());
        }

        #[test]
        fn creating_with_a_typed_zero_writes_the_zero_row() {
            let env = food_env();
            let done = submit_meal(
                &env.app,
                None,
                new_meal("Café preto", &[(Nutrient::Kcal, 0.0)]),
                false,
            )
            .expect("grava");
            let meal = stored(&env, done.meal_id);
            assert_eq!(meal.nutrients.get(Nutrient::Kcal), Some(0.0));
            assert_eq!(meal.nutrients.len(), 1);
        }

        #[test]
        fn editing_keeps_the_date_deletes_the_emptied_row_and_keeps_a_typed_zero() {
            let env = food_env();
            let past = crate::testing::date(2026, 11, 29);
            let added = add_meal(
                &env.app,
                past,
                new_meal(
                    "Almoço",
                    &[
                        (Nutrient::Kcal, 720.0),
                        (Nutrient::Fiber, 13.0),
                        (Nutrient::Fat, 16.0),
                    ],
                ),
            )
            .expect("grava");

            // Fibras esvaziado, gorduras digitado como 0, kcal alterado.
            let edited = new_meal(
                "Almoço leve",
                &[(Nutrient::Kcal, 600.0), (Nutrient::Fat, 0.0)],
            );
            let done = submit_meal(&env.app, Some(added.meal_id), edited, false).expect("edita");
            assert_eq!(done.meal_id, added.meal_id);
            let meal = stored(&env, added.meal_id);
            assert_eq!(meal.date, past, "a data não muda na edição");
            assert_eq!(meal.name, "Almoço leve");
            assert_eq!(meal.nutrients.get(Nutrient::Kcal), Some(600.0));
            assert_eq!(meal.nutrients.get(Nutrient::Fat), Some(0.0));
            assert_eq!(meal.nutrients.get(Nutrient::Fiber), None, "linha apagada");
        }

        #[test]
        fn save_as_reusable_stores_only_the_informed_nutrients() {
            let env = food_env();
            let pairs = [(Nutrient::Kcal, 610.0), (Nutrient::Fiber, 0.0)];
            let done =
                submit_meal(&env.app, None, new_meal("Jantar", &pairs), true).expect("grava");
            let saved = saved_meals(&env.app).expect("lê");
            assert_eq!(saved.len(), 1);
            assert_eq!(Some(saved[0].id), done.saved_meal_id);
            assert_eq!(saved[0].name, "Jantar");
            assert_eq!(saved[0].nutrients.len(), 2);
            assert_eq!(saved[0].nutrients.get(Nutrient::Fiber), Some(0.0));
            assert_eq!(saved[0].nutrients.get(Nutrient::Protein), None);
        }

        #[test]
        fn saving_again_with_the_same_name_creates_another_saved_meal() {
            let env = food_env();
            let pairs = [(Nutrient::Kcal, 610.0)];
            let first =
                submit_meal(&env.app, None, new_meal("Jantar", &pairs), true).expect("grava");
            let second =
                submit_meal(&env.app, None, new_meal("Jantar", &pairs), true).expect("grava");
            let saved = saved_meals(&env.app).expect("lê");
            assert_eq!(saved.len(), 2, "não sobrescreve");
            assert_ne!(first.saved_meal_id, second.saved_meal_id);
        }

        #[test]
        fn a_meal_made_from_a_saved_one_has_no_live_link_to_it() {
            let env = food_env();
            let saved = save_reusable_meal(
                &env.app,
                "Pós-treino",
                &kcal_and(&[(Nutrient::Kcal, 380.0), (Nutrient::Protein, 35.0)]),
            )
            .expect("salva");
            let mut input = new_meal("Pós-treino", &[(Nutrient::Kcal, 380.0)]);
            input.saved_meal_id = Some(saved);
            let done = submit_meal(&env.app, None, input, false).expect("grava");
            let meal = stored(&env, done.meal_id);
            assert_eq!(
                meal.nutrients.get(Nutrient::Protein),
                None,
                "campo esvaziado"
            );
            let origin = env
                .app
                .store()
                .saved_meal(saved)
                .expect("lê")
                .expect("existe");
            assert_eq!(origin.nutrients.get(Nutrient::Protein), Some(35.0));
        }

        #[test]
        fn without_the_food_habit_nothing_is_written_not_even_the_reusable_meal() {
            let env = test_env();
            let error =
                submit_meal(&env.app, None, new_meal("Almoço", &[]), true).expect_err("rejeita");
            assert_eq!(error, AppError::MissingHabit(HabitKind::Food));
            assert!(saved_meals(&env.app).expect("lê").is_empty());
        }

        #[test]
        fn an_empty_name_is_rejected_and_nothing_is_written() {
            let env = food_env();
            let error =
                submit_meal(&env.app, None, new_meal("   ", &[]), true).expect_err("rejeita");
            assert_eq!(error, AppError::Validation(ValidationError::EmptyName));
            assert!(saved_meals(&env.app).expect("lê").is_empty());
            let today = env.app.today();
            assert!(
                env.app
                    .store()
                    .meals_between(today, today)
                    .expect("lê")
                    .is_empty()
            );
        }

        #[test]
        fn editing_an_unknown_meal_is_not_found() {
            let env = food_env();
            let error = submit_meal(&env.app, Some(MealId(99)), new_meal("X", &[]), false)
                .expect_err("rejeita");
            assert_eq!(error, AppError::not_found(Entity::Meal, 99));
        }

        #[test]
        fn sheet_data_of_a_new_meal_has_today_the_saved_meals_the_catalog_and_the_goal() {
            let env = food_env();
            set_nutrition_goal(&env.app, Nutrient::Kcal, Some(2400.0)).expect("meta");
            save_reusable_meal(
                &env.app,
                "Café padrão",
                &kcal_and(&[(Nutrient::Kcal, 420.0)]),
            )
            .expect("salva");
            add_meal(
                &env.app,
                env.app.today(),
                new_meal("Almoço", &[(Nutrient::Kcal, 1480.0)]),
            )
            .expect("grava");

            let data = meal_sheet_data(&env.app, None).expect("lê");
            assert_eq!(data.date, env.app.today());
            assert!(data.meal.is_none());
            assert_eq!(data.saved_meals.len(), 1);
            assert_eq!(data.defs.len(), 7);
            assert_eq!(data.defs[0].label, "Calorias");
            assert_eq!(data.energy_unit, EnergyUnit::Kcal);
            assert_eq!(data.kcal_before, 1480.0);
            assert_eq!(data.kcal_goals.expect("meta").ideal(), 2400.0);
        }

        #[test]
        fn sheet_data_of_an_edit_discounts_the_old_kcal_of_that_meal() {
            let env = food_env();
            let today = env.app.today();
            let first = add_meal(
                &env.app,
                today,
                new_meal("Café", &[(Nutrient::Kcal, 420.0)]),
            )
            .expect("grava");
            add_meal(
                &env.app,
                today,
                new_meal("Almoço", &[(Nutrient::Kcal, 720.0)]),
            )
            .expect("grava");

            let data = meal_sheet_data(&env.app, Some(first.meal_id)).expect("lê");
            assert_eq!(data.meal.expect("em edição").name, "Café");
            assert_eq!(data.kcal_before, 720.0, "sem os 420 do café");
        }

        #[test]
        fn sheet_data_of_an_edit_uses_the_date_of_the_meal() {
            let env = food_env();
            let past = crate::testing::date(2026, 11, 28);
            let added = add_meal(
                &env.app,
                past,
                new_meal("Almoço", &[(Nutrient::Kcal, 900.0)]),
            )
            .expect("grava");
            let data = meal_sheet_data(&env.app, Some(added.meal_id)).expect("lê");
            assert_eq!(data.date, past);
            assert_eq!(data.kcal_before, 0.0, "só havia esta refeição no dia");
        }

        #[test]
        fn sheet_data_keeps_the_day_total_when_the_edited_meal_has_no_kcal() {
            let env = food_env();
            let today = env.app.today();
            add_meal(
                &env.app,
                today,
                new_meal("Almoço", &[(Nutrient::Kcal, 700.0)]),
            )
            .expect("grava");
            let plain = add_meal(&env.app, today, new_meal("Água de coco", &[])).expect("grava");
            let data = meal_sheet_data(&env.app, Some(plain.meal_id)).expect("lê");
            assert_eq!(data.kcal_before, 700.0);
        }

        #[test]
        fn sheet_data_without_kcal_goal_or_meals_starts_at_zero() {
            let env = food_env();
            let data = meal_sheet_data(&env.app, None).expect("lê");
            assert_eq!(data.kcal_before, 0.0);
            assert!(data.kcal_goals.is_none());
            assert!(data.saved_meals.is_empty());
        }

        #[test]
        fn sheet_data_of_an_unknown_meal_is_not_found() {
            let env = food_env();
            assert_eq!(
                meal_sheet_data(&env.app, Some(MealId(7))).expect_err("rejeita"),
                AppError::not_found(Entity::Meal, 7)
            );
        }

        #[test]
        fn sheet_data_reads_the_energy_unit_setting() {
            let env = food_env();
            update_settings(&env.app, |settings| settings.energy_unit = EnergyUnit::Kj)
                .expect("atualiza");
            let data = meal_sheet_data(&env.app, None).expect("lê");
            assert_eq!(data.energy_unit, EnergyUnit::Kj);
        }
    }
}
