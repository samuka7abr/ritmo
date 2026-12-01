//! Formato de troca entre o Rust e o Kotlin: texto simples, uma linha por item e campos separados
//! por tab. Código puro (sem JNI): compila e é testado em qualquer alvo.
//!
//! Os códigos de tipo de alarme e o separador são espelhados em `Wire.kt`, no pacote `xyz.ritmo.app`
//! do projeto `android/`. Mudou aqui, mude lá.
//!
//! - **Agenda** (`RitmoBridge.scheduleAlarms`): `tipo \t id-do-hábito \t epoch-ms`, uma linha por
//!   alarme. `id-do-hábito` é [`NO_HABIT`] nos avisos globais. O título não vai na agenda: o
//!   receptor o pede ao Rust no disparo (`RitmoNative.describeAlarm`), porque a porta
//!   `Platform::schedule_alarms` só recebe `ScheduledAlarm`.
//! - **Conteúdo** (`RitmoNative.describeAlarm`): `1|0 \t título`, em que o primeiro campo diz se a
//!   notificação leva a ação "Concluir". O título é tudo depois do primeiro tab.

use chrono::{Local, NaiveDateTime, TimeDelta, TimeZone};
use ritmo_app::usecases::reminders::AlarmContent;
use ritmo_domain::reminders::{AlarmKind, ScheduledAlarm};

/// Lembrete de hábito.
pub const KIND_HABIT_REMINDER: i32 = 0;
/// Resumo do dia.
pub const KIND_DAILY_SUMMARY: i32 = 1;
/// Sequência em risco.
pub const KIND_STREAK_RISK: i32 = 2;
// O tipo 3 (`KIND_ROLL`, alarme de rolagem) só existe no Kotlin: o Rust não o conhece.

/// `id-do-hábito` dos alarmes sem hábito.
pub const NO_HABIT: i64 = -1;

pub fn kind_code(kind: AlarmKind) -> i32 {
    match kind {
        AlarmKind::HabitReminder => KIND_HABIT_REMINDER,
        AlarmKind::DailySummary => KIND_DAILY_SUMMARY,
        AlarmKind::StreakRisk => KIND_STREAK_RISK,
    }
}

pub fn kind_from_code(code: i32) -> Option<AlarmKind> {
    match code {
        KIND_HABIT_REMINDER => Some(AlarmKind::HabitReminder),
        KIND_DAILY_SUMMARY => Some(AlarmKind::DailySummary),
        KIND_STREAK_RISK => Some(AlarmKind::StreakRisk),
        _ => None,
    }
}

/// Instante, em milissegundos desde a época Unix, de um horário local do aparelho no fuso `tz`.
/// Horário que o fuso repete (fim do horário de verão) vale o primeiro; horário que não existe
/// (início do horário de verão) vale uma hora depois. `None` só se nem isso existir.
pub fn epoch_millis_in<Tz: TimeZone>(tz: &Tz, at: NaiveDateTime) -> Option<i64> {
    tz.from_local_datetime(&at)
        .earliest()
        .or_else(|| {
            let shifted = at.checked_add_signed(TimeDelta::hours(1))?;
            tz.from_local_datetime(&shifted).earliest()
        })
        .map(|moment| moment.timestamp_millis())
}

/// [`epoch_millis_in`] no fuso do aparelho (`chrono::Local`, a mesma fonte do relógio do app).
pub fn local_epoch_millis(at: NaiveDateTime) -> Option<i64> {
    epoch_millis_in(&Local, at)
}

