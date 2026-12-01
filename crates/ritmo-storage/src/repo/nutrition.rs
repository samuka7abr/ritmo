//! `NutritionRepo` sobre SQLite: `meal`, `meal_nutrient`, `saved_meal`,
//! `saved_meal_nutrient`, `nutrition_goal`, `nutrient_def` e a view
//! `v_daily_nutrient`.
//!
//! Regra central (banco.md, invariante 1): nutriente ausente é ausência de
//! linha. `NutrientAmounts` só guarda o informado, então escrever é inserir uma
//! linha por nutriente do mapa (o zero digitado entra como `amount = 0`) e
//! `NutrientChange::Remove` é `DELETE`, nunca `UPDATE ... SET amount = 0`.

use std::collections::HashMap;

use chrono::{NaiveDate, NaiveDateTime, NaiveTime};
use ritmo_app::ports::nutrition::{NutrientDef, NutritionRepo};
use ritmo_app::{AppError, AppResult, Entity};
use ritmo_domain::ids::{HabitId, MealId, SavedMealId};
use ritmo_domain::nutrition::{
    Meal, MealDraft, Nutrient, NutrientAmounts, NutrientChange, NutritionGoals, SavedMeal,
};
use rusqlite::{Connection, Row, params};

use super::{
    Res, date_text, exists, get_date, get_parsed, get_time, not_found, query_all, stamp_text,
    time_text,
};
use crate::store::SqliteStore;

fn nutrient_from_row(row: &Row<'_>, index: usize) -> rusqlite::Result<Nutrient> {
    get_parsed(row, index, "nutriente", Nutrient::parse)
}

/// Nutrientes informados por dono (refeição ou refeição salva), a partir das
/// linhas `(dono, nutriente, quantidade)` da consulta.
fn amount_rows(
    conn: &Connection,
    sql: &str,
    params: impl rusqlite::Params,
) -> Res<HashMap<i64, NutrientAmounts>> {
    let rows = query_all(conn, sql, params, |row| {
        Ok((
            row.get::<_, i64>(0)?,
            nutrient_from_row(row, 1)?,
            row.get::<_, f64>(2)?,
        ))
    })?;
    let mut grouped: HashMap<i64, NutrientAmounts> = HashMap::new();
    for (owner, nutrient, amount) in rows {
        grouped
            .entry(owner)
            .or_default()
            .set(nutrient, amount)
            .map_err(|error| AppError::Storage(format!("quantidade inválida no banco: {error}")))?;
    }
    Ok(grouped)
}

fn insert_meal_nutrients(
    conn: &Connection,
    meal_id: i64,
    nutrients: &NutrientAmounts,
) -> rusqlite::Result<()> {
    for (nutrient, amount) in nutrients.iter() {
        conn.prepare_cached(
            "INSERT INTO meal_nutrient (meal_id, nutrient, amount) VALUES (?1, ?2, ?3)",
        )?
        .execute(params![meal_id, nutrient.as_str(), amount])?;
    }
    Ok(())
}

/// Refeições que passam em `filter` (sobre o alias `m`), por data, hora e id,
/// cada uma com os nutrientes informados.
fn meals_where(
    conn: &Connection,
    filter: &str,
    params: impl rusqlite::Params + Copy,
) -> Res<Vec<Meal>> {
    let mut nutrients = amount_rows(
        conn,
        &format!(
            "SELECT n.meal_id, n.nutrient, n.amount FROM meal_nutrient n \
             JOIN meal m ON m.id = n.meal_id WHERE {filter}"
        ),
        params,
    )?;
    let meals = query_all(
        conn,
        &format!(
            "SELECT m.id, m.date, m.time, m.name FROM meal m WHERE {filter} \
             ORDER BY m.date, m.time, m.id"
        ),
        params,
        |row| {
            Ok(Meal {
                id: MealId(row.get(0)?),
                date: get_date(row, 1)?,
                time: get_time(row, 2)?,
                name: row.get(3)?,
                nutrients: NutrientAmounts::new(),
            })
        },
    )?;
    Ok(meals
        .into_iter()
        .map(|mut meal| {
            meal.nutrients = nutrients.remove(&meal.id.0).unwrap_or_default();
            meal
        })
        .collect())
}

