//! Fluxo da tela de Hidratação pelos callbacks do `HidratacaoState` (os mesmos que os botões
//! chamam), com o backend de teste do Slint (sem display). Um único `#[test]`: o backend só
//! inicializa uma vez por processo.

use std::rc::Rc;

use ritmo_app::testing::{test_env, water_habit};
use ritmo_app::usecases::habits::create_habit;
use ritmo_ui::{HidratacaoState, Nav, Screen, Ui};
use slint::{ComponentHandle, Model};

fn entry_values(state: &HidratacaoState<'_>) -> Vec<String> {
    state
        .get_entries()
        .iter()
        .map(|entry| entry.value.to_string())
        .collect()
}

#[test]
fn hydration_flow_taps_undo_custom_amount_and_evolution() {
    i_slint_backend_testing::init_no_event_loop();

    let env = test_env();
    create_habit(&env.app, water_habit()).expect("cria o hábito de água");
    let ui = Ui::new(Rc::new(env.app)).expect("janela");
    let window = ui.window();
    let nav = window.global::<Nav>();
    let state = window.global::<HidratacaoState>();

    nav.invoke_open_hydration();
    assert_eq!(nav.get_screen(), Screen::Hydration);
    assert_eq!(state.get_total_label().as_str(), "0 ml");
    assert_eq!(state.get_goal_label().as_str(), "Meta 3 L");
    assert!(state.get_habit_id() > 0, "o botão Meta tem o que editar");
    assert!(!state.get_snackbar_visible(), "sem adição, sem snackbar");
    assert_eq!(state.get_amounts().row_count(), 4);
    assert_eq!(state.get_bars().row_count(), 7);

    // Um toque é uma linha e mostra o snackbar com a quantidade.
    state.invoke_add_water(250);
    assert_eq!(state.get_total_label().as_str(), "250 ml");
    assert!(state.get_snackbar_visible());
    assert_eq!(state.get_snackbar_message().as_str(), "+250 ml adicionado");
    assert_eq!(state.get_snackbar_action().as_str(), "Desfazer");
    let first_id = state.get_last_entry_id();
    assert!(first_id > 0);

    // "Desfazer" do snackbar apaga exatamente a linha do último toque.
    state.invoke_add_water(500);
    assert_ne!(state.get_last_entry_id(), first_id);
    assert_eq!(state.get_total_label().as_str(), "750 ml");
    state.invoke_undo_last();
    assert_eq!(entry_values(&state), ["250 ml"]);
    assert!(!state.get_snackbar_visible(), "some ao desfazer");
    assert_eq!(state.get_last_entry_id(), 0);

    // Apagar um item da lista (não o último) também esconde o snackbar.
    state.invoke_add_water(100);
    assert!(state.get_snackbar_visible());
    state.invoke_undo_entry(first_id);
    assert_eq!(entry_values(&state), ["100 ml"]);
    assert!(!state.get_snackbar_visible());
    assert_eq!(state.get_entries_count_label().as_str(), "1 registro");

    // Campo personalizado: só dígitos; vazio, zero e letras não gravam.
    state.invoke_custom_edited("2a5b0 ml".into());
    assert_eq!(state.get_custom_text().as_str(), "250");
    for rejected in ["", "0", "000", "abc"] {
        state.invoke_add_custom(rejected.into());
    }
    assert_eq!(entry_values(&state), ["100 ml"], "nada novo foi gravado");
    state.invoke_add_custom("250".into());
    assert_eq!(state.get_entries().row_count(), 2);
    assert_eq!(
        state.get_custom_text().as_str(),
        "",
        "gravou: limpa o campo"
    );
    assert_eq!(state.get_total_label().as_str(), "350 ml");

    // Evolução: Semana tem 7 barras, Mês tem 30; só hoje tem registro.
    state.invoke_set_range(1);
    assert_eq!(state.get_range(), 1);
    assert_eq!(state.get_bars().row_count(), 30);
    state.invoke_set_range(0);
    assert_eq!(state.get_bars().row_count(), 7);
    let bars: Vec<_> = state.get_bars().iter().collect();
    assert!(
        bars[..6].iter().all(|bar| !bar.has_data),
        "dias sem registro: lacuna"
    );
    assert!(bars[6].has_data && bars[6].today);
    assert_eq!(state.get_average_label().as_str(), "0,4 L");
    assert_eq!(state.get_goal_days_label().as_str(), "0 de 7 dias");

    // Meta atingida: o copo para em 100% e a % mostra o valor real.
    state.invoke_add_water(1000);
    state.invoke_add_water(1000);
    state.invoke_add_water(1000);
    assert_eq!(state.get_remaining_label().as_str(), "Meta atingida");
    assert_eq!(state.get_total_label().as_str(), "3.350 ml");
    assert_eq!(state.get_percent_label().as_str(), "112%");
    assert_eq!(state.get_fill(), 1.0);

    // Sair da tela e voltar: o snackbar some.
    assert!(state.get_snackbar_visible());
    nav.invoke_back();
    assert_eq!(nav.get_screen(), Screen::None);
    nav.invoke_open_hydration();
    assert!(!state.get_snackbar_visible());
    assert_eq!(state.get_last_entry_id(), 0);

    // Sem o hábito de água, o toque abre a criação dele (decisão D4).
    let empty = test_env();
    let empty_ui = Ui::new(Rc::new(empty.app)).expect("janela");
    let empty_nav = empty_ui.window().global::<Nav>();
    let empty_state = empty_ui.window().global::<HidratacaoState>();
    empty_nav.invoke_open_hydration();
    assert_eq!(empty_state.get_habit_id(), 0, "sem hábito, sem botão Meta");
    assert_eq!(empty_state.get_total_label().as_str(), "0 ml");
    empty_state.invoke_add_water(250);
    assert_eq!(empty_nav.get_screen(), Screen::HabitForm);
}
