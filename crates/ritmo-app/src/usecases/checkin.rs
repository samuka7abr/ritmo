//! Registro de progresso: checkbox (D6), valores, conclusão manual, pular e
//! subtarefas. Água e refeição têm os arquivos `water.rs` e `nutrition.rs`.
//!
//! Toda função devolve um `CheckinResult` com o estado novo, para a UI
//! atualizar a linha na hora. Quando o hábito passa a concluído, vibra (se
//! "Vibração ao concluir" estiver ligada) e reagenda os alarmes.
//!
//! O bloqueio por dependência não é imposto aqui: a UI desabilita o check
//! (`TodayHabit::blocked_by`). O alcance do bloqueio está em aberto
//! (subtarefas-e-dependencias.md, item 4).

use chrono::NaiveDate;
use ritmo_domain::habit::{Habit, HabitLog};
use ritmo_domain::ids::{HabitId, SubtaskId};
use ritmo_domain::state::{HabitDayState, Mechanism};
use ritmo_domain::subtasks::{ManualAction, manual_done_after};

use super::engine::{HabitProgress, habit_progress, require_habit};
use super::{reminders, settings};
use crate::app::App;
use crate::error::{AppError, AppResult, Entity, ValidationError};

/// Estado do hábito no dia depois de uma escrita.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CheckinResult {
    pub habit_id: HabitId,
    pub date: NaiveDate,
    pub state_before: HabitDayState,
    pub state: HabitDayState,
    pub min_reached: bool,
    /// Na unidade das metas (subtarefas, ml, kcal, valor).
    pub progress_value: f64,
    pub fraction: f64,
    /// O hábito passou a concluído com esta escrita.
    pub completed_now: bool,
}

/// Estado antes de uma escrita, para `finish` comparar.
pub(crate) fn capture(app: &App, habit_id: HabitId, date: NaiveDate) -> AppResult<HabitProgress> {
    habit_progress(app, habit_id, date)
}

/// Fecha uma escrita: recalcula o estado, vibra se concluiu e reagenda alarmes.
pub(crate) fn finish(
    app: &App,
    habit_id: HabitId,
    date: NaiveDate,
    before: &HabitProgress,
) -> AppResult<CheckinResult> {
    let after = habit_progress(app, habit_id, date)?;
    let completed_now = before.state != HabitDayState::Done && after.state == HabitDayState::Done;
    if completed_now && settings::haptics_enabled(app)? {
        app.platform().vibrate();
    }
    reminders::refresh(app);
    Ok(CheckinResult {
        habit_id,
        date,
        state_before: before.state,
        state: after.state,
        min_reached: after.min_reached,
        progress_value: after.progress_value,
        fraction: after.fraction,
        completed_now,
    })
}

fn ensure_mechanism(habit: &Habit, expected: Mechanism) -> AppResult<()> {
    if Mechanism::of(habit) == expected {
        Ok(())
    } else {
        Err(ValidationError::WrongMechanism.into())
    }
}

/// Linha sem nada a guardar: some do banco (nada gravado para dia sem interação).
fn is_blank(log: &HabitLog) -> bool {
    log.value.is_none() && log.manual_done.is_none() && !log.skipped && log.note.is_none()
}

/// Lê a linha do dia (ou uma vazia), aplica a edição e grava; se sobrar uma
/// linha vazia, apaga.
fn mutate_log(
    app: &App,
    habit_id: HabitId,
    date: NaiveDate,
    edit: impl FnOnce(&Habit, &HabitProgress, &mut HabitLog) -> AppResult<()>,
) -> AppResult<CheckinResult> {
    let habit = require_habit(app, habit_id)?;
    let before = capture(app, habit_id, date)?;
    let store = app.store();
    let mut log = store.habit_log(habit_id, date)?.unwrap_or_default();
    edit(&habit, &before, &mut log)?;
    if is_blank(&log) {
        store.delete_habit_log(habit_id, date)?;
    } else {
        store.save_habit_log(habit_id, date, &log, app.clock().now())?;
    }
    finish(app, habit_id, date, &before)
}

