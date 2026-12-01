//! Lembretes locais (§6.9, decisão D7): o que agendar e o que exibir no disparo.
//! Regras em docs/dominio/lembretes.md. Recebe dados prontos e não sabe de
//! Android: o `AlarmManager` agenda a lista daqui (já filtrada pelas funções
//! `should_display_*`, reaplicadas a cada mudança) e o receptor só exibe.

use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};

use chrono::{NaiveDate, NaiveDateTime, NaiveTime, TimeDelta, Timelike};
use thiserror::Error;

use crate::habit::Tracking;
use crate::ids::{HabitId, ReminderId};

/// Alcance do agendamento a partir de "agora".
pub const HORIZON_HOURS: i64 = 24;

const fn hm(hour: u32, minute: u32) -> NaiveTime {
    match NaiveTime::from_hms_opt(hour, minute, 0) {
        Some(time) => time,
        None => panic!("hora inválida"),
    }
}

fn minutes_of_day(time: NaiveTime) -> u32 {
    time.hour() * 60 + time.minute()
}

/// Lê "HH:MM".
pub fn parse_hhmm(value: &str) -> Option<NaiveTime> {
    let (hour, minute) = value.trim().split_once(':')?;
    if hour.len() != 2 || minute.len() != 2 {
        return None;
    }
    NaiveTime::from_hms_opt(hour.parse().ok()?, minute.parse().ok()?, 0)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum ReminderError {
    #[error("o intervalo deve ser de pelo menos 1 minuto")]
    ZeroInterval,
    #[error("o fim da janela não pode ser antes do início")]
    InvertedWindow,
}

/// Quando um lembrete dispara.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReminderSchedule {
    /// Horário único (`reminder.time`).
    At(NaiveTime),
    /// A cada `minutes` dentro da janela, do início ao fim inclusive (PROVISÓRIO:
    /// o primeiro disparo é `window_start`; `time` é ignorado nessa linha).
    Interval {
        minutes: u32,
        window_start: NaiveTime,
        window_end: NaiveTime,
    },
}

impl ReminderSchedule {
    /// Validação do formulário: intervalo positivo e janela dentro do mesmo dia.
    pub fn validate(&self) -> Result<(), ReminderError> {
        match *self {
            ReminderSchedule::At(_) => Ok(()),
            ReminderSchedule::Interval {
                minutes,
                window_start,
                window_end,
            } => {
                if minutes == 0 {
                    Err(ReminderError::ZeroInterval)
                } else if window_end < window_start {
                    Err(ReminderError::InvertedWindow)
                } else {
                    Ok(())
                }
            }
        }
    }

    /// Horários de disparo num dia, em ordem. Agenda inválida não dispara.
    pub fn firing_times(&self) -> Vec<NaiveTime> {
        match *self {
            ReminderSchedule::At(time) => vec![time],
            ReminderSchedule::Interval {
                minutes,
                window_start,
                window_end,
            } => {
                if self.validate().is_err() {
                    return Vec::new();
                }
                let end = minutes_of_day(window_end);
                let mut times = Vec::new();
                let mut at = minutes_of_day(window_start);
                while at <= end {
                    if let Some(time) = NaiveTime::from_hms_opt(at / 60, at % 60, 0) {
                        times.push(time);
                    }
                    at = at.saturating_add(minutes);
                }
                times
            }
        }
    }

    /// O disparo em `time` cabe na agenda? Horário único: sempre (o alarme foi
    /// agendado para ele; tolera atraso do sistema). Intervalo: dentro da janela,
    /// com precisão de minuto.
    fn allows(&self, time: NaiveTime) -> bool {
        match *self {
            ReminderSchedule::At(_) => true,
            ReminderSchedule::Interval {
                window_start,
                window_end,
                ..
            } => {
                let now = minutes_of_day(time);
                now >= minutes_of_day(window_start) && now <= minutes_of_day(window_end)
            }
        }
    }
}

/// Uma linha de `reminder` de um hábito.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Reminder {
    pub id: ReminderId,
    pub schedule: ReminderSchedule,
    pub only_if_pending: bool,
    pub enabled: bool,
}

/// Situação do hábito num dia, do ponto de vista do lembrete.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HabitDayStatus {
    /// Não programado: fora do período, pausado, arquivado ou dia sem recorrência.
    NotScheduled,
    Pending,
    Partial,
    Completed,
    Skipped,
}

impl HabitDayStatus {
    /// "Ainda pendente" de `only_if_pending` e da sequência em risco: não
    /// concluído, ou seja, pendente ou parcial (PROVISÓRIO).
    pub fn needs_attention(self) -> bool {
        match self {
            HabitDayStatus::Pending | HabitDayStatus::Partial => true,
            HabitDayStatus::NotScheduled | HabitDayStatus::Completed | HabitDayStatus::Skipped => {
                false
            }
        }
    }

    /// Dia em que o hábito pode lembrar: programado e não pulado (PROVISÓRIO).
    pub fn is_reminder_day(self) -> bool {
        match self {
            HabitDayStatus::Pending | HabitDayStatus::Partial | HabitDayStatus::Completed => true,
            HabitDayStatus::NotScheduled | HabitDayStatus::Skipped => false,
        }
    }
}

