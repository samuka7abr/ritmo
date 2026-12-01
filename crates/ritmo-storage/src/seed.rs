//! Seed de desenvolvimento: carrega exatamente os dados de `docs/dados/seed.md`.
//!
//! Só para desenvolvimento e testes; nunca entra em build de release. Assume banco recém-migrado
//! e não apaga nem mescla dados existentes. Sem relógio do sistema: todas as datas saem do
//! parâmetro `today`, e o histórico sintético usa um gerador determinístico de semente fixa.
//!
//! O seed é descrito em torno da data de referência ([`REFERENCE_DATE`], segunda-feira
//! 2026-11-30). Com `today` diferente, todas as datas se deslocam juntas, desde que o deslocamento
//! seja múltiplo de 7 dias (os dias da semana se mantêm: Upper Body continua na segunda).

use chrono::{Datelike, NaiveDate, TimeDelta};
use rusqlite::{Connection, Transaction, params};

use crate::StorageError;

/// Data de referência do seed: segunda-feira, 2026-11-30 (16:40 na tela).
pub const REFERENCE_DATE: NaiveDate = match NaiveDate::from_ymd_opt(2026, 11, 30) {
    Some(date) => date,
    None => panic!("data de referência do seed inválida"),
};

/// Primeiro dia do histórico (domingo, primeira coluna do heatmap de 16 semanas).
const WINDOW_START: &str = "2026-08-16";
/// Semente fixa do gerador do histórico.
const SEED: u64 = 0x5249_544D_4F30_3031;
/// Tentativas máximas ao sortear água por rejeição.
const MAX_ATTEMPTS: u32 = 10_000;

const FOOD_HABIT_ID: i64 = 8;
const WATER_HABIT_ID: i64 = 9;
const UPPER_BODY_ID: i64 = 5;
const SAVED_BREAKFAST_ID: i64 = 1;

/// Carrega o seed completo numa única transação (desfeita se algo falhar).
///
/// Exige banco migrado e sem hábitos. `today` deve ser [`REFERENCE_DATE`] ou diferir dela por
/// múltiplo de 7 dias.
pub fn seed(conn: &mut Connection, today: NaiveDate) -> Result<(), StorageError> {
    let shift = today.signed_duration_since(REFERENCE_DATE);
    if shift.num_days() % 7 != 0 {
        return Err(StorageError::SeedDateNotAligned {
            today,
            reference: REFERENCE_DATE,
        });
    }
    let habits: i64 = conn.query_row("SELECT COUNT(*) FROM habit", [], |row| row.get(0))?;
    if habits > 0 {
        return Err(StorageError::SeedRequiresEmptyDatabase);
    }

    let ctx = Ctx { shift };
    let tx = conn.transaction()?;
    insert_habits(&tx, &ctx)?;
    insert_status_periods(&tx, &ctx)?;
    insert_subtasks(&tx)?;
    insert_reminders(&tx)?;
    insert_nutrition_goals(&tx)?;
    insert_saved_meals(&tx, &ctx)?;
    insert_history(&tx, &ctx)?;
    insert_today(&tx, &ctx)?;
    tx.commit()?;
    Ok(())
}

// ------------------------------------------------------------------ datas

/// Desloca as datas do seed (descritas na referência) para o "hoje" recebido.
struct Ctx {
    shift: TimeDelta,
}

impl Ctx {
    /// `YYYY-MM-DD` da data de referência `date` já deslocada.
    fn date(&self, date: NaiveDate) -> Result<String, StorageError> {
        let shifted = date
            .checked_add_signed(self.shift)
            .ok_or_else(|| StorageError::Seed(format!("data fora do intervalo: {date}")))?;
        Ok(shifted.format("%Y-%m-%d").to_string())
    }

    /// Igual a [`Ctx::date`], a partir de texto `YYYY-MM-DD`.
    fn date_str(&self, text: &str) -> Result<String, StorageError> {
        self.date(parse_date(text)?)
    }

    /// `YYYY-MM-DDTHH:MM:SS` da data de referência `date` no minuto do dia `minute`.
    fn stamp(&self, date: NaiveDate, minute: i64) -> Result<String, StorageError> {
        Ok(format!("{}T{}:00", self.date(date)?, hm(minute)))
    }

    /// Desloca um timestamp `YYYY-MM-DDTHH:MM:SS`.
    fn stamp_str(&self, text: &str) -> Result<String, StorageError> {
        let (day, time) = text
            .split_once('T')
            .ok_or_else(|| StorageError::Seed(format!("timestamp inválido no seed: {text}")))?;
        Ok(format!("{}T{time}", self.date_str(day)?))
    }
}

fn parse_date(text: &str) -> Result<NaiveDate, StorageError> {
    NaiveDate::parse_from_str(text, "%Y-%m-%d")
        .map_err(|_| StorageError::Seed(format!("data inválida no seed: {text}")))
}

/// `HH:MM` do minuto do dia.
fn hm(minute: i64) -> String {
    format!("{:02}:{:02}", minute / 60, minute % 60)
}

// ------------------------------------------------------------------ hábitos

struct HabitSeed {
    id: i64,
    name: &'static str,
    kind: &'static str,
    category: &'static str,
    color_index: i64,
    tracking: &'static str,
    unit: Option<&'static str>,
    step_value: Option<f64>,
    goal_min: Option<f64>,
    goal_ideal: Option<f64>,
    frequency: &'static str,
    weekdays_mask: i64,
    time_of_day: Option<&'static str>,
    start_date: &'static str,
    status: &'static str,
    status_changed_at: Option<&'static str>,
}