/// Checkbox (decisão D6): marcado é uma linha em `habit_log` com `value = 1`;
/// desmarcar apaga a linha (só mantém a linha se houver nota, pulo ou
/// override manual).
pub fn toggle_checkbox(app: &App, habit_id: HabitId, date: NaiveDate) -> AppResult<CheckinResult> {
    mutate_log(app, habit_id, date, |habit, _, log| {
        ensure_mechanism(habit, Mechanism::Checkbox)?;
        let checked = log.value.is_some_and(|value| value >= 1.0);
        log.value = if checked { None } else { Some(1.0) };
        Ok(())
    })
}

/// O toque no check da linha. Checkbox: marca e desmarca (D6). Demais
/// mecanismos: concluído vira "desmarcado manualmente" (`manual_done = 0`,
/// vale também para a conclusão automática); não concluído vira "concluído
/// manualmente" (`manual_done = 1`). Dashboard.md, "Check da linha".
pub fn toggle_habit(app: &App, habit_id: HabitId, date: NaiveDate) -> AppResult<CheckinResult> {
    let habit = require_habit(app, habit_id)?;
    if Mechanism::of(&habit) == Mechanism::Checkbox {
        return toggle_checkbox(app, habit_id, date);
    }
    mutate_log(app, habit_id, date, |_, before, log| {
        log.manual_done = Some(before.state != HabitDayState::Done);
        Ok(())
    })
}

/// Define o valor do dia (contador, duração, quantidade). Zero apaga o valor.
pub fn set_value(
    app: &App,
    habit_id: HabitId,
    date: NaiveDate,
    value: f64,
) -> AppResult<CheckinResult> {
    if !value.is_finite() || value < 0.0 {
        return Err(ValidationError::InvalidValue.into());
    }
    mutate_log(app, habit_id, date, |habit, _, log| {
        ensure_mechanism(habit, Mechanism::LoggedValue)?;
        log.value = (value > 0.0).then_some(value);
        Ok(())
    })
}

/// Soma `delta` ao valor do dia (contador, duração, quantidade). O resultado
/// não fica abaixo de zero.
pub fn add_value(
    app: &App,
    habit_id: HabitId,
    date: NaiveDate,
    delta: f64,
) -> AppResult<CheckinResult> {
    if !delta.is_finite() {
        return Err(ValidationError::InvalidValue.into());
    }
    mutate_log(app, habit_id, date, |habit, _, log| {
        ensure_mechanism(habit, Mechanism::LoggedValue)?;
        let next = (log.value.unwrap_or(0.0) + delta).max(0.0);
        log.value = (next > 0.0).then_some(next);
        Ok(())
    })
}

/// "Concluir manualmente": `manual_done = 1`. Não toca nas subtarefas.
pub fn complete_manually(
    app: &App,
    habit_id: HabitId,
    date: NaiveDate,
) -> AppResult<CheckinResult> {
    mutate_log(app, habit_id, date, |_, _, log| {
        log.manual_done = manual_done_after(ManualAction::Complete);
        Ok(())
    })
}

/// "Desfazer conclusão manual": `manual_done` volta a `NULL` (decisão D6) e o
/// estado volta a seguir o progresso.
pub fn undo_manual_completion(
    app: &App,
    habit_id: HabitId,
    date: NaiveDate,
) -> AppResult<CheckinResult> {
    mutate_log(app, habit_id, date, |_, _, log| {
        if log.manual_done == Some(true) {
            log.manual_done = manual_done_after(ManualAction::UndoComplete);
        }
        Ok(())
    })
}

/// "Pular hoje": o hábito sai do cálculo do dia.
pub fn skip_habit(app: &App, habit_id: HabitId, date: NaiveDate) -> AppResult<CheckinResult> {
    mutate_log(app, habit_id, date, |_, _, log| {
        log.skipped = true;
        Ok(())
    })
}

/// Desfaz o pulo.
pub fn undo_skip(app: &App, habit_id: HabitId, date: NaiveDate) -> AppResult<CheckinResult> {
    mutate_log(app, habit_id, date, |_, _, log| {
        log.skipped = false;
        Ok(())
    })
}

