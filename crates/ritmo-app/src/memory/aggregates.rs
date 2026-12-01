//! `AggregateRepo` em memória: SEM cache.
//!
//! O `MemoryStore` não guarda agregados: as leituras voltam vazias e a gravação
//! é descartada, então `usecases::analytics::ensure_aggregates` recalcula tudo
//! pelo domínio a cada chamada. É correto (nunca devolve um dia velho, porque a
//! invalidação do SQLite é feita por triggers que aqui não existem) e basta
//! para testes e prévia de UI. O cache de verdade é o do SQLite.

use std::collections::BTreeMap;

use chrono::NaiveDate;
use ritmo_domain::analytics::HabitDayFact;
use ritmo_domain::nutrition::Nutrient;

use super::MemoryStore;
use crate::error::{AppError, AppResult};
use crate::ports::aggregates::{AggregateRepo, DayAggregate};
use crate::ports::nutrition::NutritionRepo;

impl AggregateRepo for MemoryStore {
    fn day_aggregates_between(
        &self,
        _from: NaiveDate,
        _to: NaiveDate,
    ) -> AppResult<Vec<DayAggregate>> {
        Ok(Vec::new())
    }

    fn habit_day_aggregates_between(
        &self,
        _from: NaiveDate,
        _to: NaiveDate,
    ) -> AppResult<Vec<HabitDayFact>> {
        Ok(Vec::new())
    }

    fn save_aggregates(&self, _days: &[DayAggregate], _habits: &[HabitDayFact]) -> AppResult<()> {
        Ok(())
    }

    fn clear_aggregates(&self) -> AppResult<()> {
        if self.clear_aggregates_fails() {
            return Err(AppError::Storage(
                "falha simulada ao limpar o cache".to_string(),
            ));
        }
        Ok(())
    }

    fn nutrient_totals_between(
        &self,
        from: NaiveDate,
        to: NaiveDate,
    ) -> AppResult<Vec<(NaiveDate, Nutrient, f64)>> {
        let mut totals: BTreeMap<(NaiveDate, Nutrient), f64> = BTreeMap::new();
        for meal in self.meals_between(from, to)? {
            for (nutrient, amount) in meal.nutrients.iter() {
                *totals.entry((meal.date, nutrient)).or_insert(0.0) += amount;
            }
        }
        Ok(totals
            .into_iter()
            .map(|((date, nutrient), total)| (date, nutrient, total))
            .collect())
    }
}
