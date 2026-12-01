//! Casos de uso: funções livres `pub fn nome(app: &App, ...) -> AppResult<_>`,
//! um arquivo por área. Uma sessão só acrescenta funções no arquivo da sua
//! área; `engine` é o cálculo do dia compartilhado (interno).

pub mod analytics;
pub mod backup;
pub mod calendar;
pub mod checkin;
pub mod dashboard;
pub mod day_complete;
mod engine;
pub mod habit_detail;
pub mod habit_form;
pub mod habits;
pub mod nutrition;
pub mod reminders;
pub mod settings;
pub mod today;
pub mod water;
pub mod workout;
