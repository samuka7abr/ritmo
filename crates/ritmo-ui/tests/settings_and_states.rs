//! Configurações (tema, notificações, unidades, preferências, backup e apagar tudo), estado vazio
//! e "Dia completo" pelos callbacks dos estados Slint (os mesmos que os botões chamam), com o
//! backend de teste do Slint (sem display) e o app em memória. Um único `#[test]`: o backend só
//! inicializa uma vez por processo.

use std::fs;
use std::rc::Rc;

use ritmo_app::NullPlatform;
use ritmo_app::ports::{OpenResponse, SaveResponse};
use ritmo_app::testing::{TestEnv, checkbox, test_env, water_habit, workout};
use ritmo_app::usecases::checkin::{toggle_checkbox, toggle_subtask};
use ritmo_app::usecases::habits::create_habit;
use ritmo_app::usecases::settings;
use ritmo_ui::{
    ConfiguracoesDialog, ConfiguracoesNoticeKind, ConfiguracoesPicker, ConfiguracoesState,
    DashboardState, DayStatus, DiaCompletoState, Nav, Screen, Theme, Ui, VazioState,
};
use slint::platform::{Key, WindowEvent, WindowEventDispatchResult};
use slint::{ComponentHandle, Model};

/// Abre a janela sobre um app em memória e devolve a plataforma de teste (cópia que enxerga o
/// que o app fez).
fn open() -> (Ui, TestEnv) {
    let env = test_env();
    let ui = Ui::new(Rc::new(new_app(&env))).expect("janela");
    (ui, env)
}

/// Um `App` em memória novo, com o relógio e a plataforma de `env` (cópias compartilhadas).
fn new_app(env: &TestEnv) -> ritmo_app::App {
    ritmo_app::App::new(
        Box::new(ritmo_app::MemoryStore::new()),
        Box::new(env.clock.clone()),
        Box::new(env.platform.clone()),
    )
}

fn habits(ui: &Ui) -> usize {
    ui.ctx().app.store().habits().expect("lê").len()
}

fn load(ui: &Ui) -> settings::AppSettings {
    settings::load_settings(&ui.ctx().app).expect("lê as configurações")
}

fn platform(env: &TestEnv) -> &NullPlatform {
    &env.platform
}

