//! Formulário de hábito sobre o SQLite com o seed de 2026-11-30: abrir e salvar sem mudar nada
//! não altera nenhum hábito do seed (subtarefas, lembretes por intervalo, metas nulas de
//! alimentação...), editar persiste a mudança e criar grava cada mecanismo.

use ritmo_app::testing::{at, date, time};
use ritmo_app::usecases::habit_form::{
    FormDraft, FormIssue, FormTarget, load_draft, new_draft, save_habit, save_template,
};
use ritmo_app::usecases::habits::{HabitDetail, get_habit, templates};
use ritmo_app::{App, FixedClock, NullPlatform};
use ritmo_domain::habit::{Habit, HabitKind, HabitStatus, Tracking};
use ritmo_domain::habit_form::SubtaskDraft;
use ritmo_domain::ids::{HabitId, SubtaskId};
use ritmo_domain::reminders::ReminderSchedule;
use ritmo_storage::SqliteStore;
use ritmo_storage::seed::REFERENCE_DATE;

fn seeded_app() -> App {
    let store = SqliteStore::open_in_memory().expect("banco em memória");
    store.seed_reference(REFERENCE_DATE).expect("seed");
    App::new(
        Box::new(store),
        Box::new(FixedClock::new(at(date(2026, 11, 30), 10, 0))),
        Box::new(NullPlatform::new()),
    )
}

type Fingerprint = (
    Habit,
    Vec<(SubtaskId, String, Option<String>)>,
    Vec<HabitId>,
    Vec<(ReminderSchedule, bool, bool)>,
);

/// O hábito inteiro sem o que muda por ser regravado: os ids dos lembretes e o número absoluto
/// de `subtask.position` (o seed numera de 1 e `update_habit` de 0; a ordem é a mesma).
fn fingerprint(detail: &HabitDetail) -> Fingerprint {
    (
        detail.habit.clone(),
        detail
            .subtasks
            .iter()
            .map(|s| (s.id, s.name.clone(), s.detail.clone()))
            .collect(),
        detail.dependencies.clone(),
        detail
            .reminders
            .iter()
            .map(|r| (r.schedule, r.only_if_pending, r.enabled))
            .collect(),
    )
}

#[test]
fn opening_and_saving_every_seed_habit_changes_nothing() {
    let app = seeded_app();
    for id in (1..=15).map(HabitId) {
        let before = fingerprint(&get_habit(&app, id).expect("lê"));
        let draft = load_draft(&app, id).expect("carrega");
        assert_eq!(
            save_habit(&app, Some(id), &draft),
            Ok(id),
            "{}",
            before.0.name
        );
        let after = fingerprint(&get_habit(&app, id).expect("lê"));
        assert_eq!(
            after, before,
            "{} mudou ao salvar sem editar",
            before.0.name
        );
    }
}

#[test]
fn editing_a_seed_habit_persists_the_change() {
    let app = seeded_app();
    let upper_body = HabitId(5);
    let before = get_habit(&app, upper_body).expect("lê");
    assert_eq!(before.habit.name, "Upper Body");
    assert_eq!(before.subtasks.len(), 5);

    let mut draft = load_draft(&app, upper_body).expect("carrega");
    assert_eq!(draft.fields.goal_min, "4");
    assert_eq!(draft.fields.time, "18:30");
    draft.fields.name = "Upper Body A".to_string();
    draft.fields.goal_min = "3".to_string();
    draft.fields.time = "19:00".to_string();
    draft.fields.color_index = 4;
    draft.fields.subtasks[0].name = "Supino reto".to_string();
    draft.fields.subtasks[0].detail = "4 × 10 · 60 kg".to_string();
    draft.fields.subtasks.pop();
    save_habit(&app, Some(upper_body), &draft).expect("salva");

    let after = get_habit(&app, upper_body).expect("lê");
    assert_eq!(after.habit.name, "Upper Body A");
    assert_eq!(after.habit.goal_min, Some(3.0));
    assert_eq!(after.habit.time_of_day, Some(time(19, 0)));
    assert_eq!(after.habit.color_index, 4);
    assert_eq!(after.habit.status, HabitStatus::Active);
    assert_eq!(after.subtasks.len(), 4);
    assert_eq!(after.subtasks[0].id, before.subtasks[0].id, "id mantido");
    assert_eq!(after.subtasks[0].name, "Supino reto");
    assert_eq!(after.subtasks[0].detail.as_deref(), Some("4 × 10 · 60 kg"));
}

