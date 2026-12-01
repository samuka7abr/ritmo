//! Apoio a testes e a prévias de UI: ambiente em memória com relógio fixo e
//! construtores de hábito. Hoje nos testes é segunda, 2026-11-30, 10:00 (a
//! data do seed).
//!
//! Sem `unwrap` nem `expect`: datas inválidas viram a data padrão do `chrono`.

use chrono::{NaiveDate, NaiveDateTime, NaiveTime};
use ritmo_domain::habit::{HabitKind, Tracking};

use crate::app::App;
use crate::memory::MemoryStore;
use crate::ports::habits::{HabitConfig, HabitWrite, SubtaskInput};
use crate::ports::{FixedClock, NullPlatform};

/// Um `App` em memória e as pontas que o teste mexe: o relógio e a plataforma
/// (cópias compartilhadas com as que o `App` guarda).
pub struct TestEnv {
    pub app: App,
    pub clock: FixedClock,
    pub platform: NullPlatform,
}

pub fn date(year: i32, month: u32, day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(year, month, day).unwrap_or_default()
}

pub fn time(hour: u32, minute: u32) -> NaiveTime {
    NaiveTime::from_hms_opt(hour, minute, 0).unwrap_or_default()
}

pub fn at(date: NaiveDate, hour: u32, minute: u32) -> NaiveDateTime {
    date.and_time(time(hour, minute))
}

/// Segunda, 2026-11-30, 10:00.
pub fn test_env() -> TestEnv {
    test_env_at(at(date(2026, 11, 30), 10, 0))
}

pub fn test_env_at(now: NaiveDateTime) -> TestEnv {
    let clock = FixedClock::new(now);
    let platform = NullPlatform::new();
    let app = App::new(
        Box::new(MemoryStore::new()),
        Box::new(clock.clone()),
        Box::new(platform.clone()),
    );
    TestEnv {
        app,
        clock,
        platform,
    }
}

fn base(name: &str, kind: HabitKind, tracking: Tracking) -> HabitConfig {
    HabitConfig::new(name, kind, tracking, date(2026, 11, 1))
}

/// Genérico, checkbox, diário, desde 2026-11-01.
pub fn checkbox(name: &str) -> HabitWrite {
    HabitWrite::new(base(name, HabitKind::Generic, Tracking::Checkbox))
}

/// Leitura em páginas (quantidade), com meta mínima e ideal.
pub fn counter(name: &str, goal_min: Option<f64>, goal_ideal: f64) -> HabitWrite {
    let mut config = base(name, HabitKind::Reading, Tracking::Quantity);
    config.unit = Some("páginas".to_string());
    config.goal_min = goal_min;
    config.goal_ideal = Some(goal_ideal);
    HabitWrite::new(config)
}

/// Treino com subtarefas, concluído ao marcar todas.
pub fn workout(name: &str, subtasks: &[&str]) -> HabitWrite {
    let mut write = HabitWrite::new(base(name, HabitKind::Workout, Tracking::Subtasks));
    write.subtasks = subtasks.iter().map(|s| SubtaskInput::new(*s)).collect();
    write
}

/// Hidratação como no seed: ideal 3.000 ml, mínima 2.400 ml.
pub fn water_habit() -> HabitWrite {
    let mut config = base("Hidratação", HabitKind::Water, Tracking::Counter);
    config.unit = Some("ml".to_string());
    config.step_value = Some(250.0);
    config.goal_min = Some(2400.0);
    config.goal_ideal = Some(3000.0);
    HabitWrite::new(config)
}

/// Alimentação: metas do hábito nulas (decisão D5).
pub fn food_habit() -> HabitWrite {
    let mut config = base("Alimentação", HabitKind::Food, Tracking::Quantity);
    config.unit = Some("kcal".to_string());
    HabitWrite::new(config)
}
