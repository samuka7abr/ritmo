//! Testes de contrato das portas de dados.
//!
//! Cada cenário é uma função sobre `&dyn Store` e roda duas vezes: contra o
//! `SqliteStore` em memória (o que se entrega) e contra o `MemoryStore` (a
//! referência de `ritmo-app`). Passar nos dois prova que o SQLite se comporta
//! como a referência. Os cenários evitam, de propósito, as duas diferenças
//! conhecidas (os testes `sqlite_*` abaixo as documentam):
//!
//! - o SQLite já nasce com as configurações padrão da migration `0001`; o
//!   `MemoryStore` nasce sem nenhuma chave;
//! - o SQLite reaproveita o id mais alto depois de apagá-lo (`INTEGER PRIMARY
//!   KEY` sem `AUTOINCREMENT`); o `MemoryStore` nunca reaproveita.

use std::fmt::Debug;

use chrono::{NaiveDate, NaiveDateTime};
use ritmo_app::ports::{HabitConfig, HabitWrite, NewHabitRecord, ReminderDraft, SubtaskInput};
use ritmo_app::ports::{
    HabitRepo, LogRepo, NewTemplate, NewWaterEntry, NutritionRepo, SettingsRepo, TemplateRepo,
    WaterRepo,
};
use ritmo_app::testing::{at, checkbox, counter, date, food_habit, time, water_habit, workout};
use ritmo_app::{AppError, AppResult, Entity, MemoryStore, Store, ValidationError};
use ritmo_domain::habit::{
    Frequency, HabitKind, HabitLog, HabitStatus, StatusPeriod, Tracking, Weekdays,
};
use ritmo_domain::ids::{HabitId, MealId, SavedMealId, SubtaskId, TemplateId, WaterEntryId};
use ritmo_domain::lifecycle::{HabitSnapshot, RecordCounts, SubtaskSnapshot, TemplateSnapshot};
use ritmo_domain::nutrition::{
    AmountError, Meal, MealDraft, Nutrient, NutrientAmounts, NutrientChange, SavedMeal,
};
use ritmo_domain::reminders::ReminderSchedule;
use ritmo_domain::subtasks::DependencyEdge;
use ritmo_domain::water::WaterEntry;
use ritmo_storage::seed::REFERENCE_DATE;
use ritmo_storage::{SqliteStore, StorageError};

// ------------------------------------------------------------------ apoio

fn day(day: u32) -> NaiveDate {
    date(2026, 11, day)
}

/// Segunda, 2026-11-30, 10:00.
fn now() -> NaiveDateTime {
    at(day(30), 10, 0)
}

fn amounts(pairs: &[(Nutrient, f64)]) -> NutrientAmounts {
    NutrientAmounts::from_pairs(pairs).expect("quantidades válidas")
}

fn record(write: HabitWrite, sort_order: i64) -> NewHabitRecord {
    let from = write.config.start_date;
    NewHabitRecord {
        write,
        sort_order,
        initial_period: StatusPeriod {
            status: HabitStatus::Active,
            from,
            to: None,
        },
    }
}

fn create_at(store: &dyn Store, write: HabitWrite, sort_order: i64) -> HabitId {
    store
        .create_habits(&[record(write, sort_order)], now())
        .expect("cria o hábito")[0]
}

fn create(store: &dyn Store, write: HabitWrite) -> HabitId {
    create_at(store, write, 0)
}

fn assert_conflict<T: Debug>(result: AppResult<T>) {
    let error = result.expect_err("deveria ser recusado");
    assert!(
        matches!(error, AppError::Conflict(_)),
        "esperava Conflict, veio {error:?}"
    );
}

fn assert_storage<T: Debug>(result: AppResult<T>) {
    let error = result.expect_err("deveria ser recusado");
    assert!(
        matches!(error, AppError::Storage(_)),
        "esperava Storage, veio {error:?}"
    );
}

fn pause(store: &dyn Store, id: HabitId, from: NaiveDate) {
    let first = store.habit(id).expect("lê").expect("existe").start_date;
    let periods = [
        StatusPeriod {
            status: HabitStatus::Active,
            from: first,
            to: from.pred_opt(),
        },
        StatusPeriod {
            status: HabitStatus::Paused,
            from,
            to: None,
        },
    ];
    store
        .save_status_periods(id, &periods, now())
        .expect("pausa");
}

fn meal_draft(name: &str, hour: u32, minute: u32, pairs: &[(Nutrient, f64)]) -> MealDraft {
    MealDraft {
        saved_meal_id: None,
        name: name.to_string(),
        time: time(hour, minute),
        nutrients: amounts(pairs),
    }
}

fn snapshot_habit(name: &str) -> HabitSnapshot {
    HabitSnapshot {
        name: name.to_string(),
        description: Some("com \"aspas\", \\ barra e\nquebra de linha · 🏋️".to_string()),
        kind: HabitKind::Workout,
        category: HabitKind::Study,
        icon: "cat-workout".to_string(),
        color_index: 3,
        tracking: Tracking::Subtasks,
        unit: None,
        step_value: Some(0.1 + 0.2),
        goal_min: Some(4.0),
        goal_ideal: None,
        frequency: Frequency::Monthly,
        weekdays: Weekdays(2),
        month_days: vec![1, 15],
        time_of_day: Some(time(18, 30)),
        auto_complete: false,
        subtasks: vec![
            SubtaskSnapshot {
                name: "Supino reto".to_string(),
                detail: Some("4 séries × 10 · 60 kg".to_string()),
            },
            SubtaskSnapshot {
                name: "Remada".to_string(),
                detail: None,
            },
        ],
    }
}

// ------------------------------------------------------------------ hábitos

fn habit_config_round_trips(store: &dyn Store) {
    let mut config = HabitConfig::new("Leitura", HabitKind::Reading, Tracking::Quantity, day(1));
    config.description = Some("Antes de dormir".to_string());
    config.category = HabitKind::Study;
    config.icon = "book".to_string();
    config.color_index = 5;
    config.unit = Some("páginas".to_string());
    config.step_value = Some(2.5);
    config.goal_min = Some(10.0);
    config.goal_ideal = Some(20.0);
    config.frequency = Frequency::Monthly;
    config.weekdays = Weekdays(62);
    config.month_days = vec![1, 15];
    config.time_of_day = Some(time(21, 30));
    config.end_date = Some(date(2027, 1, 31));
    config.auto_complete = false;

    let mut write = HabitWrite::new(config.clone());
    write.subtasks = vec![
        SubtaskInput {
            id: None,
            name: "Capítulo".to_string(),
            detail: Some("20 min".to_string()),
        },
        SubtaskInput::new("Resumo"),
    ];
    let interval = ReminderSchedule::Interval {
        minutes: 120,
        window_start: time(9, 0),
        window_end: time(21, 0),
    };
    write.reminders = vec![
        ReminderDraft::at(time(21, 0)),
        ReminderDraft {
            schedule: interval,
            only_if_pending: true,
            enabled: false,
        },
    ];

    let id = create_at(store, write, 3);
    let habit = store.habit(id).expect("lê").expect("existe");
    assert_eq!(habit.id, id);
    assert_eq!(HabitConfig::from_habit(&habit), config);
    assert_eq!(habit.status, HabitStatus::Active);
    assert_eq!(habit.sort_order, 3);

    let subtasks = store.subtasks(id).expect("lê");
    let shape: Vec<_> = subtasks
        .iter()
        .map(|s| (s.position, s.name.as_str(), s.detail.as_deref()))
        .collect();
    assert_eq!(
        shape,
        [(0, "Capítulo", Some("20 min")), (1, "Resumo", None)]
    );
    assert!(subtasks.iter().all(|s| s.habit_id == id));
    assert_eq!(
        store.subtask(subtasks[1].id).expect("lê"),
        Some(subtasks[1].clone())
    );

    let reminders = store.reminders(id).expect("lê");
    let shape: Vec<_> = reminders
        .iter()
        .map(|r| (r.schedule, r.only_if_pending, r.enabled))
        .collect();
    assert_eq!(
        shape,
        [
            (ReminderSchedule::At(time(21, 0)), false, true),
            (interval, true, false)
        ]
    );
    assert_eq!(store.all_reminders().expect("lê").len(), 2);

    assert_eq!(
        store.status_periods(id).expect("lê"),
        [StatusPeriod {
            status: HabitStatus::Active,
            from: day(1),
            to: None
        }]
    );
    assert_eq!(store.habit(HabitId(999)).expect("lê"), None);
    assert_eq!(store.subtask(SubtaskId(999)).expect("lê"), None);
}