#[test]
fn creating_each_mechanism_persists_it() {
    let app = seeded_app();
    let create = |kind: HabitKind, name: &str, set: &dyn Fn(&mut FormDraft)| {
        let mut draft = new_draft(&app, kind);
        draft.fields.name = name.to_string();
        set(&mut draft);
        save_habit(&app, None, &draft).expect("cria")
    };

    let checkbox = create(HabitKind::Generic, "Alongar", &|_| {});
    let counter = create(HabitKind::Generic, "Copos", &|d| {
        d.fields.set_tracking(Tracking::Counter);
        d.fields.unit = "copos".to_string();
        d.fields.goal_ideal = "8".to_string();
    });
    let quantity = create(HabitKind::Reading, "Artigos", &|d| {
        d.fields.goal_ideal = "3".to_string();
    });
    let duration = create(HabitKind::Study, "Violão", &|d| {
        d.fields.goal_min = "20".to_string();
        d.fields.goal_ideal = "30".to_string();
    });
    let subtasks = create(HabitKind::Workout, "Costas", &|d| {
        d.fields.subtasks = vec![
            SubtaskDraft {
                id: None,
                name: "Barra".to_string(),
                detail: "3 × 8".to_string(),
            },
            SubtaskDraft {
                id: None,
                name: "Remada".to_string(),
                detail: String::new(),
            },
        ];
        d.fields.goal_min = "1".to_string();
    });

    let tracking = |id| get_habit(&app, id).expect("lê").habit.tracking;
    assert_eq!(tracking(checkbox), Tracking::Checkbox);
    assert_eq!(tracking(counter), Tracking::Counter);
    assert_eq!(tracking(quantity), Tracking::Quantity);
    assert_eq!(tracking(duration), Tracking::Duration);
    assert_eq!(tracking(subtasks), Tracking::Subtasks);
    let counter = get_habit(&app, counter).expect("lê").habit;
    assert_eq!(
        (
            counter.unit.as_deref(),
            counter.step_value,
            counter.goal_ideal
        ),
        (Some("copos"), Some(1.0), Some(8.0))
    );
    let duration = get_habit(&app, duration).expect("lê").habit;
    assert_eq!(
        (duration.goal_min, duration.goal_ideal),
        (Some(20.0), Some(30.0))
    );
    let subtasks = get_habit(&app, subtasks).expect("lê");
    assert_eq!(
        subtasks
            .subtasks
            .iter()
            .map(|s| (s.name.as_str(), s.detail.as_deref()))
            .collect::<Vec<_>>(),
        [("Barra", Some("3 × 8")), ("Remada", None)]
    );
    assert_eq!(subtasks.habit.goal_min, Some(1.0));
}

#[test]
fn the_seed_already_has_water_and_food_so_a_second_one_is_refused_without_writing() {
    let app = seeded_app();
    let before = ritmo_app::usecases::habits::list_habits(&app, HabitStatus::Active)
        .expect("lê")
        .len();
    for (kind, message) in [
        (HabitKind::Water, "Já existe um hábito de hidratação."),
        (HabitKind::Food, "Já existe um hábito de alimentação."),
    ] {
        let mut draft = new_draft(&app, kind);
        draft.fields.name = "Outro".to_string();
        assert_eq!(
            save_habit(&app, None, &draft),
            Err(vec![FormIssue {
                target: FormTarget::General,
                message: message.to_string()
            }])
        );
    }
    let after = ritmo_app::usecases::habits::list_habits(&app, HabitStatus::Active)
        .expect("lê")
        .len();
    assert_eq!(after, before);
}

#[test]
fn saving_a_template_adds_a_user_template_next_to_the_builtin_ones() {
    let app = seeded_app();
    let builtin = templates(&app).expect("lê").len();
    let mut draft = new_draft(&app, HabitKind::Workout);
    draft.fields.name = "Treino de perna".to_string();
    draft.fields.subtasks = vec![SubtaskDraft {
        id: None,
        name: "Agachamento".to_string(),
        detail: "4 × 10".to_string(),
    }];
    let id = save_template(&app, &draft).expect("salva");
    let all = templates(&app).expect("lê");
    assert_eq!(all.len(), builtin + 1);
    let saved = all.iter().find(|t| t.id == id).expect("existe");
    assert_eq!(saved.name, "Treino de perna");
    assert!(!saved.builtin);
    assert_eq!(saved.snapshot.habits[0].subtasks.len(), 1);
}
