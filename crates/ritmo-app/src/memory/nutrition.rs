//! `NutritionRepo` em memória.

use std::collections::BTreeMap;

use chrono::{NaiveDate, NaiveDateTime, NaiveTime};
use ritmo_domain::ids::{HabitId, MealId, SavedMealId};
use ritmo_domain::nutrition::{
    Meal, MealDraft, Nutrient, NutrientAmounts, NutrientChange, NutritionGoals, SavedMeal,
};

use super::MemoryStore;
use crate::error::{AppError, AppResult, Entity};
use crate::ports::nutrition::{NutrientDef, NutritionRepo};

#[derive(Debug)]
struct MealRow {
    habit_id: HabitId,
    saved_meal_id: Option<SavedMealId>,
    meal: Meal,
}

#[derive(Debug)]
pub(super) struct NutritionData {
    last_meal: i64,
    last_saved: i64,
    meals: Vec<MealRow>,
    saved: Vec<SavedMeal>,
    goals: BTreeMap<Nutrient, f64>,
    defs: Vec<NutrientDef>,
}

impl Default for NutritionData {
    fn default() -> Self {
        NutritionData {
            last_meal: 0,
            last_saved: 0,
            meals: Vec::new(),
            saved: Vec::new(),
            goals: BTreeMap::new(),
            defs: default_defs(),
        }
    }
}

impl NutritionData {
    pub(super) fn remove_habit(&mut self, habit_id: HabitId) {
        self.meals.retain(|row| row.habit_id != habit_id);
    }

    pub(super) fn meal_count(&self, habit_id: HabitId) -> usize {
        self.meals
            .iter()
            .filter(|row| row.habit_id == habit_id)
            .count()
    }
}

/// O mesmo catálogo que a migration 0001 insere.
fn default_defs() -> Vec<NutrientDef> {
    let def =
        |nutrient: Nutrient, label: &str, unit: &str, sort_order: i64, builtin: bool| NutrientDef {
            nutrient,
            label: label.to_string(),
            unit: unit.to_string(),
            sort_order,
            builtin,
        };
    vec![
        def(Nutrient::Kcal, "Calorias", "kcal", 0, true),
        def(Nutrient::Protein, "Proteínas", "g", 1, true),
        def(Nutrient::Carbs, "Carboidratos", "g", 2, true),
        def(Nutrient::Fat, "Gorduras", "g", 3, true),
        def(Nutrient::Fiber, "Fibras", "g", 4, true),
        def(Nutrient::Sodium, "Sódio", "mg", 5, false),
        def(Nutrient::Sugar, "Açúcar", "g", 6, false),
    ]
}

impl NutritionRepo for MemoryStore {
    fn add_meal(
        &self,
        habit_id: HabitId,
        date: NaiveDate,
        draft: &MealDraft,
        _created_at: NaiveDateTime,
    ) -> AppResult<MealId> {
        let mut guard = self.data();
        let data = &mut *guard;
        if !data.habits.contains(habit_id) {
            return Err(AppError::not_found(Entity::Habit, habit_id.0));
        }
        if let Some(saved_id) = draft.saved_meal_id
            && !data.nutrition.saved.iter().any(|s| s.id == saved_id)
        {
            return Err(AppError::not_found(Entity::SavedMeal, saved_id.0));
        }
        let nutrition = &mut data.nutrition;
        nutrition.last_meal += 1;
        let id = MealId(nutrition.last_meal);
        nutrition.meals.push(MealRow {
            habit_id,
            saved_meal_id: draft.saved_meal_id,
            meal: Meal {
                id,
                date,
                time: draft.time,
                name: draft.name.clone(),
                nutrients: draft.nutrients.clone(),
            },
        });
        Ok(id)
    }

    fn update_meal(
        &self,
        id: MealId,
        name: &str,
        time: NaiveTime,
        changes: &[NutrientChange],
    ) -> AppResult<()> {
        let mut guard = self.data();
        let Some(row) = guard.nutrition.meals.iter_mut().find(|r| r.meal.id == id) else {
            return Err(AppError::not_found(Entity::Meal, id.0));
        };
        let mut nutrients = row.meal.nutrients.clone();
        for change in changes {
            match *change {
                NutrientChange::Upsert { nutrient, amount } => nutrients.set(nutrient, amount)?,
                NutrientChange::Remove { nutrient } => {
                    nutrients.remove(nutrient);
                }
            }
        }
        row.meal.name = name.to_string();
        row.meal.time = time;
        row.meal.nutrients = nutrients;
        Ok(())
    }

