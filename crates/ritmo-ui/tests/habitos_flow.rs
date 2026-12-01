//! Fluxo das três telas de gerenciamento (Hábitos, sheet Ações do hábito e diálogo de exclusão)
//! pelos callbacks, com o backend de teste do Slint (sem display). Um único `#[test]`: o
//! backend só inicializa uma vez por processo.

use std::rc::Rc;

use ritmo_app::App;
use ritmo_app::testing::{checkbox, test_env, water_habit, workout};
use ritmo_app::usecases::checkin::toggle_checkbox;
use ritmo_app::usecases::habits::{archive_habit, create_habit, pause_habit, save_as_template};
use ritmo_app::usecases::today::today_habits;
use ritmo_domain::ids::HabitId;
use ritmo_domain::state::HabitDayState;
use ritmo_ui::{
    AppWindow, ConfirmarExclusaoState, Dialog, HabitosState, MenuDoHabitoState, Nav, Screen, Sheet,
    Tab, Ui,
};
use slint::{ComponentHandle, Model};

fn id(habit: HabitId) -> i32 {
    i32::try_from(habit.0).expect("id cabe em i32")
}

/// Nomes dos itens da lista, na ordem.
fn names(app: &AppWindow) -> Vec<String> {
    app.global::<HabitosState>()
        .get_items()
        .iter()
        .map(|item| item.name.to_string())
        .collect()
}