/// Aviso global com horário (`notify.daily_summary`, `notify.streak_risk`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TimedAlert {
    pub enabled: bool,
    pub time: NaiveTime,
}

/// Não perturbe (`notify.dnd`). Início inclusivo, fim exclusivo (PROVISÓRIO).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DndWindow {
    pub enabled: bool,
    pub start: NaiveTime,
    pub end: NaiveTime,
}

impl DndWindow {
    /// Lê `'HH:MM-HH:MM'`.
    pub fn parse(value: &str, enabled: bool) -> Option<Self> {
        let (start, end) = value.split_once('-')?;
        Some(DndWindow {
            enabled,
            start: parse_hhmm(start)?,
            end: parse_hhmm(end)?,
        })
    }

    /// `time` está na janela? Cruza a meia-noite quando `start > end`.
    /// Desligado, ou com `start == end`, não suprime nada.
    pub fn contains(&self, time: NaiveTime) -> bool {
        if !self.enabled {
            return false;
        }
        match self.start.cmp(&self.end) {
            Ordering::Less => self.start <= time && time < self.end,
            Ordering::Greater => time >= self.start || time < self.end,
            Ordering::Equal => false,
        }
    }
}

/// Configurações globais de notificação (`notify.*`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NotificationSettings {
    /// `notify.reminders`: liga e desliga os lembretes por hábito.
    pub reminders_enabled: bool,
    pub daily_summary: TimedAlert,
    pub streak_risk: TimedAlert,
    pub dnd: DndWindow,
}

impl Default for NotificationSettings {
    /// Padrões do banco: lembretes ligados, resumo 21:00, sequência em risco
    /// 20:00, não perturbe 22:00-07:00, todos ligados.
    fn default() -> Self {
        NotificationSettings {
            reminders_enabled: true,
            daily_summary: TimedAlert {
                enabled: true,
                time: hm(21, 0),
            },
            streak_risk: TimedAlert {
                enabled: true,
                time: hm(20, 0),
            },
            dnd: DndWindow {
                enabled: true,
                start: hm(22, 0),
                end: hm(7, 0),
            },
        }
    }
}

/// Decisão no disparo: a notificação de um lembrete de hábito aparece?
/// `status` é a situação do hábito no dia do disparo e `at` a hora do disparo.
pub fn should_display_habit_reminder(
    reminder: &Reminder,
    status: HabitDayStatus,
    settings: &NotificationSettings,
    at: NaiveTime,
) -> bool {
    reminder.enabled
        && settings.reminders_enabled
        && status.is_reminder_day()
        && (!reminder.only_if_pending || status.needs_attention())
        && reminder.schedule.allows(at)
        && !settings.dnd.contains(at)
}

/// Decisão no disparo do resumo do dia.
pub fn should_display_daily_summary(settings: &NotificationSettings, at: NaiveTime) -> bool {
    settings.daily_summary.enabled && !settings.dnd.contains(at)
}

/// Decisão no disparo da sequência em risco. `day_statuses` traz a situação de
/// cada hábito do dia; exige ao menos um pendente ou parcial, sem exigir
/// sequência maior que zero (PROVISÓRIO).
pub fn should_display_streak_risk(
    day_statuses: &[HabitDayStatus],
    settings: &NotificationSettings,
    at: NaiveTime,
) -> bool {
    settings.streak_risk.enabled
        && !settings.dnd.contains(at)
        && day_statuses.iter().any(|s| s.needs_attention())
}

/// A notificação do hábito leva a ação "Concluir"? Só no checkbox, e não quando
/// o hábito está bloqueado por dependência (PROVISÓRIO).
pub fn show_complete_action(tracking: Tracking, blocked: bool) -> bool {
    match tracking {
        Tracking::Checkbox => !blocked,
        Tracking::Subtasks | Tracking::Counter | Tracking::Duration | Tracking::Quantity => false,
    }
}

/// Próximo horário de lembrete de um hábito no dia, estritamente depois de
/// `after`: o primeiro disparo que o app de fato exibiria (mesmas decisões de
/// `should_display_habit_reminder`). `None` sem lembrete, ou sem disparo que
/// sobre no dia. Usado pela caixa "Próximo lembrete" da tela de Hidratação.
pub fn next_habit_reminder_after(
    reminders: &[Reminder],
    status: HabitDayStatus,
    settings: &NotificationSettings,
    after: NaiveTime,
) -> Option<NaiveTime> {
    reminders
        .iter()
        .flat_map(|reminder| {
            reminder
                .schedule
                .firing_times()
                .into_iter()
                .filter(move |time| {
                    *time > after
                        && should_display_habit_reminder(reminder, status, settings, *time)
                })
        })
        .min()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum AlarmKind {
    HabitReminder,
    DailySummary,
    StreakRisk,
}

/// Um disparo a agendar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ScheduledAlarm {
    pub at: NaiveDateTime,
    pub kind: AlarmKind,
    /// Presente só em `HabitReminder`.
    pub habit_id: Option<HabitId>,
}

