//! Porta `WaterRepo`: `water_entry` (uma linha por toque, decisão D4).

use chrono::{NaiveDate, NaiveDateTime, NaiveTime};
use ritmo_domain::ids::{HabitId, WaterEntryId};
use ritmo_domain::water::WaterEntry;

use crate::error::AppResult;

/// Toque de água a gravar. `ml` sempre inteiro e maior que zero (`CHECK`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NewWaterEntry {
    pub date: NaiveDate,
    pub time: NaiveTime,
    pub ml: i64,
}

pub trait WaterRepo {
    /// `habit_id` é o hábito `water` (a aplicação garante o `kind`).
    fn add_water_entry(
        &self,
        habit_id: HabitId,
        entry: &NewWaterEntry,
        created_at: NaiveDateTime,
    ) -> AppResult<WaterEntryId>;

    fn water_entry(&self, id: WaterEntryId) -> AppResult<Option<WaterEntry>>;

    /// `DELETE` da linha. `false` se não existia.
    fn delete_water_entry(&self, id: WaterEntryId) -> AppResult<bool>;

    /// Linhas do dia, por `id`.
    fn water_entries(&self, date: NaiveDate) -> AppResult<Vec<WaterEntry>>;

    /// Total por dia (`v_daily_water`), só dias com registro, por data.
    fn water_totals_between(
        &self,
        from: NaiveDate,
        to: NaiveDate,
    ) -> AppResult<Vec<(NaiveDate, i64)>>;
}
