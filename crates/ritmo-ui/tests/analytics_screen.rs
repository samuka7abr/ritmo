//! A tela Analytics pelos callbacks do Slint (os mesmos que o segmentado e as linhas chamam),
//! com o backend de teste (sem display). Garante que a escolha do período recalcula o
//! `AnalyticsState` e que o estado vazio mostra `—`. Um único `#[test]`: o backend só
//! inicializa uma vez por processo.

use std::rc::Rc;

use ritmo_app::testing::{checkbox, date, food_habit, test_env, water_habit};
use ritmo_app::usecases::checkin::toggle_checkbox;
use ritmo_app::usecases::habits::create_habit;
use ritmo_ui::{AnalyticsState, AnalyticsTone, Nav, Screen, Tab, Ui};
use slint::{ComponentHandle, Model};

fn kpi_labels(state: &AnalyticsState) -> Vec<String> {
    state
        .get_kpis()
        .iter()
        .map(|kpi| kpi.label.to_string())
        .collect()
}

#[test]
fn the_period_selector_recalculates_the_screen_and_the_empty_state_shows_dashes() {
    i_slint_backend_testing::init_no_event_loop();

    // Com dados: hábito diário desde 1/11, feito de 1 a 10.
    let env = test_env();
    let habit = create_habit(&env.app, checkbox("Meditar")).expect("cria");
    create_habit(&env.app, water_habit()).expect("água");
    create_habit(&env.app, food_habit()).expect("alimentação");
    for day in 1..=10 {
        toggle_checkbox(&env.app, habit, date(2026, 11, day)).expect("marca");
    }
    let ui = Ui::new(Rc::new(env.app)).expect("janela");
    let window = ui.window();
    let nav = window.global::<Nav>();
    let state = window.global::<AnalyticsState>();

    nav.invoke_select_tab(Tab::Analytics);
    assert_eq!(state.get_period(), 1, "o padrão é Mês");
    assert_eq!(state.get_range_text().as_str(), "1 – 30 nov 2026");
    assert_eq!(state.get_compare_text().as_str(), "comparado a outubro");
    assert!(!state.get_empty());
    assert_eq!(
        kpi_labels(&state),
        [
            "Taxa de conclusão",
            "Dias perfeitos",
            "Streak atual",
            "Hábitos ativos"
        ]
    );
    assert_eq!(state.get_heat_first().row_count(), 182);
    assert_eq!(state.get_heat_second().row_count(), 182);
    assert_eq!(state.get_heat_title().as_str(), "2026");
    assert_eq!(state.get_weekdays().row_count(), 7);
    assert_eq!(
        state.get_rates().row_count(),
        3,
        "meditação, água e alimentação"
    );
    assert!(state.get_has_hydration());
    assert!(state.get_has_nutrition());
    assert_eq!(state.get_water_bars().row_count(), 30);
    assert_eq!(state.get_kcal_bars().row_count(), 30);
    assert_eq!(
        state
            .get_kcal_axis()
            .row_data(0)
            .map(|s| s.to_string())
            .as_deref(),
        Some("1 nov")
    );
    assert_eq!(state.get_error_text().as_str(), "");

    // Ano: o terceiro e o quarto KPI trocam.
    state.invoke_select_period(2);
    assert_eq!(state.get_period(), 2);
    assert_eq!(
        kpi_labels(&state),
        [
            "Taxa de conclusão",
            "Dias perfeitos",
            "Maior streak",
            "Hábitos criados"
        ]
    );
    assert_eq!(state.get_range_text().as_str(), "jan – nov 2026");
    assert_eq!(state.get_compare_text().as_str(), "comparado a 2025");

    // Período: últimos 90 dias.
    state.invoke_select_period(3);
    assert_eq!(state.get_range_text().as_str(), "02/09 – 30/11/2026");
    // Os hábitos começam em 1/11: uma barra por semana de 1 a 30/11 (1-7, 8-14, 15-21, 22-28, 29-30).
    assert_eq!(state.get_water_bars().row_count(), 5);

    // Semana (domingo primeiro): só 29/11 está fechado, mas já há dado.
    state.invoke_select_period(0);
    assert_eq!(state.get_range_text().as_str(), "29 – 30 nov 2026");
    assert!(!state.get_empty());
    // 29/11 e 22/11 (o primeiro dia da semana anterior) não foram feitos: 0% contra 0%.
    assert_eq!(state.get_evolution_delta().as_str(), "Sem alteração");
    assert_eq!(state.get_evolution_tone(), AnalyticsTone::Neutral);

    // Uma linha de "Taxa por hábito" abre o Detalhe do hábito.
    state.invoke_select_period(1);
    let first = state.get_rates().row_data(0).expect("primeira linha");
    nav.invoke_open_habit(first.id);
    assert_eq!(nav.get_screen(), Screen::HabitDetail);
    nav.invoke_back();
    assert_eq!(nav.get_tab(), Tab::Analytics);

    // O ⚙ do cabeçalho abre as Configurações.
    nav.invoke_open_settings();
    assert_eq!(nav.get_screen(), Screen::Settings);

    // Sem nenhum hábito: KPIs com `—` e nenhuma seção de dados.
    let empty = Ui::new(Rc::new(test_env().app)).expect("janela vazia");
    let empty_window = empty.window();
    empty_window
        .global::<Nav>()
        .invoke_select_tab(Tab::Analytics);
    let state = empty_window.global::<AnalyticsState>();
    assert!(state.get_empty());
    assert_eq!(state.get_kpis().row_count(), 4);
    assert!(state.get_kpis().iter().all(|kpi| kpi.value.as_str() == "—"));
    assert_eq!(state.get_rates().row_count(), 0);
    assert_eq!(state.get_quants().row_count(), 0);
    assert!(!state.get_has_hydration());
    assert!(!state.get_has_nutrition());
    assert_eq!(
        state.get_heat_first().row_count(),
        182,
        "o heatmap segue desenhado"
    );
}
