//! `TemplateRepo` sobre SQLite: tabela `template`.
//!
//! PROVISÓRIO (banco.md, pendência 8): o formato do `payload` ainda não foi
//! definido pelo handoff. Hoje é o `TemplateSnapshot` em JSON, escrito à mão
//! (o domínio não tem serde), assim:
//!
//! ```json
//! {"version":1,"habits":[{"name":"Treino","description":null,"kind":"workout",
//!  "category":"workout","icon":"cat-workout","color_index":0,"tracking":"subtasks",
//!  "unit":null,"step_value":null,"goal_min":null,"goal_ideal":null,
//!  "frequency":"weekly","weekdays":2,"month_days":[],"time_of_day":"18:30",
//!  "auto_complete":true,"subtasks":[{"name":"Supino","detail":"4 séries × 10"}]}]}
//! ```
//!
//! Campos opcionais ausentes valem `null`. `version` é a do snapshot
//! (`TEMPLATE_FORMAT_VERSION`): quem lê decide se a versão é suportada (o caso
//! de uso `instantiate_template`), o repositório só devolve o que está gravado.

use chrono::NaiveDateTime;
use ritmo_app::AppResult;
use ritmo_app::ports::templates::{NewTemplate, Template, TemplateRepo};
use ritmo_domain::habit::{Frequency, HabitKind, Tracking, Weekdays};
use ritmo_domain::ids::TemplateId;
use ritmo_domain::lifecycle::{HabitSnapshot, SubtaskSnapshot, TemplateSnapshot};
use rusqlite::{Row, params};

use super::json::Json;
use super::{get_stamp, invalid, parse_time, query_all, stamp_text, time_text};
use crate::store::SqliteStore;

// ------------------------------------------------------------------ escrita

fn snapshot_json(snapshot: &TemplateSnapshot) -> Json {
    Json::Obj(vec![
        Json::field("version", Json::Num(f64::from(snapshot.version))),
        Json::field(
            "habits",
            Json::Arr(snapshot.habits.iter().map(habit_json).collect()),
        ),
    ])
}

fn text(value: &str) -> Json {
    Json::Str(value.to_string())
}

fn habit_json(habit: &HabitSnapshot) -> Json {
    Json::Obj(vec![
        Json::field("name", text(&habit.name)),
        Json::field("description", Json::opt_str(&habit.description)),
        Json::field("kind", text(habit.kind.as_str())),
        Json::field("category", text(habit.category.as_str())),
        Json::field("icon", text(&habit.icon)),
        Json::field("color_index", Json::Num(f64::from(habit.color_index))),
        Json::field("tracking", text(habit.tracking.as_str())),
        Json::field("unit", Json::opt_str(&habit.unit)),
        Json::field("step_value", Json::opt_num(habit.step_value)),
        Json::field("goal_min", Json::opt_num(habit.goal_min)),
        Json::field("goal_ideal", Json::opt_num(habit.goal_ideal)),
        Json::field("frequency", text(habit.frequency.as_str())),
        Json::field("weekdays", Json::Num(f64::from(habit.weekdays.0))),
        Json::field(
            "month_days",
            Json::Arr(
                habit
                    .month_days
                    .iter()
                    .map(|day| Json::Num(f64::from(*day)))
                    .collect(),
            ),
        ),
        Json::field(
            "time_of_day",
            habit
                .time_of_day
                .map_or(Json::Null, |time| Json::Str(time_text(time))),
        ),
        Json::field("auto_complete", Json::Bool(habit.auto_complete)),
        Json::field(
            "subtasks",
            Json::Arr(
                habit
                    .subtasks
                    .iter()
                    .map(|subtask| {
                        Json::Obj(vec![
                            Json::field("name", text(&subtask.name)),
                            Json::field("detail", Json::opt_str(&subtask.detail)),
                        ])
                    })
                    .collect(),
            ),
        ),
    ])
}

// ------------------------------------------------------------------ leitura

/// Campos de um objeto JSON, com erros que dizem qual campo falhou.
struct Fields<'a>(&'a [(String, Json)]);

impl<'a> Fields<'a> {
    fn of(json: &'a Json) -> Result<Self, String> {
        match json {
            Json::Obj(fields) => Ok(Fields(fields)),
            _ => Err("objeto esperado".to_string()),
        }
    }