fn batch_create_is_all_or_nothing(store: &dyn Store) {
    // O segundo hábito de água viola o tipo único: o lote inteiro cai.
    let batch = [
        record(checkbox("A"), 0),
        record(water_habit(), 1),
        record(water_habit(), 2),
    ];
    assert_conflict(store.create_habits(&batch, now()));
    assert!(store.habits().expect("lê").is_empty());

    // Dependência só vale para hábito que já existe, nunca para o do mesmo lote.
    let mut dependent = checkbox("B");
    dependent.dependencies = vec![HabitId(1)];
    let batch = [record(checkbox("A"), 0), record(dependent, 1)];
    assert_eq!(
        store.create_habits(&batch, now()),
        Err(AppError::not_found(Entity::Habit, 1))
    );
    assert!(store.habits().expect("lê").is_empty());

    // CHECK goal_min <= goal_ideal e período inicial fechado.
    assert_storage(store.create_habits(&[record(counter("C", Some(30.0), 20.0), 0)], now()));
    let mut closed = record(checkbox("D"), 0);
    closed.initial_period.to = Some(day(5));
    assert_storage(store.create_habits(&[closed], now()));
    assert!(store.habits().expect("lê").is_empty());

    // Sucesso: ids na ordem dada, lista por sort_order.
    let ids = store
        .create_habits(&[record(checkbox("E"), 2), record(checkbox("F"), 1)], now())
        .expect("cria");
    assert_eq!(ids.len(), 2);
    let habits = store.habits().expect("lê");
    let names: Vec<&str> = habits.iter().map(|h| h.name.as_str()).collect();
    assert_eq!(names, ["F", "E"]);
    assert_eq!((habits[1].id, habits[0].id), (ids[0], ids[1]));
}

fn habits_with_the_same_order_come_by_id(store: &dyn Store) {
    let first = create(store, checkbox("Primeiro"));
    let second = create(store, checkbox("Segundo"));
    let third = create_at(store, checkbox("Terceiro"), -1);
    let ids: Vec<HabitId> = store.habits().expect("lê").iter().map(|h| h.id).collect();
    assert_eq!(ids, [third, first, second]);
}

fn water_and_food_are_singletons(store: &dyn Store) {
    let water = create(store, water_habit());
    assert_conflict(store.create_habits(&[record(water_habit(), 1)], now()));

    // Pausado e arquivado contam: só excluir libera o tipo.
    pause(store, water, day(30));
    assert_conflict(store.create_habits(&[record(water_habit(), 1)], now()));

    let food = create(store, food_habit());
    assert_conflict(store.create_habits(&[record(food_habit(), 1)], now()));
    assert_eq!(store.habits().expect("lê").len(), 2);

    // Trocar o tipo de outro hábito para água na edição também conflita.
    let plain = create(store, checkbox("Comum"));
    assert_conflict(store.update_habit(plain, &water_habit(), now()));
    assert_eq!(
        store.habit(plain).expect("lê").expect("existe").kind,
        HabitKind::Generic
    );
    // Editar o próprio hábito de água não conflita.
    store
        .update_habit(water, &water_habit(), now())
        .expect("edita a si mesmo");

    assert!(store.delete_habit(water).expect("exclui"));
    assert!(store.delete_habit(food).expect("exclui"));
    create(store, water_habit());
    create(store, food_habit());
}

fn update_habit_replaces_children(store: &dyn Store) {
    let a = create(store, checkbox("A"));
    let mut write = workout("Treino", &["Supino", "Remada", "Rosca"]);
    write.dependencies = vec![a];
    write.reminders = vec![ReminderDraft::at(time(7, 0))];
    let train = create_at(store, write, 7);
    pause(store, train, day(20));

    let subs = store.subtasks(train).expect("lê");
    assert_eq!(subs.len(), 3);
    store
        .mark_subtask(subs[0].id, day(30), now())
        .expect("marca");
    store
        .mark_subtask(subs[2].id, day(30), now())
        .expect("marca");

    let mut update = workout("Treino B", &[]);
    update.subtasks = vec![
        SubtaskInput {
            id: Some(subs[2].id),
            name: "Rosca direta".to_string(),
            detail: Some("3x12".to_string()),
        },
        SubtaskInput::new("Barra"),
    ];
    update.reminders = vec![ReminderDraft::at(time(8, 0)), ReminderDraft::at(time(9, 0))];
    store.update_habit(train, &update, now()).expect("edita");

    // O status e a ordem não passam pela edição.
    let habit = store.habit(train).expect("lê").expect("existe");
    assert_eq!(habit.name, "Treino B");
    assert_eq!(habit.status, HabitStatus::Paused);
    assert_eq!(habit.sort_order, 7);
    assert_eq!(store.status_periods(train).expect("lê").len(), 2);

    // A subtarefa mantida segue com o mesmo id; as que saíram somem com os registros.
    let after = store.subtasks(train).expect("lê");
    assert_eq!(after.len(), 2);
    assert_eq!(
        (
            after[0].id,
            after[0].position,
            after[0].name.as_str(),
            after[0].detail.as_deref()
        ),
        (subs[2].id, 0, "Rosca direta", Some("3x12"))
    );
    assert_eq!((after[1].position, after[1].name.as_str()), (1, "Barra"));
    assert!(subs.iter().all(|s| s.id != after[1].id), "id novo");
    assert_eq!(store.subtask(subs[0].id).expect("lê"), None);
    let logs = store.subtask_logs_between(day(30), day(30)).expect("lê");
    assert_eq!(logs.len(), 1);
    assert_eq!(logs[0].subtask_id, subs[2].id);
    assert_eq!(store.all_subtasks().expect("lê").len(), 2);

    // Dependências e lembretes são substituídos por inteiro.
    assert!(store.dependencies(train).expect("lê").is_empty());
    assert_eq!(store.reminders(train).expect("lê").len(), 2);
    update.dependencies = vec![a, a];
    update.subtasks = Vec::new();
    update.reminders = Vec::new();
    store.update_habit(train, &update, now()).expect("edita");
    let edge = DependencyEdge {
        habit: train,
        depends_on: a,
    };
    assert_eq!(store.dependencies(train).expect("lê"), [edge]);
    assert_eq!(store.all_dependencies().expect("lê"), [edge]);
    assert!(store.reminders(train).expect("lê").is_empty());
    assert!(store.all_reminders().expect("lê").is_empty());
    assert!(store.subtasks(train).expect("lê").is_empty());
}

fn update_habit_rejects_bad_input(store: &dyn Store) {
    let a = create(store, checkbox("A"));
    let b = create(store, workout("B", &["X"]));
    let before = store.habit(a).expect("lê").expect("existe");

    assert_eq!(
        store.update_habit(HabitId(99), &checkbox("Z"), now()),
        Err(AppError::not_found(Entity::Habit, 99))
    );

    let mut self_dependent = checkbox("A");
    self_dependent.dependencies = vec![a];
    assert_storage(store.update_habit(a, &self_dependent, now()));

    let mut unknown_dependency = checkbox("A");
    unknown_dependency.dependencies = vec![HabitId(99)];
    assert_eq!(
        store.update_habit(a, &unknown_dependency, now()),
        Err(AppError::not_found(Entity::Habit, 99))
    );

    // Subtarefa de outro hábito não se "mantém" aqui.
    let foreign = store.subtasks(b).expect("lê")[0].id;
    let mut foreign_subtask = checkbox("A");
    foreign_subtask.subtasks = vec![SubtaskInput {
        id: Some(foreign),
        name: "roubada".to_string(),
        detail: None,
    }];
    assert_eq!(
        store.update_habit(a, &foreign_subtask, now()),
        Err(AppError::not_found(Entity::Subtask, foreign.0))
    );

    assert_storage(store.update_habit(a, &counter("A", Some(30.0), 20.0), now()));

    // Nada mudou, nem no outro hábito.
    assert_eq!(store.habit(a).expect("lê").expect("existe"), before);
    assert_eq!(store.subtasks(b).expect("lê").len(), 1);
    assert_eq!(store.subtasks(b).expect("lê")[0].id, foreign);
}

