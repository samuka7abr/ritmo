//! Dia completo. Spec: docs/telas/estados-especiais.md.
//!
//! Os dados vêm do caso de uso `day_complete::day_complete_view`; aqui só se formata (pt-BR, na
//! unidade escolhida em Configurações). Os botões navegam direto pelo `Nav`, então não há
//! callback próprio. Quem abre a tela, uma vez por dia, é o Dashboard.

use chrono::Datelike;
use ritmo_app::usecases::day_complete::{self, DayCompleteView, WeekDay, WorkoutProgress};
use ritmo_app::usecases::settings::{self, AppSettings};
use ritmo_domain::day::StreakResult;
use ritmo_domain::units::{EnergyUnit, WaterUnit, kcal_to_kj, ml_to_oz};
use slint::{ComponentHandle, ModelRc, VecModel};

use crate::ctx::UiCtx;
use crate::format;
use crate::{DayStatus, DiaCompletoDay, DiaCompletoState};

pub fn bind(_ctx: &UiCtx) {}

pub fn refresh(ctx: &UiCtx) {
    let Some(ui) = ctx.ui.upgrade() else {
        return;
    };
    let state = ui.global::<DiaCompletoState>();
    state.set_date_label(format::full_date_upper(ctx.today()).into());
    let settings = settings::load_settings(&ctx.app).unwrap_or_default();
    match day_complete::day_complete_view(&ctx.app) {
        Ok(view) => fill(&state, &view, &settings),
        // Sem estado de erro desenhado: mostra a tela sem os números.
        Err(_) => fill(&state, &empty_view(ctx), &settings),
    }
}

/// Visão de reserva quando a leitura falha: nenhum dado, sem inventar números.
fn empty_view(ctx: &UiCtx) -> DayCompleteView {
    DayCompleteView {
        date: ctx.today(),
        habits_today: 0,
        streaks: ritmo_domain::day::Streaks {
            current: 0,
            record: 0,
        },
        week: Vec::new(),
        workout: None,
        water_ml: None,
        kcal: None,
    }
}

fn fill(state: &DiaCompletoState<'_>, view: &DayCompleteView, settings: &AppSettings) {
    state.set_message(message(view.habits_today).into());
    state.set_streak_label(streak_label(view.streaks.current).into());
    state.set_record_label(record_label(view.streaks.record).into());
    let days: Vec<DiaCompletoDay> = view
        .week
        .iter()
        .map(|day| day_row(day, view.date))
        .collect();
    state.set_days(ModelRc::new(VecModel::from(days)));
    state.set_workout_value(workout_value(view.workout).into());
    state.set_water_value(water_value(view.water_ml, settings.water_unit).into());
    state.set_energy_value(energy_value(view.kcal, settings.energy_unit).into());
}

/// `Você concluiu os 8 hábitos de hoje.`; no singular, `o 1 hábito`.
fn message(habits_today: u32) -> String {
    if habits_today == 1 {
        "Você concluiu o 1 hábito de hoje.".to_string()
    } else {
        format!("Você concluiu os {habits_today} hábitos de hoje.")
    }
}

/// `13 dias seguidos`, `1 dia seguido`.
fn streak_label(days: u32) -> String {
    if days == 1 {
        "1 dia seguido".to_string()
    } else {
        format!("{days} dias seguidos")
    }
}

fn record_label(days: u32) -> String {
    format!("Recorde: {days}")
}

/// Tile Treino: `5/5`. PROVISÓRIO: `—` sem treino programado hoje.
fn workout_value(workout: Option<WorkoutProgress>) -> String {
    workout.map_or_else(
        || "—".to_string(),
        |progress| format!("{}/{}", progress.done, progress.total),
    )
}

/// Tile Água na unidade escolhida: `3,0 L` (ml) ou `101,4 oz`. PROVISÓRIO: `—` sem hábito de
/// hidratação hoje; litros sempre com uma casa.
fn water_value(water_ml: Option<i64>, unit: WaterUnit) -> String {
    let Some(ml) = water_ml else {
        return "—".to_string();
    };
    match unit {
        WaterUnit::Ml => format!("{} L", format::decimal(ml as f64 / 1000.0, 1)),
        WaterUnit::Oz => format!("{} oz", format::decimal(ml_to_oz(ml as f64), 1)),
    }
}

/// Tile Calorias: `2.380` (kcal) ou `9.958 kJ`. PROVISÓRIO: `—` sem hábito de alimentação hoje.
fn energy_value(kcal: Option<f64>, unit: EnergyUnit) -> String {
    let Some(kcal) = kcal else {
        return "—".to_string();
    };
    match unit {
        EnergyUnit::Kcal => format::thousands(kcal.round() as i64),
        EnergyUnit::Kj => format!("{} kJ", format::thousands(kcal_to_kj(kcal).round() as i64)),
    }
}

