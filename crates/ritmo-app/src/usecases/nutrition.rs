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
}
