//! Sheet Nova refeição pelos callbacks do `SheetNovaRefeicaoState` (os mesmos que os campos e os
//! botões chamam), com o backend de teste do Slint (sem display) e um `App` em memória. Um único
//! `#[test]`: o backend só inicializa uma vez por processo.

use std::rc::Rc;

use ritmo_app::App;
use ritmo_app::testing::{food_habit, test_env, time};
use ritmo_app::usecases::habits::create_habit;
use ritmo_app::usecases::nutrition::{
    MealInput, add_meal, save_reusable_meal, saved_meals, set_nutrition_goal,
};
use ritmo_app::usecases::settings::update_settings;
use ritmo_domain::ids::MealId;
use ritmo_domain::nutrition::{Meal, Nutrient, NutrientAmounts};
use ritmo_domain::units::EnergyUnit;
use ritmo_ui::{Nav, Screen, Sheet, SheetNovaRefeicaoState, Ui};
use slint::{ComponentHandle, Model};

fn amounts(pairs: &[(Nutrient, f64)]) -> NutrientAmounts {
    NutrientAmounts::from_pairs(pairs).expect("valores válidos")
}

/// Refeições de hoje, por horário.
fn meals(app: &App) -> Vec<Meal> {
    let today = app.today();
    app.store().meals_between(today, today).expect("lê")
}

fn meal_named(app: &App, name: &str) -> Meal {
    meals(app)
        .into_iter()
        .find(|meal| meal.name == name)
        .unwrap_or_else(|| panic!("refeição {name:?} não encontrada"))
}

fn slint_id(id: MealId) -> i32 {
    i32::try_from(id.0).expect("id pequeno")
}

/// Escreve o texto como o `TextInput` faria (a propriedade muda) e avisa o Rust.
fn type_in(state: &SheetNovaRefeicaoState<'_>, key: &str, text: &str) {
    match key {
        "name" => state.set_name_text(text.into()),
        "time" => state.set_time_text(text.into()),
        "kcal" => state.set_kcal_text(text.into()),
        "protein" => state.set_protein_text(text.into()),
        "carbs" => state.set_carbs_text(text.into()),
        "fat" => state.set_fat_text(text.into()),
        "fiber" => state.set_fiber_text(text.into()),
        "sodium" => state.set_sodium_text(text.into()),
        "sugar" => state.set_sugar_text(text.into()),
        other => panic!("campo desconhecido {other:?}"),
    }
    state.invoke_field_edited(key.into(), text.into());
}

fn amount_error(state: &SheetNovaRefeicaoState<'_>, index: usize) -> String {
    state
        .get_amount_errors()
        .row_data(index)
        .expect("um erro por nutriente")
        .to_string()
}

fn label(state: &SheetNovaRefeicaoState<'_>, index: usize) -> String {
    state
        .get_labels()
        .row_data(index)
        .expect("rótulo")
        .to_string()
}

fn unit(state: &SheetNovaRefeicaoState<'_>, index: usize) -> String {
    state
        .get_units()
        .row_data(index)
        .expect("unidade")
        .to_string()
}

/// App com o hábito de alimentação, meta de 2.400 kcal e o Almoço do dia (1.480 kcal, 13 g de
/// fibras). Devolve também o id do Almoço.
fn app_with_lunch() -> (Rc<App>, MealId) {
    let env = test_env();
    create_habit(&env.app, food_habit()).expect("cria o hábito de alimentação");
    set_nutrition_goal(&env.app, Nutrient::Kcal, Some(2400.0)).expect("meta");
    let lunch = add_meal(
        &env.app,
        env.app.today(),
        MealInput::new(
            "Almoço",
            time(12, 30),
            amounts(&[(Nutrient::Kcal, 1480.0), (Nutrient::Fiber, 13.0)]),
        ),
    )
    .expect("grava");
    (Rc::new(env.app), lunch.meal_id)
}