fn delete_habit_cascades(store: &dyn Store) {
    let day30 = day(30);
    let water = create(store, water_habit());
    let food = create(store, food_habit());
    let reading = create(store, counter("Leitura", Some(10.0), 20.0));
    let mut write = workout("Treino", &["Supino", "Remada"]);
    write.dependencies = vec![reading];
    write.reminders = vec![ReminderDraft::at(time(18, 0))];
    let train = create(store, write);
    let mut write = checkbox("Alongar");
    write.dependencies = vec![train];
    let stretch = create(store, write);

    let subs = store.subtasks(train).expect("lê");
    let log = HabitLog {
        value: Some(1.0),
        ..HabitLog::default()
    };
    store
        .save_habit_log(train, day30, &log, now())
        .expect("grava");
    store
        .save_habit_log(reading, day30, &log, now())
        .expect("grava");
    for subtask in &subs {
        store.mark_subtask(subtask.id, day30, now()).expect("marca");
    }
    assert_eq!(
        store.record_counts(train).expect("conta"),
        RecordCounts {
            habit_logs: 1,
            subtask_logs: 2,
            water_entries: 0,
            meals: 0
        }
    );
    assert_eq!(store.all_dependencies().expect("lê").len(), 2);

    // Exclui o treino: subtarefas, registros, lembretes, períodos e as duas
    // pontas das dependências vão junto; os outros hábitos ficam.
    assert!(store.delete_habit(train).expect("exclui"));
    assert_eq!(store.habit(train).expect("lê"), None);
    assert!(store.subtasks(train).expect("lê").is_empty());
    assert!(store.all_subtasks().expect("lê").is_empty());
    assert!(
        store
            .subtask_logs_between(day30, day30)
            .expect("lê")
            .is_empty()
    );
    assert_eq!(store.habit_log(train, day30).expect("lê"), None);
    assert!(store.reminders(train).expect("lê").is_empty());
    assert!(store.status_periods(train).expect("lê").is_empty());
    assert!(store.all_dependencies().expect("lê").is_empty());
    assert_eq!(
        store.record_counts(train).expect("conta"),
        RecordCounts::default()
    );
    assert!(store.habit(stretch).expect("lê").is_some());
    assert_eq!(store.habit_log(reading, day30).expect("lê"), Some(log));
    assert!(!store.delete_habit(train).expect("exclui de novo"));

    // Água: as entradas vão com o hábito.
    for ml in [250, 500] {
        let entry = NewWaterEntry {
            date: day30,
            time: time(9, 0),
            ml,
        };
        store.add_water_entry(water, &entry, now()).expect("água");
    }
    assert_eq!(store.record_counts(water).expect("conta").water_entries, 2);
    assert!(store.delete_habit(water).expect("exclui"));
    assert!(store.water_entries(day30).expect("lê").is_empty());
    assert!(
        store
            .water_totals_between(day30, day30)
            .expect("lê")
            .is_empty()
    );

    // Alimentação: refeições e nutrientes vão; a refeição salva fica.
    let saved = store
        .add_saved_meal("Café padrão", &amounts(&[(Nutrient::Kcal, 420.0)]), now())
        .expect("salva");
    let draft = meal_draft("Almoço", 12, 30, &[(Nutrient::Kcal, 700.0)]);
    store
        .add_meal(food, day30, &draft, now())
        .expect("refeição");
    assert_eq!(store.record_counts(food).expect("conta").meals, 1);
    assert!(store.delete_habit(food).expect("exclui"));
    assert!(store.meals_between(day30, day30).expect("lê").is_empty());
    assert!(
        store
            .kcal_totals_between(day30, day30)
            .expect("lê")
            .is_empty()
    );
    assert_eq!(store.saved_meals().expect("lê").len(), 1);
    assert!(store.saved_meal(saved).expect("lê").is_some());
}

fn status_periods_follow_the_open_one(store: &dyn Store) {
    let a = create(store, checkbox("A"));
    let b = create(store, checkbox("B"));
    let active_then_paused = [
        StatusPeriod {
            status: HabitStatus::Active,
            from: day(1),
            to: Some(day(11)),
        },
        StatusPeriod {
            status: HabitStatus::Paused,
            from: day(12),
            to: None,
        },
    ];
    store
        .save_status_periods(a, &active_then_paused, now())
        .expect("pausa");
    let habit = store.habit(a).expect("lê").expect("existe");
    assert_eq!(habit.status, HabitStatus::Paused);
    assert_eq!(
        store.status_periods(a).expect("lê"),
        active_then_paused.to_vec()
    );

    let archived = [StatusPeriod {
        status: HabitStatus::Archived,
        from: day(1),
        to: None,
    }];
    store
        .save_status_periods(b, &archived, now())
        .expect("arquiva");
    assert_eq!(
        store.all_status_periods().expect("lê"),
        [
            (a, active_then_paused[0]),
            (a, active_then_paused[1]),
            (b, archived[0])
        ]
    );

    // Substitui por inteiro e o cache acompanha.
    let resumed = [StatusPeriod {
        status: HabitStatus::Active,
        from: day(1),
        to: None,
    }];
    store
        .save_status_periods(a, &resumed, now())
        .expect("retoma");
    assert_eq!(
        store.habit(a).expect("lê").expect("existe").status,
        HabitStatus::Active
    );
    assert_eq!(store.status_periods(a).expect("lê"), resumed.to_vec());

    // Exatamente um período aberto: zero ou dois recusam e nada muda.
    let none_open = [StatusPeriod {
        status: HabitStatus::Active,
        from: day(1),
        to: Some(day(11)),
    }];
    assert_conflict(store.save_status_periods(a, &none_open, now()));
    let two_open = [
        StatusPeriod {
            status: HabitStatus::Active,
            from: day(1),
            to: None,
        },
        StatusPeriod {
            status: HabitStatus::Paused,
            from: day(12),
            to: None,
        },
    ];
    assert_conflict(store.save_status_periods(a, &two_open, now()));
    assert_conflict(store.save_status_periods(a, &[], now()));
    assert_eq!(store.status_periods(a).expect("lê"), resumed.to_vec());
    assert_eq!(
        store.habit(a).expect("lê").expect("existe").status,
        HabitStatus::Active
    );

    assert_eq!(
        store.save_status_periods(HabitId(99), &resumed, now()),
        Err(AppError::not_found(Entity::Habit, 99))
    );
    assert!(store.status_periods(HabitId(99)).expect("lê").is_empty());
}

fn habit_order_is_set_by_position(store: &dyn Store) {
    let a = create_at(store, checkbox("A"), 0);
    let b = create_at(store, checkbox("B"), 1);
    let c = create_at(store, checkbox("C"), 2);
    store.set_habit_order(&[c, a, b]).expect("ordena");
    let habits = store.habits().expect("lê");
    let order: Vec<(HabitId, i64)> = habits.iter().map(|h| (h.id, h.sort_order)).collect();
    assert_eq!(order, [(c, 0), (a, 1), (b, 2)]);

    // Id desconhecido: nada muda.
    assert_eq!(
        store.set_habit_order(&[b, HabitId(99), a]),
        Err(AppError::not_found(Entity::Habit, 99))
    );
    let again: Vec<HabitId> = store.habits().expect("lê").iter().map(|h| h.id).collect();
    assert_eq!(again, [c, a, b]);
}

// ------------------------------------------------------------------ registros

fn habit_logs_are_upserted_per_day(store: &dyn Store) {
    let h = create(store, checkbox("A"));
    let other = create(store, checkbox("B"));
    assert_eq!(store.habit_log(h, day(28)).expect("lê"), None);

    let done = HabitLog {
        value: Some(1.0),
        ..HabitLog::default()
    };
    let skipped = HabitLog {
        value: None,
        manual_done: Some(false),
        skipped: true,
        note: Some("dor no joelho".to_string()),
    };
    store
        .save_habit_log(h, day(28), &done, now())
        .expect("grava");
    store
        .save_habit_log(h, day(29), &skipped, now())
        .expect("grava");
    store
        .save_habit_log(other, day(28), &done, now())
        .expect("grava");
    assert_eq!(store.habit_log(h, day(28)).expect("lê"), Some(done.clone()));
    assert_eq!(store.habit_log(h, day(29)).expect("lê"), Some(skipped));

    // Segunda gravação no mesmo dia atualiza a linha, com o tri-estado.
    for manual_done in [Some(true), Some(false), None] {
        let log = HabitLog {
            value: Some(2.0),
            manual_done,
            skipped: false,
            note: None,
        };
        store
            .save_habit_log(h, day(28), &log, now())
            .expect("grava");
        assert_eq!(store.habit_log(h, day(28)).expect("lê"), Some(log));
    }

    // Intervalo inclusivo, por data e depois por hábito.
    let rows = store.habit_logs_between(day(28), day(29)).expect("lê");
    let keys: Vec<(NaiveDate, HabitId)> = rows.iter().map(|r| (r.date, r.habit_id)).collect();
    assert_eq!(keys, [(day(28), h), (day(28), other), (day(29), h)]);
    assert_eq!(
        store
            .habit_logs_between(day(29), day(29))
            .expect("lê")
            .len(),
        1
    );
    assert!(
        store
            .habit_logs_between(day(30), day(30))
            .expect("lê")
            .is_empty()
    );
    assert!(
        store
            .habit_logs_between(day(29), day(28))
            .expect("lê")
            .is_empty()
    );

    // Apagar é idempotente.
    store.delete_habit_log(h, day(28)).expect("apaga");
    store.delete_habit_log(h, day(28)).expect("apaga de novo");
    assert_eq!(store.habit_log(h, day(28)).expect("lê"), None);
    assert_eq!(
        store.habit_log(other, day(28)).expect("lê"),
        Some(done.clone())
    );

    assert_eq!(
        store.save_habit_log(HabitId(99), day(28), &done, now()),
        Err(AppError::not_found(Entity::Habit, 99))
    );
}

