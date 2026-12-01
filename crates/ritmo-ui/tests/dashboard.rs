//! Dashboard pelos callbacks do `DashboardState` (os mesmos que os botões chamam), com o
//! backend de teste do Slint (sem display) e dados reais do caso de uso. Um único `#[test]`:
//! o backend só inicializa uma vez por processo.

use std::rc::Rc;

use ritmo_app::testing::{checkbox, counter, food_habit, test_env, time, water_habit};
use ritmo_app::usecases::checkin::skip_habit;
use ritmo_app::usecases::habits::create_habit;
use ritmo_app::usecases::nutrition::set_nutrition_goal;
use ritmo_domain::nutrition::Nutrient;
use ritmo_ui::{DashboardHabit, DashboardState, HeatKind, Ui};
use slint::{ComponentHandle, Model, VecModel};

fn row(state: &DashboardState<'_>, name: &str) -> DashboardHabit {
    state
        .get_habits()
        .iter()
        .find(|habit| habit.name == name)
        .unwrap_or_else(|| panic!("linha {name} na lista"))
}

#[test]
fn dashboard_shows_real_data_and_recalculates_after_every_action() {
    i_slint_backend_testing::init_no_event_loop();
    let env = test_env();
    let create = |write| create_habit(&env.app, write).expect("cria o hábito");
    let mut meditate = checkbox("Meditar");
    meditate.config.time_of_day = Some(time(7, 0));
    create(meditate);
    create(counter("Leitura", Some(10.0), 20.0));
    create(water_habit());
    let food = create(food_habit());
    set_nutrition_goal(&env.app, Nutrient::Kcal, Some(2400.0)).expect("meta de kcal");
    // Alimentação pulada hoje: sai da lista e do cálculo, mas o card continua.
    skip_habit(&env.app, food, env.app.today()).expect("pula");

    let ui = Ui::new(Rc::new(env.app)).expect("janela");
    let state = ui.window().global::<DashboardState>();

    // Cabeçalho e resumo iniciais (segunda, 10:00, nada feito).
    assert_eq!(state.get_greeting(), "Bom dia");
    assert_eq!(state.get_date_label(), "Segunda, 30 de novembro");
    assert!(state.get_has_percent());
    assert_eq!((state.get_done_count(), state.get_total_count()), (0, 3));
    assert_eq!(state.get_pending_count(), 3);
    assert_eq!(state.get_percent(), 0);
    assert_eq!(state.get_streak_value(), "0");

    // Lista por horário, pulado fora, subtítulos por tipo.
    let names: Vec<String> = state
        .get_habits()
        .iter()
        .map(|habit| habit.name.to_string())
        .collect();
    assert_eq!(names, ["Meditar", "Leitura", "Hidratação"]);
    assert_eq!(row(&state, "Meditar").subtitle, "07:00");
    assert_eq!(row(&state, "Leitura").subtitle, "0 / 20 páginas");
    assert_eq!(row(&state, "Hidratação").subtitle, "0 / 3.000 ml");
    assert_eq!(row(&state, "Hidratação").quick_add_ml, 250);
    assert_eq!(row(&state, "Hidratação").quick_add_label, "+250 ml");
    assert_eq!(row(&state, "Meditar").quick_add_ml, 0);

    // Faixa, heatmap e cards.
    assert_eq!(state.get_week().row_count(), 7);
    let today = state.get_week().row_data(6).expect("hoje");
    assert!(today.today);
    assert_eq!(today.iso, "2026-11-30");
    assert_eq!(state.get_heatmap().row_count(), 112);
    let cells: Vec<_> = state.get_heatmap().iter().collect();
    assert_eq!(cells.iter().filter(|cell| cell.today).count(), 1);
    assert_eq!(
        cells
            .iter()
            .filter(|cell| cell.kind == HeatKind::Future)
            .count(),
        5,
        "terça a sábado da semana atual"
    );
    assert!(state.get_has_water());
    assert_eq!(state.get_water_value(), "0,00 L");
    assert_eq!(state.get_water_caption(), "de 3 L · restam 3,00 L");
    let amounts: Vec<(String, i32)> = state
        .get_water_amounts()
        .iter()
        .map(|amount| (amount.label.to_string(), amount.ml))
        .collect();
    assert_eq!(
        amounts,
        [("+250".to_owned(), 250), ("+500".to_owned(), 500)]
    );
    assert!(state.get_has_nutrition());
    assert_eq!(state.get_kcal_value(), "—", "sem refeição não é 0");
    assert_eq!(state.get_kcal_caption(), "de 2.400 kcal");
    assert_eq!(state.get_macros().row_count(), 0);

    // A lista é um `VecModel` e é atualizada no lugar: quem guardou o modelo antes da ação
    // enxerga o novo estado (o check anima em vez de recriar a linha).
    let before = state.get_habits();
    assert!(
        before
            .as_any()
            .downcast_ref::<VecModel<DashboardHabit>>()
            .is_some()
    );

    // Check: marca, o anel e as contagens mudam na hora.
    let meditate_id = row(&state, "Meditar").id;
    assert!(
        !state.invoke_toggle_habit(meditate_id),
        "ainda há pendentes"
    );
    assert!(row(&state, "Meditar").done);
    assert!(
        before.row_data(0).expect("linha").done,
        "atualizada no lugar"
    );
    assert_eq!((state.get_done_count(), state.get_pending_count()), (1, 2));
    assert_eq!(state.get_percent(), 33);
    assert_eq!(state.get_streak_value(), "0", "hoje ainda não cumpriu");

    // Água: o botão da linha e o do card gravam e recalculam linha, barra e legenda.
    assert!(!state.invoke_add_water(250));
    assert_eq!(state.get_water_value(), "0,25 L");
    assert_eq!(row(&state, "Hidratação").subtitle, "250 / 3.000 ml");
    assert!((state.get_water_fraction() - 250.0 / 3000.0).abs() < 1e-4);
    assert!(!state.invoke_add_water(500));
    assert_eq!(state.get_water_caption(), "de 3 L · restam 2,25 L");
    assert!(
        !state.invoke_add_water(2250),
        "o Leitura ainda está pendente"
    );
    assert!(row(&state, "Hidratação").done);
    assert_eq!(
        row(&state, "Hidratação").quick_add_ml,
        0,
        "concluído esconde o botão"
    );
    assert_eq!(state.get_water_caption(), "de 3 L · restam 0 L");
    assert_eq!(state.get_percent(), 67);

    // Concluir o último pendente pede o "Dia completo", uma vez só.
    let reading_id = row(&state, "Leitura").id;
    assert!(state.invoke_toggle_habit(reading_id));
    assert_eq!(state.get_percent(), 100);
    assert_eq!(state.get_streak_value(), "1");
    assert_eq!(state.get_streak_unit(), "dia");
    assert!(!state.invoke_toggle_habit(reading_id), "desmarcar não abre");
    assert_eq!(state.get_percent(), 67);
    assert_eq!(
        state.get_streak_value(),
        "0",
        "desmarcar derruba a sequência de hoje"
    );
    assert!(
        !state.invoke_toggle_habit(reading_id),
        "já exibido hoje: não reabre"
    );

    // Check de hábito inexistente não derruba a tela.
    assert!(!state.invoke_toggle_habit(9999));
    assert_eq!(state.get_total_count(), 3);
}
