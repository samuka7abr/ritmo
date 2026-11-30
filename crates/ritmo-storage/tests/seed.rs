//! O seed de docs/dados/seed.md carrega sem erro e reproduz as contagens, os registros de hoje,
//! o histórico (sequência 12, recorde 34) e os números das views. Hoje = seg 2026-11-30.

use chrono::{Datelike, NaiveDate};
use ritmo_storage::seed::{REFERENCE_DATE, seed};
use ritmo_storage::{Connection, StorageError, open_in_memory};
use rusqlite::types::FromSql;

const TODAY: &str = "2026-11-30";

fn seeded() -> Connection {
    let mut conn = open_in_memory().expect("banco em memória deve migrar");
    seed(&mut conn, REFERENCE_DATE).expect("seed deve carregar");
    conn
}

fn scalar<T: FromSql>(conn: &Connection, sql: &str) -> T {
    conn.query_row(sql, [], |row| row.get(0))
        .unwrap_or_else(|err| panic!("consulta falhou ({err}): {sql}"))
}

fn count(conn: &Connection, sql: &str) -> i64 {
    scalar(conn, sql)
}

/// Primeira coluna de cada linha, como texto (números e NULL viram texto).
fn column(conn: &Connection, sql: &str) -> Vec<String> {
    let mut stmt = conn.prepare(sql).expect("consulta válida");
    stmt.query_map([], |row| {
        Ok(match row.get_ref(0)? {
            rusqlite::types::ValueRef::Null => "NULL".to_owned(),
            rusqlite::types::ValueRef::Integer(n) => n.to_string(),
            rusqlite::types::ValueRef::Real(x) => x.to_string(),
            rusqlite::types::ValueRef::Text(t) => String::from_utf8_lossy(t).into_owned(),
            rusqlite::types::ValueRef::Blob(_) => "BLOB".to_owned(),
        })
    })
    .expect("consulta executa")
    .collect::<Result<_, _>>()
    .expect("linhas legíveis")
}

fn date(text: &str) -> NaiveDate {
    NaiveDate::parse_from_str(text, "%Y-%m-%d").expect("data válida")
}

// ------------------------------------------------------------------ contagens

#[test]
fn seed_counts_match_seed_md() {
    let conn = seeded();
    let expected = [
        ("habit", 15),
        ("habit_status_period", 20),
        ("subtask", 18),
        ("habit_dependency", 0),
        ("reminder", 1),
        ("nutrition_goal", 5),
        ("saved_meal", 4),
        ("saved_meal_nutrient", 14),
        ("template", 0),
        ("setting", 17),
        ("nutrient_def", 7),
    ];
    for (table, rows) in expected {
        assert_eq!(
            count(&conn, &format!("SELECT COUNT(*) FROM {table}")),
            rows,
            "{table}"
        );
    }
    for (habit, subtasks) in [(5, 5), (6, 6), (7, 7)] {
        assert_eq!(
            count(
                &conn,
                &format!("SELECT COUNT(*) FROM subtask WHERE habit_id = {habit}")
            ),
            subtasks,
            "subtarefas do hábito {habit}"
        );
    }
}

#[test]
fn habits_follow_seed_md_section_1() {
    let conn = seeded();
    assert_eq!(
        column(
            &conn,
            "SELECT status || ':' || COUNT(*) FROM habit GROUP BY status ORDER BY status"
        ),
        ["active:10", "archived:3", "paused:2"]
    );
    assert_eq!(
        column(&conn, "SELECT name FROM habit ORDER BY id"),
        [
            "Meditação",
            "Sono",
            "Estudos · Inglês",
            "Creatina",
            "Upper Body",
            "Lower Body",
            "Full Body",
            "Alimentação",
            "Hidratação",
            "Leitura",
            "Corrida 5 km",
            "Diário de gratidão",
            "Duolingo",
            "Jejum 16h",
            "Sem telas após 22h",
        ]
    );
    // Valores comuns: sort_order = id - 1, icon = cat-<category>, campos opcionais nulos.
    assert_eq!(
        count(
            &conn,
            "SELECT COUNT(*) FROM habit WHERE sort_order <> id - 1"
        ),
        0
    );
    assert_eq!(
        count(
            &conn,
            "SELECT COUNT(*) FROM habit WHERE icon <> 'cat-' || category"
        ),
        0
    );
    assert_eq!(
        count(
            &conn,
            "SELECT COUNT(*) FROM habit WHERE description IS NOT NULL OR month_days IS NOT NULL \
             OR end_date IS NOT NULL OR auto_complete <> 1"
        ),
        0
    );
    // Cores por categoria (tokens.color.habit-color-picker).
    assert_eq!(
        column(
            &conn,
            "SELECT category || ':' || color_index FROM habit GROUP BY category ORDER BY category"
        ),
        [
            "food:1",
            "generic:2",
            "reading:5",
            "sleep:7",
            "study:4",
            "water:3",
            "workout:0"
        ]
    );
    // Programação.
    assert_eq!(
        scalar::<i64>(&conn, "SELECT weekdays_mask FROM habit WHERE id = 3"),
        62
    );
    assert_eq!(
        column(
            &conn,
            "SELECT weekdays_mask FROM habit WHERE id IN (5, 6, 7) ORDER BY id"
        ),
        ["2", "8", "32"]
    );
    assert_eq!(
        scalar::<i64>(&conn, "SELECT weekdays_mask FROM habit WHERE id = 11"),
        20
    );
    assert_eq!(
        column(
            &conn,
            "SELECT COALESCE(time_of_day, '-') FROM habit WHERE id <= 10 ORDER BY id"
        ),
        [
            "07:00", "06:30", "08:00", "13:00", "18:30", "18:30", "18:30", "-", "-", "21:30"
        ]
    );
    // Jejum 16h: kind generic e category food de propósito (só um hábito `food`, D4).
    assert_eq!(
        column(
            &conn,
            "SELECT kind || '/' || category FROM habit WHERE id = 14"
        ),
        ["generic/food"]
    );
    assert_eq!(
        count(&conn, "SELECT COUNT(*) FROM habit WHERE kind = 'food'"),
        1
    );
    assert_eq!(
        count(&conn, "SELECT COUNT(*) FROM habit WHERE kind = 'water'"),
        1
    );
}