/// Um círculo da semana: letra do dia, estado real e texto para o leitor de tela.
fn day_row(day: &WeekDay, today: chrono::NaiveDate) -> DiaCompletoDay {
    let is_today = day.date == today;
    let (status, state_text) = match day.result {
        StreakResult::Met => (DayStatus::Done, "metas cumpridas"),
        StreakResult::Failed => (DayStatus::Missed, "não cumprido"),
        StreakResult::Neutral => (DayStatus::Unscheduled, "sem hábitos programados"),
    };
    let weekday = format::weekday_name(day.date.weekday());
    let description = if is_today {
        format!("{weekday} (hoje), {state_text}")
    } else {
        format!("{weekday}, {state_text}")
    };
    DiaCompletoDay {
        label: format::weekday_initial(day.date.weekday())
            .to_string()
            .into(),
        status,
        today: is_today,
        description: description.into(),
    }
}

#[cfg(test)]
mod tests {
    use chrono::NaiveDate;

    use super::*;

    fn nov(day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 11, day).expect("data válida")
    }

    #[test]
    fn message_counts_the_habits_of_the_day() {
        assert_eq!(message(8), "Você concluiu os 8 hábitos de hoje.");
        assert_eq!(message(2), "Você concluiu os 2 hábitos de hoje.");
    }

    #[test]
    fn message_uses_the_singular_for_one_habit() {
        assert_eq!(message(1), "Você concluiu o 1 hábito de hoje.");
    }

    #[test]
    fn streak_and_record_read_like_the_design() {
        assert_eq!(streak_label(13), "13 dias seguidos");
        assert_eq!(streak_label(1), "1 dia seguido");
        assert_eq!(streak_label(0), "0 dias seguidos");
        assert_eq!(record_label(34), "Recorde: 34");
    }

    #[test]
    fn workout_tile_shows_done_over_total_or_a_dash() {
        assert_eq!(
            workout_value(Some(WorkoutProgress { done: 5, total: 5 })),
            "5/5"
        );
        assert_eq!(workout_value(None), "—");
    }

    #[test]
    fn water_tile_uses_the_chosen_unit() {
        assert_eq!(water_value(Some(3000), WaterUnit::Ml), "3,0 L");
        assert_eq!(water_value(Some(750), WaterUnit::Ml), "0,8 L");
        assert_eq!(water_value(Some(3000), WaterUnit::Oz), "101,4 oz");
        assert_eq!(water_value(None, WaterUnit::Ml), "—");
    }

    #[test]
    fn energy_tile_uses_the_chosen_unit() {
        assert_eq!(energy_value(Some(2380.0), EnergyUnit::Kcal), "2.380");
        assert_eq!(energy_value(Some(2380.0), EnergyUnit::Kj), "9.958 kJ");
        assert_eq!(energy_value(Some(0.0), EnergyUnit::Kcal), "0");
        assert_eq!(energy_value(None, EnergyUnit::Kj), "—");
    }

    #[test]
    fn week_circle_carries_the_real_state_of_the_day() {
        let today = nov(30);
        let met = day_row(
            &WeekDay {
                date: nov(29),
                result: StreakResult::Met,
            },
            today,
        );
        assert_eq!(met.label, "D");
        assert_eq!(met.status, DayStatus::Done);
        assert!(!met.today);
        assert_eq!(met.description, "Domingo, metas cumpridas");

        let failed = day_row(
            &WeekDay {
                date: nov(28),
                result: StreakResult::Failed,
            },
            today,
        );
        assert_eq!(failed.status, DayStatus::Missed, "× e não check");
        assert_eq!(failed.label, "S");

        let neutral = day_row(
            &WeekDay {
                date: nov(27),
                result: StreakResult::Neutral,
            },
            today,
        );
        assert_eq!(neutral.status, DayStatus::Unscheduled);

        let current = day_row(
            &WeekDay {
                date: today,
                result: StreakResult::Met,
            },
            today,
        );
        assert!(current.today);
        assert_eq!(current.description, "Segunda (hoje), metas cumpridas");
    }

    #[test]
    fn week_letters_follow_the_design_for_a_monday() {
        // Terça 24 a segunda 30: T Q Q S S D S.
        let today = nov(30);
        let letters: String = (24..=30)
            .map(|day| {
                day_row(
                    &WeekDay {
                        date: nov(day),
                        result: StreakResult::Met,
                    },
                    today,
                )
                .label
                .to_string()
            })
            .collect();
        assert_eq!(letters, "TQQSSDS");
    }
}
