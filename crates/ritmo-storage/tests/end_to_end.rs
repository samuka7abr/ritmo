//! Ponta a ponta: `SqliteStore` em memória com o seed de 2026-11-30 por baixo
//! da `App` de `ritmo-app` (relógio fixo em 2026-11-30 10:00, `NullPlatform`).
//! Os números vêm de `docs/dados/seed.md`: água 1.750 ml, 1.480 kcal, sequência
//! atual 12 e recorde 34.

use ritmo_app::testing::{at, date, time};
use ritmo_app::usecases::checkin::toggle_checkbox;
use ritmo_app::usecases::nutrition::{MealInput, add_meal, day_nutrition, update_meal};
use ritmo_app::usecases::today::{TodayView, today_view};
use ritmo_app::usecases::water::{add_water, undo_water, water_total};
use ritmo_app::{App, FixedClock, NullPlatform};
use ritmo_domain::habit::HabitKind;
use ritmo_domain::ids::HabitId;
use ritmo_domain::nutrition::{Nutrient, NutrientAmounts};
use ritmo_domain::state::HabitDayState;
use ritmo_storage::SqliteStore;
use ritmo_storage::seed::REFERENCE_DATE;

fn seeded_app() -> App {
    let store = SqliteStore::open_in_memory().expect("banco em memória");
    store.seed_reference(REFERENCE_DATE).expect("seed");
    App::new(
        Box::new(store),
        Box::new(FixedClock::new(at(date(2026, 11, 30), 10, 0))),
        Box::new(NullPlatform::new()),
    )
}

fn row_of_kind(view: &TodayView, kind: HabitKind) -> &ritmo_app::usecases::today::TodayHabit {
    view.habits
        .iter()
        .find(|h| h.kind == kind)
        .unwrap_or_else(|| panic!("hábito {kind:?} na lista de hoje"))
}

fn amounts(pairs: &[(Nutrient, f64)]) -> NutrientAmounts {
    NutrientAmounts::from_pairs(pairs).expect("quantidades válidas")
}

#[test]
fn today_view_reproduces_the_seed_numbers() {
    let app = seeded_app();
    let view = today_view(&app).expect("lê o dia");
    assert_eq!(view.date, date(2026, 11, 30));

    // Segunda: Meditação, Sono, Inglês, Creatina, Upper Body, Alimentação,
    // Hidratação e Leitura. Corrida e Diário de gratidão estão pausados.
    assert_eq!(view.habits.len(), 8);
    assert_eq!(view.summary.scheduled, 8);
    assert_eq!(view.summary.done, 4);

    let water = row_of_kind(&view, HabitKind::Water);
    assert_eq!(water.progress_value, 1750.0);
    assert_eq!(water.goal_ideal, Some(3000.0));
    assert_eq!(water.goal_min, Some(2400.0));
    assert_eq!(water.state, HabitDayState::Partial);
    assert!(!water.min_reached, "1.750 < mínima de 2.400");

    let food = row_of_kind(&view, HabitKind::Food);
    assert_eq!(food.progress_value, 1480.0);
    assert_eq!(
        food.goal_ideal,
        Some(2400.0),
        "a meta vem de nutrition_goal"
    );
    assert_eq!(food.goal_min, Some(1920.0), "mínima = 80% da meta");
    assert_eq!(food.meals_count, 3);
    assert_eq!(food.state, HabitDayState::Partial);

    let upper_body = view
        .habits
        .iter()
        .find(|h| h.name == "Upper Body")
        .expect("Upper Body hoje");
    assert_eq!(
        (upper_body.subtasks_done, upper_body.subtasks_total),
        (3, 5)
    );
    assert_eq!(upper_body.state, HabitDayState::Partial);

    assert_eq!(view.streaks.current, 12, "sequência atual");
    assert_eq!(view.streaks.record, 34, "recorde");
}

