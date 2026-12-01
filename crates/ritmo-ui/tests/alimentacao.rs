//! Fluxo da tela de Alimentação pelos callbacks do `AlimentacaoState` e do `Nav` (os mesmos que
//! os botões chamam), com o backend de teste do Slint (sem display) e um `App` em memória. Um
//! único `#[test]`: o backend só inicializa uma vez por processo.

use std::rc::Rc;

use ritmo_app::testing::{food_habit, test_env, time};
use ritmo_app::usecases::habits::create_habit;
use ritmo_app::usecases::nutrition::{MealInput, add_meal, save_reusable_meal, set_nutrition_goal};
use ritmo_app::usecases::settings::update_settings;
use ritmo_domain::ids::MealId;
use ritmo_domain::nutrition::{Nutrient, NutrientAmounts};
use ritmo_domain::units::EnergyUnit;
use ritmo_ui::nav::Sheet as NavSheet;
use ritmo_ui::{AlimentacaoMeal, AlimentacaoState, Nav, Screen, Sheet, Ui};
use slint::{ComponentHandle, Model};

fn amounts(pairs: &[(Nutrient, f64)]) -> NutrientAmounts {
    NutrientAmounts::from_pairs(pairs).expect("valores válidos")
}

fn meal(state: &AlimentacaoState<'_>, index: usize) -> AlimentacaoMeal {
    state.get_meals().row_data(index).expect("refeição")
}

fn meal_names(state: &AlimentacaoState<'_>) -> Vec<String> {
    state
        .get_meals()
        .iter()
        .map(|meal| meal.name.to_string())
        .collect()
}