/// Valores comuns a todos: `description`, `month_days` e `end_date` nulos, `auto_complete` 1,
/// `icon` = `cat-<category>`, `sort_order` = id − 1 (seed.md, seção 1).
const HABITS: [HabitSeed; 15] = [
    HabitSeed {
        id: 1,
        name: "Meditação",
        kind: "generic",
        category: "generic",
        color_index: 2,
        tracking: "checkbox",
        unit: None,
        step_value: None,
        goal_min: None,
        goal_ideal: None,
        frequency: "daily",
        weekdays_mask: 127,
        time_of_day: Some("07:00"),
        start_date: "2026-08-16",
        status: "active",
        status_changed_at: None,
    },
    HabitSeed {
        id: 2,
        name: "Sono",
        kind: "sleep",
        category: "sleep",
        color_index: 7,
        tracking: "duration",
        unit: Some("h"),
        step_value: None,
        goal_min: Some(7.0),
        goal_ideal: Some(8.0),
        frequency: "daily",
        weekdays_mask: 127,
        time_of_day: Some("06:30"),
        start_date: "2026-08-16",
        status: "active",
        status_changed_at: None,
    },
    HabitSeed {
        id: 3,
        name: "Estudos · Inglês",
        kind: "study",
        category: "study",
        color_index: 4,
        tracking: "duration",
        unit: Some("min"),
        step_value: None,
        goal_min: None,
        goal_ideal: Some(45.0),
        frequency: "weekly",
        weekdays_mask: 62,
        time_of_day: Some("08:00"),
        start_date: "2026-08-16",
        status: "active",
        status_changed_at: None,
    },
    HabitSeed {
        id: 4,
        name: "Creatina",
        kind: "generic",
        category: "generic",
        color_index: 2,
        tracking: "checkbox",
        unit: None,
        step_value: None,
        goal_min: None,
        goal_ideal: None,
        frequency: "daily",
        weekdays_mask: 127,
        time_of_day: Some("13:00"),
        start_date: "2026-08-16",
        status: "active",
        status_changed_at: None,
    },
    HabitSeed {
        id: 5,
        name: "Upper Body",
        kind: "workout",
        category: "workout",
        color_index: 0,
        tracking: "subtasks",
        unit: None,
        step_value: None,
        goal_min: Some(4.0),
        goal_ideal: None,
        frequency: "weekly",
        weekdays_mask: 2,
        time_of_day: Some("18:30"),
        start_date: "2026-08-16",
        status: "active",
        status_changed_at: None,
    },
    HabitSeed {
        id: 6,
        name: "Lower Body",
        kind: "workout",
        category: "workout",
        color_index: 0,
        tracking: "subtasks",
        unit: None,
        step_value: None,
        goal_min: None,
        goal_ideal: None,
        frequency: "weekly",
        weekdays_mask: 8,
        time_of_day: Some("18:30"),
        start_date: "2026-08-16",
        status: "active",
        status_changed_at: None,
    },
    HabitSeed {
        id: 7,
        name: "Full Body",
        kind: "workout",
        category: "workout",
        color_index: 0,
        tracking: "subtasks",
        unit: None,
        step_value: None,
        goal_min: None,
        goal_ideal: None,
        frequency: "weekly",
        weekdays_mask: 32,
        time_of_day: Some("18:30"),
        start_date: "2026-08-16",
        status: "active",
        status_changed_at: None,
    },
    // Alimentação: metas nulas; a meta de kcal vive só em `nutrition_goal` (D5).
    HabitSeed {
        id: 8,
        name: "Alimentação",
        kind: "food",
        category: "food",
        color_index: 1,
        tracking: "quantity",
        unit: Some("kcal"),
        step_value: None,
        goal_min: None,
        goal_ideal: None,
        frequency: "daily",
        weekdays_mask: 127,
        time_of_day: None,
        start_date: "2026-08-16",
        status: "active",
        status_changed_at: None,
    },
    // Hidratação: mínima 2.400 ml vem da decisão D3; step 250 é sugestão.
    HabitSeed {
        id: 9,
        name: "Hidratação",
        kind: "water",
        category: "water",
        color_index: 3,
        tracking: "counter",
        unit: Some("ml"),
        step_value: Some(250.0),
        goal_min: Some(2400.0),
        goal_ideal: Some(3000.0),
        frequency: "daily",
        weekdays_mask: 127,
        time_of_day: None,
        start_date: "2026-08-16",
        status: "active",
        status_changed_at: None,
    },
    HabitSeed {
        id: 10,
        name: "Leitura",
        kind: "reading",
        category: "reading",
        color_index: 5,
        tracking: "quantity",
        unit: Some("páginas"),
        step_value: None,
        goal_min: Some(10.0),
        goal_ideal: Some(20.0),
        frequency: "daily",
        weekdays_mask: 127,
        time_of_day: Some("21:30"),
        start_date: "2026-08-16",
        status: "active",
        status_changed_at: None,
    },
    HabitSeed {
        id: 11,
        name: "Corrida 5 km",
        kind: "workout",
        category: "workout",
        color_index: 0,
        tracking: "duration",
        unit: Some("min"),
        step_value: None,
        goal_min: None,
        goal_ideal: Some(30.0),
        frequency: "weekly",
        weekdays_mask: 20,
        time_of_day: None,
        start_date: "2026-08-16",
        status: "paused",
        status_changed_at: Some("2026-11-12T08:00:00"),
    },
    HabitSeed {
        id: 12,
        name: "Diário de gratidão",
        kind: "generic",
        category: "generic",
        color_index: 2,
        tracking: "checkbox",
        unit: None,
        step_value: None,
        goal_min: None,
        goal_ideal: None,
        frequency: "daily",
        weekdays_mask: 127,
        time_of_day: None,
        start_date: "2026-08-16",
        status: "paused",
        status_changed_at: Some("2026-11-03T08:00:00"),
    },
    HabitSeed {
        id: 13,
        name: "Duolingo",
        kind: "study",
        category: "study",
        color_index: 4,
        tracking: "counter",
        unit: Some("lição"),
        step_value: None,
        goal_min: None,
        goal_ideal: Some(1.0),
        frequency: "daily",
        weekdays_mask: 127,
        time_of_day: None,
        start_date: "2026-08-16",
        status: "archived",
        status_changed_at: Some("2026-09-14T08:00:00"),
    },
    // Jejum 16h: kind `generic` e category `food` de propósito (só pode haver um hábito
    // `food`, e aqui a duração é `habit_log.value`).
    HabitSeed {
        id: 14,
        name: "Jejum 16h",
        kind: "generic",
        category: "food",
        color_index: 1,
        tracking: "duration",
        unit: Some("h"),
        step_value: None,
        goal_min: None,
        goal_ideal: Some(16.0),
        frequency: "daily",
        weekdays_mask: 127,
        time_of_day: None,
        start_date: "2026-06-01",
        status: "archived",
        status_changed_at: Some("2026-08-02T08:00:00"),
    },
    HabitSeed {
        id: 15,
        name: "Sem telas após 22h",
        kind: "generic",
        category: "generic",
        color_index: 2,
        tracking: "checkbox",
        unit: None,
        step_value: None,
        goal_min: None,
        goal_ideal: None,
        frequency: "daily",
        weekdays_mask: 127,
        time_of_day: None,
        start_date: "2026-06-01",
        status: "archived",
        status_changed_at: Some("2026-07-20T08:00:00"),
    },
];

