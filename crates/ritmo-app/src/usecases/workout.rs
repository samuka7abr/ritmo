//! Casos de uso da tela Treino (subtarefas), só para hoje.
//!
//! Marcar subtarefa, concluir manualmente e desfazer estão em `checkin`
//! (`toggle_subtask`, `complete_manually`, `undo_manual_completion`): é lá que
//! a vibração ao concluir e o reagendamento dos alarmes acontecem. Aqui fica a
//! leitura da tela inteira, numa chamada só: [`workout_view`].

use std::collections::HashSet;

use chrono::{NaiveDate, NaiveTime, TimeDelta};
use ritmo_domain::ids::{HabitId, SubtaskId};
use ritmo_domain::state::HabitDayState;
use ritmo_domain::subtasks::{
    CompletionKind, SessionSummary, completion_kind, min_goal_count, previous_sessions, progress,
    series_count, session_duration,
};

use super::engine::{RangeData, require_habit};
use super::today::streaks;
use crate::app::App;
use crate::error::{AppError, AppResult, Entity};

/// Quantas sessões anteriores a tela mostra (o `.dc.html` mostra quatro).
/// PROVISÓRIO (treino.md, Em aberto).
pub const PREVIOUS_SESSIONS: usize = 4;

/// Uma linha da lista "Exercícios".
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkoutExercise {
    pub id: SubtaskId,
    pub name: String,
    /// `subtask.detail` como o usuário escreveu (`4 séries × 10 · 60 kg`).
    pub detail: Option<String>,
    /// Feito hoje (`subtask_log` do dia).
    pub done: bool,
    /// Marcadores de séries a desenhar (0 = nenhum). Só visuais, não marcáveis.
    pub series: usize,
}

/// Tudo que a tela Treino lê para hoje.
#[derive(Debug, Clone, PartialEq)]
pub struct WorkoutView {
    pub habit_id: HabitId,
    pub name: String,
    pub date: NaiveDate,
    pub time_of_day: Option<NaiveTime>,
    /// Estado do hábito hoje, calculado pelo domínio.
    pub state: HabitDayState,
    /// Como concluiu (ou que ainda não): decide banner e botão manual.
    pub completion: CompletionKind,
    /// Subtarefas feitas hoje e total atual (`3/5`).
    pub done: usize,
    pub total: usize,
    /// "Meta mínima: N" (`goal_min` limitado ao total; sem meta vale o total, D3).
    pub min_goal: usize,
    /// Anel e barra, 0..=1. Cheios quando concluído, mesmo por conclusão manual
    /// (o `3/5` continua mostrando o que foi marcado).
    pub fraction: f64,
    /// O hábito conclui sozinho ao marcar todos os exercícios.
    pub auto_complete: bool,
    /// Sequência atual para o banner "Sequência mantida · N dias". Só é lida
    /// quando concluído; 0 caso contrário. Inclui hoje só se hoje cumpriu.
    pub streak: u32,
    pub exercises: Vec<WorkoutExercise>,
    /// `habit_log.note` de hoje, só leitura. Vazio ou só espaços vira `None`.
    pub note: Option<String>,
    /// Até [`PREVIOUS_SESSIONS`] sessões antes de hoje, a mais recente primeiro.
    pub sessions: Vec<SessionSummary>,
}