/// Marca a subtarefa no dia (`done_at` = agora) ou desmarca se já estava
/// marcada. A conclusão automática é derivada, nunca grava `manual_done`.
pub fn toggle_subtask(
    app: &App,
    subtask_id: SubtaskId,
    date: NaiveDate,
) -> AppResult<CheckinResult> {
    let store = app.store();
    let subtask = store
        .subtask(subtask_id)?
        .ok_or_else(|| AppError::not_found(Entity::Subtask, subtask_id.0))?;
    let habit = require_habit(app, subtask.habit_id)?;
    ensure_mechanism(&habit, Mechanism::Subtasks)?;

    let before = capture(app, habit.id, date)?;
    let marked = store
        .subtask_logs_between(date, date)?
        .iter()
        .any(|log| log.subtask_id == subtask_id);
    if marked {
        store.unmark_subtask(subtask_id, date)?;
    } else {
        store.mark_subtask(subtask_id, date, app.clock().now())?;
    }
    finish(app, habit.id, date, &before)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{TestEnv, checkbox, counter, date, test_env, water_habit, workout};
    use crate::usecases::habits::create_habit;
    use crate::usecases::settings::update_settings;

    fn create(env: &TestEnv, write: crate::ports::habits::HabitWrite) -> HabitId {
        create_habit(&env.app, write).expect("cria o hábito")
    }

    fn log_of(env: &TestEnv, habit: HabitId, day: NaiveDate) -> Option<HabitLog> {
        env.app.store().habit_log(habit, day).expect("lê a linha")
    }

    #[test]
    fn checkbox_toggle_creates_a_row_with_value_one_and_toggling_again_deletes_it() {
        let env = test_env();
        let today = env.app.today();
        let habit = create(&env, checkbox("Meditar"));
        assert_eq!(
            log_of(&env, habit, today),
            None,
            "nada gravado sem interação"
        );

        let first = toggle_checkbox(&env.app, habit, today).expect("marca");
        assert_eq!(first.state, HabitDayState::Done);
        assert!(first.completed_now);
        assert_eq!(
            log_of(&env, habit, today),
            Some(HabitLog {
                value: Some(1.0),
                ..HabitLog::default()
            })
        );

        let second = toggle_checkbox(&env.app, habit, today).expect("desmarca");
        assert_eq!(second.state, HabitDayState::Pending);
        assert!(!second.completed_now);
        assert_eq!(log_of(&env, habit, today), None, "desmarcar apaga a linha");
    }

    #[test]
    fn unchecking_keeps_the_row_when_it_still_holds_a_note() {
        let env = test_env();
        let today = env.app.today();
        let habit = create(&env, checkbox("Meditar"));
        toggle_checkbox(&env.app, habit, today).expect("marca");
        let log = HabitLog {
            value: Some(1.0),
            note: Some("foi bem".to_string()),
            ..HabitLog::default()
        };
        env.app
            .store()
            .save_habit_log(habit, today, &log, env.app.clock().now())
            .expect("grava a nota");
        toggle_checkbox(&env.app, habit, today).expect("desmarca");
        let kept = log_of(&env, habit, today).expect("a nota continua");
        assert_eq!(kept.value, None);
        assert_eq!(kept.note.as_deref(), Some("foi bem"));
    }

    #[test]
    fn checkbox_toggle_rejects_other_mechanisms() {
        let env = test_env();
        let habit = create(&env, counter("Leitura", None, 20.0));
        let error = toggle_checkbox(&env.app, habit, env.app.today()).expect_err("rejeita");
        assert_eq!(error, AppError::Validation(ValidationError::WrongMechanism));
    }

    #[test]
    fn add_value_accumulates_and_completing_the_goal_is_reported_once() {
        let env = test_env();
        let today = env.app.today();
        let habit = create(&env, counter("Leitura", Some(10.0), 20.0));

        let first = add_value(&env.app, habit, today, 12.0).expect("soma");
        assert_eq!(first.state, HabitDayState::Partial);
        assert!(first.min_reached);
        assert!(!first.completed_now);
        assert_eq!(first.progress_value, 12.0);

        let second = add_value(&env.app, habit, today, 8.0).expect("soma");
        assert_eq!(second.state, HabitDayState::Done);
        assert!(second.completed_now);
        assert_eq!(second.progress_value, 20.0);
        assert_eq!(log_of(&env, habit, today).and_then(|l| l.value), Some(20.0));

        let third = add_value(&env.app, habit, today, 1.0).expect("soma");
        assert!(!third.completed_now, "já estava concluído");
    }

    #[test]
    fn add_value_never_goes_below_zero_and_drops_the_empty_row() {
        let env = test_env();
        let today = env.app.today();
        let habit = create(&env, counter("Leitura", None, 20.0));
        add_value(&env.app, habit, today, 5.0).expect("soma");
        add_value(&env.app, habit, today, -50.0).expect("subtrai");
        assert_eq!(log_of(&env, habit, today), None);
    }

    #[test]
    fn set_value_replaces_and_rejects_negative_or_non_finite() {
        let env = test_env();
        let today = env.app.today();
        let habit = create(&env, counter("Leitura", None, 20.0));
        set_value(&env.app, habit, today, 7.0).expect("define");
        set_value(&env.app, habit, today, 3.0).expect("redefine");
        assert_eq!(log_of(&env, habit, today).and_then(|l| l.value), Some(3.0));
        for bad in [-1.0, f64::NAN, f64::INFINITY] {
            assert_eq!(
                set_value(&env.app, habit, today, bad).expect_err("rejeita"),
                AppError::Validation(ValidationError::InvalidValue)
            );
        }
    }

    #[test]
    fn add_value_rejects_a_checkbox_habit() {
        let env = test_env();
        let habit = create(&env, checkbox("Meditar"));
        let error = add_value(&env.app, habit, env.app.today(), 1.0).expect_err("rejeita");
        assert_eq!(error, AppError::Validation(ValidationError::WrongMechanism));
    }

    #[test]
    fn manual_completion_wins_over_progress_and_undo_returns_to_null() {
        let env = test_env();
        let today = env.app.today();
        let habit = create(&env, counter("Leitura", Some(10.0), 20.0));
        add_value(&env.app, habit, today, 5.0).expect("soma");

        let done = complete_manually(&env.app, habit, today).expect("conclui");
        assert_eq!(done.state, HabitDayState::Done);
        assert!(done.completed_now);
        assert_eq!(done.progress_value, 5.0, "o progresso não muda");
        assert_eq!(
            log_of(&env, habit, today).and_then(|l| l.manual_done),
            Some(true)
        );

        let undone = undo_manual_completion(&env.app, habit, today).expect("desfaz");
        assert_eq!(undone.state, HabitDayState::Partial);
        assert_eq!(log_of(&env, habit, today).and_then(|l| l.manual_done), None);
    }

    #[test]
    fn undoing_manual_completion_deletes_a_row_that_became_blank() {
        let env = test_env();
        let today = env.app.today();
        let habit = create(&env, counter("Leitura", Some(10.0), 20.0));
        complete_manually(&env.app, habit, today).expect("conclui");
        assert!(log_of(&env, habit, today).is_some());
        undo_manual_completion(&env.app, habit, today).expect("desfaz");
        assert_eq!(log_of(&env, habit, today), None);
    }

    #[test]
    fn row_tap_on_a_non_checkbox_habit_cycles_manual_done_true_and_false() {
        let env = test_env();
        let today = env.app.today();
        let habit = create(&env, counter("Leitura", Some(10.0), 20.0));

        let first = toggle_habit(&env.app, habit, today).expect("toca");
        assert_eq!(first.state, HabitDayState::Done);
        assert_eq!(
            log_of(&env, habit, today).and_then(|l| l.manual_done),
            Some(true)
        );

        let second = toggle_habit(&env.app, habit, today).expect("toca");
        assert_eq!(second.state, HabitDayState::Pending);
        assert_eq!(
            log_of(&env, habit, today).and_then(|l| l.manual_done),
            Some(false)
        );
    }

    #[test]
    fn row_tap_on_an_automatically_completed_habit_unchecks_it() {
        let env = test_env();
        let today = env.app.today();
        let habit = create(&env, counter("Leitura", Some(10.0), 20.0));
        add_value(&env.app, habit, today, 20.0).expect("soma");
        let result = toggle_habit(&env.app, habit, today).expect("toca");
        assert_ne!(result.state, HabitDayState::Done);
        assert_eq!(result.state, HabitDayState::Partial);
        assert_eq!(
            log_of(&env, habit, today).and_then(|l| l.manual_done),
            Some(false)
        );
    }

    #[test]
    fn row_tap_on_a_checkbox_habit_is_the_d6_toggle() {
        let env = test_env();
        let today = env.app.today();
        let habit = create(&env, checkbox("Meditar"));
        toggle_habit(&env.app, habit, today).expect("toca");
        assert_eq!(log_of(&env, habit, today).and_then(|l| l.value), Some(1.0));
        toggle_habit(&env.app, habit, today).expect("toca");
        assert_eq!(log_of(&env, habit, today), None);
    }

    #[test]
    fn skip_takes_the_habit_out_of_the_day_and_undo_brings_it_back() {
        let env = test_env();
        let today = env.app.today();
        let habit = create(&env, checkbox("Correr"));
        let skipped = skip_habit(&env.app, habit, today).expect("pula");
        assert_eq!(skipped.state, HabitDayState::Skipped);
        assert_eq!(log_of(&env, habit, today).map(|l| l.skipped), Some(true));
        let back = undo_skip(&env.app, habit, today).expect("desfaz");
        assert_eq!(back.state, HabitDayState::Pending);
        assert_eq!(log_of(&env, habit, today), None, "linha vazia some");
    }

    #[test]
    fn subtasks_toggle_and_auto_complete_when_all_are_marked() {
        let env = test_env();
        let today = env.app.today();
        let habit = create(&env, workout("Upper Body", &["Supino", "Remada", "Rosca"]));
        let subtasks = env.app.store().subtasks(habit).expect("lê");
        assert_eq!(subtasks.len(), 3);

        let first = toggle_subtask(&env.app, subtasks[0].id, today).expect("marca");
        assert_eq!(first.state, HabitDayState::Partial);
        assert_eq!(first.progress_value, 1.0);
        toggle_subtask(&env.app, subtasks[1].id, today).expect("marca");
        let last = toggle_subtask(&env.app, subtasks[2].id, today).expect("marca");
        assert_eq!(last.state, HabitDayState::Done);
        assert!(last.completed_now);
        assert_eq!(
            log_of(&env, habit, today),
            None,
            "a conclusão automática não grava manual_done"
        );

        let undone = toggle_subtask(&env.app, subtasks[2].id, today).expect("desmarca");
        assert_eq!(undone.state, HabitDayState::Partial);
        assert_eq!(undone.progress_value, 2.0);
    }

    #[test]
    fn subtask_toggle_rejects_an_unknown_subtask() {
        let env = test_env();
        let error = toggle_subtask(&env.app, SubtaskId(999), env.app.today()).expect_err("rejeita");
        assert_eq!(error, AppError::not_found(Entity::Subtask, 999));
    }

    #[test]
    fn completing_vibrates_only_when_haptics_is_on() {
        let env = test_env();
        let today = env.app.today();
        let habit = create(&env, checkbox("Meditar"));
        toggle_checkbox(&env.app, habit, today).expect("marca");
        assert_eq!(env.platform.vibrations(), 1);
        toggle_checkbox(&env.app, habit, today).expect("desmarca");
        assert_eq!(env.platform.vibrations(), 1, "desmarcar não vibra");

        update_settings(&env.app, |s| s.haptics = false).expect("desliga");
        toggle_checkbox(&env.app, habit, today).expect("marca");
        assert_eq!(env.platform.vibrations(), 1, "vibração desligada");
    }

    #[test]
    fn past_days_can_be_edited_and_follow_the_minimum_goal_rule() {
        let env = test_env();
        let habit = create(&env, counter("Leitura", Some(10.0), 20.0));
        let day = date(2026, 11, 27);
        let result = add_value(&env.app, habit, day, 10.0).expect("soma");
        assert_eq!(result.state, HabitDayState::Partial);
        assert!(result.min_reached);
    }

    #[test]
    fn water_habit_row_tap_marks_it_manually() {
        let env = test_env();
        let today = env.app.today();
        let habit = create(&env, water_habit());
        let result = toggle_habit(&env.app, habit, today).expect("toca");
        assert_eq!(result.state, HabitDayState::Done);
    }

    #[test]
    fn unknown_habit_is_not_found() {
        let env = test_env();
        let error = toggle_checkbox(&env.app, HabitId(42), env.app.today()).expect_err("rejeita");
        assert_eq!(error, AppError::not_found(Entity::Habit, 42));
    }
}