fn insert_habits(tx: &Transaction<'_>, ctx: &Ctx) -> Result<(), StorageError> {
    let mut stmt = tx.prepare(
        "INSERT INTO habit (id, name, kind, category, icon, color_index, tracking, unit, \
         step_value, goal_min, goal_ideal, frequency, weekdays_mask, time_of_day, start_date, \
         status, status_changed_at, sort_order, created_at, updated_at) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, \
         ?18, ?19, ?20)",
    )?;
    for habit in &HABITS {
        let created_at = ctx.stamp_str(&format!("{}T08:00:00", habit.start_date))?;
        let changed_at = habit
            .status_changed_at
            .map(|text| ctx.stamp_str(text))
            .transpose()?;
        let updated_at = changed_at.clone().unwrap_or_else(|| created_at.clone());
        stmt.execute(params![
            habit.id,
            habit.name,
            habit.kind,
            habit.category,
            format!("cat-{}", habit.category),
            habit.color_index,
            habit.tracking,
            habit.unit,
            habit.step_value,
            habit.goal_min,
            habit.goal_ideal,
            habit.frequency,
            habit.weekdays_mask,
            habit.time_of_day,
            ctx.date_str(habit.start_date)?,
            habit.status,
            changed_at,
            habit.id - 1,
            created_at,
            updated_at,
        ])?;
    }
    Ok(())
}

// ------------------------------------------------------------------ períodos de status

struct PeriodSeed {
    habit_id: i64,
    status: &'static str,
    from_date: &'static str,
    to_date: Option<&'static str>,
}

/// Períodos dos hábitos 11 a 15. Os hábitos 1 a 10 têm um único período `active` aberto desde
/// 2026-08-16. `habit.status` é o status do período aberto.
const CHANGED_PERIODS: [PeriodSeed; 10] = [
    PeriodSeed {
        habit_id: 11,
        status: "active",
        from_date: "2026-08-16",
        to_date: Some("2026-11-11"),
    },
    PeriodSeed {
        habit_id: 11,
        status: "paused",
        from_date: "2026-11-12",
        to_date: None,
    },
    PeriodSeed {
        habit_id: 12,
        status: "active",
        from_date: "2026-08-16",
        to_date: Some("2026-11-02"),
    },
    PeriodSeed {
        habit_id: 12,
        status: "paused",
        from_date: "2026-11-03",
        to_date: None,
    },
    PeriodSeed {
        habit_id: 13,
        status: "active",
        from_date: "2026-08-16",
        to_date: Some("2026-09-13"),
    },
    PeriodSeed {
        habit_id: 13,
        status: "archived",
        from_date: "2026-09-14",
        to_date: None,
    },
    PeriodSeed {
        habit_id: 14,
        status: "active",
        from_date: "2026-06-01",
        to_date: Some("2026-08-01"),
    },
    PeriodSeed {
        habit_id: 14,
        status: "archived",
        from_date: "2026-08-02",
        to_date: None,
    },
    PeriodSeed {
        habit_id: 15,
        status: "active",
        from_date: "2026-06-01",
        to_date: Some("2026-07-19"),
    },
    PeriodSeed {
        habit_id: 15,
        status: "archived",
        from_date: "2026-07-20",
        to_date: None,
    },
];

fn insert_status_periods(tx: &Transaction<'_>, ctx: &Ctx) -> Result<(), StorageError> {
    let mut stmt = tx.prepare(
        "INSERT INTO habit_status_period (habit_id, status, from_date, to_date) \
         VALUES (?1, ?2, ?3, ?4)",
    )?;
    for habit_id in 1..=10_i64 {
        stmt.execute(params![
            habit_id,
            "active",
            ctx.date_str("2026-08-16")?,
            None::<String>
        ])?;
    }
    for period in &CHANGED_PERIODS {
        stmt.execute(params![
            period.habit_id,
            period.status,
            ctx.date_str(period.from_date)?,
            period.to_date.map(|text| ctx.date_str(text)).transpose()?,
        ])?;
    }
    Ok(())
}

// ------------------------------------------------------------------ subtarefas

struct SubtaskSeed {
    id: i64,
    habit_id: i64,
    position: i64,
    name: &'static str,
    detail: &'static str,
}