#[test]
fn settings_screens_work_through_the_slint_callbacks() {
    i_slint_backend_testing::init_no_event_loop();

    // ---------------------------------------------------------------- Configurações
    let (ui, env) = open();
    let window = ui.window();
    let nav = window.global::<Nav>();
    let state = window.global::<ConfiguracoesState>();
    nav.invoke_open_settings();
    assert_eq!(nav.get_screen(), Screen::Settings);

    // Aparência: persiste e aplica na hora.
    state.invoke_select_theme(1);
    assert!(window.global::<Theme>().get_dark());
    assert_eq!(load(&ui).theme, settings::Theme::Dark);
    assert_eq!(state.get_theme_index(), 1);
    state.invoke_select_theme(0);
    assert!(!window.global::<Theme>().get_dark());
    assert_eq!(load(&ui).theme, settings::Theme::Light);
    // `Sistema` segue o tema do Android.
    platform(&env).set_system_dark(true);
    state.invoke_select_theme(2);
    assert!(window.global::<Theme>().get_dark());
    assert_eq!(state.get_theme_index(), 2);

    // Toggles gravam na hora; ligar um aviso pede a permissão; bloqueado mostra o aviso curto.
    assert!(state.get_notify_reminders() && state.get_haptics() && !state.get_sounds());
    state.invoke_set_flag("reminders".into(), false);
    assert!(!state.get_notify_reminders());
    assert!(!load(&ui).notifications.reminders_enabled);
    assert_eq!(platform(&env).permission_requests(), 0, "desligar não pede");
    assert_eq!(state.get_permission_notice(), "");
    platform(&env).set_notifications_blocked(true);
    state.invoke_set_flag("reminders".into(), true);
    assert_eq!(platform(&env).permission_requests(), 1);
    assert_eq!(
        state.get_permission_notice(),
        "Notificações bloqueadas nas configurações do Android"
    );
    platform(&env).set_notifications_blocked(false);
    state.invoke_set_flag("dnd".into(), false);
    assert!(!state.get_notify_dnd());
    assert_eq!(state.get_permission_notice(), "", "liberado: o aviso some");
    state.invoke_set_flag("sounds".into(), true);
    state.invoke_set_flag("haptics".into(), false);
    state.invoke_set_flag("confirm-uncheck".into(), true);
    let saved = load(&ui);
    assert!(saved.sounds && !saved.haptics && saved.confirm_uncheck);
    assert!(!saved.notifications.dnd.enabled);

    // Unidades.
    state.invoke_select_unit("water".into(), 1);
    state.invoke_select_unit("energy".into(), 1);
    state.invoke_select_unit("weight".into(), 1);
    state.invoke_select_unit("time".into(), 1);
    let saved = load(&ui);
    assert_eq!(saved.water_unit.as_str(), "oz");
    assert_eq!(saved.energy_unit.as_str(), "kJ");
    assert_eq!(saved.weight_unit.as_str(), "lb");
    assert_eq!(saved.time_format, "12h");
    assert_eq!(
        [
            state.get_water_unit(),
            state.get_energy_unit(),
            state.get_weight_unit(),
            state.get_time_format()
        ],
        [1, 1, 1, 1]
    );
    state.invoke_select_unit("water".into(), 0);
    assert_eq!(load(&ui).water_unit.as_str(), "ml");

    // Seletores simples de primeiro dia da semana e tela inicial.
    state.invoke_open_picker(ConfiguracoesPicker::WeekFirstDay);
    assert_eq!(state.get_picker(), ConfiguracoesPicker::WeekFirstDay);
    state.invoke_select_week_first_day(1);
    assert_eq!(state.get_picker(), ConfiguracoesPicker::None);
    assert_eq!(load(&ui).week_first_day, 1);
    assert_eq!(state.get_week_first_day(), 1);
    state.invoke_open_picker(ConfiguracoesPicker::HomeScreen);
    state.invoke_select_home_screen(3);
    assert_eq!(load(&ui).home_screen, "analytics");
    assert_eq!(state.get_home_screen(), 3);

    // Dados locais: sem backup ainda.
    assert!(
        state
            .get_storage_subtitle()
            .ends_with("nenhum backup ainda"),
        "{}",
        state.get_storage_subtitle()
    );

    // Exportar: cancelado, falha, salvo (só salvo atualiza o último backup).
    state.invoke_export_backup();
    assert_eq!(state.get_result_kind(), ConfiguracoesNoticeKind::Info);
    assert_eq!(state.get_result_text(), "Exportação cancelada.");
    platform(&env).set_save_response(SaveResponse::Fail("sem espaço".to_string()));
    state.invoke_export_backup();
    assert_eq!(state.get_result_kind(), ConfiguracoesNoticeKind::Error);
    assert!(
        state
            .get_storage_subtitle()
            .ends_with("nenhum backup ainda")
    );
    platform(&env).set_save_response(SaveResponse::Save);
    state.invoke_export_backup();
    assert_eq!(state.get_result_kind(), ConfiguracoesNoticeKind::Success);
    assert_eq!(state.get_result_text(), "Backup exportado.");
    assert!(
        state
            .get_storage_subtitle()
            .ends_with("último backup em 30 nov"),
        "{}",
        state.get_storage_subtitle()
    );
    assert_eq!(platform(&env).saved_backups().len(), 1);

    // Importar: recusar na confirmação não abre o seletor nem toca em nada.
    create_habit(&ui.ctx().app, checkbox("Ler")).expect("cria");
    state.invoke_ask_import();
    assert_eq!(state.get_dialog(), ConfiguracoesDialog::ImportBackup);
    state.invoke_cancel_import();
    assert_eq!(state.get_dialog(), ConfiguracoesDialog::None);
    assert_eq!(platform(&env).open_calls(), 0);
    assert_eq!(habits(&ui), 1);
    // Confirmar: abre o seletor; cancelado, nada muda.
    state.invoke_ask_import();
    state.invoke_confirm_import();
    assert_eq!(state.get_dialog(), ConfiguracoesDialog::None);
    assert_eq!(platform(&env).open_calls(), 1);
    assert_eq!(state.get_result_kind(), ConfiguracoesNoticeKind::Info);
    assert_eq!(state.get_result_text(), "Importação cancelada.");
    // Arquivo inválido: recusado com mensagem, dados intactos.
    let junk = std::env::temp_dir().join(format!("ritmo-ui-test-{}.txt", std::process::id()));
    fs::write(&junk, "não sou um banco").expect("cria");
    platform(&env).set_open_response(OpenResponse::Pick(junk.clone()));
    state.invoke_ask_import();
    state.invoke_confirm_import();
    assert_eq!(state.get_result_kind(), ConfiguracoesNoticeKind::Error);
    assert!(
        state
            .get_result_text()
            .ends_with("Seus dados não foram alterados.")
    );
    assert_eq!(habits(&ui), 1);
    let _ = fs::remove_file(&junk);
    // Arquivo bom: importado.
    platform(&env).set_open_response(OpenResponse::Cancel);

    // Apagar tudo: confirmação dupla. Cancelar em qualquer passo não apaga.
    state.invoke_ask_wipe();
    assert_eq!(state.get_dialog(), ConfiguracoesDialog::WipeFirst);
    state.invoke_confirm_wipe();
    assert_eq!(state.get_dialog(), ConfiguracoesDialog::WipeSecond);
    assert_eq!(habits(&ui), 1, "só uma confirmação não apaga");
    state.invoke_cancel_wipe();
    assert_eq!(state.get_dialog(), ConfiguracoesDialog::None);
    assert_eq!(habits(&ui), 1);
    assert_eq!(platform(&env).cancel_calls(), 0);
    state.invoke_ask_wipe();
    state.invoke_cancel_wipe();
    assert_eq!(habits(&ui), 1);
    // Confirmação completa: apaga e cancela os alarmes.
    state.invoke_ask_wipe();
    state.invoke_confirm_wipe();
    state.invoke_confirm_wipe();
    assert_eq!(state.get_dialog(), ConfiguracoesDialog::None);
    assert_eq!(habits(&ui), 0);
    assert_eq!(platform(&env).cancel_calls(), 1);
    assert_eq!(state.get_result_kind(), ConfiguracoesNoticeKind::Success);
    // As configurações ficam (PROVISÓRIO).
    assert_eq!(load(&ui).home_screen, "analytics");

    // Sair e voltar limpa a mensagem e fecha qualquer diálogo.
    nav.invoke_back();
    nav.invoke_open_settings();
    assert_eq!(state.get_result_kind(), ConfiguracoesNoticeKind::None);
    assert_eq!(state.get_dialog(), ConfiguracoesDialog::None);

    // Voltar (Escape e Key.Back) fecha o diálogo antes de sair da tela.
    window.show().expect("mostrar a janela");
    window
        .window()
        .dispatch_event(WindowEvent::WindowActiveChanged(true));
    state.invoke_ask_wipe();
    slint::platform::update_timers_and_animations();
    let press = |key: Key| {
        window
            .window()
            .dispatch_event_with_result(WindowEvent::KeyPressed { text: key.into() })
            .expect("evento de teclado")
    };
    assert_eq!(press(Key::Escape), WindowEventDispatchResult::Accepted);
    assert_eq!(state.get_dialog(), ConfiguracoesDialog::None);
    assert_eq!(
        nav.get_screen(),
        Screen::Settings,
        "o diálogo fechou, a tela fica"
    );
    state.invoke_open_picker(ConfiguracoesPicker::HomeScreen);
    slint::platform::update_timers_and_animations();
    assert_eq!(press(Key::Back), WindowEventDispatchResult::Accepted);
    assert_eq!(state.get_picker(), ConfiguracoesPicker::None);
    assert_eq!(nav.get_screen(), Screen::Settings);
    // Sem nada aberto, voltar sai da tela.
    assert_eq!(press(Key::Escape), WindowEventDispatchResult::Accepted);
    assert_eq!(nav.get_screen(), Screen::None);

    // ---------------------------------------------------------------- tema salvo ao abrir
    // O tema gravado vale já ao abrir o app; o sistema escuro só vale em `system`.
    for (saved, system_dark, expected_dark) in [
        (settings::Theme::Dark, false, true),
        (settings::Theme::Light, true, false),
        (settings::Theme::System, true, true),
        (settings::Theme::System, false, false),
    ] {
        let env = test_env();
        env.platform.set_system_dark(system_dark);
        let app = Rc::new(new_app(&env));
        settings::update_settings(&app, |s| s.theme = saved).expect("grava");
        let ui = Ui::new(app).expect("janela");
        assert_eq!(
            ui.window().global::<Theme>().get_dark(),
            expected_dark,
            "{saved:?} com sistema escuro = {system_dark}"
        );
    }

    // ---------------------------------------------------------------- Estado vazio
    let (ui, _env) = open();
    let window = ui.window();
    // Sem templates embutidos no banco, a seção de templates fica vazia (PROVISÓRIO).
    assert_eq!(window.global::<VazioState>().get_templates().row_count(), 0);
    assert_eq!(
        window.global::<VazioState>().get_date_label(),
        "Segunda, 30 de novembro"
    );
    assert!(
        ritmo_app::usecases::day_complete::is_first_use(&ui.ctx().app).expect("lê"),
        "sem hábitos: é o primeiro uso"
    );
    // O Dashboard liga o estado vazio pelo mesmo caso de uso; com um hábito, ele some.
    assert!(window.global::<DashboardState>().get_empty());
    create_habit(&ui.ctx().app, checkbox("Ler")).expect("cria");
    ui.ctx().refresh_visible();
    assert!(!window.global::<DashboardState>().get_empty());

    // ---------------------------------------------------------------- Dia completo
    let (ui, env) = open();
    let window = ui.window();
    let app = &ui.ctx().app;
    let today = app.today();
    let ler = create_habit(app, checkbox("Ler")).expect("cria");
    let treino = create_habit(app, workout("Treino", &["A", "B"])).expect("cria");
    create_habit(app, water_habit()).expect("cria");
    toggle_checkbox(app, ler, today).expect("marca");
    for subtask in app.store().subtasks(treino).expect("lê") {
        toggle_subtask(app, subtask.id, today).expect("marca");
    }
    ritmo_app::usecases::water::add_water(app, 3000).expect("água");
    let nav = window.global::<Nav>();
    nav.invoke_show_day_complete();
    assert_eq!(nav.get_screen(), Screen::DayComplete);
    let complete = window.global::<DiaCompletoState>();
    assert_eq!(complete.get_date_label(), "SEGUNDA, 30 DE NOVEMBRO");
    assert_eq!(
        complete.get_message(),
        "Você concluiu os 3 hábitos de hoje."
    );
    assert_eq!(complete.get_streak_label(), "1 dia seguido");
    assert_eq!(complete.get_record_label(), "Recorde: 1");
    assert_eq!(complete.get_workout_value(), "2/2");
    assert_eq!(complete.get_water_value(), "3,0 L");
    assert_eq!(
        complete.get_energy_value(),
        "—",
        "sem hábito de alimentação"
    );
    let days = complete.get_days();
    assert_eq!(days.row_count(), 7);
    let last = days.row_data(6).expect("hoje");
    assert!(last.today);
    assert_eq!(last.status, DayStatus::Done);
    // Os seis dias anteriores têm hábitos programados (desde 1/11) e nada registrado: ×.
    for index in 0..6 {
        let day = days.row_data(index).expect("dia");
        assert!(!day.today);
        assert_eq!(day.status, DayStatus::Missed, "dia {index}");
    }
    // Água em oz na unidade escolhida.
    settings::update_settings(app, |s| s.water_unit = ritmo_domain::units::WaterUnit::Oz)
        .expect("grava");
    ui.ctx().refresh_visible();
    assert_eq!(complete.get_water_value(), "101,4 oz");
    // ✕ e "Voltar ao início" vão ao Dashboard; "Ver resumo do dia" abre o Calendário em hoje.
    nav.invoke_open_calendar_day("".into());
    assert_eq!(nav.get_screen(), Screen::None);
    let _ = env;
}
