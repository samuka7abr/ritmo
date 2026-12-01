//! `WaterRepo` em memória.

use std::collections::BTreeMap;

use chrono::{NaiveDate, NaiveDateTime};
use ritmo_domain::ids::{HabitId, WaterEntryId};
use ritmo_domain::water::WaterEntry;

use super::MemoryStore;
use crate::error::{AppError, AppResult, Entity};
use crate::ports::water::{NewWaterEntry, WaterRepo};

#[derive(Debug, Default)]
pub(super) struct WaterData {
    last_id: i64,
    entries: Vec<(HabitId, WaterEntry)>,
}

impl WaterData {
    pub(super) fn remove_habit(&mut self, habit_id: HabitId) {
        self.entries.retain(|(owner, _)| *owner != habit_id);
    }

    /// Todas as entradas, de todos os hábitos (contagem de registros de "Dados locais").
    pub(super) fn entry_total(&self) -> usize {
        self.entries.len()
    }

    pub(super) fn entry_count(&self, habit_id: HabitId) -> usize {
        self.entries
            .iter()
            .filter(|(owner, _)| *owner == habit_id)
            .count()
    }
}

impl WaterRepo for MemoryStore {
    fn add_water_entry(
        &self,
        habit_id: HabitId,
        entry: &NewWaterEntry,
        _created_at: NaiveDateTime,
    ) -> AppResult<WaterEntryId> {
        let mut guard = self.data();
        if !guard.habits.contains(habit_id) {
            return Err(AppError::not_found(Entity::Habit, habit_id.0));
        }
        if entry.ml <= 0 {
            return Err(AppError::Storage("CHECK ml > 0".to_string()));
        }
        let water = &mut guard.water;
        water.last_id += 1;
        let id = WaterEntryId(water.last_id);
        water.entries.push((
            habit_id,
            WaterEntry {
                id,
                date: entry.date,
                time: entry.time,
                ml: entry.ml,
            },
        ));
        Ok(id)
    }

    fn water_entry(&self, id: WaterEntryId) -> AppResult<Option<WaterEntry>> {
        Ok(self
            .data()
            .water
            .entries
            .iter()
            .find(|(_, e)| e.id == id)
            .map(|(_, e)| *e))
    }

    fn delete_water_entry(&self, id: WaterEntryId) -> AppResult<bool> {
        let mut guard = self.data();
        let before = guard.water.entries.len();
        guard.water.entries.retain(|(_, e)| e.id != id);
        Ok(guard.water.entries.len() != before)
    }

    fn water_entries(&self, date: NaiveDate) -> AppResult<Vec<WaterEntry>> {
        let mut entries: Vec<WaterEntry> = self
            .data()
            .water
            .entries
            .iter()
            .map(|(_, e)| *e)
            .filter(|e| e.date == date)
            .collect();
        entries.sort_by_key(|e| e.id);
        Ok(entries)
    }

    fn water_totals_between(
        &self,
        from: NaiveDate,
        to: NaiveDate,
    ) -> AppResult<Vec<(NaiveDate, i64)>> {
        let mut totals: BTreeMap<NaiveDate, i64> = BTreeMap::new();
        for (_, entry) in &self.data().water.entries {
            if entry.date >= from && entry.date <= to {
                *totals.entry(entry.date).or_insert(0) += entry.ml;
            }
        }
        Ok(totals.into_iter().collect())
    }
}
