//! Calendário pelos callbacks do `CalendarioState` e do `Nav` (os mesmos que os botões chamam),
//! com o backend de teste do Slint (sem display). Um único `#[test]`: o backend só inicializa
//! uma vez por processo.

use std::rc::Rc;

use ritmo_app::testing::{checkbox, test_env};
use ritmo_app::usecases::habits::create_habit;
use ritmo_ui::{BadgeTone, CalendarioState, DayStatus, Nav, Tab, Ui};
use slint::{ComponentHandle, Model};

#[test]
fn calendar_screen_follows_view_selection_and_period_navigation() {
    i_slint_backend_testing::init_no_event_loop();
    let env = test_env();
    create_habit(&env.app, checkbox("Meditar")).expect("cria o hábito");
    let ui = Ui::new(Rc::new(env.app)).expect("janela");
    let window = ui.window();
    let nav = window.global::<Nav>();
    let state = window.global::<CalendarioState>();

    // Aba Calendário: hoje, visão Mês.
    nav.invoke_select_tab(Tab::Calendar);
    assert_eq!(state.get_view(), 2);
    assert_eq!(state.get_selected_iso(), "2026-11-30");
    assert_eq!(state.get_selected_label(), "Segunda, 30 de novembro");
    assert_eq!(state.get_period_title(), "Novembro 2026");
    assert_eq!(state.get_card_kicker(), "HOJE");
    assert_eq!(state.get_card_badge(), "Programado", "hoje sem progresso");
    assert_eq!(state.get_card_badge_tone(), BadgeTone::Neutral);
    assert_eq!(state.get_tile_habits(), "0/1");
    assert_eq!(state.get_tile_calories(), "—");
    assert_eq!(state.get_tile_water(), "0 L");
    assert_eq!(state.get_weekdays().row_count(), 7);
    assert_eq!(
        state.get_weeks().row_count(),
        5,
        "novembro de 2026: 5 semanas"
    );
    let first_week = state.get_weeks().row_data(0).expect("semana");
    let first = first_week.cells.row_data(0).expect("célula");
    assert_eq!((first.day, first.in_month), (1, true));
    assert_eq!(first.status, DayStatus::Missed, "passado sem registro");
    let last_week = state.get_weeks().row_data(4).expect("semana");
    let last = last_week.cells.row_data(6).expect("célula");
    assert_eq!((last.day, last.in_month), (5, false), "5 de dezembro");
    assert_eq!(last.status, DayStatus::Pending, "futuro nunca não cumprido");
    let entries = state.get_entries();
    assert_eq!(entries.row_count(), 1);
    assert_eq!(entries.row_data(0).expect("linha").status_text, "Pendente");

    // Toque num dia passado.
    state.invoke_select_day("2026-11-25".into());
    assert_eq!(state.get_selected_label(), "Quarta, 25 de novembro");
    assert_eq!(state.get_card_kicker(), "DIA SELECIONADO");
    assert_eq!(state.get_card_badge(), "Não cumprido");
    assert_eq!(state.get_card_badge_tone(), BadgeTone::Missed);
    let entries = state.get_entries();
    assert_eq!(
        entries.row_data(0).expect("linha").status_text,
        "Não cumprido"
    );

    // Semana: mantém o dia, domingo a sábado.
    state.invoke_select_view(1);
    assert_eq!(state.get_selected_iso(), "2026-11-25");
    assert_eq!(state.get_period_title(), "22 nov – 28 nov");
    assert_eq!(
        state.get_period_subtitle(),
        "0 de 1 hábito no dia selecionado"
    );
    assert_eq!(state.get_heads().row_count(), 7);
    assert_eq!(state.get_rows().row_count(), 1);
    assert_eq!(state.get_weeks().row_count(), 0, "a grade do mês sai");
    let row = state.get_rows().row_data(0).expect("linha");
    assert_eq!(row.marks.row_count(), 7);
    assert_eq!(
        row.marks.row_data(6).expect("marca").status,
        DayStatus::Missed
    );
    state.invoke_next();
    assert_eq!(state.get_selected_iso(), "2026-12-02");
    assert_eq!(state.get_period_title(), "29 nov – 5 dez");

    // Dia: linha do tempo, sem grade.
    state.invoke_select_view(0);
    assert_eq!(state.get_period_title(), "Quarta, 2 de dezembro");
    assert_eq!(state.get_period_subtitle(), "Programação do dia");
    assert_eq!(state.get_card_kicker(), "LINHA DO TEMPO");
    assert_eq!(state.get_tile_water(), "—", "água de dia futuro: ausência");
    assert_eq!(state.get_heads().row_count(), 0);
    state.invoke_previous();
    assert_eq!(state.get_selected_iso(), "2026-12-01");

    // Mês: ‹ e › andam um mês (dia limitado ao fim do mês).
    state.invoke_select_view(2);
    state.invoke_next();
    assert_eq!(state.get_selected_iso(), "2027-01-01");
    assert_eq!(state.get_period_title(), "Janeiro 2027");
    assert_eq!(state.get_period_subtitle(), "Sem dias fechados");
    state.invoke_previous();
    state.invoke_previous();
    assert_eq!(state.get_period_title(), "Novembro 2026");
    assert_eq!(
        state.get_period_subtitle(),
        "0 de 29 dias com metas cumpridas"
    );

    // Configurações e voltar mantêm visão e dia; chegar de outra aba reinicia.
    state.invoke_select_day("2026-11-12".into());
    nav.invoke_open_settings();
    nav.invoke_back();
    assert_eq!(state.get_selected_iso(), "2026-11-12");
    assert_eq!(state.get_view(), 2);
    nav.invoke_select_tab(Tab::Dashboard);
    nav.invoke_select_tab(Tab::Calendar);
    assert_eq!(state.get_selected_iso(), "2026-11-30");

    // "Ver resumo do dia" (do Dashboard): visão Dia no dia pedido.
    nav.invoke_select_tab(Tab::Dashboard);
    nav.invoke_open_calendar_day("2026-11-27".into());
    assert_eq!(state.get_view(), 0);
    assert_eq!(state.get_selected_label(), "Sexta, 27 de novembro");
    assert_eq!(state.get_card_kicker(), "LINHA DO TEMPO");

    // Data inválida num callback é ignorada.
    state.invoke_select_day("lixo".into());
    assert_eq!(state.get_selected_iso(), "2026-11-27");
}
