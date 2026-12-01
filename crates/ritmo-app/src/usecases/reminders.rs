//! Lembretes: reconstrói os alarmes das próximas 24 horas (domínio decide o
//! que agendar, `Platform` agenda).
//!
//! Toda mudança que altera os lembretes ou o estado do dia chama `refresh`
//! (criar, editar, excluir, pausar, arquivar, check-in, água, refeição,
//! configurações). O app também deve chamar `reschedule` ao abrir e no boot.

use std::collections::{BTreeMap, HashMap};

use ritmo_domain::ids::HabitId;
use ritmo_domain::reminders::{
    AlarmKind, HabitDayStatus, HabitReminders, Reminder, ScheduledAlarm, schedule_alarms,
    show_complete_action,
};
use ritmo_domain::state::{HabitDayState, Mechanism};

use super::checkin::toggle_checkbox;
use super::engine::{RangeData, require_habit};
use super::settings::load_settings;
use super::today::today_habits;
use crate::app::App;
use crate::error::{AppResult, ValidationError};

fn day_status(state: HabitDayState) -> HabitDayStatus {
    match state {
        HabitDayState::Done => HabitDayStatus::Completed,
        HabitDayState::Partial => HabitDayStatus::Partial,
        // Não cumprido só existe em dia passado; aqui só entram hoje e o dia
        // seguinte, então cai no mesmo caso de pendente.
        HabitDayState::Pending | HabitDayState::Missed => HabitDayStatus::Pending,
        HabitDayState::Skipped => HabitDayStatus::Skipped,
        HabitDayState::Unscheduled => HabitDayStatus::NotScheduled,
    }
}

/// Reconstrói os alarmes das próximas 24 horas a partir do banco e os entrega
/// à plataforma, que substitui o conjunto anterior. Devolve a lista agendada.
pub fn reschedule(app: &App) -> AppResult<Vec<ScheduledAlarm>> {
    let now = app.clock().now();
    let today = now.date();
    let tomorrow = today.succ_opt().unwrap_or(today);

    let settings = load_settings(app)?.notifications;
    let data = RangeData::load(app, today, tomorrow)?;

    let mut reminders: HashMap<HabitId, Vec<Reminder>> = HashMap::new();
    for (habit_id, reminder) in app.store().all_reminders()? {
        reminders.entry(habit_id).or_default().push(reminder);
    }

    // Todos os hábitos entram, com ou sem lembrete: o aviso de sequência em
    // risco olha o estado de todos os hábitos do dia.
    let mut days: HashMap<HabitId, BTreeMap<_, _>> = HashMap::new();
    for date in [today, tomorrow] {
        for eval in data.evaluate_day(date, today) {
            days.entry(eval.habit.id)
                .or_default()
                .insert(date, day_status(eval.outcome.state));
        }
    }
    let habits: Vec<HabitReminders> = data
        .habits()
        .iter()
        .map(|habit| HabitReminders {
            habit_id: habit.id,
            reminders: reminders.remove(&habit.id).unwrap_or_default(),
            days: days.remove(&habit.id).unwrap_or_default(),
        })
        .collect();

    let alarms = schedule_alarms(&habits, &settings, now);
    app.platform().schedule_alarms(&alarms)?;
    Ok(alarms)
}

/// Reagenda sem falhar o caso de uso que chamou: a escrita já foi feita e os
/// alarmes são reconstruídos na próxima mudança, ao abrir o app e no boot.
pub(crate) fn refresh(app: &App) {
    // Erro ignorado de propósito, pelo motivo acima.
    let _ = reschedule(app);
}

/// Cancela todos os alarmes (por exemplo, ao apagar todos os dados).
pub fn cancel_all(app: &App) -> AppResult<()> {
    app.platform().cancel_alarms()
}

/// Título do resumo do dia. PROVISÓRIO (lembretes.md, Em aberto 8): o handoff só define o título do
/// lembrete de hábito; usa-se o nome da configuração, sem corpo.
pub const DAILY_SUMMARY_TITLE: &str = "Resumo do dia";