fn habit_log_times_follow_the_last_write_of_each_day(store: &dyn Store) {
    let h = create(store, checkbox("A"));
    let other = create(store, checkbox("B"));
    let log = HabitLog {
        value: Some(1.0),
        ..HabitLog::default()
    };
    store
        .save_habit_log(h, day(28), &log, at(day(28), 21, 48))
        .expect("grava");
    store
        .save_habit_log(h, day(29), &log, at(day(29), 7, 5))
        .expect("grava");
    store
        .save_habit_log(other, day(28), &log, at(day(28), 9, 0))
        .expect("grava");
    // Gravar de novo no mesmo dia troca a hora.
    store
        .save_habit_log(h, day(29), &log, at(day(29), 22, 10))
        .expect("grava");

    // Só o hábito pedido, por data, e o intervalo é inclusivo.
    assert_eq!(
        store.habit_log_times(h, day(28), day(30)).expect("lê"),
        [
            (day(28), at(day(28), 21, 48)),
            (day(29), at(day(29), 22, 10))
        ]
    );
    assert_eq!(
        store.habit_log_times(h, day(29), day(29)).expect("lê"),
        [(day(29), at(day(29), 22, 10))]
    );
    assert!(
        store
            .habit_log_times(h, day(30), day(30))
            .expect("lê")
            .is_empty()
    );

    // Apagar a linha apaga a hora.
    store.delete_habit_log(h, day(28)).expect("apaga");
    assert_eq!(
        store.habit_log_times(h, day(28), day(30)).expect("lê"),
        [(day(29), at(day(29), 22, 10))]
    );
}

fn subtask_logs_are_one_per_subtask_and_day(store: &dyn Store) {
    let train = create(store, workout("Treino", &["A", "B", "C"]));
    let subs = store.subtasks(train).expect("lê");
    let at_time = |hour, minute| at(day(30), hour, minute);

    store
        .mark_subtask(subs[0].id, day(30), at_time(18, 40))
        .expect("marca");
    store
        .mark_subtask(subs[1].id, day(30), at_time(18, 35))
        .expect("marca");
    store
        .mark_subtask(subs[0].id, day(29), at(day(29), 19, 0))
        .expect("marca");

    // Ordem: data, hora do registro, subtarefa.
    let logs = store.subtask_logs_between(day(30), day(30)).expect("lê");
    let shape: Vec<_> = logs.iter().map(|l| (l.subtask_id, l.done_at)).collect();
    assert_eq!(
        shape,
        [(subs[1].id, at_time(18, 35)), (subs[0].id, at_time(18, 40))]
    );
    assert!(logs.iter().all(|l| l.date == day(30)));
    assert_eq!(
        store
            .subtask_logs_between(day(29), day(30))
            .expect("lê")
            .len(),
        3
    );

    // Marcar de novo substitui o horário, não duplica.
    store
        .mark_subtask(subs[0].id, day(30), at_time(18, 50))
        .expect("marca");
    let logs = store.subtask_logs_between(day(30), day(30)).expect("lê");
    let shape: Vec<_> = logs.iter().map(|l| (l.subtask_id, l.done_at)).collect();
    assert_eq!(
        shape,
        [(subs[1].id, at_time(18, 35)), (subs[0].id, at_time(18, 50))]
    );

    // Desmarcar é idempotente.
    store.unmark_subtask(subs[1].id, day(30)).expect("desmarca");
    store
        .unmark_subtask(subs[1].id, day(30))
        .expect("desmarca de novo");
    assert_eq!(
        store
            .subtask_logs_between(day(30), day(30))
            .expect("lê")
            .len(),
        1
    );

    assert_eq!(
        store.mark_subtask(SubtaskId(999), day(30), now()),
        Err(AppError::not_found(Entity::Subtask, 999))
    );
}

// ------------------------------------------------------------------ água

fn water_entries_are_rows_per_tap(store: &dyn Store) {
    let entry = |d: NaiveDate, hour, minute, ml| NewWaterEntry {
        date: d,
        time: time(hour, minute),
        ml,
    };
    assert_eq!(
        store.add_water_entry(HabitId(99), &entry(day(30), 7, 30, 500), now()),
        Err(AppError::not_found(Entity::Habit, 99))
    );

    let habit = create(store, water_habit());
    let first = store
        .add_water_entry(habit, &entry(day(30), 7, 30, 500), now())
        .expect("água");
    let second = store
        .add_water_entry(habit, &entry(day(30), 9, 45, 250), now())
        .expect("água");
    let third = store
        .add_water_entry(habit, &entry(day(29), 21, 0, 1000), now())
        .expect("água");

    assert_eq!(
        store.water_entry(first).expect("lê"),
        Some(WaterEntry {
            id: first,
            date: day(30),
            time: time(7, 30),
            ml: 500
        })
    );
    assert_eq!(store.water_entry(WaterEntryId(999)).expect("lê"), None);
    let ids: Vec<WaterEntryId> = store
        .water_entries(day(30))
        .expect("lê")
        .iter()
        .map(|e| e.id)
        .collect();
    assert_eq!(ids, [first, second]);
    assert_eq!(store.water_entries(day(29)).expect("lê").len(), 1);
    assert!(store.water_entries(day(28)).expect("lê").is_empty());

    // Total por dia: só dias com registro, por data.
    assert_eq!(
        store.water_totals_between(day(1), day(30)).expect("lê"),
        [(day(29), 1000), (day(30), 750)]
    );
    assert_eq!(
        store.water_totals_between(day(30), day(30)).expect("lê"),
        [(day(30), 750)]
    );
    assert!(
        store
            .water_totals_between(day(1), day(28))
            .expect("lê")
            .is_empty()
    );

    // ml positivo (CHECK): zero e negativo recusam sem gravar.
    assert_storage(store.add_water_entry(habit, &entry(day(30), 10, 0, 0), now()));
    assert_storage(store.add_water_entry(habit, &entry(day(30), 10, 0, -250), now()));
    assert_eq!(store.water_entries(day(30)).expect("lê").len(), 2);

    // Desfazer é DELETE da linha.
    assert!(store.delete_water_entry(second).expect("desfaz"));
    assert!(!store.delete_water_entry(second).expect("desfaz de novo"));
    assert_eq!(store.water_entry(second).expect("lê"), None);
    assert_eq!(
        store.water_totals_between(day(30), day(30)).expect("lê"),
        [(day(30), 500)]
    );
    assert!(store.water_entry(third).expect("lê").is_some());
}

// ------------------------------------------------------------------ alimentação

