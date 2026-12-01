//! Sheet Novo hábito e Formulário de hábito, de ponta a ponta pelos callbacks (os mesmos que os
//! botões chamam), com o backend de teste do Slint e o `App` em memória. Um único `#[test]`: o
//! backend só inicializa uma vez por processo.

use std::rc::Rc;

use ritmo_app::testing::{checkbox, test_env};
use ritmo_app::usecases::habits::{self, get_habit, list_habits};
use ritmo_domain::habit::{HabitKind, HabitStatus, Tracking};
use ritmo_ui::{FormularioDeHabitoState, Nav, Screen, Sheet, SheetNovoHabitoState, Tab, Ui};
use slint::{ComponentHandle, Model};

fn names(model: slint::ModelRc<slint::SharedString>) -> Vec<String> {
    model.iter().map(|s| s.to_string()).collect()
}

#[test]
fn the_create_sheet_and_the_form_create_and_edit_every_mechanism() {
    i_slint_backend_testing::init_no_event_loop();
    let env = test_env();
    let app = Rc::new(env.app);
    // Um hábito para editar: o primeiro do seed da memória (id 1).
    let seeded = habits::create_habit(&app, checkbox("Meditar")).expect("cria");
    let ui = Ui::new(app.clone()).expect("janela");
    let window = ui.window();
    let nav = window.global::<Nav>();
    let form = window.global::<FormularioDeHabitoState>();
    let active = || list_habits(&app, HabitStatus::Active).expect("lê");

    // Sheet: Alimentação sem o hábito abre o formulário do tipo (D4), com a meta só de leitura.
    nav.invoke_select_tab(Tab::Habits);
    nav.invoke_open_create_sheet();
    assert_eq!(nav.get_sheet(), Sheet::Create);
    window.global::<SheetNovoHabitoState>().invoke_open_food();
    assert_eq!(nav.get_sheet(), Sheet::None);
    assert_eq!(nav.get_screen(), Screen::HabitForm);
    assert_eq!(form.get_title(), "Novo hábito");
    assert_eq!(form.get_subtitle(), "Tipo: Alimentação");
    assert_eq!(form.get_primary_label(), "Criar hábito");
    assert!(form.get_tracking_locked());
    assert_eq!(
        form.get_goals_mode(),
        3,
        "metas de alimentação só de leitura"
    );
    assert!(!form.get_show_value_fields());
    nav.invoke_back();
    assert_eq!(nav.get_tab(), Tab::Habits, "voltar cai na aba de origem");

    // Checkbox: tipo Genérico, nome, salvar leva a Hábitos.
    nav.invoke_open_create_sheet();
    nav.invoke_open_form_create("generic".into());
    assert_eq!(form.get_tracking_index(), 0);
    assert_eq!(form.get_goals_mode(), 0);
    assert_eq!(form.get_start_date(), "30/11/2026");
    form.set_name("Alongar".into());
    form.invoke_save();
    assert_eq!(nav.get_screen(), Screen::None);
    assert_eq!(nav.get_tab(), Tab::Habits);
    assert_eq!(active().len(), 2);

    // Erros: nome vazio e contador sem unidade e sem meta. Nada grava e a tela fica.
    nav.invoke_open_form_create("generic".into());
    form.invoke_pick_tracking(2);
    assert_eq!(form.get_unit(), "vez");
    assert_eq!(form.get_step(), "1");
    form.set_unit("".into());
    form.invoke_save();
    assert_eq!(nav.get_screen(), Screen::HabitForm);
    assert_eq!(form.get_error_name(), "Dê um nome ao hábito.");
    assert_eq!(form.get_error_unit(), "Informe a unidade.");
    assert_eq!(form.get_error_goal_ideal(), "Informe a meta ideal.");
    assert_eq!(form.get_error_general(), "Corrija os campos destacados.");
    assert!(form.get_scroll_token() > 0);
    assert_eq!(form.get_scroll_section(), 0);
    assert_eq!(active().len(), 2, "nada foi gravado");

    // Contador: preenche e salva.
    form.set_name("Copos".into());
    form.set_unit("copos".into());
    form.set_goal_ideal("8".into());
    form.set_goal_min("6".into());
    form.invoke_save();
    assert_eq!(nav.get_screen(), Screen::None);
    let counter = active()
        .into_iter()
        .find(|h| h.name == "Copos")
        .expect("criado");
    assert_eq!(counter.tracking, Tracking::Counter);
    assert_eq!(counter.unit.as_deref(), Some("copos"));
    assert_eq!(
        (counter.goal_min, counter.goal_ideal),
        (Some(6.0), Some(8.0))
    );
    assert_eq!(counter.step_value, Some(1.0));

    // Quantidade, duração: pelos tipos do sheet.
    nav.invoke_open_form_create("reading".into());
    assert_eq!(form.get_unit(), "páginas");
    assert_eq!(form.get_tracking_index(), 4);
    form.set_name("Leitura".into());
    form.set_goal_ideal("20".into());
    form.invoke_save();
    nav.invoke_open_form_create("sleep".into());
    assert_eq!(form.get_tracking_index(), 3);
    form.set_name("Sono".into());
    form.set_goal_min("7".into());
    form.set_goal_ideal("8".into());
    form.invoke_save();
    let by_name = |name: &str| {
        active()
            .into_iter()
            .find(|h| h.name == name)
            .expect("criado")
    };
    assert_eq!(by_name("Leitura").tracking, Tracking::Quantity);
    assert_eq!(by_name("Sono").tracking, Tracking::Duration);
    assert_eq!(by_name("Sono").goal_min, Some(7.0));

    // Subtarefas: linhas editáveis, a vazia sai, mínima `N de M`.
    nav.invoke_open_form_create("workout".into());
    assert_eq!(form.get_goals_mode(), 1);
    assert_eq!(form.get_subtasks_title(), "Subtarefas · 0 exercícios");
    form.invoke_add_subtask();
    form.invoke_add_subtask();
    form.invoke_add_subtask();
    assert_eq!(names(form.get_subtask_names()).len(), 3);
    form.invoke_subtask_edited(0, "Supino".into(), "4 × 10 · 60 kg".into());
    form.invoke_subtask_edited(2, "Remada".into(), "".into());
    assert_eq!(form.get_subtasks_title(), "Subtarefas · 2 exercícios");
    assert_eq!(form.get_goal_total(), "de 2");
    assert_eq!(form.get_goal_ideal_label(), "2 de 2");
    form.set_name("Upper Body".into());
    form.invoke_pick_frequency(1);
    form.invoke_toggle_weekday(0);
    assert_eq!(
        form.get_frequency_index(),
        1,
        "tocar um dia em Diária vira Semanal"
    );
    form.set_time("18:30".into());
    form.invoke_save();
    assert_eq!(nav.get_screen(), Screen::None);
    let upper = by_name("Upper Body");
    let detail = get_habit(&app, upper.id).expect("lê");
    assert_eq!(upper.tracking, Tracking::Subtasks);
    assert_eq!(
        detail
            .subtasks
            .iter()
            .map(|s| s.name.as_str())
            .collect::<Vec<_>>(),
        ["Supino", "Remada"]
    );
    assert_eq!(detail.subtasks[0].detail.as_deref(), Some("4 × 10 · 60 kg"));
    assert_eq!(
        upper.time_of_day.map(|t| t.to_string()),
        Some("18:30:00".to_owned())
    );

    // Água: sem o hábito abre o formulário com 3.000 ml; com ele, a tela Hidratação.
    nav.invoke_open_create_sheet();
    window.global::<SheetNovoHabitoState>().invoke_open_water();
    assert_eq!(nav.get_screen(), Screen::HabitForm);
    assert_eq!(form.get_goal_ideal(), "3000");
    assert_eq!(form.get_step(), "250");
    form.set_name("Hidratação".into());
    form.invoke_save();
    assert_eq!(by_name("Hidratação").kind, HabitKind::Water);
    nav.invoke_open_create_sheet();
    window.global::<SheetNovoHabitoState>().invoke_open_water();
    assert_eq!(nav.get_screen(), Screen::Hydration);
    nav.invoke_back();
    // Um segundo hábito de água direto pelo formulário é recusado (D4), sem gravar.
    nav.invoke_open_form_create("water".into());
    form.set_name("Água 2".into());
    form.invoke_save();
    assert_eq!(nav.get_screen(), Screen::HabitForm);
    assert_eq!(
        form.get_error_general(),
        "Já existe um hábito de hidratação."
    );
    nav.invoke_back();

    // Mensal sem dia: erro. Com dia: grava.
    nav.invoke_open_form_create("generic".into());
    form.set_name("Pagar contas".into());
    form.invoke_pick_frequency(2);
    form.invoke_save();
    assert_eq!(
        form.get_error_month_days(),
        "Escolha ao menos um dia do mês."
    );
    assert_eq!(
        form.invoke_add_month_day("40".into()),
        "Informe um dia de 1 a 31."
    );
    assert_eq!(form.invoke_add_month_day("15".into()), "");
    assert_eq!(form.invoke_add_month_day("1".into()), "");
    assert_eq!(form.get_month_days().iter().collect::<Vec<_>>(), [1, 15]);
    form.invoke_save();
    assert_eq!(by_name("Pagar contas").month_days, [1, 15]);

    // Lembrete e dependência: o novo lembrete valida `HH:MM`; a dependência escolhe entre ativos.
    nav.invoke_open_form_create("generic".into());
    form.set_name("Creatina".into());
    assert_eq!(
        form.invoke_add_reminder("9h".into(), false),
        "Use o formato HH:MM."
    );
    assert_eq!(form.invoke_add_reminder("08:00".into(), true), "");
    assert_eq!(names(form.get_reminder_titles()), ["08:00"]);
    assert_eq!(
        names(form.get_reminder_details()),
        ["Se ainda estiver pendente"]
    );
    form.invoke_toggle_reminder(0, false);
    assert!(!form.get_reminder_enabled().row_data(0).expect("linha"));
    let options = names(form.get_dependency_option_names());
    assert!(options.contains(&"Meditar".to_owned()), "{options:?}");
    let meditar = options
        .iter()
        .position(|n| n == "Meditar")
        .expect("oferece");
    form.invoke_add_dependency(i32::try_from(meditar).expect("índice"));
    assert_eq!(names(form.get_dependency_names()), ["Meditar"]);
    assert!(!names(form.get_dependency_option_names()).contains(&"Meditar".to_owned()));
    form.invoke_save();
    let creatina = by_name("Creatina");
    let d = get_habit(&app, creatina.id).expect("lê");
    assert_eq!(d.dependencies, [seeded]);
    assert_eq!(
        (
            d.reminders.len(),
            d.reminders[0].enabled,
            d.reminders[0].only_if_pending
        ),
        (1, false, true)
    );

    // Editar: carrega o hábito, muda e volta (a tela de origem reaparece).
    nav.invoke_select_tab(Tab::Habits);
    let count_before_edit = active().len();
    nav.invoke_open_form_edit(i32::try_from(creatina.id.0).expect("id"));
    assert_eq!(form.get_title(), "Editar hábito");
    assert_eq!(form.get_primary_label(), "Salvar");
    assert_eq!(form.get_name(), "Creatina");
    assert_eq!(names(form.get_dependency_names()), ["Meditar"]);
    form.set_name("Creatina 5 g".into());
    form.invoke_remove_dependency(0);
    form.invoke_pick_color(5);
    form.invoke_pick_icon(1);
    form.invoke_save();
    assert_eq!(nav.get_screen(), Screen::None, "editar volta");
    assert_eq!(nav.get_tab(), Tab::Habits);
    let d = get_habit(&app, creatina.id).expect("lê");
    assert_eq!(d.habit.name, "Creatina 5 g");
    assert!(d.dependencies.is_empty());
    assert_eq!((d.habit.color_index, d.habit.icon.as_str()), (5, "flame"));
    assert_eq!(active().len(), count_before_edit, "editar não cria hábito");

    // Salvar template: só o template, com o nome do hábito; volta para Hábitos.
    nav.invoke_open_form_create("workout".into());
    form.invoke_add_subtask();
    form.invoke_subtask_edited(0, "Agachamento".into(), "".into());
    form.set_name("Treino de perna".into());
    let before = active().len();
    form.invoke_save_template();
    assert_eq!(nav.get_screen(), Screen::None);
    assert_eq!(nav.get_tab(), Tab::Habits);
    assert_eq!(active().len(), before, "não cria o hábito");
    let templates = habits::templates(&app).expect("lê");
    assert_eq!(templates.len(), 1);
    assert_eq!(templates[0].name, "Treino de perna");

    // Duplicar abre uma criação com `(cópia)`; sair não grava nada.
    nav.invoke_open_form_duplicate(i32::try_from(upper.id.0).expect("id"));
    assert_eq!(form.get_name(), "Upper Body (cópia)");
    assert_eq!(form.get_title(), "Duplicar hábito");
    nav.invoke_back();
    assert_eq!(active().len(), before);

    // Hábito inexistente: o formulário abre com aviso e não quebra.
    nav.invoke_open_form_edit(999);
    assert_eq!(nav.get_screen(), Screen::HabitForm);
    assert!(
        form.get_error_general()
            .starts_with("Não foi possível abrir o hábito")
    );
    form.invoke_save();
    assert_eq!(
        nav.get_screen(),
        Screen::HabitForm,
        "salvar um hábito que não existe falha"
    );
    nav.invoke_back();

    // No fim há um único hábito de água (D4).
    assert_eq!(
        active()
            .iter()
            .filter(|h| h.kind == HabitKind::Water)
            .count(),
        1
    );
}