    fn get(&self, key: &str) -> Option<&'a Json> {
        self.0
            .iter()
            .find(|(name, _)| name == key)
            .map(|(_, value)| value)
    }

    fn required(&self, key: &str) -> Result<&'a Json, String> {
        self.get(key)
            .ok_or_else(|| format!("campo '{key}' ausente"))
    }

    fn string(&self, key: &str) -> Result<String, String> {
        match self.required(key)? {
            Json::Str(value) => Ok(value.clone()),
            _ => Err(format!("campo '{key}' deve ser texto")),
        }
    }

    /// Ausente ou `null` é `None`.
    fn opt_string(&self, key: &str) -> Result<Option<String>, String> {
        match self.get(key) {
            None | Some(Json::Null) => Ok(None),
            Some(Json::Str(value)) => Ok(Some(value.clone())),
            Some(_) => Err(format!("campo '{key}' deve ser texto ou nulo")),
        }
    }

    fn opt_number(&self, key: &str) -> Result<Option<f64>, String> {
        match self.get(key) {
            None | Some(Json::Null) => Ok(None),
            Some(Json::Num(value)) => Ok(Some(*value)),
            Some(_) => Err(format!("campo '{key}' deve ser número ou nulo")),
        }
    }

    fn small(&self, key: &str) -> Result<u8, String> {
        small_of(self.required(key)?, key)
    }

    fn boolean(&self, key: &str) -> Result<bool, String> {
        match self.required(key)? {
            Json::Bool(value) => Ok(*value),
            _ => Err(format!("campo '{key}' deve ser verdadeiro ou falso")),
        }
    }

    fn array(&self, key: &str) -> Result<&'a [Json], String> {
        match self.required(key)? {
            Json::Arr(items) => Ok(items),
            _ => Err(format!("campo '{key}' deve ser lista")),
        }
    }

    fn parsed<T>(&self, key: &str, parse: fn(&str) -> Option<T>) -> Result<T, String> {
        let value = self.string(key)?;
        parse(&value).ok_or_else(|| format!("campo '{key}' inválido: {value:?}"))
    }
}

/// Inteiro sem sinal pequeno (`u8`).
fn small_of(json: &Json, what: &str) -> Result<u8, String> {
    match json {
        Json::Num(number) if number.fract() == 0.0 && (0.0..=255.0).contains(number) => {
            Ok(*number as u8)
        }
        _ => Err(format!("'{what}' deve ser um inteiro de 0 a 255")),
    }
}

fn snapshot_from_json(json: &Json) -> Result<TemplateSnapshot, String> {
    let root = Fields::of(json)?;
    let version = match root.required("version")? {
        Json::Num(number)
            if number.fract() == 0.0 && (0.0..=f64::from(u32::MAX)).contains(number) =>
        {
            *number as u32
        }
        _ => return Err("'version' deve ser um inteiro sem sinal".to_string()),
    };
    let habits = root
        .array("habits")?
        .iter()
        .map(habit_from_json)
        .collect::<Result<Vec<_>, _>>()?;
    Ok(TemplateSnapshot { version, habits })
}

fn habit_from_json(json: &Json) -> Result<HabitSnapshot, String> {
    let fields = Fields::of(json)?;
    let time_of_day = match fields.opt_string("time_of_day")? {
        Some(value) => Some(parse_time(&value).ok_or_else(|| format!("hora inválida: {value:?}"))?),
        None => None,
    };
    Ok(HabitSnapshot {
        name: fields.string("name")?,
        description: fields.opt_string("description")?,
        kind: fields.parsed("kind", HabitKind::parse)?,
        category: fields.parsed("category", HabitKind::parse)?,
        icon: fields.string("icon")?,
        color_index: fields.small("color_index")?,
        tracking: fields.parsed("tracking", Tracking::parse)?,
        unit: fields.opt_string("unit")?,
        step_value: fields.opt_number("step_value")?,
        goal_min: fields.opt_number("goal_min")?,
        goal_ideal: fields.opt_number("goal_ideal")?,
        frequency: fields.parsed("frequency", Frequency::parse)?,
        weekdays: Weekdays(fields.small("weekdays")?),
        month_days: fields
            .array("month_days")?
            .iter()
            .map(|day| small_of(day, "month_days"))
            .collect::<Result<Vec<_>, _>>()?,
        time_of_day,
        auto_complete: fields.boolean("auto_complete")?,
        subtasks: fields
            .array("subtasks")?
            .iter()
            .map(|subtask| {
                let subtask = Fields::of(subtask)?;
                Ok(SubtaskSnapshot {
                    name: subtask.string("name")?,
                    detail: subtask.opt_string("detail")?,
                })
            })
            .collect::<Result<Vec<_>, String>>()?,
    })
}

const TEMPLATE_SELECT: &str =
    "SELECT id, name, description, payload, builtin, created_at FROM template";

fn template_from_row(row: &Row<'_>) -> rusqlite::Result<Template> {
    let payload: String = row.get(3)?;
    let snapshot = Json::parse(&payload)
        .and_then(|json| snapshot_from_json(&json))
        .map_err(|reason| invalid(3, "payload do template", &reason))?;
    Ok(Template {
        id: TemplateId(row.get(0)?),
        name: row.get(1)?,
        description: row.get(2)?,
        snapshot,
        builtin: row.get(4)?,
        created_at: get_stamp(row, 5)?,
    })
}

