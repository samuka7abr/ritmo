//! Porta `LogRepo`: `habit_log` e `subtask_log`.
//!
//! Só linhas, sem regra: estado e progresso saem do domínio. Intervalos são
//! inclusivos (`date BETWEEN from AND to`).

use chrono::{NaiveDate, NaiveDateTime};
use ritmo_domain::habit::HabitLog;
use ritmo_domain::ids::{HabitId, SubtaskId};
use ritmo_domain::subtasks::SubtaskLog;

use crate::error::AppResult;

/// Uma linha de `habit_log` com a chave.
#[derive(Debug, Clone, PartialEq)]
pub struct HabitLogRow {
    pub habit_id: HabitId,
    pub date: NaiveDate,
    pub log: HabitLog,
}

pub trait LogRepo {
    fn habit_log(&self, habit_id: HabitId, date: NaiveDate) -> AppResult<Option<HabitLog>>;

    fn habit_logs_between(&self, from: NaiveDate, to: NaiveDate) -> AppResult<Vec<HabitLogRow>>;

    /// Insere ou atualiza a linha `(habit_id, date)`; `updated_at = now`.
    fn save_habit_log(
        &self,
        habit_id: HabitId,
        date: NaiveDate,
        log: &HabitLog,
        now: NaiveDateTime,
    ) -> AppResult<()>;

    /// Apaga a linha. Idempotente (sem linha, não faz nada).
    fn delete_habit_log(&self, habit_id: HabitId, date: NaiveDate) -> AppResult<()>;

    /// Quando cada registro do hábito no intervalo foi gravado pela última vez
    /// (`habit_log.updated_at`), por data. Só dias com linha. Origem do
    /// "Registrado às" do Detalhe do hábito (PROVISÓRIO sessão C).
    fn habit_log_times(
        &self,
        habit_id: HabitId,
        from: NaiveDate,
        to: NaiveDate,
    ) -> AppResult<Vec<(NaiveDate, NaiveDateTime)>>;

    fn subtask_logs_between(&self, from: NaiveDate, to: NaiveDate) -> AppResult<Vec<SubtaskLog>>;

    /// Marca a subtarefa no dia (`INSERT OR REPLACE` em `subtask_log`).
    fn mark_subtask(
        &self,
        subtask_id: SubtaskId,
        date: NaiveDate,
        done_at: NaiveDateTime,
    ) -> AppResult<()>;

    /// Desmarca: apaga a linha. Idempotente.
    fn unmark_subtask(&self, subtask_id: SubtaskId, date: NaiveDate) -> AppResult<()>;
}