#[test]
fn checkbox_toggle_writes_and_deletes_the_habit_log_row() {
    let app = seeded_app();
    let today = app.today();
    let meditation = HabitId(1);
    assert!(
        app.store()
            .habit_log(meditation, today)
            .expect("lê")
            .is_some_and(|log| log.value == Some(1.0))
    );

    // Desmarcar apaga a linha (D6); marcar de novo grava value = 1.
    let result = toggle_checkbox(&app, meditation, today).expect("desmarca");
    assert_eq!(result.state, HabitDayState::Pending);
    assert_eq!(app.store().habit_log(meditation, today).expect("lê"), None);

    let result = toggle_checkbox(&app, meditation, today).expect("marca");
    assert_eq!(result.state, HabitDayState::Done);
    assert!(result.completed_now);
    let log = app
        .store()
        .habit_log(meditation, today)
        .expect("lê")
        .expect("linha de hoje");
    assert_eq!(log.value, Some(1.0));

    let view = today_view(&app).expect("lê o dia");
    assert_eq!(view.summary.done, 4);
    assert_eq!(view.streaks.current, 12);
}

#[test]
fn add_water_and_undo_water_are_one_row_per_tap() {
    let app = seeded_app();
    let today = app.today();
    assert_eq!(water_total(&app, today).expect("lê"), 1750);

    let added = add_water(&app, 250).expect("toque");
    assert_eq!(added.total_ml, 2000);
    assert_eq!(added.result.progress_value, 2000.0);
    let entry = app
        .store()
        .water_entry(added.entry_id)
        .expect("lê")
        .expect("linha criada");
    assert_eq!(
        (entry.date, entry.time, entry.ml),
        (today, time(10, 0), 250)
    );
    assert_eq!(app.store().water_entries(today).expect("lê").len(), 6);

    // Desfazer apaga exatamente aquela linha.
    undo_water(&app, added.entry_id).expect("desfaz");
    assert_eq!(app.store().water_entry(added.entry_id).expect("lê"), None);
    assert_eq!(water_total(&app, today).expect("lê"), 1750);
    assert_eq!(app.store().water_entries(today).expect("lê").len(), 5);
    assert_eq!(
        app.store().water_totals_between(today, today).expect("lê"),
        [(today, 1750)]
    );
}

#[test]
fn a_meal_without_nutrients_writes_no_nutrient_row_and_changes_no_total() {
    let app = seeded_app();
    let today = app.today();

    let added = add_meal(
        &app,
        today,
        MealInput::new("Ceia", time(21, 0), NutrientAmounts::new()),
    )
    .expect("refeição");
    let meal = app
        .store()
        .meal(added.meal_id)
        .expect("lê")
        .expect("refeição gravada");
    assert!(meal.nutrients.is_empty(), "nenhuma linha em meal_nutrient");
    for nutrient in Nutrient::ALL {
        assert_eq!(
            meal.nutrients.get(nutrient),
            None,
            "{nutrient:?} é ausência, não 0"
        );
    }

    // O total de kcal não muda; a nota passa a dizer "3 de 4 refeições".
    assert_eq!(
        app.store().kcal_totals_between(today, today).expect("lê"),
        [(today, 1480.0)]
    );
    let day = day_nutrition(&app, today).expect("lê");
    assert_eq!(day.summary.meals_in_day, 4);
    let kcal = day
        .summary
        .nutrient(Nutrient::Kcal)
        .expect("kcal informada");
    assert_eq!(
        (kcal.total, kcal.meals_with_value, kcal.meals_in_day),
        (1480.0, 3, 4)
    );
    let fiber = day
        .summary
        .nutrient(Nutrient::Fiber)
        .expect("fibras informadas");
    assert_eq!(
        (fiber.total, fiber.meals_with_value, fiber.meals_in_day),
        (18.0, 2, 4)
    );

    let view = today_view(&app).expect("lê o dia");
    let food = row_of_kind(&view, HabitKind::Food);
    assert_eq!(food.progress_value, 1480.0);
    assert_eq!(food.meals_count, 4);
}