impl TemplateRepo for SqliteStore {
    fn templates(&self) -> AppResult<Vec<Template>> {
        self.read(|conn| {
            Ok(query_all(
                conn,
                &format!("{TEMPLATE_SELECT} ORDER BY id"),
                [],
                template_from_row,
            )?)
        })
    }

    fn template(&self, id: TemplateId) -> AppResult<Option<Template>> {
        self.read(|conn| {
            let mut rows = query_all(
                conn,
                &format!("{TEMPLATE_SELECT} WHERE id = ?1"),
                [id.0],
                template_from_row,
            )?;
            Ok(rows.pop())
        })
    }

    fn add_template(
        &self,
        template: &NewTemplate,
        created_at: NaiveDateTime,
    ) -> AppResult<TemplateId> {
        self.write(|conn| {
            conn.prepare_cached(
                "INSERT INTO template (name, description, payload, builtin, created_at) \
                 VALUES (?1, ?2, ?3, 0, ?4)",
            )?
            .execute(params![
                template.name,
                template.description,
                snapshot_json(&template.snapshot).to_text(),
                stamp_text(created_at),
            ])?;
            Ok(TemplateId(conn.last_insert_rowid()))
        })
    }

    fn delete_template(&self, id: TemplateId) -> AppResult<bool> {
        self.write(|conn| {
            let deleted = conn
                .prepare_cached("DELETE FROM template WHERE id = ?1")?
                .execute([id.0])?;
            Ok(deleted > 0)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn habit(name: &str) -> HabitSnapshot {
        HabitSnapshot {
            name: name.to_string(),
            description: Some("com \"aspas\" e \\ barra\n".to_string()),
            kind: HabitKind::Workout,
            category: HabitKind::Study,
            icon: "cat-workout".to_string(),
            color_index: 7,
            tracking: Tracking::Subtasks,
            unit: None,
            step_value: Some(0.1 + 0.2),
            goal_min: Some(4.0),
            goal_ideal: None,
            frequency: Frequency::Monthly,
            weekdays: Weekdays(2),
            month_days: vec![1, 15, 31],
            time_of_day: parse_time("18:30"),
            auto_complete: false,
            subtasks: vec![
                SubtaskSnapshot {
                    name: "Supino".to_string(),
                    detail: Some("4 séries × 10 · 60 kg".to_string()),
                },
                SubtaskSnapshot {
                    name: "Remada".to_string(),
                    detail: None,
                },
            ],
        }
    }

    #[test]
    fn snapshot_survives_the_json_round_trip() {
        let snapshot = TemplateSnapshot::new(vec![habit("Treino A"), habit("Treino B")]);
        let payload = snapshot_json(&snapshot).to_text();
        let back = Json::parse(&payload)
            .and_then(|json| snapshot_from_json(&json))
            .expect("payload lido");
        assert_eq!(back, snapshot);
    }

    #[test]
    fn payload_has_the_documented_shape() {
        let mut simple = habit("Simples");
        simple.description = None;
        simple.month_days.clear();
        simple.subtasks.clear();
        simple.time_of_day = None;
        simple.step_value = None;
        let payload = snapshot_json(&TemplateSnapshot::new(vec![simple])).to_text();
        assert_eq!(
            payload,
            r#"{"version":1,"habits":[{"name":"Simples","description":null,"kind":"workout","category":"study","icon":"cat-workout","color_index":7,"tracking":"subtasks","unit":null,"step_value":null,"goal_min":4,"goal_ideal":null,"frequency":"monthly","weekdays":2,"month_days":[],"time_of_day":null,"auto_complete":false,"subtasks":[]}]}"#
        );
    }

    #[test]
    fn missing_optional_fields_read_as_none_and_missing_required_ones_fail() {
        let minimal = r#"{"version":1,"habits":[{"name":"X","kind":"generic","category":"generic","icon":"i","color_index":0,"tracking":"checkbox","frequency":"daily","weekdays":127,"month_days":[],"auto_complete":true,"subtasks":[]}]}"#;
        let snapshot = Json::parse(minimal)
            .and_then(|json| snapshot_from_json(&json))
            .expect("campos opcionais podem faltar");
        assert_eq!(snapshot.habits[0].description, None);
        assert_eq!(snapshot.habits[0].time_of_day, None);

        let broken = minimal.replace("\"tracking\":\"checkbox\",", "");
        assert!(
            Json::parse(&broken)
                .and_then(|json| snapshot_from_json(&json))
                .is_err()
        );
        let bad_kind = minimal.replace("\"generic\",\"category\"", "\"nope\",\"category\"");
        assert!(
            Json::parse(&bad_kind)
                .and_then(|json| snapshot_from_json(&json))
                .is_err()
        );
    }
}