/// Refeições salvas (só a de `only`, se dado), por id, cada uma com os
/// nutrientes informados.
fn saved_meals_where(conn: &Connection, only: Option<SavedMealId>) -> Res<Vec<SavedMeal>> {
    let only = only.map(|id| id.0);
    let mut nutrients = amount_rows(
        conn,
        "SELECT saved_meal_id, nutrient, amount FROM saved_meal_nutrient \
         WHERE ?1 IS NULL OR saved_meal_id = ?1",
        [only],
    )?;
    let saved = query_all(
        conn,
        "SELECT id, name FROM saved_meal WHERE ?1 IS NULL OR id = ?1 ORDER BY id",
        [only],
        |row| Ok((row.get::<_, i64>(0)?, row.get::<_, String>(1)?)),
    )?;
    Ok(saved
        .into_iter()
        .map(|(id, name)| SavedMeal {
            id: SavedMealId(id),
            name,
            nutrients: nutrients.remove(&id).unwrap_or_default(),
        })
        .collect())
}

impl NutritionRepo for SqliteStore {
    fn add_meal(
        &self,
        habit_id: HabitId,
        date: NaiveDate,
        draft: &MealDraft,
        created_at: NaiveDateTime,
    ) -> AppResult<MealId> {
        self.write(|conn| {
            if !exists(conn, "habit", habit_id.0)? {
                return Err(not_found(Entity::Habit, habit_id.0));
            }
            if let Some(saved_id) = draft.saved_meal_id
                && !exists(conn, "saved_meal", saved_id.0)?
            {
                return Err(not_found(Entity::SavedMeal, saved_id.0));
            }
            conn.prepare_cached(
                "INSERT INTO meal (habit_id, date, time, name, description, saved_meal_id, \
                 created_at) VALUES (?1, ?2, ?3, ?4, NULL, ?5, ?6)",
            )?
            .execute(params![
                habit_id.0,
                date_text(date),
                time_text(draft.time),
                draft.name,
                draft.saved_meal_id.map(|id| id.0),
                stamp_text(created_at),
            ])?;
            let id = conn.last_insert_rowid();
            insert_meal_nutrients(conn, id, &draft.nutrients)?;
            Ok(MealId(id))
        })
    }

    fn update_meal(
        &self,
        id: MealId,
        name: &str,
        time: NaiveTime,
        changes: &[NutrientChange],
    ) -> AppResult<()> {
        self.write(|conn| {
            if !exists(conn, "meal", id.0)? {
                return Err(not_found(Entity::Meal, id.0));
            }
            // Valida tudo antes de gravar (negativo e não finito são recusados
            // pelo domínio, como no MemoryStore): nada é gravado se algum falhar.
            let mut checked = NutrientAmounts::new();
            for change in changes {
                if let NutrientChange::Upsert { nutrient, amount } = *change {
                    checked.set(nutrient, amount).map_err(AppError::from)?;
                }
            }

            conn.prepare_cached("UPDATE meal SET name = ?1, time = ?2 WHERE id = ?3")?
                .execute(params![name, time_text(time), id.0])?;
            for change in changes {
                match *change {
                    NutrientChange::Upsert { nutrient, amount } => {
                        conn.prepare_cached(
                            "INSERT INTO meal_nutrient (meal_id, nutrient, amount) \
                             VALUES (?1, ?2, ?3) \
                             ON CONFLICT (meal_id, nutrient) DO UPDATE SET amount = excluded.amount",
                        )?
                        .execute(params![id.0, nutrient.as_str(), amount])?;
                    }
                    NutrientChange::Remove { nutrient } => {
                        conn.prepare_cached(
                            "DELETE FROM meal_nutrient WHERE meal_id = ?1 AND nutrient = ?2",
                        )?
                        .execute(params![id.0, nutrient.as_str()])?;
                    }
                }
            }
            Ok(())
        })
    }

    fn delete_meal(&self, id: MealId) -> AppResult<bool> {
        self.write(|conn| {
            let deleted = conn
                .prepare_cached("DELETE FROM meal WHERE id = ?1")?
                .execute([id.0])?;
            Ok(deleted > 0)
        })
    }

    fn meal(&self, id: MealId) -> AppResult<Option<Meal>> {
        self.read(|conn| {
            let mut meals = meals_where(conn, "m.id = ?1", [id.0])?;
            Ok(meals.pop())
        })
    }

    fn meals_between(&self, from: NaiveDate, to: NaiveDate) -> AppResult<Vec<Meal>> {
        self.read(|conn| {
            meals_where(
                conn,
                "m.date BETWEEN ?1 AND ?2",
                [date_text(from).as_str(), date_text(to).as_str()],
            )
        })
    }

