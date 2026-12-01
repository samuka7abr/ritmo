//! Casos de uso da tela Treino entram aqui (onda 2).
//!
//! Marcar subtarefa, concluir manualmente e desfazer estão em `checkin`
//! (`toggle_subtask`, `complete_manually`, `undo_manual_completion`).

use chrono::{NaiveDate, TimeDelta};
use ritmo_domain::ids::{HabitId, SubtaskId};
use ritmo_domain::subtasks::session_duration;

use super::engine::require_habit;
use crate::app::App;
use crate::error::AppResult;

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
    use super::*;
    use crate::testing::{at, test_env, workout};
    use crate::usecases::checkin::{complete_manually, toggle_subtask};
    use crate::usecases::habits::create_habit;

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