fn meals_hold_only_the_informed_nutrients(store: &dyn Store) {
    let d = day(30);
    assert_eq!(
        store.add_meal(HabitId(99), d, &meal_draft("x", 8, 0, &[]), now()),
        Err(AppError::not_found(Entity::Habit, 99))
    );

    let food = create(store, food_habit());
    // Fora de ordem de propósito: a lista sai por data, hora e id.
    let snack = store
        .add_meal(
            food,
            d,
            &meal_draft("Lanche", 16, 0, &[(Nutrient::Kcal, 340.0)]),
            now(),
        )
        .expect("refeição");
    let breakfast_pairs = [
        (Nutrient::Kcal, 420.0),
        (Nutrient::Protein, 26.0),
        (Nutrient::Fiber, 0.0),
    ];
    let breakfast = store
        .add_meal(food, d, &meal_draft("Café", 7, 40, &breakfast_pairs), now())
        .expect("refeição");
    let dinner = store
        .add_meal(food, d, &meal_draft("Jantar", 19, 45, &[]), now())
        .expect("refeição");
    let lunch = store
        .add_meal(
            food,
            d,
            &meal_draft("Almoço", 12, 30, &[(Nutrient::Protein, 52.0)]),
            now(),
        )
        .expect("refeição");
    let supper = store
        .add_meal(
            food,
            day(29),
            &meal_draft("Ceia", 21, 0, &[(Nutrient::Protein, 10.0)]),
            now(),
        )
        .expect("refeição");

    // O zero digitado é gravado; o que não foi informado não existe.
    assert_eq!(
        store.meal(breakfast).expect("lê"),
        Some(Meal {
            id: breakfast,
            date: d,
            time: time(7, 40),
            name: "Café".to_string(),
            nutrients: amounts(&breakfast_pairs),
        })
    );
    let breakfast_meal = store.meal(breakfast).expect("lê").expect("existe");
    assert_eq!(breakfast_meal.nutrients.get(Nutrient::Fiber), Some(0.0));
    assert_eq!(breakfast_meal.nutrients.get(Nutrient::Carbs), None);
    assert!(
        store
            .meal(dinner)
            .expect("lê")
            .expect("existe")
            .nutrients
            .is_empty()
    );
    assert_eq!(store.meal(MealId(999)).expect("lê"), None);

    let ids: Vec<MealId> = store
        .meals_between(d, d)
        .expect("lê")
        .iter()
        .map(|m| m.id)
        .collect();
    assert_eq!(ids, [breakfast, lunch, snack, dinner]);
    let ids: Vec<MealId> = store
        .meals_between(day(29), d)
        .expect("lê")
        .iter()
        .map(|m| m.id)
        .collect();
    assert_eq!(ids, [supper, breakfast, lunch, snack, dinner]);
    assert!(store.meals_between(day(1), day(28)).expect("lê").is_empty());

    // kcal: só dias em que alguma refeição informou; o almoço (sem kcal) não soma.
    assert_eq!(
        store.kcal_totals_between(day(1), d).expect("lê"),
        [(d, 760.0)]
    );

    // Edição: Upsert grava, Remove apaga a linha (nunca vira 0); Remove de
    // nutriente ausente não faz nada.
    store
        .update_meal(
            breakfast,
            "Café da manhã",
            time(8, 5),
            &[
                NutrientChange::Upsert {
                    nutrient: Nutrient::Protein,
                    amount: 30.0,
                },
                NutrientChange::Remove {
                    nutrient: Nutrient::Fiber,
                },
                NutrientChange::Upsert {
                    nutrient: Nutrient::Carbs,
                    amount: 38.0,
                },
                NutrientChange::Remove {
                    nutrient: Nutrient::Sodium,
                },
            ],
        )
        .expect("edita");
    let edited = store.meal(breakfast).expect("lê").expect("existe");
    assert_eq!(edited.name, "Café da manhã");
    assert_eq!(edited.time, time(8, 5));
    assert_eq!(
        edited.nutrients,
        amounts(&[
            (Nutrient::Kcal, 420.0),
            (Nutrient::Protein, 30.0),
            (Nutrient::Carbs, 38.0)
        ])
    );
    assert_eq!(edited.nutrients.get(Nutrient::Fiber), None);

    // Zero digitado por cima de um valor é 0, não ausência.
    store
        .update_meal(
            snack,
            "Lanche",
            time(16, 0),
            &[NutrientChange::Upsert {
                nutrient: Nutrient::Kcal,
                amount: 0.0,
            }],
        )
        .expect("edita");
    assert_eq!(
        store
            .meal(snack)
            .expect("lê")
            .expect("existe")
            .nutrients
            .get(Nutrient::Kcal),
        Some(0.0)
    );
    assert_eq!(store.kcal_totals_between(d, d).expect("lê"), [(d, 420.0)]);

    // Valor inválido recusa a edição inteira, sem gravar nada.
    for (amount, reason) in [
        (-1.0, AmountError::Negative),
        (f64::NAN, AmountError::Invalid),
    ] {
        let error = store
            .update_meal(
                breakfast,
                "Mudou",
                time(9, 0),
                &[
                    NutrientChange::Remove {
                        nutrient: Nutrient::Kcal,
                    },
                    NutrientChange::Upsert {
                        nutrient: Nutrient::Fat,
                        amount,
                    },
                ],
            )
            .expect_err("deveria recusar");
        assert_eq!(error, AppError::Validation(ValidationError::Amount(reason)));
        assert_eq!(store.meal(breakfast).expect("lê"), Some(edited.clone()));
    }
    assert_eq!(
        store.update_meal(MealId(999), "x", time(8, 0), &[]),
        Err(AppError::not_found(Entity::Meal, 999))
    );

    assert!(store.delete_meal(dinner).expect("exclui"));
    assert!(!store.delete_meal(dinner).expect("exclui de novo"));
    assert_eq!(store.meal(dinner).expect("lê"), None);
    assert_eq!(store.meals_between(d, d).expect("lê").len(), 3);
}

fn saved_meals_are_copies_not_links(store: &dyn Store) {
    assert!(store.saved_meals().expect("lê").is_empty());
    let after_workout = amounts(&[(Nutrient::Kcal, 380.0), (Nutrient::Protein, 35.0)]);
    let soup = amounts(&[
        (Nutrient::Kcal, 180.0),
        (Nutrient::Carbs, 24.0),
        (Nutrient::Fiber, 0.0),
    ]);
    let first = store
        .add_saved_meal("Pós-treino", &after_workout, now())
        .expect("salva");
    let second = store.add_saved_meal("Sopa", &soup, now()).expect("salva");
    let saved = [
        SavedMeal {
            id: first,
            name: "Pós-treino".to_string(),
            nutrients: after_workout.clone(),
        },
        SavedMeal {
            id: second,
            name: "Sopa".to_string(),
            nutrients: soup,
        },
    ];
    assert_eq!(store.saved_meals().expect("lê"), saved);
    assert_eq!(
        store.saved_meal(second).expect("lê"),
        Some(saved[1].clone())
    );
    assert_eq!(store.saved_meal(SavedMealId(99)).expect("lê"), None);

    // Usar a salva copia os nutrientes (ausente continua ausente).
    let food = create(store, food_habit());
    let draft = MealDraft::from_saved(&saved[0], time(17, 5));
    let meal = store
        .add_meal(food, day(30), &draft, now())
        .expect("refeição");
    let mut unknown = draft.clone();
    unknown.saved_meal_id = Some(SavedMealId(99));
    assert_eq!(
        store.add_meal(food, day(30), &unknown, now()),
        Err(AppError::not_found(Entity::SavedMeal, 99))
    );
    assert_eq!(store.meals_between(day(30), day(30)).expect("lê").len(), 1);

    // Apagar a salva não apaga a refeição registrada nem os nutrientes dela.
    assert!(store.delete_saved_meal(first).expect("exclui"));
    assert!(!store.delete_saved_meal(first).expect("exclui de novo"));
    assert_eq!(store.saved_meal(first).expect("lê"), None);
    assert_eq!(store.saved_meals().expect("lê"), [saved[1].clone()]);
    let kept = store.meal(meal).expect("lê").expect("existe");
    assert_eq!(kept.nutrients, after_workout);
    assert_eq!(kept.name, "Pós-treino");
}