#[test]
fn typed_zero_is_stored_and_clearing_the_field_removes_the_row() {
    let app = seeded_app();
    let today = app.today();

    // Fibra 0 digitada é valor: entra como informada (3 de 4), soma 0.
    let added = add_meal(
        &app,
        today,
        MealInput::new(
            "Chá",
            time(21, 30),
            amounts(&[(Nutrient::Kcal, 20.0), (Nutrient::Fiber, 0.0)]),
        ),
    )
    .expect("refeição");
    let stored = app
        .store()
        .meal(added.meal_id)
        .expect("lê")
        .expect("existe");
    assert_eq!(stored.nutrients.get(Nutrient::Fiber), Some(0.0));
    let day = day_nutrition(&app, today).expect("lê");
    let fiber = day.summary.nutrient(Nutrient::Fiber).expect("fibras");
    assert_eq!(
        (fiber.total, fiber.meals_with_value, fiber.meals_in_day),
        (18.0, 3, 4)
    );
    assert_eq!(day.summary.total(Nutrient::Kcal), Some(1500.0));

    // Esvaziar o campo na edição apaga a linha: nunca vira 0.
    update_meal(
        &app,
        added.meal_id,
        "Chá",
        time(21, 30),
        &amounts(&[(Nutrient::Kcal, 20.0)]),
    )
    .expect("edita");
    let stored = app
        .store()
        .meal(added.meal_id)
        .expect("lê")
        .expect("existe");
    assert_eq!(stored.nutrients.get(Nutrient::Fiber), None);
    assert_eq!(stored.nutrients.get(Nutrient::Kcal), Some(20.0));
    let day = day_nutrition(&app, today).expect("lê");
    let fiber = day.summary.nutrient(Nutrient::Fiber).expect("fibras");
    assert_eq!(
        (fiber.total, fiber.meals_with_value, fiber.meals_in_day),
        (18.0, 2, 4)
    );
}

// --- Tela Alimentação ---

use ritmo_app::usecases::nutrition::nutrition_overview;

#[test]
fn nutrition_overview_reproduces_the_seed_screen() {
    let app = seeded_app();
    let today = app.today();
    let overview = nutrition_overview(&app, today).expect("lê a tela");

    // Hoje: 3 refeições, 1.480 kcal, anel de 1.480 de 2.400.
    assert_eq!(overview.day.meals.len(), 3);
    assert_eq!(overview.day.summary.total(Nutrient::Kcal), Some(1480.0));
    assert_eq!(
        overview.day.kcal_goals.expect("meta de kcal").ideal(),
        2400.0
    );

    // A descrição de uma linha vem da coluna `meal.description` (só as de hoje).
    let first = overview.day.meals.first().expect("café da manhã");
    assert_eq!(first.name, "Café da manhã");
    assert_eq!(
        overview.descriptions.get(&first.id).map(String::as_str),
        Some("Ovos mexidos, pão integral e café")
    );
    assert_eq!(overview.descriptions.len(), 3);

    // Refeições salvas do seed, por id.
    assert_eq!(overview.saved.len(), 4);
    assert_eq!(overview.saved[0].name, "Café padrão");

    // Últimos 7 dias: o histórico sintético informa kcal em todos os dias fechados.
    assert_eq!(overview.week.days.len(), 7);
    let (closed, current) = overview.week.days.split_at(6);
    assert!(closed.iter().all(|day| day.kcal.is_some()));
    assert_eq!(current[0].kcal, Some(1480.0));
    assert!(current[0].is_today);
    assert!(overview.week.average.is_some());

    // Histórico: os 7 dias antes de hoje, mais recente primeiro, sem hoje.
    assert_eq!(overview.history.len(), 7);
    assert_eq!(overview.history[0].date, date(2026, 11, 29));
    assert!(overview.history.iter().all(|day| day.date < today));
    assert!(overview.history.iter().all(|day| day.meals >= 3));
}
