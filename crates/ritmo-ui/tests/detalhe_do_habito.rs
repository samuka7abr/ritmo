//! Detalhe do hábito pelos callbacks do `DetalheDoHabitoState` e do `Nav` (os mesmos que os
//! botões chamam), com o backend de teste do Slint (sem display). Um único `#[test]`: o backend só
//! inicializa uma vez por processo. Hoje é 2026-11-30.

use std::rc::Rc;

use ritmo_app::testing::{checkbox, counter, test_env, water_habit};
use ritmo_app::usecases::checkin::set_value;
use ritmo_app::usecases::habits::{create_habit, delete_habit, list_habits};
use ritmo_domain::habit::HabitStatus;
use ritmo_domain::ids::HabitId;
use ritmo_ui::{BadgeTone, DayStatus, DetalheDoHabitoState, Nav, Screen, Ui};
use slint::{ComponentHandle, Model};

fn date(day: u32) -> chrono::NaiveDate {
    chrono::NaiveDate::from_ymd_opt(2026, 11, day).expect("data válida")
}

fn id_of(id: HabitId) -> i32 {
    i32::try_from(id.0).expect("id cabe em i32")
}

#[test]
fn detail_screen_shows_the_habit_and_follows_pause_and_archive() {
    i_slint_backend_testing::init_no_event_loop();
    let env = test_env();
    // Leitura: mínima 10, ideal 20 páginas. Ideal ontem de manhã, mínima ontem e ideal hoje.
    let reading = create_habit(&env.app, counter("Leitura", Some(10.0), 20.0)).expect("cria");
    for (day, value) in [(28, 24.0), (29, 12.0), (30, 20.0)] {
        set_value(&env.app, reading, date(day), value).expect("registra");
    }
    let meditate = create_habit(&env.app, checkbox("Meditar")).expect("cria");
    let water = create_habit(&env.app, water_habit()).expect("cria");

    let ui = Ui::new(Rc::new(env.app)).expect("janela");
    let window = ui.window();
    let nav = window.global::<Nav>();
    let state = window.global::<DetalheDoHabitoState>();

    // Abre pelo Nav, como o Dashboard e a lista de Hábitos fazem.
    nav.invoke_open_habit(id_of(reading));
    assert_eq!(nav.get_screen(), Screen::HabitDetail);
    assert_eq!(state.get_habit_id(), id_of(reading));
    assert_eq!(state.get_name(), "Leitura");
    assert_eq!(state.get_mechanism_badge(), "Quantidade · páginas");
    assert_eq!(state.get_recurrence_badge(), "Diário");
    assert_eq!(state.get_category_badge(), "Leitura");
    assert_eq!(state.get_status_badge(), "", "ativo não tem selo");

    // Tiles 2×2.
    let tiles = state.get_tiles();
    assert_eq!(tiles.row_count(), 4);
    let tile = |index| tiles.row_data(index).expect("tile");
    assert_eq!(tile(0).label, "Taxa de conclusão");
    assert_eq!(tile(0).value, "7%", "2 de 30 dias");
    assert_eq!(tile(0).legend, "", "outubro é antes do início: sem legenda");
    assert_eq!(tile(1).value, "3 dias");
    assert_eq!(tile(1).legend, "Recorde: 3 dias");
    assert_eq!(tile(2).label, "Total lido");
    assert_eq!(tile(2).value, "56 págs");
    assert_eq!(tile(2).legend, "Desde 1 nov 2026");
    assert_eq!(tile(3).label, "Média diária");
    assert_eq!(tile(3).value, "1,9 págs");
    assert_eq!(tile(3).legend, "Abaixo da meta mínima");
    assert_eq!(tile(3).legend_tone, BadgeTone::Missed);

    // Gráfico dos últimos 14 dias com as duas linhas de meta.
    assert_eq!(state.get_chart_title(), "Páginas por dia");
    assert_eq!(state.get_chart_range(), "Últimos 14 dias");
    let bars = state.get_bars();
    assert_eq!(bars.row_count(), 14);
    let last = bars.row_data(13).expect("barra");
    assert_eq!((last.day.as_str(), last.status), ("30", DayStatus::Done));
    assert_eq!(bars.row_data(12).expect("barra").status, DayStatus::Partial);
    assert_eq!(bars.row_data(11).expect("barra").status, DayStatus::Done);
    assert_eq!(bars.row_data(10).expect("barra").status, DayStatus::Missed);
    assert_eq!(state.get_ideal_label(), "ideal 20");
    assert_eq!(state.get_minimum_label(), "mín. 10");
    // Escala: a maior barra (24) com 10% de folga. A linha ideal fica em 20 / 26,4.
    assert!((state.get_ideal_ratio() - 20.0 / 26.4).abs() < 1e-4);
    assert!((state.get_minimum_ratio() - 10.0 / 26.4).abs() < 1e-4);

    // Mapa do mês: três linhas de dez, uma célula por dia.
    assert_eq!(state.get_month_title(), "Novembro");
    assert_eq!(state.get_month_subtitle(), "3 de 30 dias na meta");
    let rows = state.get_month_rows();
    assert_eq!(rows.row_count(), 3);
    let cell = |row: usize, col: usize| {
        rows.row_data(row)
            .expect("linha")
            .cells
            .row_data(col)
            .expect("célula")
    };
    assert_eq!((cell(0, 0).day, cell(0, 0).status), (1, DayStatus::Missed));
    assert_eq!(cell(2, 7).status, DayStatus::Done, "28");
    assert_eq!(cell(2, 8).status, DayStatus::Partial, "29");
    assert_eq!((cell(2, 9).day, cell(2, 9).status), (30, DayStatus::Done));
    assert_eq!(cell(2, 7).label, "28 de novembro: meta ideal");

    // Histórico: hoje primeiro, com a hora do registro; dia sem registro diz isso.
    let history = state.get_history();
    assert_eq!(history.row_count(), 10);
    let row = |index| history.row_data(index).expect("linha");
    assert_eq!(row(0).date, "Hoje, 30 nov");
    assert_eq!(row(0).time, "Registrado às 10:00");
    assert_eq!(
        (row(0).value.as_str(), row(0).seal.as_str()),
        ("20 págs", "Ideal")
    );
    assert_eq!(row(0).tone, BadgeTone::Accent);
    assert_eq!(row(1).date, "Domingo, 29 nov");
    assert_eq!(row(1).seal, "Mínima");
    assert_eq!(row(1).tone, BadgeTone::Partial);
    assert_eq!(row(3).date, "Sexta, 27 nov");
    assert_eq!(row(3).time, "Sem registro");
    assert_eq!(row(3).value, "—");
    assert_eq!(row(3).seal, "Não cumprido");
    assert_eq!(row(3).tone, BadgeTone::Missed);

    // Configuração.
    let config = state.get_config();
    let pairs: Vec<(String, String)> = (0..config.row_count())
        .map(|i| {
            let entry = config.row_data(i).expect("linha");
            (entry.key.to_string(), entry.value.to_string())
        })
        .collect();
    assert_eq!(
        pairs,
        vec![
            ("Frequência".to_owned(), "Diária · todos os dias".to_owned()),
            ("Horário".to_owned(), "Sem horário".to_owned()),
            ("Lembrete local".to_owned(), "Desligado".to_owned()),
            (
                "Meta mínima / ideal".to_owned(),
                "10 / 20 páginas".to_owned()
            ),
            ("Dependência".to_owned(), "Nenhuma".to_owned()),
            ("Período".to_owned(), "1 nov 2026 · sem término".to_owned()),
        ]
    );

    // Ações de um hábito ativo.
    assert!(state.get_can_duplicate());
    assert_eq!(state.get_pause_label(), "Pausar");
    assert!(state.get_pause_enabled());
    assert_eq!(state.get_archive_label(), "Arquivar");
    assert!(state.get_archive_enabled());

    // Pausar: a tela fica e já vem atualizada (PROVISÓRIO: o .dc.html levaria a Hábitos).
    state.invoke_pause();
    assert_eq!(nav.get_screen(), Screen::HabitDetail);
    assert_eq!(state.get_status_badge(), "Pausado");
    assert_eq!(state.get_pause_label(), "Retomar");
    assert!(state.get_pause_enabled());
    assert_eq!(state.get_archive_label(), "Arquivar");
    assert!(state.get_archive_enabled(), "pausado arquiva direto (P2)");
    // Retomar.
    state.invoke_pause();
    assert_eq!(state.get_status_badge(), "");
    assert_eq!(state.get_pause_label(), "Pausar");
    // Arquivar e restaurar.
    state.invoke_archive();
    assert_eq!(nav.get_screen(), Screen::HabitDetail);
    assert_eq!(state.get_status_badge(), "Arquivado");
    assert_eq!(state.get_archive_label(), "Restaurar");
    assert!(state.get_archive_enabled());
    assert_eq!(state.get_pause_label(), "Pausar");
    assert!(!state.get_pause_enabled(), "arquivado não pausa");
    assert_eq!(state.get_name(), "Leitura", "o histórico continua à mostra");
    state.invoke_archive();
    assert_eq!(state.get_status_badge(), "");
    assert_eq!(state.get_archive_label(), "Arquivar");

    // Hábito checkbox sem registros: tudo funciona com zeros e traços, sem linhas de meta.
    nav.invoke_open_habit(id_of(meditate));
    assert_eq!(state.get_name(), "Meditar");
    assert_eq!(state.get_mechanism_badge(), "Checkbox");
    let tiles = state.get_tiles();
    assert_eq!(tiles.row_data(1).expect("tile").value, "0 dias");
    assert_eq!(tiles.row_data(2).expect("tile").label, "Dias concluídos");
    assert_eq!(tiles.row_data(2).expect("tile").value, "0 dias");
    assert_eq!(tiles.row_data(3).expect("tile").label, "Dias na meta");
    assert_eq!(tiles.row_data(3).expect("tile").value, "0%");
    assert_eq!(state.get_chart_title(), "Conclusão por dia");
    assert!(state.get_ideal_ratio() < 0.0 && state.get_minimum_ratio() < 0.0);
    assert_eq!(state.get_ideal_label(), "");
    assert_eq!(
        state.get_config().row_count(),
        5,
        "checkbox não tem linha de meta"
    );
    assert_eq!(state.get_history().row_count(), 10);
    assert_eq!(
        state.get_history().row_data(0).expect("linha").seal,
        "Pendente"
    );

    // Duplicar copia direto, como o sheet de ações (DESIGN.md §6.8), e a tela fica no original.
    state.invoke_duplicate();
    assert_eq!(nav.get_screen(), Screen::HabitDetail);
    assert_eq!(state.get_habit_id(), id_of(meditate));
    assert_eq!(state.get_name(), "Meditar");
    let names: Vec<String> = list_habits(ui.ctx().app.as_ref(), HabitStatus::Active)
        .expect("lê")
        .into_iter()
        .map(|h| h.name)
        .collect();
    assert!(names.iter().any(|n| n == "Meditar (cópia)"), "{names:?}");

    // Hidratação não duplica (D4).
    nav.invoke_open_habit(id_of(water));
    assert_eq!(state.get_name(), "Hidratação");
    assert!(!state.get_can_duplicate());
    assert_eq!(state.get_mechanism_badge(), "Contador · ml");
    assert_eq!(state.get_chart_title(), "Água por dia");

    // Editar e Excluir só pedem ao Nav; o Navigator decide.
    nav.invoke_open_form_edit(id_of(water));
    assert_eq!(nav.get_screen(), Screen::HabitForm);
    nav.invoke_back();
    nav.invoke_confirm_delete(id_of(water));
    assert_eq!(nav.get_screen(), Screen::HabitDetail);
    nav.invoke_back();

    // Hábito excluído por baixo da tela: tela vazia, nada habilitado, sem queda.
    delete_habit(ui.ctx().app.as_ref(), water).expect("exclui");
    ui.ctx().refresh_visible();
    assert_eq!(state.get_name(), "");
    assert_eq!(state.get_tiles().row_count(), 0);
    assert!(!state.get_pause_enabled() && !state.get_archive_enabled());
    assert!(!state.get_can_duplicate());
}
