//! Percorre a navegação pelos callbacks do `Nav` (os mesmos que os botões chamam), com o
//! backend de teste do Slint (sem display). Garante que o `Navigator`, o `refresh` de cada
//! camada e o espelho no global `Nav` andam juntos. Um único `#[test]`: o backend só
//! inicializa uma vez por processo.

use std::rc::Rc;

use ritmo_ui::{
    CalendarioState, ConfiguracoesState, DashboardState, Dialog, Nav, Screen, Sheet, Tab, Theme, Ui,
};
use slint::platform::{Key, WindowEvent, WindowEventDispatchResult};
use slint::{ComponentHandle, Model};

#[test]
fn nav_callbacks_reach_every_screen_and_back_unwinds() {
    i_slint_backend_testing::init_no_event_loop();
    let env = ritmo_app::testing::test_env();
    // Um hábito para o Dashboard ter o que marcar.
    ritmo_app::usecases::habits::create_habit(&env.app, ritmo_app::testing::checkbox("Meditar"))
        .expect("cria o hábito");
    let ui = Ui::new(Rc::new(env.app)).expect("janela");
    let app = ui.window();
    let nav = app.global::<Nav>();

    // Começa no Início, sem nada aberto.
    assert_eq!(nav.get_tab(), Tab::Dashboard);
    assert_eq!(nav.get_screen(), Screen::None);

    // Dashboard › Treino / Alimentação / Hidratação / Detalhe, e voltar.
    for (open, expected) in [
        (
            Box::new(|| nav.invoke_open_workout(2)) as Box<dyn Fn()>,
            Screen::Workout,
        ),
        (Box::new(|| nav.invoke_open_nutrition()), Screen::Nutrition),
        (Box::new(|| nav.invoke_open_hydration()), Screen::Hydration),
        (Box::new(|| nav.invoke_open_habit(1)), Screen::HabitDetail),
        (Box::new(|| nav.invoke_open_settings()), Screen::Settings),
    ] {
        open();
        assert_eq!(nav.get_screen(), expected);
        nav.invoke_back();
        assert_eq!(nav.get_screen(), Screen::None);
        assert_eq!(nav.get_tab(), Tab::Dashboard);
    }

    // Abas: trocar limpa a pilha; voltar na raiz de outra aba vai ao Dashboard.
    nav.invoke_select_tab(Tab::Habits);
    assert_eq!(nav.get_tab(), Tab::Habits);
    nav.invoke_back();
    assert_eq!(nav.get_tab(), Tab::Dashboard);

    // Hábitos › Detalhe › ⋮ (sheet) › Excluir (diálogo) › voltar fecha diálogo, depois tela.
    nav.invoke_select_tab(Tab::Habits);
    nav.invoke_open_habit(3);
    nav.invoke_open_habit_menu(3);
    assert_eq!(nav.get_sheet(), Sheet::HabitMenu);
    nav.invoke_confirm_delete(3);
    assert_eq!(nav.get_sheet(), Sheet::None);
    assert_eq!(nav.get_dialog(), Dialog::ConfirmDelete);
    nav.invoke_back();
    assert_eq!(nav.get_dialog(), Dialog::None);
    assert_eq!(nav.get_screen(), Screen::HabitDetail);
    nav.invoke_back();
    assert_eq!(nav.get_screen(), Screen::None);
    assert_eq!(nav.get_tab(), Tab::Habits);

    // (+) › Novo hábito › Formulário de criação; voltar cai na aba de origem.
    nav.invoke_open_create_sheet();
    assert_eq!(nav.get_sheet(), Sheet::Create);
    nav.invoke_open_form_create("workout".into());
    assert_eq!(nav.get_sheet(), Sheet::None);
    assert_eq!(nav.get_screen(), Screen::HabitForm);
    nav.invoke_back();
    assert_eq!(nav.get_screen(), Screen::None);
    assert_eq!(nav.get_tab(), Tab::Habits);

    // Formulário de edição, duplicação e template.
    for open in [
        Box::new(|| nav.invoke_open_form_edit(1)) as Box<dyn Fn()>,
        Box::new(|| nav.invoke_open_form_duplicate(1)),
        Box::new(|| nav.invoke_open_form_template(2)),
        Box::new(|| nav.invoke_open_form_template(0)),
    ] {
        open();
        assert_eq!(nav.get_screen(), Screen::HabitForm);
        nav.invoke_back();
    }

    // Alimentação › sheet Nova refeição (criar e editar) › voltar fecha o sheet.
    nav.invoke_open_nutrition();
    nav.invoke_open_meal_sheet(0);
    assert_eq!(nav.get_sheet(), Sheet::Meal);
    nav.invoke_back();
    nav.invoke_open_meal_sheet(7);
    assert_eq!(nav.get_sheet(), Sheet::Meal);
    nav.invoke_close_sheet();
    assert_eq!(nav.get_sheet(), Sheet::None);
    assert_eq!(nav.get_screen(), Screen::Nutrition);
    nav.invoke_back();

    // Dia completo › Ver resumo do dia: Calendário em foco no dia pedido.
    nav.invoke_select_tab(Tab::Dashboard);
    nav.invoke_show_day_complete();
    assert_eq!(nav.get_screen(), Screen::DayComplete);
    nav.invoke_open_calendar_day("2026-11-30".into());
    assert_eq!(nav.get_screen(), Screen::None);
    assert_eq!(nav.get_tab(), Tab::Calendar);
    assert_eq!(
        app.global::<CalendarioState>().get_selected_label(),
        "Segunda, 30 de novembro"
    );
    nav.invoke_select_tab(Tab::Analytics);
    nav.invoke_back();
    assert_eq!(nav.get_tab(), Tab::Dashboard);

    // Diálogo: cancelar fecha só o diálogo.
    nav.invoke_open_habit(1);
    nav.invoke_confirm_delete(1);
    nav.invoke_close_dialog();
    assert_eq!(nav.get_dialog(), Dialog::None);
    assert_eq!(nav.get_screen(), Screen::HabitDetail);
    nav.invoke_back();

    // Tecla voltar: Escape (desktop) e Key.Back (Android) chamam `Nav.back()`.
    app.show().expect("mostrar a janela");
    app.window()
        .dispatch_event(WindowEvent::WindowActiveChanged(true));
    let press = |key: Key| {
        app.window()
            .dispatch_event_with_result(WindowEvent::KeyPressed { text: key.into() })
            .expect("evento de teclado")
    };
    for key in [Key::Escape, Key::Back] {
        nav.invoke_open_settings();
        assert_eq!(nav.get_screen(), Screen::Settings);
        assert_eq!(press(key), WindowEventDispatchResult::Accepted);
        assert_eq!(nav.get_screen(), Screen::None, "tecla {key:?} não voltou");
    }
    // Raiz do Dashboard: nada a fechar. `Nav.back()` devolve false e a tecla é rejeitada, o
    // que faz o backend Android encerrar a Activity.
    nav.invoke_select_tab(Tab::Dashboard);
    assert!(!nav.invoke_back());
    assert_eq!(press(Key::Back), WindowEventDispatchResult::Rejected);
    assert_eq!(nav.get_tab(), Tab::Dashboard);

    // Dashboard: marcar o hábito atualiza o resumo na hora; concluir o último pendente pede o
    // "Dia completo" (o callback devolve true, uma vez por dia). Detalhes em tests/dashboard.rs.
    let dashboard = app.global::<DashboardState>();
    assert_eq!(dashboard.get_total_count(), 1);
    assert_eq!(dashboard.get_done_count(), 0);
    let habit = dashboard.get_habits().row_data(0).expect("hábito na lista");
    assert!(dashboard.invoke_toggle_habit(habit.id));
    assert_eq!(dashboard.get_done_count(), 1);

    // Configurações: escolher Escuro liga o Dark; Claro desliga.
    nav.invoke_open_settings();
    app.global::<ConfiguracoesState>().invoke_select_theme(1);
    assert!(app.global::<Theme>().get_dark());
    app.global::<ConfiguracoesState>().invoke_select_theme(0);
    assert!(!app.global::<Theme>().get_dark());
}