/// Leitura da tela Treino do hábito `habit_id` em hoje (`app.today()`).
/// `NotFound` se o hábito não existe.
pub fn workout_view(app: &App, habit_id: HabitId) -> AppResult<WorkoutView> {
    let today = app.today();
    let data = RangeData::load(app, today, today)?;
    let habit = data
        .habit(habit_id)
        .ok_or_else(|| AppError::not_found(Entity::Habit, habit_id.0))?;
    let eval = data.evaluate(habit, today, today);

    let store = app.store();
    let subtasks = store.subtasks(habit_id)?;
    let ids: Vec<SubtaskId> = subtasks.iter().map(|s| s.id).collect();
    let logs = store.subtask_logs_between(habit.start_date.min(today), today)?;

    let done_today: HashSet<SubtaskId> = logs
        .iter()
        .filter(|log| log.date == today)
        .map(|log| log.subtask_id)
        .collect();
    let exercises = subtasks
        .iter()
        .map(|subtask| WorkoutExercise {
            id: subtask.id,
            name: subtask.name.clone(),
            detail: subtask
                .detail
                .clone()
                .filter(|detail| !detail.trim().is_empty()),
            done: done_today.contains(&subtask.id),
            series: series_count(subtask.detail.as_deref()),
        })
        .collect();

    let counted = progress(&ids, &logs, today);
    let state = eval.outcome.state;
    let completion = completion_kind(
        state == HabitDayState::Done,
        eval.log.and_then(|log| log.manual_done),
    );
    let finished = completion != CompletionKind::InProgress;
    let note = eval
        .log
        .and_then(|log| log.note.as_deref())
        .map(str::trim)
        .filter(|note| !note.is_empty())
        .map(str::to_owned);

    Ok(WorkoutView {
        habit_id,
        name: habit.name.clone(),
        date: today,
        time_of_day: habit.time_of_day,
        state,
        completion,
        done: counted.done,
        total: counted.total,
        min_goal: min_goal_count(habit.goal_min, counted.total),
        fraction: if finished {
            1.0
        } else {
            counted.fraction().unwrap_or(0.0)
        },
        auto_complete: habit.auto_complete,
        streak: if finished {
            streaks(app, today)?.current
        } else {
            0
        },
        exercises,
        note,
        sessions: previous_sessions(&ids, &logs, today, PREVIOUS_SESSIONS),
    })
}

/// Duração da sessão do dia (decisão D7): maior `done_at` menos menor das
/// subtarefas do hábito em `date`. `None` sem nenhuma subtarefa marcada.
pub fn session_duration_on(
    app: &App,
    habit_id: HabitId,
    date: NaiveDate,
) -> AppResult<Option<TimeDelta>> {
    require_habit(app, habit_id)?;
    let subtasks: Vec<SubtaskId> = app
        .store()
        .subtasks(habit_id)?
        .iter()
        .map(|s| s.id)
        .collect();
    let logs = app.store().subtask_logs_between(date, date)?;
    Ok(session_duration(&subtasks, &logs, date))
}

#[cfg(test)]
mod tests {
    use ritmo_domain::habit::HabitLog;

    use super::*;
    use crate::ports::habits::HabitWrite;
    use crate::testing::{TestEnv, at, date, test_env, time, workout};
    use crate::usecases::checkin::{complete_manually, toggle_subtask, undo_manual_completion};
    use crate::usecases::habits::create_habit;

    const NAMES: [&str; 5] = [
        "Supino reto",
        "Supino inclinado",
        "Remada curvada",
        "Desenvolvimento",
        "Rosca direta",
    ];
    const DETAILS: [&str; 5] = [
        "4 séries × 10 · 60 kg",
        "3 séries × 12 · 22 kg",
        "4 séries × 10 · 50 kg",
        "3 séries × 12 · 18 kg",
        "3 séries × 12 · 14 kg",
    ];

    /// Upper Body com cinco exercícios e detalhes, mínima 4, às 18:30.
    fn upper_body() -> HabitWrite {
        let mut write = workout("Upper Body", &NAMES);
        for (subtask, detail) in write.subtasks.iter_mut().zip(DETAILS) {
            subtask.detail = Some(detail.to_owned());
        }
        write.config.goal_min = Some(4.0);
        write.config.time_of_day = Some(time(18, 30));
        write
    }

    fn setup(write: HabitWrite) -> (TestEnv, HabitId, Vec<SubtaskId>) {
        let env = test_env();
        let habit = create_habit(&env.app, write).expect("cria");
        let ids = env
            .app
            .store()
            .subtasks(habit)
            .expect("lê")
            .iter()
            .map(|s| s.id)
            .collect();
        (env, habit, ids)
    }

    /// Marca a subtarefa em `day` às `h:m` e devolve o relógio para hoje 10:00.
    fn mark_at(env: &TestEnv, subtask: SubtaskId, day: NaiveDate, h: u32, m: u32) {
        env.clock.set(at(day, h, m));
        toggle_subtask(&env.app, subtask, day).expect("marca");
        env.clock.set(at(date(2026, 11, 30), 10, 0));
    }