    fn kcal_totals_between(
        &self,
        from: NaiveDate,
        to: NaiveDate,
    ) -> AppResult<Vec<(NaiveDate, f64)>> {
        self.read(|conn| {
            Ok(query_all(
                conn,
                "SELECT date, total FROM v_daily_nutrient \
                 WHERE nutrient = 'kcal' AND date BETWEEN ?1 AND ?2 ORDER BY date",
                params![date_text(from), date_text(to)],
                |row| Ok((get_date(row, 0)?, row.get(1)?)),
            )?)
        })
    }

    fn saved_meals(&self) -> AppResult<Vec<SavedMeal>> {
        self.read(|conn| saved_meals_where(conn, None))
    }

    fn saved_meal(&self, id: SavedMealId) -> AppResult<Option<SavedMeal>> {
        self.read(|conn| {
            let mut saved = saved_meals_where(conn, Some(id))?;
            Ok(saved.pop())
        })
    }

    fn add_saved_meal(
        &self,
        name: &str,
        nutrients: &NutrientAmounts,
        created_at: NaiveDateTime,
    ) -> AppResult<SavedMealId> {
        self.write(|conn| {
            conn.prepare_cached("INSERT INTO saved_meal (name, created_at) VALUES (?1, ?2)")?
                .execute(params![name, stamp_text(created_at)])?;
            let id = conn.last_insert_rowid();
            for (nutrient, amount) in nutrients.iter() {
                conn.prepare_cached(
                    "INSERT INTO saved_meal_nutrient (saved_meal_id, nutrient, amount) \
                     VALUES (?1, ?2, ?3)",
                )?
                .execute(params![id, nutrient.as_str(), amount])?;
            }
            Ok(SavedMealId(id))
        })
    }

    fn delete_saved_meal(&self, id: SavedMealId) -> AppResult<bool> {
        // `meal.saved_meal_id` vira NULL por `ON DELETE SET NULL`.
        self.write(|conn| {
            let deleted = conn
                .prepare_cached("DELETE FROM saved_meal WHERE id = ?1")?
                .execute([id.0])?;
            Ok(deleted > 0)
        })
    }

    fn nutrition_goals(&self) -> AppResult<NutritionGoals> {
        self.read(|conn| {
            let pairs = query_all(
                conn,
                "SELECT nutrient, daily_target FROM nutrition_goal ORDER BY nutrient",
                [],
                |row| Ok((nutrient_from_row(row, 0)?, row.get::<_, f64>(1)?)),
            )?;
            Ok(NutritionGoals::from_pairs(&pairs))
        })
    }

    fn set_nutrition_goal(&self, nutrient: Nutrient, target: Option<f64>) -> AppResult<()> {
        self.write(|conn| {
            // Meta não finita não é gravável no SQLite (NaN vira NULL) e o
            // domínio já a ignora ao ler: equivale a não ter meta.
            match target.filter(|target| target.is_finite()) {
                Some(target) => {
                    conn.prepare_cached(
                        "INSERT INTO nutrition_goal (nutrient, daily_target) VALUES (?1, ?2) \
                         ON CONFLICT (nutrient) DO UPDATE SET daily_target = excluded.daily_target",
                    )?
                    .execute(params![nutrient.as_str(), target])?;
                }
                None => {
                    conn.prepare_cached("DELETE FROM nutrition_goal WHERE nutrient = ?1")?
                        .execute([nutrient.as_str()])?;
                }
            }
            Ok(())
        })
    }

    fn nutrient_defs(&self) -> AppResult<Vec<NutrientDef>> {
        self.read(|conn| {
            Ok(query_all(
                conn,
                "SELECT key, label, unit, sort_order, builtin FROM nutrient_def \
                 ORDER BY sort_order, key",
                [],
                |row| {
                    Ok(NutrientDef {
                        nutrient: nutrient_from_row(row, 0)?,
                        label: row.get(1)?,
                        unit: row.get(2)?,
                        sort_order: row.get(3)?,
                        builtin: row.get(4)?,
                    })
                },
            )?)
        })
    }

    // --- Tela Alimentação ---

    fn meal_descriptions(
        &self,
        from: NaiveDate,
        to: NaiveDate,
    ) -> AppResult<Vec<(MealId, String)>> {
        self.read(|conn| {
            Ok(query_all(
                conn,
                "SELECT id, description FROM meal \
                 WHERE description IS NOT NULL AND date BETWEEN ?1 AND ?2 \
                 ORDER BY date, time, id",
                params![date_text(from), date_text(to)],
                |row| Ok((MealId(row.get(0)?), row.get::<_, String>(1)?)),
            )?)
        })
    }
}