#[test]
fn goals_follow_decisions_d3_and_d5() {
    let conn = seeded();
    // Alimentação: metas nulas, a meta de kcal mora em nutrition_goal (D5).
    assert_eq!(
        count(
            &conn,
            "SELECT COUNT(*) FROM habit WHERE kind = 'food' AND goal_min IS NULL AND goal_ideal IS NULL"
        ),
        1
    );
    assert_eq!(
        scalar::<f64>(
            &conn,
            "SELECT daily_target FROM nutrition_goal WHERE nutrient = 'kcal'"
        ),
        2400.0
    );
    // Hidratação: mínima 2.400 (D3), ideal 3.000, passo 250.
    let water: (f64, f64, f64) = conn
        .query_row(
            "SELECT goal_min, goal_ideal, step_value FROM habit WHERE kind = 'water'",
            [],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .unwrap();
    assert_eq!(water, (2400.0, 3000.0, 250.0));
    // Sono em horas, 7 a 8; Upper Body: mínima 4 e ideal nula.
    let sleep: (String, f64, f64) = conn
        .query_row(
            "SELECT unit, goal_min, goal_ideal FROM habit WHERE id = 2",
            [],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .unwrap();
    assert_eq!(sleep, ("h".to_owned(), 7.0, 8.0));
    assert_eq!(
        count(
            &conn,
            "SELECT COUNT(*) FROM habit WHERE id = 5 AND goal_min = 4 AND goal_ideal IS NULL"
        ),
        1
    );
    assert_eq!(
        column(
            &conn,
            "SELECT nutrient || ':' || daily_target FROM nutrition_goal ORDER BY daily_target DESC"
        ),
        [
            "kcal:2400.0",
            "carbs:270.0",
            "protein:160.0",
            "fat:75.0",
            "fiber:30.0"
        ]
    );
}

#[test]
fn status_periods_follow_seed_md_and_match_the_habit_status() {
    let conn = seeded();
    assert_eq!(
        column(
            &conn,
            "SELECT habit_id || ' ' || status || ' ' || from_date || ' ' || COALESCE(to_date, 'NULL') \
             FROM habit_status_period WHERE habit_id >= 11 ORDER BY habit_id, from_date"
        ),
        [
            "11 active 2026-08-16 2026-11-11",
            "11 paused 2026-11-12 NULL",
            "12 active 2026-08-16 2026-11-02",
            "12 paused 2026-11-03 NULL",
            "13 active 2026-08-16 2026-09-13",
            "13 archived 2026-09-14 NULL",
            "14 active 2026-06-01 2026-08-01",
            "14 archived 2026-08-02 NULL",
            "15 active 2026-06-01 2026-07-19",
            "15 archived 2026-07-20 NULL",
        ]
    );
    assert_eq!(
        count(
            &conn,
            "SELECT COUNT(*) FROM habit_status_period WHERE habit_id <= 10 \
             AND status = 'active' AND from_date = '2026-08-16' AND to_date IS NULL"
        ),
        10
    );
    // Invariante 12: habit.status é o status do período aberto, e há um período aberto por hábito.
    assert_eq!(
        count(
            &conn,
            "SELECT COUNT(*) FROM habit h JOIN habit_status_period p \
             ON p.habit_id = h.id AND p.to_date IS NULL WHERE p.status <> h.status"
        ),
        0
    );
    assert_eq!(
        count(
            &conn,
            "SELECT COUNT(*) FROM habit_status_period WHERE to_date IS NULL"
        ),
        15
    );
    // O período anterior termina um dia antes do status_changed_at (seção 1).
    assert_eq!(
        count(
            &conn,
            "SELECT COUNT(*) FROM habit h JOIN habit_status_period p \
             ON p.habit_id = h.id AND p.to_date IS NOT NULL \
             WHERE date(substr(h.status_changed_at, 1, 10), '-1 day') <> p.to_date"
        ),
        0
    );
}

#[test]
fn hydration_reminder_is_an_interval_reminder() {
    let conn = seeded();
    assert_eq!(
        column(
            &conn,
            "SELECT habit_id || ' ' || time || ' ' || interval_minutes || ' ' || window_start || \
             ' ' || window_end || ' ' || enabled || ' ' || only_if_pending FROM reminder"
        ),
        ["9 09:00 120 09:00 21:00 1 1"]
    );
}

// ------------------------------------------------------------------ hoje

#[test]
fn today_records_match_seed_md_section_5() {
    let conn = seeded();
    assert_eq!(
        column(
            &conn,
            &format!(
                "SELECT habit_id || '=' || value FROM habit_log WHERE date = '{TODAY}' ORDER BY habit_id"
            )
        ),
        ["1=1.0", "2=7.0833", "3=45.0", "4=1.0", "10=20.0"]
    );
    assert_eq!(
        count(
            &conn,
            &format!(
                "SELECT COUNT(*) FROM habit_log WHERE date = '{TODAY}' \
                 AND (manual_done IS NOT NULL OR skipped <> 0 OR note IS NOT NULL)"
            )
        ),
        0
    );
    assert_eq!(
        column(
            &conn,
            &format!(
                "SELECT subtask_id || ' ' || done_at FROM subtask_log WHERE date = '{TODAY}' ORDER BY subtask_id"
            )
        ),
        [
            "1 2026-11-30T16:12:00",
            "2 2026-11-30T16:21:00",
            "3 2026-11-30T16:33:00",
        ]
    );
    assert_eq!(
        column(
            &conn,
            &format!("SELECT time || ' ' || name FROM meal WHERE date = '{TODAY}' ORDER BY time")
        ),
        ["07:40 Café da manhã", "12:30 Almoço", "16:00 Lanche"]
    );
    assert_eq!(
        column(
            &conn,
            &format!(
                "SELECT time || ' ' || ml FROM water_entry WHERE date = '{TODAY}' ORDER BY time"
            )
        ),
        [
            "07:30 500",
            "09:45 250",
            "12:40 500",
            "15:10 250",
            "16:20 250"
        ]
    );
}

#[test]
fn snack_has_no_fiber_row_and_nutrient_absence_is_never_stored_as_zero() {
    let conn = seeded();
    assert_eq!(
        column(
            &conn,
            &format!(
                "SELECT n.nutrient FROM meal m JOIN meal_nutrient n ON n.meal_id = m.id \
                 WHERE m.date = '{TODAY}' AND m.name = 'Lanche' ORDER BY n.nutrient"
            )
        ),
        ["carbs", "fat", "kcal", "protein"]
    );
    // Único zero admitido: fibra explícita (digitada). Nenhum outro nutriente guarda 0.
    assert_eq!(
        count(
            &conn,
            "SELECT COUNT(*) FROM meal_nutrient WHERE amount = 0 AND nutrient <> 'fiber'"
        ),
        0
    );
    assert!(
        count(
            &conn,
            "SELECT COUNT(*) FROM meal_nutrient WHERE amount = 0 AND nutrient = 'fiber'"
        ) >= 3,
        "zero explícito de fibra em pelo menos 3 refeições"
    );
    assert_eq!(
        count(
            &conn,
            "SELECT COUNT(*) FROM saved_meal_nutrient WHERE amount = 0"
        ),
        0
    );
}

#[test]
fn views_give_the_seed_numbers_for_today() {
    let conn = seeded();
    let water: (i64, i64) = conn
        .query_row(
            &format!("SELECT total_ml, entries FROM v_daily_water WHERE date = '{TODAY}'"),
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .unwrap();
    assert_eq!(water, (1750, 5));

    // total, refeições que informaram, refeições do dia.
    assert_eq!(
        column(
            &conn,
            &format!(
                "SELECT nutrient || ' ' || total || ' ' || meals_with_value || '/' || meals_in_day \
                 FROM v_daily_nutrient WHERE date = '{TODAY}' ORDER BY nutrient"
            )
        ),
        [
            "carbs 165.0 3/3",
            "fat 44.0 3/3",
            "fiber 18.0 2/3",
            "kcal 1480.0 3/3",
            "protein 98.0 3/3",
        ]
    );
}

#[test]
fn saved_meals_follow_seed_md_section_8() {
    let conn = seeded();
    assert_eq!(
        column(
            &conn,
            "SELECT s.name || ': ' || group_concat(n.nutrient || '=' || n.amount, ' ') \
             FROM saved_meal s JOIN saved_meal_nutrient n ON n.saved_meal_id = s.id \
             GROUP BY s.id ORDER BY s.id"
        ),
        [
            "Café padrão: kcal=420.0 protein=26.0 carbs=38.0 fat=18.0",
            "Pós-treino: kcal=380.0 protein=35.0",
            "Marmita frango: kcal=640.0 protein=48.0 carbs=70.0 fat=14.0 fiber=9.0",
            "Sopa de legumes: kcal=180.0 carbs=24.0 fiber=6.0",
        ]
    );
}

// ------------------------------------------------------------------ histórico

/// Resultado de um dia da janela, avaliado só pelas regras de `docs/dominio` aplicadas aos
/// dados gravados (o teste não usa o gerador).
struct Day {
    date: NaiveDate,
    below_minimum: Vec<i64>,
    partial: Vec<i64>,
}

fn evaluate_window(conn: &Connection) -> Vec<Day> {
    struct Habit {
        id: i64,
        kind: String,
        tracking: String,
        mask: i64,
        goal_min: Option<f64>,
        goal_ideal: Option<f64>,
    }
    let habits: Vec<Habit> = {
        let mut stmt = conn
            .prepare("SELECT id, kind, tracking, weekdays_mask, goal_min, goal_ideal FROM habit ORDER BY id")
            .unwrap();
        stmt.query_map([], |row| {
            Ok(Habit {
                id: row.get(0)?,
                kind: row.get(1)?,
                tracking: row.get(2)?,
                mask: row.get(3)?,
                goal_min: row.get(4)?,
                goal_ideal: row.get(5)?,
            })
        })
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap()
    };
    let kcal_goal: f64 = scalar(
        conn,
        "SELECT daily_target FROM nutrition_goal WHERE nutrient = 'kcal'",
    );

    let mut days = Vec::new();
    let mut day = date("2026-08-16");
    while day < REFERENCE_DATE {
        let iso = day.format("%Y-%m-%d").to_string();
        let bit = 1_i64 << day.weekday().num_days_from_sunday();
        let mut result = Day {
            date: day,
            below_minimum: Vec::new(),
            partial: Vec::new(),
        };
        for habit in &habits {
            let active: i64 = conn
                .query_row(
                    "SELECT COUNT(*) FROM habit_status_period WHERE habit_id = ?1 AND status = 'active' \
                     AND from_date <= ?2 AND (to_date IS NULL OR to_date >= ?2)",
                    rusqlite::params![habit.id, iso],
                    |row| row.get(0),
                )
                .unwrap();
            if habit.mask & bit == 0 || active == 0 {
                continue;
            }
            let subtasks = count(
                conn,
                &format!("SELECT COUNT(*) FROM subtask WHERE habit_id = {}", habit.id),
            ) as f64;
            let (progress, minimum, ideal) = match (habit.kind.as_str(), habit.tracking.as_str()) {
                ("water", _) => {
                    let ml = conn
                        .query_row(
                            "SELECT total_ml FROM v_daily_water WHERE date = ?1",
                            [&iso],
                            |r| r.get(0),
                        )
                        .unwrap_or(0.0);
                    let ideal = habit.goal_ideal.unwrap();
                    (ml, habit.goal_min.unwrap_or(ideal), ideal)
                }
                ("food", _) => {
                    let kcal = conn
                        .query_row(
                            "SELECT total FROM v_daily_nutrient WHERE date = ?1 AND nutrient = 'kcal'",
                            [&iso],
                            |r| r.get(0),
                        )
                        .unwrap_or(0.0);
                    (kcal, kcal_goal * 0.8, kcal_goal)
                }
                (_, "subtasks") => {
                    let done = count(
                        conn,
                        &format!(
                            "SELECT COUNT(*) FROM subtask_log l JOIN subtask s ON s.id = l.subtask_id \
                             WHERE s.habit_id = {} AND l.date = '{iso}'",
                            habit.id
                        ),
                    ) as f64;
                    let ideal = habit.goal_ideal.unwrap_or(subtasks);
                    (done, habit.goal_min.unwrap_or(ideal), ideal)
                }
                _ => {
                    let value = conn
                        .query_row(
                            "SELECT value FROM habit_log WHERE habit_id = ?1 AND date = ?2",
                            rusqlite::params![habit.id, iso],
                            |r| r.get(0),
                        )
                        .unwrap_or(0.0);
                    // Checkbox: mínima e ideal 1.
                    let ideal = habit.goal_ideal.unwrap_or(1.0);
                    (value, habit.goal_min.unwrap_or(ideal), ideal)
                }
            };
            if progress < minimum {
                result.below_minimum.push(habit.id);
            } else if progress < ideal {
                result.partial.push(habit.id);
            }
        }
        days.push(result);
        day = day.succ_opt().unwrap();
    }
    days
}

#[test]
fn history_reproduces_the_streak_map_of_seed_md_section_7() {
    let conn = seeded();
    let days = evaluate_window(&conn);
    assert_eq!(days.len(), 106, "de 2026-08-16 a 2026-11-29");

    // Cada dia sem metas cumpridas tem exatamente um hábito abaixo da mínima.
    let failures: Vec<(String, Vec<i64>)> = days
        .iter()
        .filter(|day| !day.below_minimum.is_empty())
        .map(|day| (day.date.to_string(), day.below_minimum.clone()))
        .collect();
    let expected: Vec<(String, Vec<i64>)> = [
        ("2026-08-24", 5),
        ("2026-09-09", 9),
        ("2026-09-12", 8),
        ("2026-10-17", 10),
        ("2026-10-24", 1),
        ("2026-11-03", 2),
        ("2026-11-17", 3),
    ]
    .into_iter()
    .map(|(day, habit)| (day.to_owned(), vec![habit]))
    .collect();
    assert_eq!(failures, expected);

    // Dias com metas cumpridas entre as falhas: 8, 15, 2, 34 (recorde), 6, 9, 13 e 12 (atual).
    let mut runs = vec![0];
    for day in &days {
        if day.below_minimum.is_empty() {
            *runs.last_mut().unwrap() += 1;
        } else {
            runs.push(0);
        }
    }
    assert_eq!(runs, [8, 15, 2, 34, 6, 9, 13, 12]);
    assert_eq!(runs.iter().max(), Some(&34), "recorde");
    assert_eq!(runs.last(), Some(&12), "sequência atual");
}

#[test]
fn history_exercises_partial_days_with_minimum_reached() {
    let conn = seeded();
    let days = evaluate_window(&conn);
    for habit in [2, 10, 9, 8, 5] {
        assert!(
            days.iter().any(|day| day.partial.contains(&habit)),
            "o hábito {habit} deveria ter dia parcial com mínima atingida"
        );
    }
    // Hábitos sem mínima menor que a ideal nunca ficam entre as duas.
    assert!(
        days.iter()
            .all(|day| day.partial.iter().all(|id| [2, 10, 9, 8, 5].contains(id)))
    );
    // Cerca de um dia em cada quatro entre os dias com metas cumpridas.
    let met = days
        .iter()
        .filter(|day| day.below_minimum.is_empty())
        .count();
    let with_partial = days
        .iter()
        .filter(|day| day.below_minimum.is_empty() && !day.partial.is_empty())
        .count();
    assert!(
        (met * 20 / 100..=met * 35 / 100).contains(&with_partial),
        "{with_partial} dias parciais em {met} dias cumpridos"
    );
}

#[test]
fn upper_body_mondays_reproduce_the_previous_sessions() {
    let conn = seeded();
    // (segunda, subtarefas feitas, duração derivada do done_at em minutos)
    for (day, done, minutes) in [
        ("2026-11-23", 5, 52),
        ("2026-11-16", 4, 47),
        ("2026-11-09", 5, 55),
        ("2026-11-02", 5, 50),
    ] {
        assert_eq!(date(day).weekday(), chrono::Weekday::Mon);
        let row: (i64, i64) = conn
            .query_row(
                "SELECT COUNT(*), (strftime('%s', MAX(l.done_at)) - strftime('%s', MIN(l.done_at))) / 60 \
                 FROM subtask_log l JOIN subtask s ON s.id = l.subtask_id \
                 WHERE s.habit_id = 5 AND l.date = ?1",
                [day],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .unwrap();
        assert_eq!(row, (done, minutes), "{day}");
    }
    // 2026-11-16: a Rosca direta (subtarefa 5) não foi feita.
    assert_eq!(
        count(
            &conn,
            "SELECT COUNT(*) FROM subtask_log WHERE subtask_id = 5 AND date = '2026-11-16'"
        ),
        0
    );
}

#[test]
fn fiber_is_informed_on_exactly_18_of_30_days_in_november() {
    let conn = seeded();
    assert_eq!(
        count(
            &conn,
            "SELECT COUNT(*) FROM v_daily_nutrient WHERE nutrient = 'fiber' \
             AND date BETWEEN '2026-11-01' AND '2026-11-30'"
        ),
        18
    );
    // Dia sem fibras: nenhuma refeição tem a linha; e hoje está entre os informados.
    assert_eq!(
        count(
            &conn,
            "SELECT COUNT(*) FROM meal m WHERE m.date BETWEEN '2026-11-01' AND '2026-11-30' \
             AND m.date NOT IN (SELECT date FROM v_daily_nutrient WHERE nutrient = 'fiber') \
             AND EXISTS (SELECT 1 FROM meal_nutrient n WHERE n.meal_id = m.id AND n.nutrient = 'fiber')"
        ),
        0
    );
    assert_eq!(
        count(
            &conn,
            "SELECT COUNT(*) FROM v_daily_nutrient WHERE nutrient = 'fiber' AND date = '2026-11-30'"
        ),
        1
    );
}

#[test]
fn every_history_meal_informs_energy_and_macros_and_extras_are_rare() {
    let conn = seeded();
    assert_eq!(
        count(
            &conn,
            "SELECT COUNT(*) FROM meal m WHERE (SELECT COUNT(*) FROM meal_nutrient n \
             WHERE n.meal_id = m.id AND n.nutrient IN ('kcal', 'protein', 'carbs', 'fat')) < 4"
        ),
        0
    );
    let extra_days = count(
        &conn,
        "SELECT COUNT(DISTINCT m.date) FROM meal m JOIN meal_nutrient n ON n.meal_id = m.id \
         WHERE n.nutrient IN ('sodium', 'sugar')",
    );
    assert!(
        (1..=10).contains(&extra_days),
        "{extra_days} dias com sódio ou açúcar"
    );
    // Refeições do histórico usam saved_meal_id (Café padrão) em algumas ocorrências.
    let from_saved = count(
        &conn,
        "SELECT COUNT(*) FROM meal WHERE saved_meal_id = 1 AND name = 'Café padrão'",
    );
    assert!(from_saved > 0);
    assert_eq!(
        count(
            &conn,
            "SELECT COUNT(*) FROM meal WHERE saved_meal_id IS NOT NULL"
        ),
        from_saved
    );
}

#[test]
fn history_meals_and_water_follow_the_daily_rules() {
    let conn = seeded();
    // Refeições: de 3 a 4 por dia; kcal diária de 1.920 a 2.650, exceto o dia em que a
    // Alimentação falhou (2026-09-12, abaixo de 1.920). Há dias acima de 2.400.
    assert_eq!(
        count(
            &conn,
            "SELECT COUNT(*) FROM (SELECT date FROM meal WHERE date < '2026-11-30' GROUP BY date \
             HAVING COUNT(*) NOT BETWEEN 3 AND 4)"
        ),
        0
    );
    assert_eq!(
        count(
            &conn,
            "SELECT COUNT(DISTINCT date) FROM meal WHERE date < '2026-11-30'"
        ),
        106
    );
    assert_eq!(
        column(
            &conn,
            "SELECT date FROM v_daily_nutrient WHERE nutrient = 'kcal' AND date < '2026-11-30' \
             AND (total < 1920 OR total > 2650) ORDER BY date"
        ),
        ["2026-09-12"]
    );
    assert!(
        scalar::<f64>(
            &conn,
            "SELECT total FROM v_daily_nutrient WHERE nutrient = 'kcal' AND date = '2026-09-12'"
        ) < 1920.0
    );
    assert!(
        count(
            &conn,
            "SELECT COUNT(*) FROM v_daily_nutrient WHERE nutrient = 'kcal' AND total > 2400"
        ) > 0
    );

    // Água: de 4 a 8 entradas por dia, entre 07:00 e 21:00; abaixo de 2.400 ml só no dia
    // em que a Hidratação falhou (2026-09-09).
    assert_eq!(
        count(
            &conn,
            "SELECT COUNT(*) FROM v_daily_water WHERE entries NOT BETWEEN 4 AND 8"
        ),
        0
    );
    assert_eq!(
        count(
            &conn,
            "SELECT COUNT(*) FROM water_entry WHERE time < '07:00' OR time > '21:00'"
        ),
        0
    );
    assert_eq!(
        column(
            &conn,
            "SELECT date FROM v_daily_water WHERE total_ml < 2400 AND date < '2026-11-30'"
        ),
        ["2026-09-09"]
    );
    assert_eq!(
        count(
            &conn,
            "SELECT COUNT(*) FROM water_entry WHERE ml NOT IN (100, 250, 500, 1000)"
        ),
        0
    );
}

#[test]
fn history_stays_inside_the_window_and_the_active_periods() {
    let conn = seeded();
    // Nada depois de hoje e nada antes de 2026-08-16 (invariante 6).
    // (o primeiro treino de Upper Body é a segunda 2026-08-17)
    for (table, first) in [
        ("habit_log", "2026-08-16"),
        ("subtask_log", "2026-08-17"),
        ("water_entry", "2026-08-16"),
        ("meal", "2026-08-16"),
    ] {
        assert_eq!(
            date_range(&conn, table),
            (first.to_owned(), TODAY.to_owned()),
            "{table}"
        );
    }

    let last_log = |habit: i64| -> String {
        scalar(
            &conn,
            &format!("SELECT MAX(date) FROM habit_log WHERE habit_id = {habit}"),
        )
    };
    assert_eq!(
        last_log(11),
        "2026-11-10",
        "Corrida (ter e qui): o período active acaba na quarta 2026-11-11, então o último treino é a terça 2026-11-10"
    );
    assert_eq!(last_log(12), "2026-11-02", "Diário de gratidão");
    assert_eq!(last_log(13), "2026-09-13", "Duolingo");
    assert_eq!(
        count(
            &conn,
            "SELECT COUNT(*) FROM habit_log WHERE habit_id IN (14, 15)"
        ),
        0,
        "Jejum 16h e Sem telas não geram linhas"
    );

    // Dias da semana programados (strftime %w: 0 = domingo).
    let weekdays = |sql: &str| column(&conn, sql);
    assert_eq!(
        weekdays(
            "SELECT DISTINCT strftime('%w', date) FROM habit_log WHERE habit_id = 3 ORDER BY 1"
        ),
        ["1", "2", "3", "4", "5"]
    );
    assert_eq!(
        weekdays(
            "SELECT DISTINCT strftime('%w', date) FROM habit_log WHERE habit_id = 11 ORDER BY 1"
        ),
        ["2", "4"]
    );
    for (habit, weekday) in [(5, "1"), (6, "3"), (7, "5")] {
        assert_eq!(
            weekdays(&format!(
                "SELECT DISTINCT strftime('%w', l.date) FROM subtask_log l \
                 JOIN subtask s ON s.id = l.subtask_id WHERE s.habit_id = {habit}"
            )),
            [weekday],
            "treino do hábito {habit}"
        );
    }
    // Hábitos de água, alimentação e treino não usam habit_log (o progresso vem de outras tabelas).
    assert_eq!(
        count(
            &conn,
            "SELECT COUNT(*) FROM habit_log WHERE habit_id IN (5, 6, 7, 8, 9)"
        ),
        0
    );
}

/// Primeira e última `date` de uma tabela de registros.
fn date_range(conn: &Connection, table: &str) -> (String, String) {
    conn.query_row(
        &format!("SELECT MIN(date), MAX(date) FROM {table}"),
        [],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )
    .unwrap()
}

#[test]
fn dates_and_timestamps_use_the_text_formats_of_banco_md() {
    let conn = seeded();
    const DATE: &str = "[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]";
    const TIMESTAMP: &str =
        "[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]T[0-9][0-9]:[0-9][0-9]:[0-9][0-9]";
    const TIME: &str = "[0-2][0-9]:[0-5][0-9]";
    let checks = [
        ("habit", "start_date", DATE),
        ("habit", "status_changed_at", TIMESTAMP),
        ("habit", "created_at", TIMESTAMP),
        ("habit", "updated_at", TIMESTAMP),
        ("habit_status_period", "from_date", DATE),
        ("habit_status_period", "to_date", DATE),
        ("habit_log", "date", DATE),
        ("habit_log", "updated_at", TIMESTAMP),
        ("subtask_log", "date", DATE),
        ("subtask_log", "done_at", TIMESTAMP),
        ("water_entry", "date", DATE),
        ("water_entry", "time", TIME),
        ("water_entry", "created_at", TIMESTAMP),
        ("meal", "date", DATE),
        ("meal", "time", TIME),
        ("meal", "created_at", TIMESTAMP),
        ("saved_meal", "created_at", TIMESTAMP),
    ];
    for (table, column, glob) in checks {
        assert_eq!(
            count(
                &conn,
                &format!(
                    "SELECT COUNT(*) FROM {table} WHERE {column} IS NOT NULL AND {column} NOT GLOB '{glob}'"
                )
            ),
            0,
            "{table}.{column}"
        );
    }
    // Timestamps vêm da data do registro, não do relógio do sistema (DEFAULT é só rede de segurança).
    assert_eq!(
        count(
            &conn,
            "SELECT COUNT(*) FROM meal WHERE substr(created_at, 1, 10) <> date"
        ),
        0
    );
    assert_eq!(
        count(
            &conn,
            "SELECT COUNT(*) FROM water_entry WHERE substr(created_at, 1, 10) <> date"
        ),
        0
    );
}

// ------------------------------------------------------------------ cascade com dados reais

#[test]
fn deleting_seeded_habits_cascades_through_their_records() {
    let conn = seeded();

    conn.execute("DELETE FROM habit WHERE id = 9", []).unwrap();
    assert_eq!(count(&conn, "SELECT COUNT(*) FROM water_entry"), 0);
    assert_eq!(count(&conn, "SELECT COUNT(*) FROM reminder"), 0);
    assert_eq!(
        count(
            &conn,
            "SELECT COUNT(*) FROM habit_status_period WHERE habit_id = 9"
        ),
        0
    );

    conn.execute("DELETE FROM habit WHERE id = 8", []).unwrap();
    assert_eq!(count(&conn, "SELECT COUNT(*) FROM meal"), 0);
    assert_eq!(count(&conn, "SELECT COUNT(*) FROM meal_nutrient"), 0);
    assert_eq!(
        count(&conn, "SELECT COUNT(*) FROM saved_meal"),
        4,
        "refeições salvas não pertencem ao hábito"
    );

    conn.execute("DELETE FROM habit WHERE id = 5", []).unwrap();
    assert_eq!(
        count(&conn, "SELECT COUNT(*) FROM subtask WHERE habit_id = 5"),
        0
    );
    assert_eq!(
        count(
            &conn,
            "SELECT COUNT(*) FROM subtask_log WHERE subtask_id <= 5"
        ),
        0
    );
    assert!(
        count(
            &conn,
            "SELECT COUNT(*) FROM subtask_log WHERE subtask_id > 5"
        ) > 0,
        "logs de Lower e Full Body ficam"
    );
    assert!(
        count(&conn, "SELECT COUNT(*) FROM habit_log") > 0,
        "logs dos outros hábitos ficam"
    );
}

// ------------------------------------------------------------------ pré-condições e determinismo

#[test]
fn seed_requires_an_empty_database() {
    let mut conn = seeded();
    let err = seed(&mut conn, REFERENCE_DATE).expect_err("segundo seed deve ser recusado");
    assert!(
        matches!(err, StorageError::SeedRequiresEmptyDatabase),
        "veio {err:?}"
    );
    assert_eq!(
        count(&conn, "SELECT COUNT(*) FROM habit"),
        15,
        "nada foi mesclado"
    );
}

#[test]
fn seed_rejects_a_today_that_breaks_the_week_alignment() {
    let mut conn = open_in_memory().unwrap();
    let err = seed(&mut conn, date("2026-12-01")).expect_err("dia da semana mudaria");
    assert!(
        matches!(err, StorageError::SeedDateNotAligned { .. }),
        "veio {err:?}"
    );
    assert_eq!(count(&conn, "SELECT COUNT(*) FROM habit"), 0);
}

#[test]
fn seed_is_deterministic() {
    let dump = |conn: &Connection| -> Vec<String> {
        let mut rows = Vec::new();
        for sql in [
            "SELECT habit_id || date || value FROM habit_log ORDER BY habit_id, date",
            "SELECT subtask_id || date || done_at FROM subtask_log ORDER BY subtask_id, date",
            "SELECT id || date || time || ml FROM water_entry ORDER BY id",
            "SELECT id || date || time || name || COALESCE(saved_meal_id, '-') FROM meal ORDER BY id",
            "SELECT meal_id || nutrient || amount FROM meal_nutrient ORDER BY meal_id, nutrient",
        ] {
            rows.extend(column(conn, sql));
        }
        rows
    };
    assert_eq!(dump(&seeded()), dump(&seeded()));
}

#[test]
fn seed_shifted_by_whole_weeks_moves_every_date_and_keeps_weekdays() {
    let mut shifted = open_in_memory().unwrap();
    seed(&mut shifted, date("2026-12-14")).expect("deslocamento de 14 dias");
    let original = seeded();

    assert_eq!(
        date_range(&shifted, "habit_log"),
        ("2026-08-30".to_owned(), "2026-12-14".to_owned())
    );
    assert_eq!(
        date_range(&original, "habit_log"),
        ("2026-08-16".to_owned(), "2026-11-30".to_owned())
    );
    // Mesma quantidade de registros e mesmos números do dia "hoje".
    for table in [
        "habit_log",
        "subtask_log",
        "water_entry",
        "meal",
        "meal_nutrient",
    ] {
        assert_eq!(
            count(&shifted, &format!("SELECT COUNT(*) FROM {table}")),
            count(&original, &format!("SELECT COUNT(*) FROM {table}")),
            "{table}"
        );
    }
    assert_eq!(
        scalar::<i64>(
            &shifted,
            "SELECT total_ml FROM v_daily_water WHERE date = '2026-12-14'"
        ),
        1750
    );
    assert_eq!(
        scalar::<String>(&shifted, "SELECT strftime('%w', MAX(date)) FROM habit_log"),
        "1",
        "hoje continua segunda-feira"
    );
    assert_eq!(
        scalar::<String>(&shifted, "SELECT start_date FROM habit WHERE id = 14"),
        "2026-06-15"
    );
}