fn nutrition_goals_and_catalog(store: &dyn Store) {
    let goals = store.nutrition_goals().expect("lê");
    assert_eq!(goals.target(Nutrient::Kcal), None);
    assert!(goals.kcal_goals().is_none());

    store
        .set_nutrition_goal(Nutrient::Kcal, Some(2400.0))
        .expect("meta");
    store
        .set_nutrition_goal(Nutrient::Protein, Some(160.0))
        .expect("meta");
    let goals = store.nutrition_goals().expect("lê");
    assert_eq!(goals.target(Nutrient::Kcal), Some(2400.0));
    assert_eq!(goals.target(Nutrient::Protein), Some(160.0));
    assert_eq!(goals.kcal_goals().map(|g| g.min()), Some(1920.0));

    // Upsert e apagar.
    store
        .set_nutrition_goal(Nutrient::Kcal, Some(2500.0))
        .expect("meta");
    store
        .set_nutrition_goal(Nutrient::Protein, None)
        .expect("apaga");
    store
        .set_nutrition_goal(Nutrient::Carbs, None)
        .expect("apaga sem meta");
    let goals = store.nutrition_goals().expect("lê");
    assert_eq!(goals.target(Nutrient::Kcal), Some(2500.0));
    assert_eq!(goals.target(Nutrient::Protein), None);

    // O domínio só enxerga metas positivas e finitas.
    store
        .set_nutrition_goal(Nutrient::Fiber, Some(0.0))
        .expect("meta");
    store
        .set_nutrition_goal(Nutrient::Sodium, Some(-5.0))
        .expect("meta");
    store
        .set_nutrition_goal(Nutrient::Fat, Some(75.0))
        .expect("meta");
    store
        .set_nutrition_goal(Nutrient::Fat, Some(f64::NAN))
        .expect("meta");
    let goals = store.nutrition_goals().expect("lê");
    for nutrient in [Nutrient::Fiber, Nutrient::Sodium, Nutrient::Fat] {
        assert_eq!(goals.target(nutrient), None, "{nutrient:?}");
    }

    // Catálogo da migration 0001, por sort_order.
    let defs = store.nutrient_defs().expect("lê");
    let nutrients: Vec<Nutrient> = defs.iter().map(|d| d.nutrient).collect();
    assert_eq!(nutrients, Nutrient::ALL);
    let shape: Vec<_> = defs
        .iter()
        .map(|d| (d.label.as_str(), d.unit.as_str(), d.sort_order, d.builtin))
        .collect();
    assert_eq!(
        shape,
        [
            ("Calorias", "kcal", 0, true),
            ("Proteínas", "g", 1, true),
            ("Carboidratos", "g", 2, true),
            ("Gorduras", "g", 3, true),
            ("Fibras", "g", 4, true),
            ("Sódio", "mg", 5, false),
            ("Açúcar", "g", 6, false),
        ]
    );
}

// ------------------------------------------------------------------ configurações e templates

fn settings_are_upserted_text(store: &dyn Store) {
    assert_eq!(store.get_setting("teste.ausente").expect("lê"), None);
    store.set_setting("teste.chave", "a").expect("grava");
    assert_eq!(
        store.get_setting("teste.chave").expect("lê"),
        Some("a".to_string())
    );
    store.set_setting("teste.chave", "b").expect("sobrescreve");
    assert_eq!(
        store.get_setting("teste.chave").expect("lê"),
        Some("b".to_string())
    );

    store
        .set_settings(&[("teste.um", "1"), ("teste.dois", "2"), ("teste.chave", "c")])
        .expect("grava vários");
    for (key, value) in [("teste.um", "1"), ("teste.dois", "2"), ("teste.chave", "c")] {
        assert_eq!(store.get_setting(key).expect("lê"), Some(value.to_string()));
    }
    store.set_settings(&[]).expect("lista vazia");
    store.set_setting("teste.vazio", "").expect("grava vazio");
    assert_eq!(
        store.get_setting("teste.vazio").expect("lê"),
        Some(String::new())
    );
}

fn templates_round_trip_the_snapshot(store: &dyn Store) {
    assert!(store.templates().expect("lê").is_empty());

    let full = NewTemplate {
        name: "Treino ABC \"clássico\"".to_string(),
        description: Some("Divisão em 3 dias\ncom descanso".to_string()),
        snapshot: TemplateSnapshot::new(vec![
            snapshot_habit("Treino A"),
            snapshot_habit("Treino B"),
        ]),
    };
    let bare = NewTemplate {
        name: "Vazio".to_string(),
        description: None,
        snapshot: TemplateSnapshot::new(Vec::new()),
    };
    let created = at(day(30), 10, 0);
    let first = store.add_template(&full, created).expect("grava");
    let later = at(day(30), 10, 5);
    let second = store.add_template(&bare, later).expect("grava");

    let expected_first = ritmo_app::ports::Template {
        id: first,
        name: full.name.clone(),
        description: full.description.clone(),
        snapshot: full.snapshot.clone(),
        builtin: false,
        created_at: created,
    };
    assert_eq!(
        store.template(first).expect("lê"),
        Some(expected_first.clone())
    );
    let all = store.templates().expect("lê");
    assert_eq!(all.len(), 2);
    assert_eq!(all[0], expected_first);
    assert_eq!(
        (all[1].id, all[1].created_at, all[1].builtin),
        (second, later, false)
    );
    assert_eq!(all[1].snapshot.habits.len(), 0);
    assert_eq!(store.template(TemplateId(999)).expect("lê"), None);

    assert!(store.delete_template(first).expect("exclui"));
    assert!(!store.delete_template(first).expect("exclui de novo"));
    assert_eq!(store.template(first).expect("lê"), None);
    assert_eq!(store.templates().expect("lê").len(), 1);
}

macro_rules! contract {
    ($($name:ident),* $(,)?) => {
        mod on_sqlite {
            use super::*;
            $(
                #[test]
                fn $name() {
                    super::$name(&SqliteStore::open_in_memory().expect("banco em memória"));
                }
            )*
        }

        mod on_memory {
            use super::*;
            $(
                #[test]
                fn $name() {
                    super::$name(&MemoryStore::new());
                }
            )*
        }
    };
}

contract!(
    habit_config_round_trips,
    batch_create_is_all_or_nothing,
    habits_with_the_same_order_come_by_id,
    water_and_food_are_singletons,
    update_habit_replaces_children,
    update_habit_rejects_bad_input,
    delete_habit_cascades,
    status_periods_follow_the_open_one,
    habit_order_is_set_by_position,
    habit_logs_are_upserted_per_day,
    habit_log_times_follow_the_last_write_of_each_day,
    subtask_logs_are_one_per_subtask_and_day,
    water_entries_are_rows_per_tap,
    meals_hold_only_the_informed_nutrients,
    saved_meals_are_copies_not_links,
    nutrition_goals_and_catalog,
    settings_are_upserted_text,
    templates_round_trip_the_snapshot,
);

// ------------------------------------------------------------------ só SQLite
//
// O que o `MemoryStore` não tem como mostrar: as linhas, o texto gravado e as
// duas diferenças conhecidas.

fn sqlite() -> SqliteStore {
    SqliteStore::open_in_memory().expect("banco em memória")
}

fn scalar<T: rusqlite::types::FromSql>(store: &SqliteStore, sql: &str) -> T {
    store
        .with_conn(|conn| conn.query_row(sql, [], |row| row.get(0)))
        .unwrap_or_else(|error| panic!("consulta falhou ({error}): {sql}"))
}

fn count(store: &SqliteStore, sql: &str) -> i64 {
    scalar(store, sql)
}

fn text(store: &SqliteStore, sql: &str) -> String {
    scalar(store, sql)
}

/// Um instante que o relógio do sistema nunca devolve (o `DEFAULT` das colunas
/// usaria `now`, então qualquer coluna com este valor veio do parâmetro).
fn stamp(second: u32) -> NaiveDateTime {
    date(2031, 3, 9)
        .and_hms_opt(3, 4, second)
        .expect("hora válida")
}

fn stamp_text(second: u32) -> String {
    format!("2031-03-09T03:04:{second:02}")
}

#[test]
fn sqlite_store_is_a_send_store() {
    fn assert_store<T: Store>() {}
    assert_store::<SqliteStore>();
    let boxed: Box<dyn Store> = Box::new(sqlite());
    assert!(boxed.habits().expect("lê").is_empty());
}

#[test]
fn sqlite_stores_a_nutrient_row_only_when_it_was_informed() {
    let store = sqlite();
    let food = create(&store, food_habit());
    let d = day(30);
    store
        .add_meal(food, d, &meal_draft("Vazia", 8, 0, &[]), now())
        .expect("refeição");
    let with_zero = store
        .add_meal(
            food,
            d,
            &meal_draft(
                "Chá",
                9,
                0,
                &[(Nutrient::Kcal, 100.0), (Nutrient::Fiber, 0.0)],
            ),
            now(),
        )
        .expect("refeição");
    store
        .add_meal(
            food,
            d,
            &meal_draft("Só kcal", 10, 0, &[(Nutrient::Kcal, 50.0)]),
            now(),
        )
        .expect("refeição");

    assert_eq!(count(&store, "SELECT COUNT(*) FROM meal"), 3);
    assert_eq!(count(&store, "SELECT COUNT(*) FROM meal_nutrient"), 3);
    // O zero digitado é uma linha com amount = 0; nenhuma outra linha vale 0.
    assert_eq!(
        count(
            &store,
            "SELECT COUNT(*) FROM meal_nutrient WHERE nutrient = 'fiber' AND amount = 0"
        ),
        1
    );
    assert_eq!(
        count(
            &store,
            "SELECT COUNT(*) FROM meal_nutrient WHERE amount = 0"
        ),
        1
    );

    // Limpar o campo apaga a linha: nunca sobra um 0.
    store
        .update_meal(
            with_zero,
            "Chá",
            time(9, 0),
            &[NutrientChange::Remove {
                nutrient: Nutrient::Fiber,
            }],
        )
        .expect("edita");
    assert_eq!(
        count(
            &store,
            "SELECT COUNT(*) FROM meal_nutrient WHERE nutrient = 'fiber'"
        ),
        0
    );
    assert_eq!(
        count(
            &store,
            "SELECT COUNT(*) FROM meal_nutrient WHERE amount = 0"
        ),
        0
    );
    // "Informadas em 2 de 3 refeições".
    assert_eq!(
        text(
            &store,
            "SELECT meals_with_value || '/' || meals_in_day FROM v_daily_nutrient \
             WHERE nutrient = 'kcal'"
        ),
        "2/3"
    );

    // Refeição salva: mesma regra.
    store
        .add_saved_meal(
            "Pós-treino",
            &amounts(&[(Nutrient::Kcal, 380.0), (Nutrient::Protein, 35.0)]),
            now(),
        )
        .expect("salva");
    assert_eq!(count(&store, "SELECT COUNT(*) FROM saved_meal_nutrient"), 2);
}