/// Título do aviso de sequência em risco. PROVISÓRIO (lembretes.md, Em aberto 8).
pub const STREAK_RISK_TITLE: &str = "Sequência em risco";

/// O que a notificação de um alarme mostra. A decisão de **exibir** já foi tomada ao agendar
/// (`schedule_alarms` aplica ativo, `only_if_pending`, dia e não perturbe); isto só preenche o texto
/// e diz se a notificação leva a ação "Concluir".
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AlarmContent {
    /// Nome do hábito (lembrete), ou o título fixo do aviso global.
    pub title: String,
    /// Ação "Concluir": só em hábito checkbox programado hoje e sem bloqueio por dependência
    /// (`show_complete_action`, lembretes.md Em aberto 7).
    pub complete_action: bool,
}

/// Conteúdo da notificação de um alarme que disparou, lido do banco no momento do disparo (com o app
/// fechado, quem chama é o receptor Android por JNI). `None` = não há o que exibir: o alarme é de um
/// hábito que já não existe, ou um lembrete sem hábito.
pub fn alarm_content(
    app: &App,
    kind: AlarmKind,
    habit_id: Option<HabitId>,
) -> AppResult<Option<AlarmContent>> {
    match kind {
        AlarmKind::DailySummary => Ok(Some(AlarmContent {
            title: DAILY_SUMMARY_TITLE.to_string(),
            complete_action: false,
        })),
        AlarmKind::StreakRisk => Ok(Some(AlarmContent {
            title: STREAK_RISK_TITLE.to_string(),
            complete_action: false,
        })),
        AlarmKind::HabitReminder => {
            let Some(habit_id) = habit_id else {
                return Ok(None);
            };
            let Some(habit) = app.store().habit(habit_id)? else {
                return Ok(None);
            };
            let complete_action = today_habits(app, app.today())?
                .iter()
                .find(|row| row.id == habit_id)
                .is_some_and(|row| {
                    show_complete_action(habit.tracking, row.blocked_by_id.is_some())
                });
            Ok(Some(AlarmContent {
                title: habit.name,
                complete_action,
            }))
        }
    }
}