/// Upper Body (ids 1 a 5, §7), Lower Body (6 a 11) e Full Body (12 a 18, sugestão).
const SUBTASKS: [SubtaskSeed; 18] = [
    SubtaskSeed {
        id: 1,
        habit_id: 5,
        position: 1,
        name: "Supino reto",
        detail: "4 séries × 10 · 60 kg",
    },
    SubtaskSeed {
        id: 2,
        habit_id: 5,
        position: 2,
        name: "Supino inclinado",
        detail: "3 séries × 12 · 22 kg",
    },
    SubtaskSeed {
        id: 3,
        habit_id: 5,
        position: 3,
        name: "Remada curvada",
        detail: "4 séries × 10 · 50 kg",
    },
    SubtaskSeed {
        id: 4,
        habit_id: 5,
        position: 4,
        name: "Desenvolvimento",
        detail: "3 séries × 12 · 18 kg",
    },
    SubtaskSeed {
        id: 5,
        habit_id: 5,
        position: 5,
        name: "Rosca direta",
        detail: "3 séries × 12 · 14 kg",
    },
    SubtaskSeed {
        id: 6,
        habit_id: 6,
        position: 1,
        name: "Agachamento livre",
        detail: "4 séries × 8",
    },
    SubtaskSeed {
        id: 7,
        habit_id: 6,
        position: 2,
        name: "Leg press 45°",
        detail: "4 séries × 12",
    },
    SubtaskSeed {
        id: 8,
        habit_id: 6,
        position: 3,
        name: "Cadeira extensora",
        detail: "3 séries × 12",
    },
    SubtaskSeed {
        id: 9,
        habit_id: 6,
        position: 4,
        name: "Mesa flexora",
        detail: "3 séries × 12",
    },
    SubtaskSeed {
        id: 10,
        habit_id: 6,
        position: 5,
        name: "Stiff",
        detail: "3 séries × 10",
    },
    SubtaskSeed {
        id: 11,
        habit_id: 6,
        position: 6,
        name: "Panturrilha em pé",
        detail: "4 séries × 15",
    },
    SubtaskSeed {
        id: 12,
        habit_id: 7,
        position: 1,
        name: "Agachamento livre",
        detail: "3 séries × 8",
    },
    SubtaskSeed {
        id: 13,
        habit_id: 7,
        position: 2,
        name: "Supino reto",
        detail: "3 séries × 8",
    },
    SubtaskSeed {
        id: 14,
        habit_id: 7,
        position: 3,
        name: "Remada curvada",
        detail: "3 séries × 10",
    },
    SubtaskSeed {
        id: 15,
        habit_id: 7,
        position: 4,
        name: "Desenvolvimento",
        detail: "3 séries × 10",
    },
    SubtaskSeed {
        id: 16,
        habit_id: 7,
        position: 5,
        name: "Levantamento terra romeno",
        detail: "3 séries × 8",
    },
    SubtaskSeed {
        id: 17,
        habit_id: 7,
        position: 6,
        name: "Barra fixa",
        detail: "3 séries × 6",
    },
    SubtaskSeed {
        id: 18,
        habit_id: 7,
        position: 7,
        name: "Prancha",
        detail: "3 × 45 s",
    },
];

fn insert_subtasks(tx: &Transaction<'_>) -> Result<(), StorageError> {
    let mut stmt = tx.prepare(
        "INSERT INTO subtask (id, habit_id, position, name, detail) VALUES (?1, ?2, ?3, ?4, ?5)",
    )?;
    for subtask in &SUBTASKS {
        stmt.execute(params![
            subtask.id,
            subtask.habit_id,
            subtask.position,
            subtask.name,
            subtask.detail
        ])?;
    }
    Ok(())
}

/// Ids das subtarefas de um hábito de treino.
fn subtask_ids(habit_id: i64) -> Vec<i64> {
    SUBTASKS
        .iter()
        .filter(|subtask| subtask.habit_id == habit_id)
        .map(|subtask| subtask.id)
        .collect()
}

// ------------------------------------------------------------------ lembretes e metas

/// Seção 3: nenhuma dependência no seed base; um lembrete por intervalo na Hidratação.
/// `time` = `window_start` e `only_if_pending` 1 são sugestões (pendência 10 em banco.md).
fn insert_reminders(tx: &Transaction<'_>) -> Result<(), StorageError> {
    tx.execute(
        "INSERT INTO reminder (id, habit_id, time, only_if_pending, enabled, interval_minutes, \
         window_start, window_end) VALUES (1, ?1, '09:00', 1, 1, 120, '09:00', '21:00')",
        params![WATER_HABIT_ID],
    )?;
    Ok(())
}

/// Seção 4: metas diárias de nutrição (§7). Fonte única da meta de kcal (D5).
const NUTRITION_GOALS: [(&str, f64); 5] = [
    ("kcal", 2400.0),
    ("protein", 160.0),
    ("carbs", 270.0),
    ("fat", 75.0),
    ("fiber", 30.0),
];

fn insert_nutrition_goals(tx: &Transaction<'_>) -> Result<(), StorageError> {
    let mut stmt =
        tx.prepare("INSERT INTO nutrition_goal (nutrient, daily_target) VALUES (?1, ?2)")?;
    for (nutrient, target) in NUTRITION_GOALS {
        stmt.execute(params![nutrient, target])?;
    }
    Ok(())
}

// ------------------------------------------------------------------ refeições salvas