    fn view(env: &TestEnv, habit: HabitId) -> WorkoutView {
        workout_view(&env.app, habit).expect("lê")
    }

    #[test]
    fn view_lists_the_exercises_in_order_with_done_flags_and_series() {
        let (env, habit, ids) = setup(upper_body());
        let today = env.app.today();
        for id in &ids[..3] {
            toggle_subtask(&env.app, *id, today).expect("marca");
        }
        let view = view(&env, habit);
        assert_eq!(view.name, "Upper Body");
        assert_eq!(view.date, today);
        assert_eq!(view.time_of_day, Some(time(18, 30)));
        let names: Vec<&str> = view.exercises.iter().map(|e| e.name.as_str()).collect();
        assert_eq!(names, NAMES);
        let done: Vec<bool> = view.exercises.iter().map(|e| e.done).collect();
        assert_eq!(done, vec![true, true, true, false, false]);
        let series: Vec<usize> = view.exercises.iter().map(|e| e.series).collect();
        assert_eq!(series, vec![4, 3, 4, 3, 3]);
        assert_eq!(view.exercises[0].detail.as_deref(), Some(DETAILS[0]));
        assert_eq!(view.exercises[0].id, ids[0]);
    }

    #[test]
    fn exercise_without_n_series_detail_has_no_markers_and_blank_detail_is_dropped() {
        let mut write = workout("Full Body", &["Prancha", "Barra", "Terra"]);
        write.subtasks[0].detail = Some("3 × 45 s".to_owned());
        write.subtasks[1].detail = Some("   ".to_owned());
        let (env, habit, _) = setup(write);
        let view = view(&env, habit);
        assert_eq!(view.exercises[0].series, 0);
        assert_eq!(view.exercises[0].detail.as_deref(), Some("3 × 45 s"));
        assert_eq!(view.exercises[1].detail, None);
        assert_eq!(view.exercises[2].detail, None);
    }

    #[test]
    fn view_counts_progress_and_shows_the_minimum_goal() {
        let (env, habit, ids) = setup(upper_body());
        let today = env.app.today();
        for id in &ids[..3] {
            toggle_subtask(&env.app, *id, today).expect("marca");
        }
        let view = view(&env, habit);
        assert_eq!((view.done, view.total, view.min_goal), (3, 5, 4));
        assert_eq!(view.state, HabitDayState::Partial);
        assert_eq!(view.completion, CompletionKind::InProgress);
        assert_eq!(view.fraction, 0.6);
        assert_eq!(view.streak, 0, "sem banner, a sequência não é lida");
    }

    #[test]
    fn minimum_goal_without_goal_min_is_every_exercise() {
        let (env, habit, _) = setup(workout("Full Body", &["A", "B", "C"]));
        assert_eq!(view(&env, habit).min_goal, 3);
    }

    #[test]
    fn nothing_marked_is_in_progress_with_an_empty_ring() {
        let (env, habit, _) = setup(upper_body());
        let view = view(&env, habit);
        assert_eq!((view.done, view.total), (0, 5));
        assert_eq!(view.state, HabitDayState::Pending);
        assert_eq!(view.completion, CompletionKind::InProgress);
        assert_eq!(view.fraction, 0.0);
    }

    #[test]
    fn marking_every_exercise_completes_automatically_with_a_full_ring() {
        let (env, habit, ids) = setup(upper_body());
        let today = env.app.today();
        for id in &ids {
            toggle_subtask(&env.app, *id, today).expect("marca");
        }
        let view = view(&env, habit);
        assert_eq!(view.state, HabitDayState::Done);
        assert_eq!(view.completion, CompletionKind::Automatic);
        assert_eq!((view.done, view.total), (5, 5));
        assert_eq!(view.fraction, 1.0);
        assert!(view.auto_complete);
    }