/// Ação "Concluir" da notificação: faz a mesma conclusão do check do app, no dia local atual
/// (`habit_log.value = 1`, decisão D6), e reagenda os alarmes (como todo check-in). Não desfaz:
/// tocar em "Concluir" com o hábito já marcado não muda nada. `Ok(true)` = marcou agora;
/// `Ok(false)` = já estava marcado. Hábito que não é checkbox: `WrongMechanism`.
pub fn complete_from_notification(app: &App, habit_id: HabitId) -> AppResult<bool> {
    let habit = require_habit(app, habit_id)?;
    if Mechanism::of(&habit) != Mechanism::Checkbox {
        return Err(ValidationError::WrongMechanism.into());
    }
    let today = app.today();
    let checked = app
        .store()
        .habit_log(habit_id, today)?
        .and_then(|log| log.value)
        .is_some_and(|value| value >= 1.0);
    if checked {
        return Ok(false);
    }
    toggle_checkbox(app, habit_id, today)?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use chrono::TimeDelta;
    use ritmo_domain::reminders::{AlarmKind, ReminderSchedule};

    use super::*;
    use crate::ports::habits::ReminderDraft;
    use crate::testing::{TestEnv, at, checkbox, counter, test_env, time};
    use crate::usecases::checkin::toggle_checkbox;
    use crate::usecases::habits::{create_habit, pause_habit};
    use crate::usecases::settings::update_settings;

    fn with_reminder(env: &TestEnv, only_if_pending: bool) -> HabitId {
        let mut write = checkbox("Ler");
        write.reminders.push(ReminderDraft {
            schedule: ReminderSchedule::At(time(18, 0)),
            only_if_pending,
            enabled: true,
        });
        create_habit(&env.app, write).expect("cria")
    }

    fn habit_alarms(env: &TestEnv, habit_id: HabitId) -> Vec<ScheduledAlarm> {
        env.platform
            .alarms()
            .into_iter()
            .filter(|a| a.kind == AlarmKind::HabitReminder && a.habit_id == Some(habit_id))
            .collect()
    }

    #[test]
    fn schedules_the_reminder_inside_the_next_24_hours() {
        let env = test_env(); // 2026-11-30 10:00
        let id = with_reminder(&env, false);
        let alarms = habit_alarms(&env, id);
        // Às 10:00, o alcance vai até amanhã 10:00: só o 18:00 de hoje entra.
        assert_eq!(alarms.len(), 1);
        assert_eq!(alarms[0].at, at(env.app.today(), 18, 0));
    }

    #[test]
    fn alarms_are_rebuilt_by_each_change() {
        let env = test_env();
        let id = with_reminder(&env, false);
        assert_eq!(habit_alarms(&env, id).len(), 1);
        pause_habit(&env.app, id).expect("pausa");
        assert!(habit_alarms(&env, id).is_empty(), "pausado não lembra");
    }

    #[test]
    fn only_if_pending_reminder_is_dropped_once_the_habit_is_done() {
        let env = test_env();
        let id = with_reminder(&env, true);
        assert_eq!(habit_alarms(&env, id).len(), 1);
        toggle_checkbox(&env.app, id, env.app.today()).expect("marca");
        assert!(habit_alarms(&env, id).is_empty());
        toggle_checkbox(&env.app, id, env.app.today()).expect("desmarca");
        assert_eq!(habit_alarms(&env, id).len(), 1, "volta ao desmarcar");
    }

    #[test]
    fn reminder_that_always_fires_survives_completion() {
        let env = test_env();
        let id = with_reminder(&env, false);
        toggle_checkbox(&env.app, id, env.app.today()).expect("marca");
        assert_eq!(habit_alarms(&env, id).len(), 1);
    }

    #[test]
    fn global_alerts_follow_the_notification_settings() {
        let env = test_env();
        create_habit(&env.app, checkbox("Ler")).expect("cria");
        let kinds = |env: &TestEnv| -> Vec<AlarmKind> {
            env.platform.alarms().iter().map(|a| a.kind).collect()
        };
        // 10:00: sequência em risco 20:00 e resumo 21:00 de hoje (o dnd 22-07
        // não cobre as duas).
        assert!(kinds(&env).contains(&AlarmKind::StreakRisk));
        assert!(kinds(&env).contains(&AlarmKind::DailySummary));

        update_settings(&env.app, |s| {
            s.notifications.streak_risk.enabled = false;
            s.notifications.daily_summary.enabled = false;
        })
        .expect("grava");
        assert!(kinds(&env).is_empty(), "avisos desligados");
    }

    #[test]
    fn habit_reminders_are_off_when_the_general_switch_is_off() {
        let env = test_env();
        let id = with_reminder(&env, false);
        update_settings(&env.app, |s| s.notifications.reminders_enabled = false).expect("grava");
        assert!(habit_alarms(&env, id).is_empty());
    }

    #[test]
    fn reschedule_after_the_time_passes_drops_the_past_alarm() {
        let env = test_env();
        let id = with_reminder(&env, false);
        env.clock.advance(TimeDelta::hours(9)); // 19:00
        reschedule(&env.app).expect("reagenda");
        let alarms = habit_alarms(&env, id);
        // 18:00 de hoje passou; 18:00 de amanhã está a 23h: entra.
        assert_eq!(alarms.len(), 1);
        assert_eq!(
            alarms[0].at.date(),
            env.app.today().succ_opt().expect("amanhã")
        );
    }

    #[test]
    fn cancel_all_clears_the_platform() {
        let env = test_env();
        with_reminder(&env, false);
        cancel_all(&env.app).expect("cancela");
        assert!(env.platform.alarms().is_empty());
        assert_eq!(env.platform.cancel_calls(), 1);
    }

    // Conteúdo da notificação e ação "Concluir".

    fn content(env: &TestEnv, id: HabitId) -> Option<AlarmContent> {
        alarm_content(&env.app, AlarmKind::HabitReminder, Some(id)).expect("lê")
    }

    #[test]
    fn reminder_content_carries_the_habit_name_and_the_complete_action_on_a_checkbox() {
        let env = test_env();
        let id = with_reminder(&env, false);
        assert_eq!(
            content(&env, id),
            Some(AlarmContent {
                title: "Ler".to_string(),
                complete_action: true
            })
        );
    }

    #[test]
    fn reminder_content_has_no_complete_action_outside_the_checkbox() {
        let env = test_env();
        let id = create_habit(&env.app, counter("Páginas", None, 20.0)).expect("cria");
        let content = content(&env, id).expect("tem conteúdo");
        assert_eq!(content.title, "Páginas");
        assert!(!content.complete_action);
    }

    #[test]
    fn reminder_content_drops_the_complete_action_while_a_dependency_blocks_the_habit() {
        let env = test_env();
        let first = create_habit(&env.app, checkbox("Almoço")).expect("cria");
        let mut second = checkbox("Escovar os dentes");
        second.dependencies.push(first);
        let second = create_habit(&env.app, second).expect("cria");
        assert!(!content(&env, second).expect("conteúdo").complete_action);

        toggle_checkbox(&env.app, first, env.app.today()).expect("marca a dependência");
        assert!(content(&env, second).expect("conteúdo").complete_action);
    }

    #[test]
    fn reminder_content_is_none_for_a_habit_that_no_longer_exists() {
        let env = test_env();
        assert_eq!(content(&env, HabitId(999)), None);
        assert_eq!(
            alarm_content(&env.app, AlarmKind::HabitReminder, None).expect("lê"),
            None
        );
    }

    #[test]
    fn global_alerts_have_fixed_titles_and_no_complete_action() {
        let env = test_env();
        let summary = alarm_content(&env.app, AlarmKind::DailySummary, None).expect("lê");
        let streak = alarm_content(&env.app, AlarmKind::StreakRisk, None).expect("lê");
        assert_eq!(
            summary,
            Some(AlarmContent {
                title: DAILY_SUMMARY_TITLE.to_string(),
                complete_action: false
            })
        );
        assert_eq!(
            streak,
            Some(AlarmContent {
                title: STREAK_RISK_TITLE.to_string(),
                complete_action: false
            })
        );
    }

    #[test]
    fn complete_from_notification_checks_the_habit_today_and_reschedules() {
        let env = test_env();
        let id = with_reminder(&env, true);
        assert_eq!(habit_alarms(&env, id).len(), 1);
        let calls = env.platform.schedule_calls();

        assert_eq!(complete_from_notification(&env.app, id), Ok(true));

        let log = env
            .app
            .store()
            .habit_log(id, env.app.today())
            .expect("lê")
            .expect("tem registro");
        assert_eq!(log.value, Some(1.0));
        assert!(env.platform.schedule_calls() > calls, "reagendou");
        assert!(habit_alarms(&env, id).is_empty(), "only_if_pending cai");
    }

    #[test]
    fn complete_from_notification_never_unchecks() {
        let env = test_env();
        let id = with_reminder(&env, false);
        assert_eq!(complete_from_notification(&env.app, id), Ok(true));
        assert_eq!(complete_from_notification(&env.app, id), Ok(false));
        let log = env
            .app
            .store()
            .habit_log(id, env.app.today())
            .expect("lê")
            .expect("continua marcado");
        assert_eq!(log.value, Some(1.0));
    }

    #[test]
    fn complete_from_notification_refuses_other_mechanisms_and_missing_habits() {
        let env = test_env();
        let counter_id = create_habit(&env.app, counter("Páginas", None, 20.0)).expect("cria");
        assert_eq!(
            complete_from_notification(&env.app, counter_id),
            Err(ValidationError::WrongMechanism.into())
        );
        assert!(matches!(
            complete_from_notification(&env.app, HabitId(999)),
            Err(crate::error::AppError::NotFound { .. })
        ));
    }
}
