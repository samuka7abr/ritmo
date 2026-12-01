//! Domínio puro do Ritmo.
//!
//! Regras de `docs/dominio/`. Sem UI, sem SQL, sem relógio: "hoje" sempre entra
//! como parâmetro.

pub mod ids;

// Cadeia principal: programação -> estado -> dia -> sequência.
pub mod day;
pub mod habit;
pub mod schedule;
pub mod state;

// Regras de apoio.
pub mod analytics;
pub mod backup;
pub mod calendar;
pub mod dashboard;
pub mod habit_form;
pub mod habit_stats;
pub mod lifecycle;
pub mod nutrition;
pub mod rate;
pub mod reminders;
pub mod subtasks;
pub mod units;
pub mod water;