    #[test]
    fn unchecking_after_completing_goes_back_to_in_progress() {
        let (env, habit, ids) = setup(upper_body());
        let today = env.app.today();
        for id in &ids {
            toggle_subtask(&env.app, *id, today).expect("marca");
        }
        toggle_subtask(&env.app, ids[4], today).expect("desmarca");
        let view = view(&env, habit);
        assert_eq!(view.completion, CompletionKind::InProgress);
        assert_eq!(view.done, 4);
        assert_eq!(view.fraction, 0.8);
    }

    #[test]
    fn manual_completion_fills_the_ring_but_keeps_the_count_and_undo_restores_it() {
        let (env, habit, ids) = setup(upper_body());
        let today = env.app.today();
        for id in &ids[..3] {
            toggle_subtask(&env.app, *id, today).expect("marca");
        }
        complete_manually(&env.app, habit, today).expect("conclui");
        let manual = view(&env, habit);
        assert_eq!(manual.state, HabitDayState::Done);
        assert_eq!(manual.completion, CompletionKind::Manual);
        assert_eq!((manual.done, manual.total), (3, 5), "o 3/5 não muda");
        assert_eq!(manual.fraction, 1.0);

        undo_manual_completion(&env.app, habit, today).expect("desfaz");
        let undone = view(&env, habit);
        assert_eq!(undone.completion, CompletionKind::InProgress);
        assert_eq!(undone.done, 3);
        assert_eq!(undone.fraction, 0.6);
    }

    #[test]
    fn without_auto_complete_marking_everything_does_not_complete_only_manual_does() {
        let mut write = upper_body();
        write.config.auto_complete = false;
        let (env, habit, ids) = setup(write);
        let today = env.app.today();
        for id in &ids {
            toggle_subtask(&env.app, *id, today).expect("marca");
        }
        let all = view(&env, habit);
        assert!(!all.auto_complete);
        assert_eq!(all.state, HabitDayState::Partial);
        assert_eq!(all.completion, CompletionKind::InProgress);
        assert_eq!((all.done, all.total), (5, 5));
        assert_eq!(all.fraction, 1.0);

        complete_manually(&env.app, habit, today).expect("conclui");
        assert_eq!(view(&env, habit).completion, CompletionKind::Manual);
    }

    #[test]
    fn streak_counts_the_days_before_and_today_once_the_workout_completes() {
        let (env, habit, ids) = setup(workout("Treino", &["A", "B"]));
        for day in [27, 28, 29] {
            for id in &ids {
                mark_at(&env, *id, date(2026, 11, day), 18, 0);
            }
        }
        let today = env.app.today();
        toggle_subtask(&env.app, ids[0], today).expect("marca");
        assert_eq!(
            view(&env, habit).streak,
            0,
            "em andamento: banner escondido"
        );
        toggle_subtask(&env.app, ids[1], today).expect("marca");
        let view = view(&env, habit);
        assert_eq!(view.completion, CompletionKind::Automatic);
        assert_eq!(view.streak, 4, "27, 28, 29 e hoje");
    }

    #[test]
    fn note_is_read_from_todays_habit_log_and_blank_notes_disappear() {
        let (env, habit, _) = setup(upper_body());
        let today = env.app.today();
        assert_eq!(view(&env, habit).note, None);

        let save = |note: &str| {
            let log = HabitLog {
                note: Some(note.to_owned()),
                ..HabitLog::default()
            };
            env.app
                .store()
                .save_habit_log(habit, today, &log, env.app.clock().now())
                .expect("grava");
        };
        save("  Descanso de 90 s entre séries.  ");
        assert_eq!(
            view(&env, habit).note.as_deref(),
            Some("Descanso de 90 s entre séries.")
        );
        save("   ");
        assert_eq!(view(&env, habit).note, None);
    }