    fn delete_meal(&self, id: MealId) -> AppResult<bool> {
        let mut guard = self.data();
        let meals = &mut guard.nutrition.meals;
        let before = meals.len();
        meals.retain(|r| r.meal.id != id);
        Ok(meals.len() != before)
    }

    fn meal(&self, id: MealId) -> AppResult<Option<Meal>> {
        Ok(self
            .data()
            .nutrition
            .meals
            .iter()
            .find(|r| r.meal.id == id)
            .map(|r| r.meal.clone()))
    }

    fn meals_between(&self, from: NaiveDate, to: NaiveDate) -> AppResult<Vec<Meal>> {
        let mut meals: Vec<Meal> = self
            .data()
            .nutrition
            .meals
            .iter()
            .map(|r| &r.meal)
            .filter(|m| m.date >= from && m.date <= to)
            .cloned()
            .collect();
        meals.sort_by_key(|m| (m.date, m.time, m.id));
        Ok(meals)
    }

    fn kcal_totals_between(
        &self,
        from: NaiveDate,
        to: NaiveDate,
    ) -> AppResult<Vec<(NaiveDate, f64)>> {
        let mut totals: BTreeMap<NaiveDate, f64> = BTreeMap::new();
        for row in &self.data().nutrition.meals {
            let meal = &row.meal;
            if meal.date < from || meal.date > to {
                continue;
            }
            if let Some(kcal) = meal.nutrients.get(Nutrient::Kcal) {
                *totals.entry(meal.date).or_insert(0.0) += kcal;
            }
        }
        Ok(totals.into_iter().collect())
    }

    fn saved_meals(&self) -> AppResult<Vec<SavedMeal>> {
        Ok(self.data().nutrition.saved.clone())
    }

    fn saved_meal(&self, id: SavedMealId) -> AppResult<Option<SavedMeal>> {
        Ok(self
            .data()
            .nutrition
            .saved
            .iter()
            .find(|s| s.id == id)
            .cloned())
    }

    fn add_saved_meal(
        &self,
        name: &str,
        nutrients: &NutrientAmounts,
        _created_at: NaiveDateTime,
    ) -> AppResult<SavedMealId> {
        let mut guard = self.data();
        let nutrition = &mut guard.nutrition;
        nutrition.last_saved += 1;
        let id = SavedMealId(nutrition.last_saved);
        nutrition.saved.push(SavedMeal {
            id,
            name: name.to_string(),
            nutrients: nutrients.clone(),
        });
        Ok(id)
    }

    fn delete_saved_meal(&self, id: SavedMealId) -> AppResult<bool> {
        let mut guard = self.data();
        let nutrition = &mut guard.nutrition;
        let before = nutrition.saved.len();
        nutrition.saved.retain(|s| s.id != id);
        let deleted = nutrition.saved.len() != before;
        if deleted {
            // ON DELETE SET NULL: as refeições já registradas permanecem.
            for row in &mut nutrition.meals {
                if row.saved_meal_id == Some(id) {
                    row.saved_meal_id = None;
                }
            }
        }
        Ok(deleted)
    }

    fn nutrition_goals(&self) -> AppResult<NutritionGoals> {
        let pairs: Vec<(Nutrient, f64)> = self
            .data()
            .nutrition
            .goals
            .iter()
            .map(|(n, t)| (*n, *t))
            .collect();
        Ok(NutritionGoals::from_pairs(&pairs))
    }

    fn set_nutrition_goal(&self, nutrient: Nutrient, target: Option<f64>) -> AppResult<()> {
        let mut guard = self.data();
        match target {
            Some(target) => {
                guard.nutrition.goals.insert(nutrient, target);
            }
            None => {
                guard.nutrition.goals.remove(&nutrient);
            }
        }
        Ok(())
    }

    fn nutrient_defs(&self) -> AppResult<Vec<NutrientDef>> {
        let mut defs = self.data().nutrition.defs.clone();
        defs.sort_by_key(|d| d.sort_order);
        Ok(defs)
    }

    // --- Tela Alimentação ---

    /// O `MealDraft` não tem descrição (nenhuma tela a edita): em memória nenhuma refeição
    /// tem.
    fn meal_descriptions(
        &self,
        _from: NaiveDate,
        _to: NaiveDate,
    ) -> AppResult<Vec<(MealId, String)>> {
        Ok(Vec::new())
    }
}