#[test]
fn habits_menu_and_delete_dialog_work_through_their_callbacks() {
    i_slint_backend_testing::init_no_event_loop();
    let env = test_env();
    let meditate = create_habit(&env.app, checkbox("Meditação")).expect("cria");
    let upper = create_habit(&env.app, workout("Upper Body", &["Supino", "Remada"])).expect("cria");
    let run = create_habit(&env.app, checkbox("Corrida")).expect("cria");
    let duo = create_habit(&env.app, checkbox("Duolingo")).expect("cria");
    let water = create_habit(&env.app, water_habit()).expect("cria");
    pause_habit(&env.app, run).expect("pausa");
    archive_habit(&env.app, duo).expect("arquiva");

    let app_handle: Rc<App> = Rc::new(env.app);
    let ui = Ui::new(app_handle.clone()).expect("janela");
    let app = ui.window();
    let nav = app.global::<Nav>();
    let list = app.global::<HabitosState>();
    nav.invoke_select_tab(Tab::Habits);

    // ---------- Hábitos: abas, contagens, filtros ----------

    assert_eq!(list.get_subtitle(), "3 ativos · 1 pausado · 1 arquivado");
    assert_eq!(
        (
            list.get_active_count(),
            list.get_paused_count(),
            list.get_archived_count()
        ),
        (3, 1, 1)
    );
    assert_eq!(names(app), ["Meditação", "Upper Body", "Hidratação"]);
    assert_eq!(list.get_count_label(), "3 hábitos");
    assert_eq!(list.get_type_label(), "Tipo: todos");
    assert_eq!(list.get_empty_text(), "");
    let rows: Vec<_> = list.get_items().iter().collect();
    assert_eq!(rows[1].badge, "Subtarefas · 2");
    assert_eq!(rows[2].badge, "Contador · 3 L");
    assert_eq!(rows[0].recurrence, "Diário");
    assert_eq!(rows[0].rate_caption, "30 dias");
    assert_eq!(rows[0].bars.row_count(), 14);

    list.invoke_tab_selected(1);
    assert_eq!(names(app), ["Corrida"]);
    let paused = list.get_items().row_data(0).expect("item");
    assert_eq!(paused.recurrence, "Pausado desde 30 nov");
    assert_eq!(paused.action, "Retomar");
    assert_eq!(paused.rate, "—");
    assert!(!paused.archived);
    assert_eq!(list.get_count_label(), "1 hábito");

    list.invoke_tab_selected(2);
    let archived = list.get_items().row_data(0).expect("item");
    assert_eq!(archived.name, "Duolingo");
    assert_eq!(archived.recurrence, "Arquivado em 30 nov");
    assert_eq!(archived.action, "Restaurar");
    assert!(archived.archived);

    // Trocar de aba zera só a categoria.
    list.invoke_tab_selected(0);
    list.invoke_type_selected(2);
    list.invoke_category_selected(2);
    assert_eq!(names(app), ["Upper Body"]);
    assert_eq!(list.get_count_label(), "1 hábito em Treino");
    assert_eq!(list.get_type_label(), "Tipo: Subtarefas");
    list.invoke_tab_selected(1);
    assert_eq!(list.get_category_filter(), 0);
    assert_eq!(list.get_type_filter(), 2, "o tipo continua");
    list.invoke_tab_selected(0);
    list.invoke_type_selected(0);

    list.invoke_query_edited("hidratacao".into());
    assert_eq!(names(app), ["Hidratação"], "sem acento e pela categoria");
    list.invoke_query_edited("xyz".into());
    assert!(names(app).is_empty());
    assert_eq!(list.get_empty_text(), "Nenhum hábito encontrado");
    list.invoke_query_edited("".into());
    assert_eq!(names(app).len(), 3);

    // ---------- Retomar e Restaurar na hora ----------

    list.invoke_reactivate(id(run));
    list.invoke_reactivate(id(duo));
    assert_eq!(
        (
            list.get_active_count(),
            list.get_paused_count(),
            list.get_archived_count()
        ),
        (5, 0, 0)
    );
    list.invoke_tab_selected(1);
    assert_eq!(list.get_empty_text(), "Nenhum hábito pausado");
    list.invoke_tab_selected(0);

    // ---------- Sheet Ações do hábito ----------

    let menu = app.global::<MenuDoHabitoState>();
    nav.invoke_open_habit_menu(id(meditate));
    assert_eq!(nav.get_sheet(), Sheet::HabitMenu);
    assert_eq!(menu.get_name(), "Meditação");
    assert_eq!(menu.get_detail(), "Checkbox · diário");
    assert!(menu.get_can_act_today());
    assert!(menu.get_can_duplicate());
    assert!(menu.get_can_pause() && menu.get_can_archive());
    assert!(!menu.get_can_resume() && !menu.get_can_restore());

    // Água: Duplicar indisponível.
    nav.invoke_open_habit_menu(id(water));
    assert!(!menu.get_can_duplicate());
    assert_eq!(menu.get_detail(), "Contador · diário");

    // Concluir hoje e Pular hoje: gravam e fecham o sheet.
    let today = app_handle.today();
    nav.invoke_open_habit_menu(id(meditate));
    menu.invoke_complete_today();
    assert_eq!(nav.get_sheet(), Sheet::None);
    let state_of = |habit: HabitId| {
        today_habits(&app_handle, today)
            .expect("lê")
            .into_iter()
            .find(|row| row.id == habit)
            .map(|row| row.state)
    };
    assert_eq!(state_of(meditate), Some(HabitDayState::Done));
    nav.invoke_open_habit_menu(id(run));
    menu.invoke_skip_today();
    assert_eq!(state_of(run), Some(HabitDayState::Skipped));

    // Pausar: some do dia, a lista de baixo reflete, e o sheet de um pausado oferece Retomar e
    // Arquivar, com Concluir e Pular hoje desligados.
    nav.invoke_open_habit_menu(id(run));
    menu.invoke_pause();
    assert_eq!(nav.get_sheet(), Sheet::None);
    assert_eq!(list.get_paused_count(), 1);
    assert_eq!(list.get_active_count(), 4);
    nav.invoke_open_habit_menu(id(run));
    assert!(!menu.get_can_act_today());
    assert!(menu.get_can_resume() && menu.get_can_archive());
    assert!(!menu.get_can_pause() && !menu.get_can_restore());
    // P2: arquivar direto a partir de pausado.
    menu.invoke_archive();
    assert_eq!(list.get_paused_count(), 0);
    assert_eq!(list.get_archived_count(), 1);
    nav.invoke_open_habit_menu(id(run));
    assert!(menu.get_can_restore() && !menu.get_can_archive());
    menu.invoke_restore();
    assert_eq!(list.get_archived_count(), 0);

    // Duplicar: cópia direta no fim da lista.
    nav.invoke_open_habit_menu(id(upper));
    menu.invoke_duplicate();
    assert_eq!(nav.get_sheet(), Sheet::None);
    assert!(names(app).contains(&"Upper Body (cópia)".to_string()));

    // Salvar como template: o nome é o do hábito; o card aparece em Templates.
    assert_eq!(list.get_templates().row_count(), 0);
    nav.invoke_open_habit_menu(id(upper));
    menu.invoke_save_as_template();
    let template = list.get_templates().row_data(0).expect("template");
    assert_eq!(template.name, "Upper Body");
    assert_eq!(template.description, "1 hábito · 2 subtarefas");
    assert_eq!(template.categories.row_count(), 1);

    // Usar o template cria os hábitos e vai à aba Ativos, sem filtros.
    let before = list.get_active_count();
    list.invoke_tab_selected(1);
    list.invoke_use_template(template.id);
    assert_eq!(list.get_tab(), 0);
    assert_eq!(list.get_active_count(), before + 1);

    // Template com hidratação, já existindo hidratação: cai no Formulário a partir do template.
    let water_template = save_as_template(&app_handle, water, "Água", None).expect("salva");
    nav.invoke_select_tab(Tab::Habits);
    list.invoke_use_template(i32::try_from(water_template.0).expect("id cabe"));
    assert_eq!(nav.get_screen(), Screen::HabitForm);
    nav.invoke_back();

    // ---------- Diálogo de exclusão ----------

    let dialog = app.global::<ConfirmarExclusaoState>();
    toggle_checkbox(&app_handle, meditate, today).expect("marca");
    toggle_checkbox(&app_handle, meditate, today.pred_opt().expect("ontem")).expect("marca");
    nav.invoke_select_tab(Tab::Habits);
    nav.invoke_open_habit_menu(id(meditate));
    nav.invoke_confirm_delete(id(meditate));
    assert_eq!(nav.get_dialog(), Dialog::ConfirmDelete);
    assert_eq!(dialog.get_title(), "Excluir “Meditação”?");
    assert!(dialog.get_message().contains("os 2 registros"));
    assert!(dialog.get_can_archive());
    // Cancelar fecha só o diálogo.
    nav.invoke_close_dialog();
    assert_eq!(nav.get_dialog(), Dialog::None);
    assert_eq!(nav.get_tab(), Tab::Habits);

    // Singular e zero.
    nav.invoke_confirm_delete(id(upper));
    assert_eq!(
        dialog.get_message(),
        "O hábito será apagado deste aparelho. Não é possível desfazer."
    );
    toggle_checkbox(&app_handle, run, today).expect("marca");
    nav.invoke_confirm_delete(id(run));
    assert!(
        dialog
            .get_message()
            .contains("O hábito e 1 registro do histórico")
    );
    nav.invoke_close_dialog();

    // Excluir a partir da lista de Hábitos: apaga e continua em Hábitos.
    nav.invoke_open_habit_menu(id(meditate));
    nav.invoke_confirm_delete(id(meditate));
    dialog.invoke_confirm_delete();
    assert_eq!(nav.get_dialog(), Dialog::None);
    assert_eq!(nav.get_tab(), Tab::Habits);
    assert_eq!(nav.get_screen(), Screen::None);
    assert!(!names(app).contains(&"Meditação".to_string()));

    // Excluir a partir do Detalhe aberto de Hábitos: volta a Hábitos (P20).
    nav.invoke_open_habit(id(run));
    nav.invoke_confirm_delete(id(run));
    dialog.invoke_archive();
    assert_eq!(nav.get_screen(), Screen::None);
    assert_eq!(nav.get_dialog(), Dialog::None);
    assert_eq!(nav.get_tab(), Tab::Habits);
    list.invoke_tab_selected(2);
    assert_eq!(names(app), ["Corrida"], "arquivado pelo diálogo");
    list.invoke_tab_selected(0);

    // Hábito já arquivado: o diálogo some com a sugestão de arquivar.
    nav.invoke_confirm_delete(id(run));
    assert!(!dialog.get_can_archive());
    nav.invoke_close_dialog();

    // Detalhe aberto de outra tela (Dashboard): excluir volta ao Dashboard (P20).
    nav.invoke_select_tab(Tab::Dashboard);
    nav.invoke_open_habit(id(upper));
    nav.invoke_confirm_delete(id(upper));
    dialog.invoke_confirm_delete();
    assert_eq!(nav.get_screen(), Screen::None);
    assert_eq!(nav.get_tab(), Tab::Dashboard);
    assert!(
        today_habits(&app_handle, today)
            .expect("lê")
            .iter()
            .all(|row| row.id != upper)
    );
}