#[test]
fn nutrition_screen_flow_open_edit_reload_saved_meal_and_units() {
    i_slint_backend_testing::init_no_event_loop();

    let env = test_env();
    create_habit(&env.app, food_habit()).expect("cria o hábito de alimentação");
    set_nutrition_goal(&env.app, Nutrient::Kcal, Some(2400.0)).expect("meta de kcal");
    let app = Rc::new(env.app);
    let today = app.today();
    add_meal(
        &app,
        today,
        MealInput::new(
            "Café da manhã",
            time(7, 40),
            amounts(&[
                (Nutrient::Kcal, 420.0),
                (Nutrient::Protein, 26.0),
                (Nutrient::Carbs, 38.0),
                (Nutrient::Fat, 18.0),
                (Nutrient::Fiber, 5.0),
            ]),
        ),
    )
    .expect("grava");
    let saved = save_reusable_meal(
        &app,
        "Pós-treino",
        &amounts(&[(Nutrient::Kcal, 380.0), (Nutrient::Protein, 35.0)]),
    )
    .expect("salva");

    let ui = Ui::new(Rc::clone(&app)).expect("janela");
    let window = ui.window();
    let nav = window.global::<Nav>();
    let state = window.global::<AlimentacaoState>();

    // Abrir pelo Nav preenche o State.
    nav.invoke_open_nutrition();
    assert_eq!(nav.get_screen(), Screen::Nutrition);
    assert_eq!(state.get_error().as_str(), "");
    assert_eq!(state.get_date_label().as_str(), "Hoje, 30 nov");
    assert_eq!(state.get_kcal_total().as_str(), "420");
    assert_eq!(state.get_kcal_goal_text().as_str(), "de 2.400 kcal");
    assert_eq!(state.get_remaining().as_str(), "1.980 kcal");
    assert_eq!(state.get_meals_count().as_str(), "1");
    assert_eq!(meal_names(&state), ["Café da manhã"]);
    assert_eq!(meal(&state, 0).chips.row_count(), 4);
    assert_eq!(state.get_saved().row_count(), 1);
    assert_eq!(
        state
            .get_saved()
            .row_data(0)
            .expect("salva")
            .subtitle
            .as_str(),
        "380 kcal · 1 nutriente"
    );
    assert_eq!(state.get_days().row_count(), 7);
    assert_eq!(
        state.get_average_label().as_str(),
        "Média —",
        "só hoje tem kcal"
    );
    assert!(state.get_goal_visible());
    assert_eq!(state.get_history().row_count(), 0);
    assert!(state.get_distribution_visible());

    // Card de refeição: abre o sheet em modo edição, com o id da refeição.
    let first_id = meal(&state, 0).id;
    nav.invoke_open_meal_sheet(first_id);
    assert_eq!(nav.get_sheet(), Sheet::Meal);
    assert_eq!(
        ui.ctx().nav.borrow().sheet(),
        Some(&NavSheet::Meal(Some(MealId(i64::from(first_id)))))
    );

    // `Adicionar refeição`: o mesmo sheet em modo criação (id 0).
    nav.invoke_open_meal_sheet(0);
    assert_eq!(ui.ctx().nav.borrow().sheet(), Some(&NavSheet::Meal(None)));

    // Uma refeição gravada com o sheet aberto aparece quando ele fecha: a tela recarrega.
    add_meal(
        &app,
        today,
        MealInput::new(
            "Almoço",
            time(12, 30),
            amounts(&[(Nutrient::Kcal, 720.0), (Nutrient::Protein, 52.0)]),
        ),
    )
    .expect("grava");
    assert_eq!(state.get_meals().row_count(), 1, "ainda não recarregou");
    nav.invoke_close_sheet();
    assert_eq!(nav.get_sheet(), Sheet::None);
    assert_eq!(nav.get_screen(), Screen::Nutrition);
    assert_eq!(meal_names(&state), ["Café da manhã", "Almoço"]);
    assert_eq!(state.get_kcal_total().as_str(), "1.140");
    assert_eq!(state.get_remaining().as_str(), "1.260 kcal");

    // `+ Adicionar` de refeição salva: cria a refeição de hoje com a hora atual (10:00) e recarrega.
    state.invoke_add_saved(i32::try_from(saved.0).expect("id pequeno"));
    assert_eq!(
        meal_names(&state),
        ["Café da manhã", "Pós-treino", "Almoço"]
    );
    assert_eq!(meal(&state, 1).time.as_str(), "10:00");
    assert_eq!(meal(&state, 1).kcal.as_str(), "380");
    assert_eq!(state.get_kcal_total().as_str(), "1.520");
    assert_eq!(state.get_meals_count().as_str(), "3");
    assert_eq!(state.get_error().as_str(), "");

    // Refeição salva que já não existe: a mensagem aparece e nada é criado.
    state.invoke_add_saved(999);
    assert_ne!(state.get_error().as_str(), "");
    assert_eq!(state.get_meals().row_count(), 3);
    // Sair e voltar relê a tela e limpa a mensagem.
    nav.invoke_back();
    assert_eq!(nav.get_screen(), Screen::None);
    nav.invoke_open_nutrition();
    assert_eq!(state.get_error().as_str(), "");

    // `unit.energy = kJ` converte só a exibição.
    update_settings(&app, |settings| settings.energy_unit = EnergyUnit::Kj).expect("unidade");
    nav.invoke_back();
    nav.invoke_open_nutrition();
    assert_eq!(state.get_kcal_total().as_str(), "6.360");
    assert_eq!(state.get_kcal_goal_text().as_str(), "de 10.042 kJ");
    assert_eq!(meal(&state, 1).kcal_unit.as_str(), "kJ");
    assert_eq!(state.get_goal_label().as_str(), "meta 10.042");

    // Sem o hábito de alimentação, `+ Adicionar` abre a criação dele (decisão D4).
    let empty = test_env();
    let saved_without_habit =
        save_reusable_meal(&empty.app, "Omelete", &amounts(&[(Nutrient::Kcal, 300.0)]))
            .expect("salva");
    let empty_ui = Ui::new(Rc::new(empty.app)).expect("janela");
    let empty_nav = empty_ui.window().global::<Nav>();
    let empty_state = empty_ui.window().global::<AlimentacaoState>();
    empty_nav.invoke_open_nutrition();
    assert_eq!(empty_state.get_kcal_total().as_str(), "—");
    assert_eq!(empty_state.get_remaining().as_str(), "—");
    assert_eq!(empty_state.get_meals().row_count(), 0);
    assert_eq!(empty_state.get_nutrients().row_count(), 0);
    assert!(!empty_state.get_distribution_visible());
    assert_eq!(empty_state.get_history().row_count(), 0);
    empty_state.invoke_add_saved(i32::try_from(saved_without_habit.0).expect("id pequeno"));
    assert_eq!(empty_nav.get_screen(), Screen::HabitForm);
}