/// Lembretes de um hábito e a situação dele em cada dia do alcance.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HabitReminders {
    pub habit_id: HabitId,
    pub reminders: Vec<Reminder>,
    /// Situação por data. Hoje traz o estado real; dias futuros programados
    /// entram como `Pending`. Data ausente vale `NotScheduled`.
    pub days: BTreeMap<NaiveDate, HabitDayStatus>,
}

impl HabitReminders {
    fn status_on(&self, date: NaiveDate) -> HabitDayStatus {
        self.days
            .get(&date)
            .copied()
            .unwrap_or(HabitDayStatus::NotScheduled)
    }
}

/// Disparos a agendar nas próximas 24 horas (`now` exclusive, `now + 24h`
/// inclusive), em ordem. Aplica as mesmas decisões do disparo: lembrete
/// desligado, chave geral, dia não programado ou pulado, `only_if_pending`
/// e não perturbe (suprimido é descartado, não adiado). Como o disparo decide
/// de novo com o estado do momento, quem agenda deve reconstruir a lista quando
/// o progresso do dia mudar.
pub fn schedule_alarms(
    habits: &[HabitReminders],
    settings: &NotificationSettings,
    now: NaiveDateTime,
) -> Vec<ScheduledAlarm> {
    let Some(end) = now.checked_add_signed(TimeDelta::hours(HORIZON_HOURS)) else {
        return Vec::new();
    };
    let in_range = |at: NaiveDateTime| at > now && at <= end;

    let mut alarms: BTreeSet<ScheduledAlarm> = BTreeSet::new();
    let mut date = now.date();
    while date <= end.date() {
        for habit in habits {
            let status = habit.status_on(date);
            for reminder in &habit.reminders {
                for time in reminder.schedule.firing_times() {
                    let at = date.and_time(time);
                    if in_range(at)
                        && should_display_habit_reminder(reminder, status, settings, time)
                    {
                        alarms.insert(ScheduledAlarm {
                            at,
                            kind: AlarmKind::HabitReminder,
                            habit_id: Some(habit.habit_id),
                        });
                    }
                }
            }
        }

        let day_statuses: Vec<HabitDayStatus> = habits.iter().map(|h| h.status_on(date)).collect();

        let summary_time = settings.daily_summary.time;
        let summary_at = date.and_time(summary_time);
        if in_range(summary_at) && should_display_daily_summary(settings, summary_time) {
            alarms.insert(ScheduledAlarm {
                at: summary_at,
                kind: AlarmKind::DailySummary,
                habit_id: None,
            });
        }

        let risk_time = settings.streak_risk.time;
        let risk_at = date.and_time(risk_time);
        if in_range(risk_at) && should_display_streak_risk(&day_statuses, settings, risk_time) {
            alarms.insert(ScheduledAlarm {
                at: risk_at,
                kind: AlarmKind::StreakRisk,
                habit_id: None,
            });
        }

        match date.succ_opt() {
            Some(next) => date = next,
            None => break,
        }
    }
    alarms.into_iter().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(y: i32, m: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, day).unwrap()
    }

    fn t(h: u32, m: u32) -> NaiveTime {
        NaiveTime::from_hms_opt(h, m, 0).unwrap()
    }

    fn today() -> NaiveDate {
        d(2026, 11, 30)
    }

    fn tomorrow() -> NaiveDate {
        d(2026, 12, 1)
    }

    fn at(date: NaiveDate, h: u32, m: u32) -> NaiveDateTime {
        date.and_time(t(h, m))
    }

    /// Seed: 16:40 de 2026-11-30.
    fn now() -> NaiveDateTime {
        at(today(), 16, 40)
    }

    fn dnd(start: (u32, u32), end: (u32, u32), enabled: bool) -> DndWindow {
        DndWindow {
            enabled,
            start: t(start.0, start.1),
            end: t(end.0, end.1),
        }
    }

    fn settings() -> NotificationSettings {
        NotificationSettings::default()
    }

    fn at_reminder(enabled: bool, only_if_pending: bool) -> Reminder {
        Reminder {
            id: ReminderId(1),
            schedule: ReminderSchedule::At(t(18, 0)),
            only_if_pending,
            enabled,
        }
    }

    fn water_reminder() -> Reminder {
        Reminder {
            id: ReminderId(2),
            schedule: ReminderSchedule::Interval {
                minutes: 120,
                window_start: t(9, 0),
                window_end: t(21, 0),
            },
            only_if_pending: true,
            enabled: true,
        }
    }

    fn show(
        reminder: &Reminder,
        status: HabitDayStatus,
        settings: &NotificationSettings,
        time: NaiveTime,
    ) -> bool {
        should_display_habit_reminder(reminder, status, settings, time)
    }

    // Casos 1 a 11: função de decisão do lembrete de hábito.

    #[test]
    fn shows_completed_habit_when_only_if_pending_is_off() {
        let r = at_reminder(true, false);
        assert!(show(&r, HabitDayStatus::Completed, &settings(), t(18, 0)));
    }

    #[test]
    fn hides_completed_habit_when_only_if_pending_is_on() {
        let r = at_reminder(true, true);
        assert!(!show(&r, HabitDayStatus::Completed, &settings(), t(18, 0)));
    }

    #[test]
    fn shows_pending_habit_when_only_if_pending_is_on() {
        let r = at_reminder(true, true);
        assert!(show(&r, HabitDayStatus::Pending, &settings(), t(18, 0)));
    }

    #[test]
    fn partial_habit_still_counts_as_pending_for_only_if_pending() {
        let r = at_reminder(true, true);
        assert!(show(&r, HabitDayStatus::Partial, &settings(), t(18, 0)));
    }

    #[test]
    fn hides_disabled_reminder() {
        let r = at_reminder(false, false);
        assert!(!show(&r, HabitDayStatus::Pending, &settings(), t(18, 0)));
    }

    #[test]
    fn hides_every_habit_reminder_when_notify_reminders_is_off() {
        let r = at_reminder(true, false);
        let mut s = settings();
        s.reminders_enabled = false;
        assert!(!show(&r, HabitDayStatus::Pending, &s, t(18, 0)));
    }

    #[test]
    fn hides_reminder_at_22_30_inside_the_night_do_not_disturb() {
        let r = at_reminder(true, false);
        assert!(!show(&r, HabitDayStatus::Pending, &settings(), t(22, 30)));
    }

    #[test]
    fn hides_reminder_at_03_00_after_midnight_inside_do_not_disturb() {
        let r = at_reminder(true, false);
        assert!(!show(&r, HabitDayStatus::Pending, &settings(), t(3, 0)));
    }

    #[test]
    fn shows_reminder_at_07_30_after_do_not_disturb_ended() {
        let r = at_reminder(true, false);
        assert!(show(&r, HabitDayStatus::Pending, &settings(), t(7, 30)));
    }

    #[test]
    fn same_day_do_not_disturb_window_hides_13_30() {
        let r = at_reminder(true, false);
        let mut s = settings();
        s.dnd = dnd((13, 0), (14, 0), true);
        assert!(!show(&r, HabitDayStatus::Pending, &s, t(13, 30)));
        assert!(show(&r, HabitDayStatus::Pending, &s, t(14, 30)));
    }

    #[test]
    fn shows_reminder_at_21_00_before_do_not_disturb_starts() {
        let r = at_reminder(true, false);
        assert!(show(&r, HabitDayStatus::Pending, &settings(), t(21, 0)));
    }

    #[test]
    fn do_not_disturb_start_is_inclusive_and_end_is_exclusive() {
        let window = dnd((22, 0), (7, 0), true);
        assert!(window.contains(t(22, 0)));
        assert!(!window.contains(t(7, 0)));
        assert!(window.contains(t(6, 59)));
        assert!(!window.contains(t(21, 59)));
    }

    #[test]
    fn disabled_or_empty_do_not_disturb_suppresses_nothing() {
        assert!(!dnd((22, 0), (7, 0), false).contains(t(23, 0)));
        assert!(!dnd((22, 0), (22, 0), true).contains(t(22, 0)));
    }

    #[test]
    fn skipped_or_unscheduled_day_never_reminds() {
        let r = at_reminder(true, false);
        assert!(!show(&r, HabitDayStatus::Skipped, &settings(), t(18, 0)));
        assert!(!show(
            &r,
            HabitDayStatus::NotScheduled,
            &settings(),
            t(18, 0)
        ));
    }

    // Casos 12 a 18: notificações globais.

    #[test]
    fn streak_risk_shows_at_20_00_with_two_pending_habits() {
        let statuses = [
            HabitDayStatus::Pending,
            HabitDayStatus::Pending,
            HabitDayStatus::Completed,
        ];
        assert!(should_display_streak_risk(&statuses, &settings(), t(20, 0)));
    }

    #[test]
    fn streak_risk_hidden_when_nothing_is_pending() {
        let statuses = [
            HabitDayStatus::Completed,
            HabitDayStatus::Skipped,
            HabitDayStatus::NotScheduled,
        ];
        assert!(!should_display_streak_risk(
            &statuses,
            &settings(),
            t(20, 0)
        ));
        assert!(!should_display_streak_risk(&[], &settings(), t(20, 0)));
    }

    #[test]
    fn streak_risk_at_22_30_is_suppressed_by_do_not_disturb() {
        let statuses = [HabitDayStatus::Pending, HabitDayStatus::Pending];
        assert!(!should_display_streak_risk(
            &statuses,
            &settings(),
            t(22, 30)
        ));
    }

    #[test]
    fn daily_summary_at_21_00_shows_outside_do_not_disturb() {
        assert!(should_display_daily_summary(&settings(), t(21, 0)));
    }

    #[test]
    fn daily_summary_hidden_when_its_toggle_is_off() {
        let mut s = settings();
        s.daily_summary.enabled = false;
        assert!(!should_display_daily_summary(&s, t(21, 0)));
    }

    #[test]
    fn streak_risk_hidden_when_its_toggle_is_off() {
        let mut s = settings();
        s.streak_risk.enabled = false;
        let statuses = [HabitDayStatus::Pending, HabitDayStatus::Pending];
        assert!(!should_display_streak_risk(&statuses, &s, t(20, 0)));
    }

    #[test]
    fn streak_risk_at_22_30_shows_when_do_not_disturb_is_off() {
        let mut s = settings();
        s.dnd.enabled = false;
        let statuses = [HabitDayStatus::Pending, HabitDayStatus::Pending];
        assert!(should_display_streak_risk(&statuses, &s, t(22, 30)));
    }

    #[test]
    fn streak_risk_counts_partial_habits_as_pending() {
        assert!(should_display_streak_risk(
            &[HabitDayStatus::Partial],
            &settings(),
            t(20, 0)
        ));
    }

    // Casos 19 a 23: lembrete por intervalo (120 min, 09:00 a 21:00).

    fn lenient() -> NotificationSettings {
        let mut s = settings();
        s.dnd.enabled = false;
        s
    }

    #[test]
    fn interval_reminder_hidden_before_the_window() {
        assert!(!show(
            &water_reminder(),
            HabitDayStatus::Pending,
            &lenient(),
            t(8, 0)
        ));
    }

    #[test]
    fn interval_reminder_shown_inside_the_window() {
        assert!(show(
            &water_reminder(),
            HabitDayStatus::Pending,
            &lenient(),
            t(15, 0)
        ));
    }

    #[test]
    fn interval_reminder_hidden_after_the_window() {
        assert!(!show(
            &water_reminder(),
            HabitDayStatus::Pending,
            &lenient(),
            t(22, 0)
        ));
    }

    #[test]
    fn disabled_interval_reminder_is_hidden_inside_the_window() {
        let mut r = water_reminder();
        r.enabled = false;
        assert!(!show(&r, HabitDayStatus::Pending, &lenient(), t(15, 0)));
    }

    #[test]
    fn interval_reminder_with_only_if_pending_hidden_when_water_goal_is_done() {
        assert!(!show(
            &water_reminder(),
            HabitDayStatus::Completed,
            &lenient(),
            t(15, 0)
        ));
    }

    #[test]
    fn interval_reminder_with_partial_water_still_reminds() {
        assert!(show(
            &water_reminder(),
            HabitDayStatus::Partial,
            &lenient(),
            t(15, 0)
        ));
    }

    #[test]
    fn window_end_is_inclusive_so_21_00_shows() {
        assert!(show(
            &water_reminder(),
            HabitDayStatus::Pending,
            &lenient(),
            t(21, 0)
        ));
    }

    #[test]
    fn interval_firing_times_start_at_window_start_and_include_the_end() {
        let times = water_reminder().schedule.firing_times();
        let expected: Vec<NaiveTime> = [9, 11, 13, 15, 17, 19, 21]
            .iter()
            .map(|&h| t(h, 0))
            .collect();
        assert_eq!(times, expected);
    }

    #[test]
    fn interval_that_does_not_land_on_the_end_stops_before_it() {
        let schedule = ReminderSchedule::Interval {
            minutes: 90,
            window_start: t(9, 0),
            window_end: t(12, 0),
        };
        assert_eq!(schedule.firing_times(), vec![t(9, 0), t(10, 30), t(12, 0)]);
        let schedule = ReminderSchedule::Interval {
            minutes: 100,
            window_start: t(9, 0),
            window_end: t(12, 0),
        };
        assert_eq!(schedule.firing_times(), vec![t(9, 0), t(10, 40)]);
    }

    #[test]
    fn single_time_reminder_fires_once() {
        assert_eq!(
            ReminderSchedule::At(t(18, 30)).firing_times(),
            vec![t(18, 30)]
        );
    }

    #[test]
    fn invalid_interval_schedules_are_rejected_and_never_fire() {
        let zero = ReminderSchedule::Interval {
            minutes: 0,
            window_start: t(9, 0),
            window_end: t(21, 0),
        };
        let inverted = ReminderSchedule::Interval {
            minutes: 60,
            window_start: t(21, 0),
            window_end: t(9, 0),
        };
        assert_eq!(zero.validate(), Err(ReminderError::ZeroInterval));
        assert_eq!(inverted.validate(), Err(ReminderError::InvertedWindow));
        assert!(zero.firing_times().is_empty());
        assert!(inverted.firing_times().is_empty());
        assert_eq!(ReminderSchedule::At(t(8, 0)).validate(), Ok(()));
        assert_eq!(water_reminder().schedule.validate(), Ok(()));
    }

    #[test]
    fn huge_interval_fires_only_at_the_window_start() {
        let schedule = ReminderSchedule::Interval {
            minutes: u32::MAX,
            window_start: t(9, 0),
            window_end: t(21, 0),
        };
        assert_eq!(schedule.firing_times(), vec![t(9, 0)]);
    }

    // Casos 24 e 25: conteúdo.

    #[test]
    fn complete_action_only_for_checkbox_habits() {
        assert!(show_complete_action(Tracking::Checkbox, false));
        for tracking in [
            Tracking::Subtasks,
            Tracking::Counter,
            Tracking::Duration,
            Tracking::Quantity,
        ] {
            assert!(!show_complete_action(tracking, false), "{tracking:?}");
        }
    }

    #[test]
    fn complete_action_is_hidden_on_a_blocked_checkbox_habit() {
        assert!(!show_complete_action(Tracking::Checkbox, true));
    }

    // Agendamento.

    fn habit_reminders(
        id: i64,
        reminders: Vec<Reminder>,
        days: &[(NaiveDate, HabitDayStatus)],
    ) -> HabitReminders {
        HabitReminders {
            habit_id: HabitId(id),
            reminders,
            days: days.iter().copied().collect(),
        }
    }

    fn alarm(
        date: NaiveDate,
        h: u32,
        m: u32,
        kind: AlarmKind,
        habit: Option<i64>,
    ) -> ScheduledAlarm {
        ScheduledAlarm {
            at: at(date, h, m),
            kind,
            habit_id: habit.map(HabitId),
        }
    }

    #[test]
    fn seed_water_reminder_schedules_17_19_21_today_and_09_to_15_tomorrow() {
        let water = habit_reminders(
            9,
            vec![water_reminder()],
            &[
                (today(), HabitDayStatus::Partial),
                (tomorrow(), HabitDayStatus::Pending),
            ],
        );
        let mut s = settings();
        s.daily_summary.enabled = false;
        s.streak_risk.enabled = false;
        let alarms = schedule_alarms(&[water], &s, now());
        let expected: Vec<ScheduledAlarm> = [
            (today(), 17),
            (today(), 19),
            (today(), 21),
            (tomorrow(), 9),
            (tomorrow(), 11),
            (tomorrow(), 13),
            (tomorrow(), 15),
        ]
        .iter()
        .map(|&(date, h)| alarm(date, h, 0, AlarmKind::HabitReminder, Some(9)))
        .collect();
        assert_eq!(alarms, expected);
    }

    #[test]
    fn alarms_are_strictly_after_now_and_within_24_hours() {
        let reminder = Reminder {
            id: ReminderId(1),
            schedule: ReminderSchedule::At(t(16, 40)),
            only_if_pending: false,
            enabled: true,
        };
        let habit = habit_reminders(
            1,
            vec![reminder],
            &[
                (today(), HabitDayStatus::Pending),
                (tomorrow(), HabitDayStatus::Pending),
            ],
        );
        let mut s = settings();
        s.daily_summary.enabled = false;
        s.streak_risk.enabled = false;
        let alarms = schedule_alarms(&[habit], &s, now());
        assert_eq!(
            alarms,
            vec![alarm(tomorrow(), 16, 40, AlarmKind::HabitReminder, Some(1))]
        );
    }

    #[test]
    fn only_if_pending_alarms_are_dropped_for_a_habit_already_completed_today() {
        let reminder = at_reminder(true, true);
        let mut s = settings();
        s.daily_summary.enabled = false;
        s.streak_risk.enabled = false;
        let morning = at(today(), 8, 0);

        let done = habit_reminders(1, vec![reminder], &[(today(), HabitDayStatus::Completed)]);
        assert!(schedule_alarms(&[done], &s, morning).is_empty());

        let partial = habit_reminders(1, vec![reminder], &[(today(), HabitDayStatus::Partial)]);
        let alarms = schedule_alarms(&[partial], &s, morning);
        assert_eq!(
            alarms,
            vec![alarm(today(), 18, 0, AlarmKind::HabitReminder, Some(1))]
        );
    }

    #[test]
    fn reminder_without_only_if_pending_still_schedules_for_a_completed_habit() {
        let reminder = at_reminder(true, false);
        let done = habit_reminders(1, vec![reminder], &[(today(), HabitDayStatus::Completed)]);
        let mut s = settings();
        s.daily_summary.enabled = false;
        s.streak_risk.enabled = false;
        let alarms = schedule_alarms(&[done], &s, now());
        assert_eq!(
            alarms,
            vec![alarm(today(), 18, 0, AlarmKind::HabitReminder, Some(1))]
        );
    }

    #[test]
    fn unscheduled_paused_or_skipped_days_get_no_habit_alarms() {
        let reminder = at_reminder(true, false);
        let weekly = habit_reminders(1, vec![reminder], &[(today(), HabitDayStatus::Skipped)]);
        let paused = habit_reminders(2, vec![reminder], &[]);
        let mut s = settings();
        s.daily_summary.enabled = false;
        s.streak_risk.enabled = false;
        assert!(schedule_alarms(&[weekly, paused], &s, now()).is_empty());
    }

    #[test]
    fn disabled_reminders_and_the_global_switch_schedule_nothing() {
        let off = habit_reminders(
            1,
            vec![at_reminder(false, false)],
            &[(today(), HabitDayStatus::Pending)],
        );
        let mut s = settings();
        s.daily_summary.enabled = false;
        s.streak_risk.enabled = false;
        assert!(schedule_alarms(&[off], &s, now()).is_empty());

        let on = habit_reminders(
            1,
            vec![at_reminder(true, false)],
            &[(today(), HabitDayStatus::Pending)],
        );
        s.reminders_enabled = false;
        assert!(schedule_alarms(&[on], &s, now()).is_empty());
    }

    #[test]
    fn do_not_disturb_drops_alarms_that_fall_inside_the_window() {
        let late = Reminder {
            id: ReminderId(1),
            schedule: ReminderSchedule::At(t(22, 30)),
            only_if_pending: false,
            enabled: true,
        };
        let early = Reminder {
            id: ReminderId(2),
            schedule: ReminderSchedule::At(t(3, 0)),
            only_if_pending: false,
            enabled: true,
        };
        let habit = habit_reminders(
            1,
            vec![late, early],
            &[
                (today(), HabitDayStatus::Pending),
                (tomorrow(), HabitDayStatus::Pending),
            ],
        );
        let mut s = settings();
        s.daily_summary.enabled = false;
        s.streak_risk.enabled = false;
        assert!(schedule_alarms(std::slice::from_ref(&habit), &s, now()).is_empty());
        s.dnd.enabled = false;
        let alarms = schedule_alarms(&[habit], &s, now());
        assert_eq!(
            alarms,
            vec![
                alarm(today(), 22, 30, AlarmKind::HabitReminder, Some(1)),
                alarm(tomorrow(), 3, 0, AlarmKind::HabitReminder, Some(1)),
            ]
        );
    }

    #[test]
    fn globals_are_scheduled_at_their_times_when_enabled() {
        let pending = habit_reminders(
            1,
            vec![],
            &[
                (today(), HabitDayStatus::Pending),
                (tomorrow(), HabitDayStatus::Pending),
            ],
        );
        let s = settings();
        let early = at(today(), 8, 0);
        let alarms = schedule_alarms(&[pending], &s, early);
        assert_eq!(
            alarms,
            vec![
                alarm(today(), 20, 0, AlarmKind::StreakRisk, None),
                alarm(today(), 21, 0, AlarmKind::DailySummary, None),
            ]
        );
    }

    #[test]
    fn streak_risk_is_not_scheduled_today_when_nothing_is_pending() {
        let done = habit_reminders(
            1,
            vec![],
            &[
                (today(), HabitDayStatus::Completed),
                (tomorrow(), HabitDayStatus::Pending),
            ],
        );
        let alarms = schedule_alarms(&[done], &settings(), at(today(), 8, 0));
        let kinds: Vec<(NaiveDate, AlarmKind)> =
            alarms.iter().map(|a| (a.at.date(), a.kind)).collect();
        assert!(!kinds.contains(&(today(), AlarmKind::StreakRisk)));
        assert!(kinds.contains(&(today(), AlarmKind::DailySummary)));
    }

    #[test]
    fn streak_risk_in_do_not_disturb_is_dropped_but_the_summary_is_kept() {
        let pending = habit_reminders(1, vec![], &[(today(), HabitDayStatus::Pending)]);
        let mut s = settings();
        s.streak_risk.time = t(22, 30);
        let alarms = schedule_alarms(&[pending], &s, at(today(), 8, 0));
        assert_eq!(
            alarms,
            vec![alarm(today(), 21, 0, AlarmKind::DailySummary, None)]
        );
    }

    #[test]
    fn disabled_globals_schedule_nothing() {
        let pending = habit_reminders(1, vec![], &[(today(), HabitDayStatus::Pending)]);
        let mut s = settings();
        s.daily_summary.enabled = false;
        s.streak_risk.enabled = false;
        assert!(schedule_alarms(&[pending], &s, at(today(), 8, 0)).is_empty());
    }

    #[test]
    fn alarms_come_sorted_and_without_duplicates() {
        let twice = Reminder {
            id: ReminderId(3),
            schedule: ReminderSchedule::At(t(18, 0)),
            only_if_pending: false,
            enabled: true,
        };
        let habit = habit_reminders(
            1,
            vec![at_reminder(true, false), twice],
            &[(today(), HabitDayStatus::Pending)],
        );
        let mut s = settings();
        s.daily_summary.enabled = false;
        let alarms = schedule_alarms(&[habit], &s, at(today(), 8, 0));
        let mut sorted = alarms.clone();
        sorted.sort();
        sorted.dedup();
        assert_eq!(alarms, sorted);
        assert_eq!(
            alarms
                .iter()
                .filter(|a| a.kind == AlarmKind::HabitReminder)
                .count(),
            1
        );
    }

    #[test]
    fn no_habits_still_schedules_the_daily_summary() {
        let alarms = schedule_alarms(&[], &settings(), at(today(), 8, 0));
        assert_eq!(
            alarms,
            vec![alarm(today(), 21, 0, AlarmKind::DailySummary, None)]
        );
    }

    // Leitura das configurações.

    #[test]
    fn hhmm_parses_valid_times_only() {
        assert_eq!(parse_hhmm("21:00"), Some(t(21, 0)));
        assert_eq!(parse_hhmm("07:05"), Some(t(7, 5)));
        assert_eq!(parse_hhmm("24:00"), None);
        assert_eq!(parse_hhmm("7:00"), None);
        assert_eq!(parse_hhmm("21-00"), None);
        assert_eq!(parse_hhmm(""), None);
    }

    #[test]
    fn do_not_disturb_setting_parses_the_default_value() {
        let window = DndWindow::parse("22:00-07:00", true).unwrap();
        assert_eq!(window, dnd((22, 0), (7, 0), true));
        assert_eq!(window, settings().dnd);
        assert_eq!(DndWindow::parse("22:00", true), None);
        assert_eq!(DndWindow::parse("aa:bb-07:00", true), None);
    }

    #[test]
    fn default_settings_match_the_database_defaults() {
        let s = settings();
        assert!(s.reminders_enabled);
        assert_eq!(
            s.daily_summary,
            TimedAlert {
                enabled: true,
                time: t(21, 0)
            }
        );
        assert_eq!(
            s.streak_risk,
            TimedAlert {
                enabled: true,
                time: t(20, 0)
            }
        );
    }

    // Próximo lembrete do dia (caixa "Próximo lembrete" da tela de Hidratação).

    fn next(
        reminders: &[Reminder],
        status: HabitDayStatus,
        settings: &NotificationSettings,
        after: NaiveTime,
    ) -> Option<NaiveTime> {
        next_habit_reminder_after(reminders, status, settings, after)
    }

    #[test]
    fn next_reminder_is_the_first_interval_slot_after_the_given_time() {
        let water = [water_reminder()];
        let found = next(&water, HabitDayStatus::Partial, &settings(), t(16, 40));
        assert_eq!(found, Some(t(17, 0)));
    }

    #[test]
    fn next_reminder_is_strictly_after_the_given_time() {
        let water = [water_reminder()];
        let found = next(&water, HabitDayStatus::Partial, &settings(), t(17, 0));
        assert_eq!(found, Some(t(19, 0)));
    }

    #[test]
    fn next_reminder_before_the_window_is_the_window_start() {
        let water = [water_reminder()];
        let found = next(&water, HabitDayStatus::Pending, &settings(), t(7, 30));
        assert_eq!(found, Some(t(9, 0)));
    }

    #[test]
    fn no_next_reminder_once_the_window_has_ended() {
        let water = [water_reminder()];
        assert_eq!(
            next(&water, HabitDayStatus::Partial, &settings(), t(21, 0)),
            None
        );
        assert_eq!(
            next(&water, HabitDayStatus::Partial, &settings(), t(21, 30)),
            None
        );
    }

    #[test]
    fn no_next_reminder_without_reminders_or_with_only_disabled_ones() {
        assert_eq!(
            next(&[], HabitDayStatus::Pending, &settings(), t(8, 0)),
            None
        );
        let off = Reminder {
            enabled: false,
            ..water_reminder()
        };
        assert_eq!(
            next(&[off], HabitDayStatus::Pending, &settings(), t(8, 0)),
            None
        );
    }

    #[test]
    fn no_next_reminder_when_the_general_switch_is_off() {
        let mut s = settings();
        s.reminders_enabled = false;
        assert_eq!(
            next(&[water_reminder()], HabitDayStatus::Pending, &s, t(8, 0)),
            None
        );
    }

    #[test]
    fn no_next_reminder_once_the_habit_is_done_when_only_if_pending_is_on() {
        let water = [water_reminder()];
        assert_eq!(
            next(&water, HabitDayStatus::Completed, &settings(), t(8, 0)),
            None
        );
    }

    #[test]
    fn next_reminder_skips_slots_inside_do_not_disturb() {
        let mut s = settings();
        s.dnd = dnd((18, 0), (20, 0), true);
        let water = [water_reminder()];
        // 19:00 cai no não perturbe: o próximo que dispara é 21:00.
        assert_eq!(
            next(&water, HabitDayStatus::Partial, &s, t(17, 30)),
            Some(t(21, 0))
        );
    }

    #[test]
    fn next_reminder_is_the_earliest_among_several() {
        let single = Reminder {
            id: ReminderId(5),
            schedule: ReminderSchedule::At(t(14, 30)),
            only_if_pending: false,
            enabled: true,
        };
        // O intervalo dispara às 15:00; o horário único das 14:30 vem antes.
        let found = next(
            &[water_reminder(), single],
            HabitDayStatus::Partial,
            &settings(),
            t(14, 0),
        );
        assert_eq!(found, Some(t(14, 30)));
    }

    #[test]
    fn no_next_reminder_on_a_day_the_habit_is_not_scheduled() {
        let water = [water_reminder()];
        assert_eq!(
            next(&water, HabitDayStatus::NotScheduled, &settings(), t(8, 0)),
            None
        );
        assert_eq!(
            next(&water, HabitDayStatus::Skipped, &settings(), t(8, 0)),
            None
        );
    }
}