type SavedMeal = (i64, &'static str, &'static [(&'static str, f64)]);

/// Seção 8. Nutriente sem linha = não informado (Pós-treino só tem kcal e protein).
const SAVED_MEALS: [SavedMeal; 4] = [
    (
        1,
        "Café padrão",
        &[
            ("kcal", 420.0),
            ("protein", 26.0),
            ("carbs", 38.0),
            ("fat", 18.0),
        ],
    ),
    (2, "Pós-treino", &[("kcal", 380.0), ("protein", 35.0)]),
    (
        3,
        "Marmita frango",
        &[
            ("kcal", 640.0),
            ("protein", 48.0),
            ("carbs", 70.0),
            ("fat", 14.0),
            ("fiber", 9.0),
        ],
    ),
    (
        4,
        "Sopa de legumes",
        &[("kcal", 180.0), ("carbs", 24.0), ("fiber", 6.0)],
    ),
];

fn insert_saved_meals(tx: &Transaction<'_>, ctx: &Ctx) -> Result<(), StorageError> {
    let created_at = ctx.stamp_str("2026-08-16T08:00:00")?;
    for (id, name, nutrients) in SAVED_MEALS {
        tx.execute(
            "INSERT INTO saved_meal (id, name, created_at) VALUES (?1, ?2, ?3)",
            params![id, name, created_at],
        )?;
        for (nutrient, amount) in nutrients {
            tx.execute(
                "INSERT INTO saved_meal_nutrient (saved_meal_id, nutrient, amount) \
                 VALUES (?1, ?2, ?3)",
                params![id, nutrient, amount],
            )?;
        }
    }
    Ok(())
}

// ------------------------------------------------------------------ gerador determinístico

/// SplitMix64: pequeno, determinístico e sem dependência. Cada dia tem a sua própria sequência
/// (semente fixa misturada com o índice do dia), então mudar um dia não altera os outros.
struct Rng(u64);

impl Rng {
    fn for_day(index: i64) -> Self {
        Rng(SEED ^ (index as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15))
    }

    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// Inteiro uniforme em `lo..=hi`.
    fn range(&mut self, lo: i64, hi: i64) -> i64 {
        let span = (hi - lo + 1) as u64;
        lo + (self.next_u64() % span) as i64
    }
}

/// Resultado esperado de um hábito num dia do histórico.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Level {
    /// Atinge a ideal.
    Ideal,
    /// Fica entre a mínima e a ideal (mínima atingida).
    Partial,
    /// Fica abaixo da mínima.
    Fail,
}

/// Dias sem metas cumpridas (seção 6, regra 2): exatamente um hábito programado termina abaixo
/// da mínima. Os demais atingem pelo menos a mínima.
const FAIL_DAYS: [(&str, i64); 7] = [
    ("2026-08-24", 5),  // Upper Body
    ("2026-09-09", 9),  // Hidratação
    ("2026-09-12", 8),  // Alimentação
    ("2026-10-17", 10), // Leitura
    ("2026-10-24", 1),  // Meditação
    ("2026-11-03", 2),  // Sono
    ("2026-11-17", 3),  // Estudos · Inglês
];

/// Upper Body nas segundas (seção 6, regra 4): data, subtarefas feitas e duração em minutos
/// (último `done_at` − primeiro `done_at`).
const UPPER_BODY_SESSIONS: [(&str, usize, i64); 4] = [
    ("2026-11-23", 5, 52),
    ("2026-11-16", 4, 47),
    ("2026-11-09", 5, 55),
    ("2026-11-02", 5, 50),
];

/// Hábitos que geram histórico: id, máscara de dias e último dia do período `active` (None =
/// ativo em toda a janela). Os hábitos 14 e 15 não geram linhas (regra 10).
const SCHEDULES: [(i64, u32, Option<&str>); 13] = [
    (1, 127, None),
    (2, 127, None),
    (3, 62, None),
    (4, 127, None),
    (5, 2, None),
    (6, 8, None),
    (7, 32, None),
    (8, 127, None),
    (9, 127, None),
    (10, 127, None),
    (11, 20, Some("2026-11-11")),
    (12, 127, Some("2026-11-02")),
    (13, 127, Some("2026-09-13")),
];

/// Hábitos com mínima menor que a ideal: candidatos a "parcial com meta mínima atingida".
const PARTIAL_CANDIDATES: [i64; 5] = [2, 10, 9, 8, UPPER_BODY_ID];

struct DayPlan {
    fail: Option<i64>,
    partial: Option<i64>,
}

impl DayPlan {
    fn level(&self, habit_id: i64) -> Level {
        if self.fail == Some(habit_id) {
            Level::Fail
        } else if self.partial == Some(habit_id) {
            Level::Partial
        } else {
            Level::Ideal
        }
    }
}

/// Tabelas fixas do histórico, com as datas já interpretadas.
struct Fixed {
    fail_days: Vec<(NaiveDate, i64)>,
    sessions: Vec<(NaiveDate, usize, i64)>,
    schedules: Vec<(i64, u32, Option<NaiveDate>)>,
}

impl Fixed {
    fn load() -> Result<Self, StorageError> {
        let fail_days = FAIL_DAYS
            .iter()
            .map(|(text, habit)| Ok((parse_date(text)?, *habit)))
            .collect::<Result<_, StorageError>>()?;
        let sessions = UPPER_BODY_SESSIONS
            .iter()
            .map(|(text, done, minutes)| Ok((parse_date(text)?, *done, *minutes)))
            .collect::<Result<_, StorageError>>()?;
        let schedules = SCHEDULES
            .iter()
            .map(|(id, mask, last)| {
                let last = last.map(parse_date).transpose()?;
                Ok((*id, *mask, last))
            })
            .collect::<Result<_, StorageError>>()?;
        Ok(Fixed {
            fail_days,
            sessions,
            schedules,
        })
    }

    /// Ids dos hábitos programados em `date` (dia da semana e período `active`).
    fn scheduled(&self, date: NaiveDate) -> Vec<i64> {
        let bit = 1_u32 << date.weekday().num_days_from_sunday();
        self.schedules
            .iter()
            .filter(|(_, mask, last)| mask & bit != 0 && last.is_none_or(|last| date <= last))
            .map(|(id, _, _)| *id)
            .collect()
    }

    fn session(&self, date: NaiveDate) -> Option<(usize, i64)> {
        self.sessions
            .iter()
            .find(|(day, _, _)| *day == date)
            .map(|(_, done, minutes)| (*done, *minutes))
    }

    fn plan(&self, index: i64, date: NaiveDate, scheduled: &[i64]) -> DayPlan {
        let fail = self
            .fail_days
            .iter()
            .find(|(day, _)| *day == date)
            .map(|(_, habit)| *habit);
        let session = self.session(date);
        let partial = if fail.is_some() {
            None
        } else if session.is_some_and(|(done, _)| done < 5) {
            Some(UPPER_BODY_ID)
        } else if index % 4 == 2 {
            // Cerca de um dia em cada quatro: um hábito fica entre a mínima e a ideal.
            let eligible: Vec<i64> = PARTIAL_CANDIDATES
                .iter()
                .copied()
                .filter(|id| scheduled.contains(id))
                .filter(|id| *id != UPPER_BODY_ID || session.is_none())
                .collect();
            let pick = (index / 4) as usize % eligible.len().max(1);
            eligible.get(pick).copied()
        } else {
            None
        };
        DayPlan { fail, partial }
    }
}

/// Valor de `habit_log.value` do dia, ou `None` quando não há linha (sem interação, ou hábito
/// cujo progresso vem de subtarefas, água ou refeições).
fn log_value(habit_id: i64, level: Level, rng: &mut Rng) -> Option<f64> {
    match habit_id {
        // Checkbox: marcado = 1; falha = sem linha.
        1 | 4 | 12 => (level != Level::Fail).then_some(1.0),
        // Sono, em horas: ideal 8h a 9h, parcial entre 7h e 8h, falha abaixo de 7h.
        2 => {
            let minutes = match level {
                Level::Ideal => rng.range(480, 540),
                Level::Partial => rng.range(420, 479),
                Level::Fail => rng.range(330, 410),
            };
            Some(minutes as f64 / 60.0)
        }
        // Estudos: mínima = ideal = 45 min.
        3 => Some(match level {
            Level::Fail => 20.0,
            Level::Ideal | Level::Partial => (45 + 5 * rng.range(0, 3)) as f64,
        }),
        10 => {
            let pages = match level {
                Level::Ideal => rng.range(20, 40),
                Level::Partial => rng.range(10, 19),
                Level::Fail => 4,
            };
            Some(pages as f64)
        }
        11 => Some(rng.range(30, 45) as f64),
        13 => Some(rng.range(1, 2) as f64),
        _ => None,
    }
}

fn insert_history(tx: &Transaction<'_>, ctx: &Ctx) -> Result<(), StorageError> {
    let fixed = Fixed::load()?;
    let start = parse_date(WINDOW_START)?;
    for (index, date) in start
        .iter_days()
        .take_while(|day| *day < REFERENCE_DATE)
        .enumerate()
    {
        let index = index as i64;
        let days_ago = REFERENCE_DATE.signed_duration_since(date).num_days();
        let mut rng = Rng::for_day(index);
        let scheduled = fixed.scheduled(date);
        let plan = fixed.plan(index, date, &scheduled);

        for &habit_id in &scheduled {
            if let Some(value) = log_value(habit_id, plan.level(habit_id), &mut rng) {
                insert_habit_log(tx, ctx, date, habit_id, value, 21 * 60)?;
            }
        }
        for habit_id in [5_i64, 6, 7] {
            if scheduled.contains(&habit_id) {
                let (done, minutes) = session_for(habit_id, &plan, fixed.session(date), &mut rng);
                insert_session(tx, ctx, date, habit_id, done, minutes, &mut rng)?;
            }
        }
        insert_water(tx, ctx, date, plan.level(WATER_HABIT_ID), &mut rng)?;
        let meals = generate_meals(index, days_ago, plan.level(FOOD_HABIT_ID), &mut rng);
        for meal in &meals {
            insert_meal(tx, ctx, date, meal)?;
        }
    }
    Ok(())
}

fn insert_habit_log(
    tx: &Transaction<'_>,
    ctx: &Ctx,
    date: NaiveDate,
    habit_id: i64,
    value: f64,
    updated_minute: i64,
) -> Result<(), StorageError> {
    tx.prepare_cached(
        "INSERT INTO habit_log (habit_id, date, value, manual_done, skipped, note, updated_at) \
         VALUES (?1, ?2, ?3, NULL, 0, NULL, ?4)",
    )?
    .execute(params![
        habit_id,
        ctx.date(date)?,
        value,
        ctx.stamp(date, updated_minute)?
    ])?;
    Ok(())
}

// ------------------------------------------------------------------ sessões de treino

/// Subtarefas feitas e duração (min) da sessão do dia. Upper Body segue a tabela fixa, a falha
/// (2 de 5) e o parcial (4 de 5); Lower e Full Body fazem todas.
fn session_for(
    habit_id: i64,
    plan: &DayPlan,
    fixed: Option<(usize, i64)>,
    rng: &mut Rng,
) -> (usize, i64) {
    let total = subtask_ids(habit_id).len();
    if let Some(session) = fixed {
        return session;
    }
    let minutes = rng.range(40, 58);
    match plan.level(habit_id) {
        Level::Fail => (2, minutes),
        Level::Partial => (4, minutes),
        Level::Ideal => (total, minutes),
    }
}

/// Marca as primeiras `done` subtarefas do hábito. O primeiro `done_at` cai por volta das 18:30 e
/// o último `minutes` minutos depois, então a duração derivada é exatamente `minutes`.
fn insert_session(
    tx: &Transaction<'_>,
    ctx: &Ctx,
    date: NaiveDate,
    habit_id: i64,
    done: usize,
    minutes: i64,
    rng: &mut Rng,
) -> Result<(), StorageError> {
    let start = 18 * 60 + 30 + rng.range(0, 10);
    let steps = done.saturating_sub(1).max(1) as i64;
    for (position, subtask_id) in subtask_ids(habit_id).into_iter().take(done).enumerate() {
        let minute = start + minutes * position as i64 / steps;
        tx.prepare_cached(
            "INSERT INTO subtask_log (subtask_id, date, done_at) VALUES (?1, ?2, ?3)",
        )?
        .execute(params![
            subtask_id,
            ctx.date(date)?,
            ctx.stamp(date, minute)?
        ])?;
    }
    Ok(())
}

// ------------------------------------------------------------------ água

/// Entradas de água do dia: (minuto do dia, ml). De 4 a 8 entradas entre 07:00 e 21:00, quase
/// sempre de 250 ou 500 ml. O total respeita o nível da Hidratação (≥ 3.000 ml na ideal, de
/// 2.400 a 2.999 ml na mínima, abaixo de 2.400 ml na falha), sorteado por rejeição.
fn pick_water(level: Level, rng: &mut Rng) -> Result<Vec<(i64, i64)>, StorageError> {
    for _ in 0..MAX_ATTEMPTS {
        let count = rng.range(4, 8);
        let amounts: Vec<i64> = (0..count)
            .map(|_| match rng.range(0, 99) {
                0..=41 => 250,
                42..=83 => 500,
                84..=91 => 100,
                _ => 1000,
            })
            .collect();
        let total: i64 = amounts.iter().sum();
        let accepted = match level {
            Level::Ideal => total >= 3000,
            Level::Partial => (2400..3000).contains(&total),
            Level::Fail => (1200..2400).contains(&total),
        };
        if accepted {
            let width = (21 * 60 - 7 * 60) / count;
            return Ok(amounts
                .into_iter()
                .enumerate()
                .map(|(slot, ml)| (7 * 60 + slot as i64 * width + rng.range(0, width - 1), ml))
                .collect());
        }
    }
    Err(StorageError::Seed(
        "o gerador não achou entradas de água para o nível do dia".to_owned(),
    ))
}

fn insert_water(
    tx: &Transaction<'_>,
    ctx: &Ctx,
    date: NaiveDate,
    level: Level,
    rng: &mut Rng,
) -> Result<(), StorageError> {
    for (minute, ml) in pick_water(level, rng)? {
        insert_water_entry(tx, ctx, date, minute, ml)?;
    }
    Ok(())
}

fn insert_water_entry(
    tx: &Transaction<'_>,
    ctx: &Ctx,
    date: NaiveDate,
    minute: i64,
    ml: i64,
) -> Result<(), StorageError> {
    tx.prepare_cached(
        "INSERT INTO water_entry (habit_id, date, time, ml, created_at) \
         VALUES (?1, ?2, ?3, ?4, ?5)",
    )?
    .execute(params![
        WATER_HABIT_ID,
        ctx.date(date)?,
        hm(minute),
        ml,
        ctx.stamp(date, minute)?
    ])?;
    Ok(())
}

// ------------------------------------------------------------------ refeições

struct MealRow {
    minute: i64,
    name: &'static str,
    description: Option<&'static str>,
    saved_meal_id: Option<i64>,
    /// Só os nutrientes informados: ausência de linha é "não informado", nunca 0.
    nutrients: Vec<(&'static str, f64)>,
}

/// Refeições do dia: nome, descrição (telas) e horário base em minutos.
const MEAL_SLOTS: [(&str, &str, i64); 4] = [
    (
        "Café da manhã",
        "Ovos mexidos, pão integral e café",
        7 * 60 + 40,
    ),
    (
        "Almoço",
        "Arroz, feijão, frango grelhado e salada",
        12 * 60 + 30,
    ),
    ("Lanche", "Iogurte natural com banana", 16 * 60),
    ("Jantar", "Peixe assado, legumes e batata", 19 * 60 + 45),
];

/// Dias (contados para trás a partir de hoje) em que o Lanche tem fibra 0 explícito: provam que
/// zero digitado é valor válido (seção 6, regra 7). Todos caem em dias com fibras informadas.
const EXPLICIT_ZERO_FIBER_DAYS_AGO: [i64; 3] = [9, 16, 19];

/// Refeições de um dia do histórico: de 3 a 4, com kcal total diária conforme o nível da
/// Alimentação (ideal 2.400 a 2.650, mínima 1.920 a 2.390, falha 1.500 a 1.890).
///
/// - Todas informam kcal, proteínas, carboidratos e gorduras.
/// - Fibras: informadas em 18 dos 30 dias de novembro (dias com `days_ago % 5` fora de 2 e 3);
///   nos dias sem fibras nenhuma refeição tem a linha. O Lanche não tem fibra, salvo o zero
///   explícito de [`EXPLICIT_ZERO_FIBER_DAYS_AGO`].
/// - Sódio e açúcar em poucos dias (`days_ago % 17 == 4`).
/// - Em um dia a cada três o café da manhã vem da refeição salva "Café padrão".
fn generate_meals(index: i64, days_ago: i64, level: Level, rng: &mut Rng) -> Vec<MealRow> {
    let total = match level {
        Level::Ideal => 2400 + 10 * rng.range(0, 25),
        Level::Partial => 1920 + 10 * rng.range(0, 47),
        Level::Fail => 1500 + 10 * rng.range(0, 39),
    };
    let shares: &[i64] = if rng.range(0, 2) == 0 {
        &[22, 33, 15, 30]
    } else {
        &[28, 45, 27]
    };
    let mut kcal: Vec<i64> = shares
        .iter()
        .map(|share| total * share / 1000 * 10)
        .collect();
    let rest: i64 = kcal.iter().sum::<i64>() - kcal[kcal.len() - 1];
    let last = kcal.len() - 1;
    kcal[last] = total - rest;

    let saved_breakfast = index % 3 == 0;
    if saved_breakfast {
        let diff = kcal[0] - 420;
        kcal[0] = 420;
        kcal[1] += diff;
    }

    let fiber_day = !matches!(days_ago % 5, 2 | 3);
    let extras_day = days_ago % 17 == 4;
    let mut meals = Vec::with_capacity(kcal.len());
    for (slot, kcal) in kcal.into_iter().enumerate() {
        let (name, description, base_minute) = MEAL_SLOTS[slot];
        let minute = base_minute + rng.range(-15, 15);
        if slot == 0 && saved_breakfast {
            meals.push(MealRow {
                minute,
                name: "Café padrão",
                description: None,
                saved_meal_id: Some(SAVED_BREAKFAST_ID),
                nutrients: vec![
                    ("kcal", 420.0),
                    ("protein", 26.0),
                    ("carbs", 38.0),
                    ("fat", 18.0),
                ],
            });
            continue;
        }
        let protein = kcal / 16 + rng.range(-2, 2);
        let carbs = kcal * 45 / 400 + rng.range(-3, 3);
        let fat = kcal / 30 + rng.range(-1, 1);
        let mut nutrients = vec![
            ("kcal", kcal as f64),
            ("protein", protein as f64),
            ("carbs", carbs as f64),
            ("fat", fat as f64),
        ];
        let fiber = match slot {
            0 => Some(rng.range(4, 6)),
            1 => Some(rng.range(8, 14)),
            3 => Some(rng.range(5, 9)),
            _ => EXPLICIT_ZERO_FIBER_DAYS_AGO
                .contains(&days_ago)
                .then_some(0),
        };
        if let Some(fiber) = fiber.filter(|_| fiber_day) {
            nutrients.push(("fiber", fiber as f64));
        }
        if extras_day && slot == 1 {
            nutrients.push(("sodium", rng.range(650, 900) as f64));
        }
        if extras_day && slot == 2 {
            nutrients.push(("sugar", rng.range(10, 24) as f64));
        }
        meals.push(MealRow {
            minute,
            name,
            description: Some(description),
            saved_meal_id: None,
            nutrients,
        });
    }
    meals
}

fn insert_meal(
    tx: &Transaction<'_>,
    ctx: &Ctx,
    date: NaiveDate,
    meal: &MealRow,
) -> Result<(), StorageError> {
    tx.prepare_cached(
        "INSERT INTO meal (habit_id, date, time, name, description, saved_meal_id, created_at) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
    )?
    .execute(params![
        FOOD_HABIT_ID,
        ctx.date(date)?,
        hm(meal.minute),
        meal.name,
        meal.description,
        meal.saved_meal_id,
        ctx.stamp(date, meal.minute)?
    ])?;
    let meal_id = tx.last_insert_rowid();
    for (nutrient, amount) in &meal.nutrients {
        tx.prepare_cached(
            "INSERT INTO meal_nutrient (meal_id, nutrient, amount) VALUES (?1, ?2, ?3)",
        )?
        .execute(params![meal_id, nutrient, amount])?;
    }
    Ok(())
}

// ------------------------------------------------------------------ hoje

/// Seção 5: registros de hoje, literais do §7 (16:40 na referência).
fn insert_today(tx: &Transaction<'_>, ctx: &Ctx) -> Result<(), StorageError> {
    let today = REFERENCE_DATE;
    let updated_minute = 16 * 60 + 40;

    // habit_log: Meditação, Sono (7h05), Inglês, Creatina e Leitura. Sem linha: hábito 5
    // (subtarefas), 8 e 9 (refeições e água) e os demais.
    for (habit_id, value) in [(1, 1.0), (2, 7.0833), (3, 45.0), (4, 1.0), (10, 20.0)] {
        insert_habit_log(tx, ctx, today, habit_id, value, updated_minute)?;
    }

    // subtask_log: Upper Body 3/5 (subtarefas 4 e 5 sem linha).
    for (subtask_id, minute) in [(1_i64, 16 * 60 + 12), (2, 16 * 60 + 21), (3, 16 * 60 + 33)] {
        tx.execute(
            "INSERT INTO subtask_log (subtask_id, date, done_at) VALUES (?1, ?2, ?3)",
            params![subtask_id, ctx.date(today)?, ctx.stamp(today, minute)?],
        )?;
    }

    // Refeições: o Lanche não tem linha de fiber (ausência, não 0).
    let meals = [
        MealRow {
            minute: 7 * 60 + 40,
            name: "Café da manhã",
            description: Some("Ovos mexidos, pão integral e café"),
            saved_meal_id: None,
            nutrients: vec![
                ("kcal", 420.0),
                ("protein", 26.0),
                ("carbs", 38.0),
                ("fat", 18.0),
                ("fiber", 5.0),
            ],
        },
        MealRow {
            minute: 12 * 60 + 30,
            name: "Almoço",
            description: Some("Arroz, feijão, frango grelhado e salada"),
            saved_meal_id: None,
            nutrients: vec![
                ("kcal", 720.0),
                ("protein", 52.0),
                ("carbs", 88.0),
                ("fat", 16.0),
                ("fiber", 13.0),
            ],
        },
        MealRow {
            minute: 16 * 60,
            name: "Lanche",
            description: Some("Iogurte natural com banana"),
            saved_meal_id: None,
            nutrients: vec![
                ("kcal", 340.0),
                ("protein", 20.0),
                ("carbs", 39.0),
                ("fat", 10.0),
            ],
        },
    ];
    for meal in &meals {
        insert_meal(tx, ctx, today, meal)?;
    }

    // Água: 1.750 ml em cinco toques.
    for (minute, ml) in [
        (7 * 60 + 30, 500),
        (9 * 60 + 45, 250),
        (12 * 60 + 40, 500),
        (15 * 60 + 10, 250),
        (16 * 60 + 20, 250),
    ] {
        insert_water_entry(tx, ctx, today, minute, ml)?;
    }
    Ok(())
}
