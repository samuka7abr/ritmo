//! Tela Treino pelos callbacks do `TreinoState` (os mesmos que as linhas e os botões chamam),
//! com o backend de teste do Slint (sem display) e um `App` em memória. Um único `#[test]`: o
//! backend só inicializa uma vez por processo.

use std::rc::Rc;

use ritmo_app::testing::{test_env, time, workout};
use ritmo_app::usecases::habits::create_habit;
use ritmo_ui::{Nav, Screen, TreinoExercise, TreinoState, Ui};
use slint::{ComponentHandle, Model};

fn exercise(state: &TreinoState<'_>, index: usize) -> TreinoExercise {
    state.get_exercises().row_data(index).expect("exercício")
}

#[test]
fn treino_callbacks_mark_complete_and_undo_through_the_state() {
    i_slint_backend_testing::init_no_event_loop();
    let env = test_env();
    let mut write = workout("Upper Body", &["Supino reto", "Remada", "Rosca direta"]);
    write.subtasks[0].detail = Some("4 séries × 10 · 60 kg".to_owned());
    write.config.goal_min = Some(2.0);
    write.config.time_of_day = Some(time(18, 30));
    let habit = create_habit(&env.app, write).expect("cria");
    let platform = env.platform.clone();
    let ui = Ui::new(Rc::new(env.app)).expect("janela");
    let window = ui.window();
    let nav = window.global::<Nav>();
    let state = window.global::<TreinoState>();

    // Abrir pelo Nav preenche o State: nada marcado, botão primário, sem banner.
    nav.invoke_open_workout(i32::try_from(habit.0).expect("id pequeno"));
    assert_eq!(nav.get_screen(), Screen::Workout);
    assert!(state.get_loaded());
    assert_eq!(state.get_error(), "");
    assert_eq!(state.get_name(), "Upper Body");
    assert_eq!(state.get_schedule(), "Segunda-feira · 18:30");
    assert_eq!(state.get_ring_label(), "0/3");
    assert_eq!(state.get_min_label(), "Meta mínima: 2");
    assert_eq!(state.get_status_label(), "Em andamento");
    assert!(!state.get_completed());
    assert!(state.get_manual_primary());
    assert!(state.get_show_helper());
    assert_eq!(state.get_exercises().row_count(), 3);
    assert_eq!(exercise(&state, 0).series, 4, "4 séries do detalhe");
    assert_eq!(exercise(&state, 1).series, 0, "sem detalhe, sem marcadores");
    assert_eq!(state.get_note(), "");
    assert_eq!(state.get_sessions().row_count(), 0);

    // Tocar numa linha marca; tocar de novo desmarca.
    let first = exercise(&state, 0).id;
    state.invoke_toggle_exercise(first);
    assert_eq!(state.get_ring_label(), "1/3");
    assert_eq!(state.get_done_label(), "1 de 3");
    assert!(exercise(&state, 0).done);
    state.invoke_toggle_exercise(first);
    assert_eq!(state.get_ring_label(), "0/3");
    assert!(!exercise(&state, 0).done);

    // O último exercício conclui sozinho: anel cheio, selo, banner, botão inerte e vibração.
    for index in 0..3 {
        state.invoke_toggle_exercise(exercise(&state, index).id);
    }
    assert!(state.get_completed());
    assert_eq!(state.get_progress(), 1.0);
    assert_eq!(state.get_status_label(), "Concluído");
    assert_eq!(state.get_banner_title(), "Treino concluído automaticamente");
    assert_eq!(state.get_manual_label(), "Treino concluído");
    assert!(!state.get_manual_primary());
    assert!(!state.get_manual_undo());
    assert_eq!(platform.vibrations(), 1, "vibra ao concluir");

    // Desmarcar um volta a andamento.
    state.invoke_toggle_exercise(exercise(&state, 2).id);
    assert!(!state.get_completed());
    assert_eq!(state.get_ring_label(), "2/3");
    assert!(state.get_manual_primary());

    // Conclusão manual: anel cheio, o 2/3 continua, o botão desfaz.
    state.invoke_complete_manually();
    assert!(state.get_completed());
    assert_eq!(state.get_progress(), 1.0);
    assert_eq!(state.get_ring_label(), "2/3");
    assert_eq!(state.get_banner_title(), "Treino concluído manualmente");
    assert_eq!(state.get_manual_label(), "Desfazer conclusão manual");
    assert!(state.get_manual_undo());
    assert_eq!(platform.vibrations(), 2, "vibra ao concluir manualmente");

    // Desfazer devolve o estado automático, com as marcações intactas.
    state.invoke_undo_manual();
    assert!(!state.get_completed());
    assert_eq!(state.get_ring_label(), "2/3");
    assert_eq!(state.get_manual_label(), "Concluir treino manualmente");

    // Hábito que não existe: sem conteúdo, só a mensagem; sem pânico.
    nav.invoke_open_workout(999);
    assert!(!state.get_loaded());
    assert_ne!(state.get_error(), "");
    assert_eq!(state.get_exercises().row_count(), 0);
}