    #[test]
    fn previous_sessions_are_the_four_latest_days_before_today_newest_first() {
        let (env, habit, ids) = setup(upper_body());
        // Cinco dias anteriores com treino: só os quatro mais recentes aparecem.
        for (day, minutes) in [(2, 50), (9, 55), (16, 47), (23, 52), (26, 40)] {
            mark_at(&env, ids[0], date(2026, 11, day), 18, 0);
            mark_at(&env, ids[4], date(2026, 11, day), 18, minutes);
        }
        // Hoje não é "sessão anterior".
        toggle_subtask(&env.app, ids[1], env.app.today()).expect("marca");

        let sessions = view(&env, habit).sessions;
        let dates: Vec<NaiveDate> = sessions.iter().map(|s| s.date).collect();
        assert_eq!(
            dates,
            vec![
                date(2026, 11, 26),
                date(2026, 11, 23),
                date(2026, 11, 16),
                date(2026, 11, 9),
            ]
        );
        assert_eq!(sessions[1].minutes, Some(52));
        assert_eq!((sessions[1].done, sessions[1].total), (2, 5));
        assert_eq!(sessions[1].marks, vec![true, false, false, false, true]);
    }

    #[test]
    fn previous_session_with_every_exercise_is_complete_and_has_the_duration() {
        let (env, habit, ids) = setup(upper_body());
        let day = date(2026, 11, 23);
        for (index, id) in ids.iter().enumerate() {
            let minute = u32::try_from(index).expect("pequeno") * 13;
            mark_at(&env, *id, day, 18, minute);
        }
        let sessions = view(&env, habit).sessions;
        assert_eq!(sessions.len(), 1);
        assert!(sessions[0].all_done());
        assert_eq!(sessions[0].minutes, Some(52));
        assert_eq!(sessions[0].marks, vec![true; 5]);
    }

    #[test]
    fn previous_session_with_one_exercise_has_no_duration() {
        let (env, habit, ids) = setup(upper_body());
        mark_at(&env, ids[2], date(2026, 11, 23), 18, 30);
        let sessions = view(&env, habit).sessions;
        assert_eq!(sessions[0].minutes, None);
        assert_eq!(sessions[0].done, 1);
    }

    #[test]
    fn days_with_only_a_manual_completion_are_not_sessions() {
        let (env, habit, _) = setup(upper_body());
        env.clock.set(at(date(2026, 11, 23), 18, 0));
        complete_manually(&env.app, habit, date(2026, 11, 23)).expect("conclui");
        env.clock.set(at(date(2026, 11, 30), 10, 0));
        assert!(view(&env, habit).sessions.is_empty());
    }

    #[test]
    fn view_of_a_habit_without_sessions_or_note_has_both_empty() {
        let (env, habit, _) = setup(upper_body());
        let view = view(&env, habit);
        assert!(view.sessions.is_empty());
        assert_eq!(view.note, None);
    }

    #[test]
    fn view_rejects_an_unknown_habit() {
        let env = test_env();
        let error = workout_view(&env.app, HabitId(42)).expect_err("rejeita");
        assert_eq!(error, AppError::not_found(Entity::Habit, 42));
    }

    #[test]
    fn session_lasts_from_the_first_to_the_last_subtask() {
        let env = test_env();
        let today = env.app.today();
        let habit = create_habit(&env.app, workout("Upper", &["A", "B", "C"])).expect("cria");
        let subtasks = env.app.store().subtasks(habit).expect("lê");

        env.clock.set(at(today, 18, 2));
        toggle_subtask(&env.app, subtasks[0].id, today).expect("marca");
        env.clock.set(at(today, 18, 20));
        toggle_subtask(&env.app, subtasks[1].id, today).expect("marca");
        env.clock.set(at(today, 18, 47));
        toggle_subtask(&env.app, subtasks[2].id, today).expect("marca");
        assert_eq!(
            session_duration_on(&env.app, habit, today).expect("lê"),
            Some(TimeDelta::minutes(45))
        );

        toggle_subtask(&env.app, subtasks[2].id, today).expect("desmarca");
        assert_eq!(
            session_duration_on(&env.app, habit, today).expect("lê"),
            Some(TimeDelta::minutes(18))
        );
    }

    #[test]
    fn manual_completion_has_no_session() {
        let env = test_env();
        let today = env.app.today();
        let habit = create_habit(&env.app, workout("Upper", &["A", "B"])).expect("cria");
        complete_manually(&env.app, habit, today).expect("conclui");
        assert_eq!(
            session_duration_on(&env.app, habit, today).expect("lê"),
            None
        );
    }
}
