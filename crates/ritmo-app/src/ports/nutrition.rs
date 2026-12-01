//! Porta `NutritionRepo`: refeições e nutrientes, refeições salvas, metas e
//! catálogo `nutrient_def`.
//!
//! Regra central (banco.md, invariante 1): nutriente ausente é ausência de
//! linha em `meal_nutrient` e `saved_meal_nutrient`. `NutrientAmounts` só
//! guarda o informado; o zero digitado grava `amount = 0`.

use chrono::{NaiveDate, NaiveDateTime, NaiveTime};
use ritmo_domain::ids::{HabitId, MealId, SavedMealId};
use ritmo_domain::nutrition::{
    Meal, MealDraft, Nutrient, NutrientAmounts, NutrientChange, NutritionGoals, SavedMeal,
};

use crate::error::AppResult;

/// Uma linha de `nutrient_def`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NutrientDef {
    pub nutrient: Nutrient,
    pub label: String,
    pub unit: String,
    pub sort_order: i64,
    pub builtin: bool,
}

pub trait NutritionRepo {
    /// Grava `meal` e um `meal_nutrient` por nutriente informado, numa
    /// transação. `habit_id` é o hábito `food`. `draft.saved_meal_id` vira
    /// `meal.saved_meal_id`.
    fn add_meal(
        &self,
        habit_id: HabitId,
        date: NaiveDate,
        draft: &MealDraft,
        created_at: NaiveDateTime,
    ) -> AppResult<MealId>;

    /// Atualiza nome e hora e aplica `changes` (`Upsert` grava a linha,
    /// `Remove` apaga; nunca `SET amount = 0` para "vazio"), numa transação.
    /// `AppError::NotFound` se a refeição não existe.
    fn update_meal(
        &self,
        id: MealId,
        name: &str,
        time: NaiveTime,
        changes: &[NutrientChange],
    ) -> AppResult<()>;

    /// Apaga a refeição (e os nutrientes, por cascade). `false` se não existia.
    fn delete_meal(&self, id: MealId) -> AppResult<bool>;

    fn meal(&self, id: MealId) -> AppResult<Option<Meal>>;

    /// Refeições do intervalo, por data, hora e id.
    fn meals_between(&self, from: NaiveDate, to: NaiveDate) -> AppResult<Vec<Meal>>;

    /// Total de kcal por dia (`v_daily_nutrient`), só dias em que alguma
    /// refeição informou kcal, por data.
    fn kcal_totals_between(
        &self,
        from: NaiveDate,
        to: NaiveDate,
    ) -> AppResult<Vec<(NaiveDate, f64)>>;

    fn saved_meals(&self) -> AppResult<Vec<SavedMeal>>;

    fn saved_meal(&self, id: SavedMealId) -> AppResult<Option<SavedMeal>>;

    /// Grava `saved_meal` e um `saved_meal_nutrient` por nutriente informado.
    fn add_saved_meal(
        &self,
        name: &str,
        nutrients: &NutrientAmounts,
        created_at: NaiveDateTime,
    ) -> AppResult<SavedMealId>;

    /// Apaga a refeição salva; `meal.saved_meal_id` das já registradas vira
    /// `NULL` (`ON DELETE SET NULL`). `false` se não existia.
    fn delete_saved_meal(&self, id: SavedMealId) -> AppResult<bool>;

    fn nutrition_goals(&self) -> AppResult<NutritionGoals>;

    /// `Some` grava (upsert) a meta diária; `None` apaga a linha.
    fn set_nutrition_goal(&self, nutrient: Nutrient, target: Option<f64>) -> AppResult<()>;

    /// Catálogo, por `sort_order`.
    fn nutrient_defs(&self) -> AppResult<Vec<NutrientDef>>;

    // --- Tela Alimentação ---

    /// Descrição de uma linha (`meal.description`) das refeições do intervalo que a têm
    /// preenchida, por id. Refeição sem descrição não aparece. O domínio não carrega esse
    /// texto: ele só serve ao cartão da tela de Alimentação.
    fn meal_descriptions(&self, from: NaiveDate, to: NaiveDate)
    -> AppResult<Vec<(MealId, String)>>;
}