#[test]
fn sqlite_timestamps_come_from_the_given_now_and_never_from_the_column_default() {
    let store = sqlite();
    let habit = store
        .create_habits(&[record(workout("Treino", &["A"]), 0)], stamp(1))
        .expect("cria")[0];
    let created = stamp_text(1);
    assert_eq!(text(&store, "SELECT created_at FROM habit"), created);
    assert_eq!(text(&store, "SELECT updated_at FROM habit"), created);
    assert_eq!(
        count(
            &store,
            "SELECT COUNT(*) FROM habit WHERE status_changed_at IS NULL"
        ),
        1
    );

    store
        .update_habit(habit, &workout("Treino B", &["A"]), stamp(2))
        .expect("edita");
    assert_eq!(text(&store, "SELECT created_at FROM habit"), created);
    assert_eq!(text(&store, "SELECT updated_at FROM habit"), stamp_text(2));

    let paused = [
        StatusPeriod {
            status: HabitStatus::Active,
            from: day(1),
            to: Some(day(9)),
        },
        StatusPeriod {
            status: HabitStatus::Paused,
            from: day(10),
            to: None,
        },
    ];
    store
        .save_status_periods(habit, &paused, stamp(3))
        .expect("pausa");
    assert_eq!(
        text(&store, "SELECT status_changed_at FROM habit"),
        stamp_text(3)
    );
    assert_eq!(text(&store, "SELECT status FROM habit"), "paused");

    store
        .save_habit_log(habit, day(30), &HabitLog::default(), stamp(4))
        .expect("grava");
    assert_eq!(
        text(&store, "SELECT updated_at FROM habit_log"),
        stamp_text(4)
    );

    let subtask = store.subtasks(habit).expect("lê")[0].id;
    store
        .mark_subtask(subtask, day(30), stamp(5))
        .expect("marca");
    assert_eq!(
        text(&store, "SELECT done_at FROM subtask_log"),
        stamp_text(5)
    );

    let water = create(&store, water_habit());
    let entry = NewWaterEntry {
        date: day(30),
        time: time(7, 30),
        ml: 250,
    };
    store
        .add_water_entry(water, &entry, stamp(6))
        .expect("água");
    assert_eq!(
        text(&store, "SELECT created_at FROM water_entry"),
        stamp_text(6)
    );

    let food = create(&store, food_habit());
    store
        .add_meal(food, day(30), &meal_draft("Almoço", 12, 0, &[]), stamp(7))
        .expect("refeição");
    assert_eq!(text(&store, "SELECT created_at FROM meal"), stamp_text(7));
    store
        .add_saved_meal("Sopa", &NutrientAmounts::new(), stamp(8))
        .expect("salva");
    assert_eq!(
        text(&store, "SELECT created_at FROM saved_meal"),
        stamp_text(8)
    );
    let template = NewTemplate {
        name: "T".to_string(),
        description: None,
        snapshot: TemplateSnapshot::new(Vec::new()),
    };
    store.add_template(&template, stamp(9)).expect("template");
    assert_eq!(
        text(&store, "SELECT created_at FROM template"),
        stamp_text(9)
    );
}

#[test]
fn sqlite_dates_times_and_lists_are_stored_as_text() {
    let store = sqlite();
    let mut config = HabitConfig::new("Contas", HabitKind::Generic, Tracking::Checkbox, day(1));
    config.frequency = Frequency::Monthly;
    config.month_days = vec![1, 15];
    config.end_date = Some(date(2027, 1, 31));
    config.time_of_day = Some(time(7, 5));
    let habit = create(&store, HabitWrite::new(config));
    create(&store, checkbox("Sem lista"));

    assert_eq!(
        text(
            &store,
            "SELECT start_date || ' ' || end_date || ' ' || time_of_day FROM habit WHERE id = 1"
        ),
        "2026-11-01 2027-01-31 07:05"
    );
    assert_eq!(
        text(&store, "SELECT month_days FROM habit WHERE id = 1"),
        "1,15"
    );
    assert_eq!(
        count(
            &store,
            "SELECT COUNT(*) FROM habit WHERE month_days IS NULL AND end_date IS NULL AND time_of_day IS NULL"
        ),
        1
    );
    assert_eq!(
        count(
            &store,
            "SELECT COUNT(*) FROM habit_status_period WHERE from_date = '2026-11-01' AND to_date IS NULL"
        ),
        2
    );

    store
        .save_habit_log(habit, day(30), &HabitLog::default(), now())
        .expect("grava");
    assert_eq!(text(&store, "SELECT date FROM habit_log"), "2026-11-30");

    let water = create(&store, water_habit());
    let entry = NewWaterEntry {
        date: day(30),
        time: time(7, 30),
        ml: 250,
    };
    store.add_water_entry(water, &entry, now()).expect("água");
    assert_eq!(
        text(&store, "SELECT date || ' ' || time FROM water_entry"),
        "2026-11-30 07:30"
    );
    assert_eq!(count(&store, "SELECT ml FROM water_entry"), 250);
}

#[test]
fn sqlite_reminder_by_interval_uses_window_start_as_time() {
    // PROVISÓRIO (banco.md, pendência 10): `time = window_start`.
    let store = sqlite();
    let mut write = checkbox("Beber água");
    write.reminders = vec![
        ReminderDraft::at(time(7, 0)),
        ReminderDraft {
            schedule: ReminderSchedule::Interval {
                minutes: 120,
                window_start: time(9, 0),
                window_end: time(21, 0),
            },
            only_if_pending: true,
            enabled: true,
        },
    ];
    create(&store, write);
    assert_eq!(
        text(
            &store,
            "SELECT time || '|' || ifnull(interval_minutes, '-') || '|' || ifnull(window_start, '-') \
             || '|' || ifnull(window_end, '-') || '|' || only_if_pending || enabled \
             FROM reminder ORDER BY id LIMIT 1"
        ),
        "07:00|-|-|-|01"
    );
    assert_eq!(
        text(
            &store,
            "SELECT time || '|' || interval_minutes || '|' || window_start || '|' || window_end \
             || '|' || only_if_pending || enabled FROM reminder ORDER BY id DESC LIMIT 1"
        ),
        "09:00|120|09:00|21:00|11"
    );
}

#[test]
fn sqlite_deleting_a_saved_meal_clears_the_origin_of_registered_meals() {
    let store = sqlite();
    let food = create(&store, food_habit());
    let saved = store
        .add_saved_meal("Café padrão", &amounts(&[(Nutrient::Kcal, 420.0)]), now())
        .expect("salva");
    let mut draft = meal_draft("Café padrão", 8, 0, &[(Nutrient::Kcal, 420.0)]);
    draft.saved_meal_id = Some(saved);
    store
        .add_meal(food, day(30), &draft, now())
        .expect("refeição");
    assert_eq!(count(&store, "SELECT saved_meal_id FROM meal"), saved.0);

    assert!(store.delete_saved_meal(saved).expect("exclui"));
    assert_eq!(
        count(
            &store,
            "SELECT COUNT(*) FROM meal WHERE saved_meal_id IS NULL"
        ),
        1
    );
    assert_eq!(count(&store, "SELECT COUNT(*) FROM saved_meal_nutrient"), 0);
    assert_eq!(count(&store, "SELECT COUNT(*) FROM meal_nutrient"), 1);
}