#[test]
fn meal_sheet_creates_edits_validates_and_deletes_through_its_callbacks() {
    i_slint_backend_testing::init_no_event_loop();

    let (app, lunch) = app_with_lunch();
    let post_workout = save_reusable_meal(
        &app,
        "Pós-treino",
        &amounts(&[(Nutrient::Kcal, 380.0), (Nutrient::Protein, 35.0)]),
    )
    .expect("salva");
    let ui = Ui::new(app.clone()).expect("janela");
    let window = ui.window();
    let nav = window.global::<Nav>();
    let state = window.global::<SheetNovaRefeicaoState>();

    // ---- Criação: abre vazio, com a hora do relógio do app e a prévia do dia ----
    nav.invoke_open_nutrition();
    nav.invoke_open_meal_sheet(0);
    assert_eq!(nav.get_sheet(), Sheet::Meal);
    assert_eq!(
        nav.get_screen(),
        Screen::Nutrition,
        "o sheet fica sobre a tela"
    );
    assert_eq!(state.get_meal_id(), 0);
    assert_eq!(state.get_title(), "Nova refeição");
    assert_eq!(state.get_submit_label(), "Adicionar refeição");
    assert_eq!(state.get_name_text(), "");
    assert_eq!(state.get_time_text(), "10:00");
    assert_eq!(state.get_kcal_text(), "", "Não informado, nunca 0");
    assert!(
        !state.get_can_submit(),
        "sem nome o botão fica desabilitado"
    );
    assert_eq!(
        state.get_name_error(),
        "",
        "o erro do nome espera o usuário mexer"
    );
    assert_eq!(state.get_preview_label(), "1.480 / 2.400 kcal");
    assert!(state.get_preview_has_goal());
    assert!((state.get_preview_before() - 1480.0 / 2400.0).abs() < 1e-4);
    assert!(
        !state.get_save_reusable(),
        "reutilizável começa desmarcado (S4)"
    );
    assert!(!state.get_sodium_visible() && !state.get_sugar_visible());
    assert!(state.get_can_add_extra());
    assert_eq!(label(&state, 0), "Calorias");
    assert_eq!(unit(&state, 0), "kcal");
    assert_eq!(label(&state, 1), "Proteínas");
    assert_eq!(unit(&state, 5), "mg");
    assert_eq!(state.get_saved_meals().row_count(), 1);
    assert_eq!(state.get_picked_saved_id(), 0);

    // ---- Validação: mensagem curta sob o campo e botão desabilitado (S1) ----
    type_in(&state, "name", "");
    assert_eq!(state.get_name_error(), "Informe o nome");
    assert!(!state.get_can_submit());
    type_in(&state, "name", "Jantar");
    assert_eq!(state.get_name_error(), "");
    assert!(state.get_can_submit());

    type_in(&state, "time", "25:00");
    assert_eq!(state.get_time_error(), "Horário inválido");
    assert!(!state.get_can_submit());
    type_in(&state, "time", "20:00");
    assert_eq!(state.get_time_error(), "");
    assert!(state.get_can_submit());

    for bad in ["abc", "-3", "1,2,3"] {
        type_in(&state, "kcal", bad);
        assert_eq!(amount_error(&state, 0), "Valor inválido", "kcal {bad:?}");
        assert_eq!(amount_error(&state, 1), "", "só o campo errado é marcado");
        assert!(!state.get_can_submit());
        assert_eq!(
            state.get_preview_label(),
            "1.480 / 2.400 kcal",
            "valor inválido não soma"
        );
    }
    // Enter ou um toque tardio com erro não grava nem fecha.
    state.invoke_submit();
    assert_eq!(nav.get_sheet(), Sheet::Meal);
    assert_eq!(meals(&app).len(), 1);

    // ---- Prévia: só soma calorias; vazio não conta (S10) ----
    type_in(&state, "kcal", "610");
    assert_eq!(amount_error(&state, 0), "");
    assert!(state.get_can_submit());
    assert_eq!(state.get_preview_label(), "2.090 / 2.400 kcal");
    assert!((state.get_preview_after() - 2090.0 / 2400.0).abs() < 1e-4);
    type_in(&state, "protein", "45");
    assert_eq!(state.get_preview_label(), "2.090 / 2.400 kcal");
    type_in(&state, "kcal", "");
    assert_eq!(state.get_preview_label(), "1.480 / 2.400 kcal");
    assert!((state.get_preview_after() - state.get_preview_before()).abs() < 1e-6);
    type_in(&state, "kcal", "0");
    assert_eq!(
        state.get_preview_label(),
        "1.480 / 2.400 kcal",
        "zero soma zero"
    );

    // Cancelar (✕, Cancelar e voltar do Android) fecha sem gravar; reabrir zera o formulário.
    nav.invoke_back();
    assert_eq!(nav.get_sheet(), Sheet::None);
    assert_eq!(nav.get_screen(), Screen::Nutrition);
    assert_eq!(meals(&app).len(), 1, "nada foi gravado");
    nav.invoke_open_meal_sheet(0);
    assert_eq!(state.get_name_text(), "");
    assert_eq!(state.get_protein_text(), "");
    assert_eq!(state.get_kcal_text(), "");
    assert_eq!(state.get_time_error(), "");
    assert_eq!(amount_error(&state, 0), "");

    // ---- Criar com todos os campos de nutriente vazios: nenhuma linha (S2) ----
    type_in(&state, "name", "  Lanche  ");
    type_in(&state, "time", "16:00");
    assert!(state.get_can_submit(), "sem nutriente nenhum também grava");
    state.invoke_submit();
    assert_eq!(nav.get_sheet(), Sheet::None, "grava e fecha (S7)");
    assert_eq!(nav.get_screen(), Screen::Nutrition, "volta para quem abriu");
    let snack = meal_named(&app, "Lanche");
    assert!(snack.nutrients.is_empty(), "vazio é ausência, não 0");
    assert_eq!(snack.time, time(16, 0));
    assert_eq!(snack.date, app.today());

    // ---- Zero digitado grava a linha com 0 ----
    nav.invoke_open_meal_sheet(0);
    type_in(&state, "name", "Café preto");
    type_in(&state, "kcal", "0");
    type_in(&state, "fiber", "");
    state.invoke_submit();
    let black_coffee = meal_named(&app, "Café preto");
    assert_eq!(black_coffee.nutrients.get(Nutrient::Kcal), Some(0.0));
    assert_eq!(black_coffee.nutrients.get(Nutrient::Fiber), None);
    assert_eq!(black_coffee.nutrients.len(), 1);

    // ---- Outro nutriente (S6): sódio, depois açúcar, com ✕ para remover ----
    nav.invoke_open_meal_sheet(0);
    type_in(&state, "name", "Sopa");
    state.invoke_add_extra();
    assert!(state.get_sodium_visible() && !state.get_sugar_visible());
    assert!(state.get_can_add_extra());
    assert_eq!(label(&state, 5), "Sódio");
    type_in(&state, "sodium", "780");
    state.invoke_add_extra();
    assert!(state.get_sugar_visible());
    assert!(!state.get_can_add_extra(), "sem mais extras o link some");
    assert_eq!(label(&state, 6), "Açúcar");
    assert_eq!(unit(&state, 6), "g");
    state.invoke_add_extra();
    assert!(state.get_sodium_visible() && state.get_sugar_visible());
    type_in(&state, "sugar", "abc");
    assert_eq!(amount_error(&state, 6), "Valor inválido");
    assert!(!state.get_can_submit(), "extra inválido também bloqueia");
    state.invoke_remove_extra("sugar".into());
    assert!(!state.get_sugar_visible());
    assert_eq!(state.get_sugar_text(), "", "remover esvazia o campo");
    assert_eq!(amount_error(&state, 6), "");
    assert!(state.get_can_submit(), "o campo removido não vale mais");
    assert!(state.get_can_add_extra());
    state.invoke_submit();
    let soup = meal_named(&app, "Sopa");
    assert_eq!(soup.nutrients.get(Nutrient::Sodium), Some(780.0));
    assert_eq!(soup.nutrients.get(Nutrient::Sugar), None);
    assert_eq!(soup.nutrients.len(), 1);

    // Extra removido antes de gravar não vira linha.
    nav.invoke_open_meal_sheet(0);
    type_in(&state, "name", "Pão");
    state.invoke_add_extra();
    type_in(&state, "sodium", "5");
    state.invoke_remove_extra("sodium".into());
    assert_eq!(state.get_sodium_text(), "");
    state.invoke_submit();
    assert!(meal_named(&app, "Pão").nutrients.is_empty());

    // ---- Refeição salva (S9): o chip copia nome e nutrientes, editáveis ----
    nav.invoke_open_meal_sheet(0);
    type_in(&state, "carbs", "9");
    type_in(&state, "time", "17:05");
    state.invoke_pick_saved(slint_id_of_saved(post_workout));
    assert_eq!(state.get_picked_saved_id(), slint_id_of_saved(post_workout));
    assert_eq!(state.get_name_text(), "Pós-treino");
    assert_eq!(state.get_kcal_text(), "380");
    assert_eq!(state.get_protein_text(), "35");
    assert_eq!(
        state.get_carbs_text(),
        "",
        "ausente na salva fica vazio, não 0"
    );
    assert_eq!(state.get_time_text(), "17:05", "a salva não tem hora");
    assert!(state.get_can_submit());
    assert_eq!(state.get_preview_label(), "1.860 / 2.400 kcal");
    type_in(&state, "kcal", "400");
    assert_eq!(state.get_preview_label(), "1.880 / 2.400 kcal");
    state.invoke_submit();
    let shake = meal_named(&app, "Pós-treino");
    assert_eq!(shake.nutrients.get(Nutrient::Kcal), Some(400.0));
    assert_eq!(shake.nutrients.get(Nutrient::Protein), Some(35.0));
    assert_eq!(shake.nutrients.get(Nutrient::Carbs), None);
    let origin = app
        .store()
        .saved_meal(post_workout)
        .expect("lê")
        .expect("existe");
    assert_eq!(
        origin.nutrients.get(Nutrient::Kcal),
        Some(380.0),
        "sem vínculo vivo: a salva não muda"
    );
    assert_eq!(
        saved_meals(&app).expect("lê").len(),
        1,
        "não duplicou a salva"
    );

    // ---- Salvar como reutilizável: sempre cria outra, mesmo com o mesmo nome (S4) ----
    for _ in 0..2 {
        nav.invoke_open_meal_sheet(0);
        type_in(&state, "name", "Jantar");
        type_in(&state, "kcal", "610");
        type_in(&state, "fiber", "0");
        state.invoke_set_save_reusable(true);
        assert!(state.get_save_reusable());
        state.invoke_submit();
    }
    let saved = saved_meals(&app).expect("lê");
    let dinners: Vec<_> = saved.iter().filter(|meal| meal.name == "Jantar").collect();
    assert_eq!(dinners.len(), 2, "não sobrescreve");
    assert_eq!(dinners[0].nutrients.len(), 2, "só os informados");
    assert_eq!(dinners[0].nutrients.get(Nutrient::Fiber), Some(0.0));
    assert_eq!(dinners[0].nutrients.get(Nutrient::Protein), None);

    // ---- Edição (S5): campos da refeição, prévia sem o kcal antigo, esvaziar apaga a linha ----
    nav.invoke_open_meal_sheet(slint_id(lunch));
    assert_eq!(state.get_meal_id(), slint_id(lunch));
    assert_eq!(state.get_title(), "Editar refeição");
    assert_eq!(state.get_submit_label(), "Salvar");
    assert_eq!(state.get_name_text(), "Almoço");
    assert_eq!(state.get_time_text(), "12:30");
    assert_eq!(state.get_kcal_text(), "1480");
    assert_eq!(state.get_fiber_text(), "13");
    assert_eq!(state.get_protein_text(), "");
    assert!(state.get_can_submit());
    // O Almoço não conta em dobro: o total do dia sem ele já tem o Pós-treino (400) e o Jantar
    // duas vezes (1.220).
    assert_eq!(state.get_preview_label(), "3.100 / 2.400 kcal");
    assert!(
        (state.get_preview_after() - 1.0).abs() < 1e-6,
        "a barra para em cheio"
    );
    type_in(&state, "kcal", "100");
    assert_eq!(state.get_preview_label(), "1.720 / 2.400 kcal");
    type_in(&state, "kcal", "1480");
    type_in(&state, "fiber", "");
    type_in(&state, "protein", "0");
    type_in(&state, "name", "Almoço leve");
    state.invoke_submit();
    assert_eq!(nav.get_sheet(), Sheet::None);
    let edited = meal_named(&app, "Almoço leve");
    assert_eq!(edited.id, lunch, "é a mesma refeição");
    assert_eq!(edited.nutrients.get(Nutrient::Kcal), Some(1480.0));
    assert_eq!(
        edited.nutrients.get(Nutrient::Fiber),
        None,
        "esvaziado: linha apagada"
    );
    assert_eq!(
        edited.nutrients.get(Nutrient::Protein),
        Some(0.0),
        "zero digitado grava 0"
    );
    assert_eq!(edited.date, app.today());

    // ---- Excluir (S5): sem confirmação extra ----
    let before = meals(&app).len();
    let snack_id = meal_named(&app, "Lanche").id;
    nav.invoke_open_meal_sheet(slint_id(snack_id));
    assert_eq!(state.get_title(), "Editar refeição");
    state.invoke_delete_meal();
    assert_eq!(nav.get_sheet(), Sheet::None);
    assert_eq!(nav.get_screen(), Screen::Nutrition);
    assert_eq!(meals(&app).len(), before - 1);
    assert!(meals(&app).iter().all(|meal| meal.name != "Lanche"));

    // Refeição que não existe abre como uma nova, e excluir sem id não faz nada.
    nav.invoke_open_meal_sheet(999);
    assert_eq!(state.get_meal_id(), 0);
    assert_eq!(state.get_title(), "Nova refeição");
    state.invoke_delete_meal();
    assert_eq!(nav.get_sheet(), Sheet::Meal);
    nav.invoke_close_sheet();

    // ---- kJ: calorias digitadas e mostradas em kJ, gravadas em kcal ----
    let (kj_app, kj_lunch) = app_with_lunch();
    update_settings(&kj_app, |settings| settings.energy_unit = EnergyUnit::Kj).expect("kJ");
    let kj_ui = Ui::new(kj_app.clone()).expect("janela");
    let kj_nav = kj_ui.window().global::<Nav>();
    let kj_state = kj_ui.window().global::<SheetNovaRefeicaoState>();
    kj_nav.invoke_open_meal_sheet(0);
    assert_eq!(unit(&kj_state, 0), "kJ");
    assert_eq!(unit(&kj_state, 1), "g", "só a energia muda de unidade");
    assert_eq!(kj_state.get_preview_label(), "6.192 / 10.042 kJ");
    type_in(&kj_state, "name", "Almoço grande");
    type_in(&kj_state, "kcal", "10041,6");
    assert_eq!(kj_state.get_preview_label(), "16.234 / 10.042 kJ");
    kj_state.invoke_submit();
    let big = meal_named(&kj_app, "Almoço grande");
    let stored = big.nutrients.get(Nutrient::Kcal).expect("kcal");
    assert!(
        (stored - 2400.0).abs() < 1e-6,
        "kJ / 4,184 antes de gravar: {stored}"
    );
    kj_nav.invoke_open_meal_sheet(slint_id(big.id));
    assert_eq!(kj_state.get_kcal_text(), "10041,6");
    kj_nav.invoke_close_sheet();
    kj_nav.invoke_open_meal_sheet(slint_id(kj_lunch));
    assert_eq!(kj_state.get_kcal_text(), "6192,32", "1480 kcal em kJ");

    // ---- Sem o hábito de alimentação (D4): gravar abre a criação dele ----
    let empty = test_env();
    let empty_ui = Ui::new(Rc::new(empty.app)).expect("janela");
    let empty_nav = empty_ui.window().global::<Nav>();
    let empty_state = empty_ui.window().global::<SheetNovaRefeicaoState>();
    empty_nav.invoke_open_meal_sheet(0);
    assert_eq!(
        empty_state.get_preview_label(),
        "0 kcal",
        "sem meta só o total, sem barra"
    );
    assert!(!empty_state.get_preview_has_goal());
    type_in(&empty_state, "name", "Almoço");
    type_in(&empty_state, "kcal", "500");
    assert_eq!(empty_state.get_preview_label(), "500 kcal");
    empty_state.invoke_submit();
    assert_eq!(empty_nav.get_sheet(), Sheet::None);
    assert_eq!(empty_nav.get_screen(), Screen::HabitForm);
}

fn slint_id_of_saved(id: ritmo_domain::ids::SavedMealId) -> i32 {
    i32::try_from(id.0).expect("id pequeno")
}