/// Serializa a agenda para o Kotlin. Alarme cujo instante não pode ser convertido é descartado.
pub fn encode_alarms(
    alarms: &[ScheduledAlarm],
    to_millis: impl Fn(NaiveDateTime) -> Option<i64>,
) -> String {
    alarms
        .iter()
        .filter_map(|alarm| {
            let millis = to_millis(alarm.at)?;
            let habit = alarm.habit_id.map_or(NO_HABIT, |id| id.0);
            Some(format!("{}\t{habit}\t{millis}", kind_code(alarm.kind)))
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Serializa o conteúdo da notificação para o receptor.
pub fn encode_content(content: &AlarmContent) -> String {
    format!("{}\t{}", u8::from(content.complete_action), content.title)
}

#[cfg(test)]
mod tests {
    use chrono::{FixedOffset, NaiveDate};
    use ritmo_domain::ids::HabitId;

    use super::*;

    fn moment(day: u32, hour: u32, minute: u32) -> NaiveDateTime {
        NaiveDate::from_ymd_opt(2026, 11, day)
            .and_then(|date| date.and_hms_opt(hour, minute, 0))
            .expect("data válida")
    }

    fn sao_paulo() -> FixedOffset {
        FixedOffset::west_opt(3 * 3600).expect("fuso válido")
    }

    #[test]
    fn kind_codes_round_trip_and_unknown_codes_are_refused() {
        for kind in [
            AlarmKind::HabitReminder,
            AlarmKind::DailySummary,
            AlarmKind::StreakRisk,
        ] {
            assert_eq!(kind_from_code(kind_code(kind)), Some(kind));
        }
        assert_eq!(kind_from_code(3), None, "3 é a rolagem, só do Kotlin");
        assert_eq!(kind_from_code(-1), None);
    }

    #[test]
    fn local_time_becomes_the_matching_instant_in_the_zone() {
        // 18:00 em UTC-3 é 21:00 UTC.
        let expected = moment(30, 21, 0).and_utc().timestamp_millis();
        assert_eq!(
            epoch_millis_in(&sao_paulo(), moment(30, 18, 0)),
            Some(expected)
        );
    }

    #[test]
    fn schedule_lines_carry_kind_habit_and_instant() {
        let alarms = [
            ScheduledAlarm {
                at: moment(30, 18, 0),
                kind: AlarmKind::HabitReminder,
                habit_id: Some(HabitId(7)),
            },
            ScheduledAlarm {
                at: moment(30, 21, 0),
                kind: AlarmKind::DailySummary,
                habit_id: None,
            },
        ];
        let text = encode_alarms(&alarms, |at| epoch_millis_in(&sao_paulo(), at));
        let lines: Vec<&str> = text.lines().collect();
        assert_eq!(lines.len(), 2);
        // 18:00 local = 21:00 UTC de 30/11; 21:00 local = 00:00 UTC de 01/12.
        let at_18 = moment(30, 21, 0).and_utc().timestamp_millis();
        let at_21 = NaiveDate::from_ymd_opt(2026, 12, 1)
            .and_then(|date| date.and_hms_opt(0, 0, 0))
            .expect("data válida")
            .and_utc()
            .timestamp_millis();
        assert_eq!(lines[0], format!("0\t7\t{at_18}"));
        assert_eq!(lines[1], format!("1\t-1\t{at_21}"));
    }

    #[test]
    fn an_empty_schedule_encodes_to_an_empty_string() {
        assert_eq!(encode_alarms(&[], |_| Some(0)), "");
    }

    #[test]
    fn alarms_that_cannot_be_converted_are_dropped() {
        let alarm = ScheduledAlarm {
            at: moment(30, 18, 0),
            kind: AlarmKind::StreakRisk,
            habit_id: None,
        };
        assert_eq!(encode_alarms(&[alarm], |_| None), "");
    }

    #[test]
    fn content_puts_the_action_flag_before_the_title() {
        let with_action = AlarmContent {
            title: "Ler 10 páginas".to_string(),
            complete_action: true,
        };
        let without = AlarmContent {
            title: "Resumo do dia".to_string(),
            complete_action: false,
        };
        assert_eq!(encode_content(&with_action), "1\tLer 10 páginas");
        assert_eq!(encode_content(&without), "0\tResumo do dia");
    }

    #[test]
    fn a_title_with_a_tab_survives_because_it_is_everything_after_the_first_tab() {
        let content = AlarmContent {
            title: "a\tb".to_string(),
            complete_action: false,
        };
        let encoded = encode_content(&content);
        let (flag, title) = encoded.split_once('\t').expect("tem separador");
        assert_eq!(flag, "0");
        assert_eq!(title, "a\tb");
    }
}