#[test]
fn sqlite_deleting_a_habit_cascades_to_every_dependent_row() {
    let store = sqlite();
    let food = create(&store, food_habit());
    let mut write = workout("Treino", &["A", "B"]);
    write.reminders = vec![ReminderDraft::at(time(18, 0))];
    let train = create(&store, write);
    let mut write = checkbox("Alongar");
    write.dependencies = vec![train];
    create(&store, write);

    let subs = store.subtasks(train).expect("lê");
    store
        .mark_subtask(subs[0].id, day(30), now())
        .expect("marca");
    store
        .save_habit_log(train, day(30), &HabitLog::default(), now())
        .expect("grava");
    store
        .add_meal(
            food,
            day(30),
            &meal_draft(
                "Almoço",
                12,
                0,
                &[(Nutrient::Kcal, 600.0), (Nutrient::Fat, 0.0)],
            ),
            now(),
        )
        .expect("refeição");

    assert!(store.delete_habit(train).expect("exclui"));
    for table in [
        "subtask",
        "subtask_log",
        "habit_log",
        "habit_dependency",
        "reminder",
    ] {
        assert_eq!(
            count(&store, &format!("SELECT COUNT(*) FROM {table}")),
            0,
            "{table}"
        );
    }
    assert_eq!(count(&store, "SELECT COUNT(*) FROM habit_status_period"), 2);

    assert!(store.delete_habit(food).expect("exclui"));
    assert_eq!(count(&store, "SELECT COUNT(*) FROM meal"), 0);
    assert_eq!(count(&store, "SELECT COUNT(*) FROM meal_nutrient"), 0);
}

#[test]
fn sqlite_starts_with_the_default_settings_unlike_the_memory_store() {
    let store = sqlite();
    assert_eq!(
        store.get_setting("theme").expect("lê"),
        Some("system".to_string())
    );
    assert_eq!(
        store.get_setting("notify.dnd").expect("lê"),
        Some("22:00-07:00".to_string())
    );
    // Sem linha = nunca (banco.md): estas só existem depois da primeira gravação.
    assert_eq!(store.get_setting("backup.last_at").expect("lê"), None);
    assert_eq!(
        store.get_setting("ui.day_complete_shown_on").expect("lê"),
        None
    );
    assert_eq!(MemoryStore::new().get_setting("theme").expect("lê"), None);

    // Escolha do usuário sobrevive: é só um upsert.
    store.set_setting("theme", "dark").expect("grava");
    assert_eq!(
        store.get_setting("theme").expect("lê"),
        Some("dark".to_string())
    );
}

#[test]
fn sqlite_template_payload_is_json_and_a_corrupt_one_is_a_storage_error() {
    let store = sqlite();
    let template = NewTemplate {
        name: "Treino".to_string(),
        description: None,
        snapshot: TemplateSnapshot::new(vec![snapshot_habit("A")]),
    };
    let id = store.add_template(&template, now()).expect("grava");
    let payload = text(&store, "SELECT payload FROM template");
    assert!(
        payload.starts_with("{\"version\":1,\"habits\":[{\"name\":\"A\""),
        "{payload}"
    );
    assert_eq!(count(&store, "SELECT builtin FROM template"), 0);

    store
        .with_conn(|conn| {
            conn.execute(
                "UPDATE template SET payload = 'isto não é json' WHERE id = ?1",
                [id.0],
            )
        })
        .expect("corrompe");
    assert_storage(store.template(id));
    assert_storage(store.templates());
}

#[test]
fn sqlite_reuses_the_highest_id_after_deleting_it_unlike_the_memory_store() {
    // Diferença conhecida: `INTEGER PRIMARY KEY` sem `AUTOINCREMENT`. Quem guarda
    // um id de linha apagada (a snackbar "Desfazer") não deve confiar que ele
    // nunca volte; mudar isso exige uma migration nova.
    fn first_and_second_id(store: &dyn Store) -> (WaterEntryId, WaterEntryId) {
        let habit = create(store, water_habit());
        let entry = NewWaterEntry {
            date: day(30),
            time: time(7, 30),
            ml: 250,
        };
        let first = store.add_water_entry(habit, &entry, now()).expect("água");
        assert!(store.delete_water_entry(first).expect("desfaz"));
        let second = store.add_water_entry(habit, &entry, now()).expect("água");
        (first, second)
    }
    let (first, second) = first_and_second_id(&sqlite());
    assert_eq!(first, second);
    let (first, second) = first_and_second_id(&MemoryStore::new());
    assert_ne!(first, second);
}

#[test]
fn sqlite_connections_have_foreign_keys_on() {
    assert_eq!(count(&sqlite(), "PRAGMA foreign_keys"), 1);
}

/// Banco em arquivo no diretório temporário, removido ao fim (com `-wal` e `-shm`).
struct TempDb(std::path::PathBuf);

impl TempDb {
    fn new(tag: &str) -> Self {
        let name = format!("ritmo-repos-{tag}-{}.db", std::process::id());
        let db = TempDb(std::env::temp_dir().join(name));
        db.remove();
        db
    }

    fn remove(&self) {
        for suffix in ["", "-wal", "-shm"] {
            let mut path = self.0.clone().into_os_string();
            path.push(suffix);
            // Melhor esforço: o arquivo pode não existir.
            let _ = std::fs::remove_file(path);
        }
    }
}

impl Drop for TempDb {
    fn drop(&mut self) {
        self.remove();
    }
}

#[test]
fn sqlite_file_store_keeps_its_data_between_opens() {
    let db = TempDb::new("persist");
    {
        let store = SqliteStore::open(&db.0).expect("abre");
        store.set_setting("teste.chave", "a").expect("grava");
        create(&store, checkbox("Meditar"));
    }
    let store = SqliteStore::open(&db.0).expect("reabre");
    assert_eq!(
        store.get_setting("teste.chave").expect("lê"),
        Some("a".to_string())
    );
    assert_eq!(store.habits().expect("lê").len(), 1);
    assert_eq!(text(&store, "PRAGMA journal_mode"), "wal");
}

#[test]
fn sqlite_seed_reference_loads_once_and_every_seeded_row_reads_back() {
    let store = sqlite();
    store.seed_reference(REFERENCE_DATE).expect("seed");
    let error = store
        .seed_reference(REFERENCE_DATE)
        .expect_err("o seed só carrega em banco vazio");
    assert!(matches!(error, StorageError::SeedRequiresEmptyDatabase));

    let habits = store.habits().expect("lê");
    assert_eq!(habits.len(), 15);
    assert_eq!(habits[0].name, "Meditação");
    assert_eq!(habits[0].time_of_day, Some(time(7, 0)));
    assert!(habits[0].month_days.is_empty());
    let run = habits
        .iter()
        .find(|h| h.name == "Corrida 5 km")
        .expect("hábito");
    assert_eq!(run.status, HabitStatus::Paused);
    assert_eq!(run.weekdays, Weekdays(20));

    assert_eq!(store.all_status_periods().expect("lê").len(), 20);
    assert_eq!(store.all_subtasks().expect("lê").len(), 18);
    assert!(store.all_dependencies().expect("lê").is_empty());
    let reminders = store.all_reminders().expect("lê");
    assert_eq!(reminders.len(), 1);
    assert_eq!(
        reminders[0].1.schedule,
        ReminderSchedule::Interval {
            minutes: 120,
            window_start: time(9, 0),
            window_end: time(21, 0)
        }
    );

    let today = REFERENCE_DATE;
    let water: i64 = store
        .water_entries(today)
        .expect("lê")
        .iter()
        .map(|e| e.ml)
        .sum();
    assert_eq!(water, 1750);
    assert_eq!(
        store.water_totals_between(today, today).expect("lê"),
        [(today, 1750)]
    );
    assert_eq!(store.meals_between(today, today).expect("lê").len(), 3);
    assert_eq!(
        store.kcal_totals_between(today, today).expect("lê"),
        [(today, 1480.0)]
    );
    assert_eq!(store.habit_logs_between(today, today).expect("lê").len(), 5);
    assert_eq!(
        store.subtask_logs_between(today, today).expect("lê").len(),
        3
    );

    let saved = store.saved_meals().expect("lê");
    assert_eq!(saved.len(), 4);
    let after_workout = saved
        .iter()
        .find(|s| s.name == "Pós-treino")
        .expect("salva");
    assert_eq!(after_workout.nutrients.get(Nutrient::Protein), Some(35.0));
    assert_eq!(after_workout.nutrients.get(Nutrient::Carbs), None);
    let goals = store.nutrition_goals().expect("lê");
    assert_eq!(goals.target(Nutrient::Kcal), Some(2400.0));
    assert_eq!(goals.target(Nutrient::Fiber), Some(30.0));
}
