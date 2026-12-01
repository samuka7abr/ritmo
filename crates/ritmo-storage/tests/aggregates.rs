//! Agregados diários (migration 0400) contra SQLite: o cache é preenchido só com
//! dias fechados, devolve o mesmo que o cálculo ao vivo, e os triggers apagam o
//! que um registro ou a configuração tornou velho.
//!
//! Três níveis: a matriz de triggers em SQL puro (cada escrita e o que ela
//! apaga), o cache pela aplicação (preenche, é lido, invalida) e as contas da
//! tela Analytics sobre o seed (hoje = seg 30/11/2026).

use std::path::PathBuf;
use std::time::Instant;

use ritmo_app::testing::{at, date, time};
use ritmo_app::usecases::analytics::{clear_aggregates, ensure_aggregates, load_analytics};
use ritmo_app::usecases::checkin::toggle_checkbox;
use ritmo_app::usecases::habits::{get_habit, update_habit};
use ritmo_app::usecases::nutrition::{MealInput, add_meal, set_nutrition_goal};
use ritmo_app::usecases::today::day_summaries;
use ritmo_app::{App, FixedClock, NullPlatform};
use ritmo_domain::analytics::PeriodKind;
use ritmo_domain::habit::HabitKind;
use ritmo_domain::ids::HabitId;
use ritmo_domain::nutrition::{Nutrient, NutrientAmounts};
use ritmo_storage::seed::{self, REFERENCE_DATE};
use ritmo_storage::{Connection, SqliteStore, db, open_in_memory};

// ------------------------------------------------------------------ apoio

fn app_over(store: SqliteStore) -> App {
    App::new(
        Box::new(store),
        Box::new(FixedClock::new(at(date(2026, 11, 30), 10, 0))),
        Box::new(NullPlatform::new()),
    )
}

fn seeded_app() -> App {
    let store = SqliteStore::open_in_memory().expect("banco em memória");
    store.seed_reference(REFERENCE_DATE).expect("seed");
    app_over(store)
}

/// Banco de arquivo temporário, apagado no fim (duas conexões no mesmo banco,
/// uma da aplicação e outra do teste).
struct TempDb(PathBuf);

impl TempDb {
    fn new(name: &str) -> Self {
        let path = std::env::temp_dir().join(format!(
            "ritmo-aggregates-{}-{name}.db",
            std::process::id()
        ));
        let db = TempDb(path);
        db.remove();
        db
    }

    fn remove(&self) {
        for suffix in ["", "-wal", "-shm", "-journal"] {
            let mut file = self.0.clone().into_os_string();
            file.push(suffix);
            let _ = std::fs::remove_file(file);
        }
    }
}

impl Drop for TempDb {
    fn drop(&mut self) {
        self.remove();
    }
}

fn count(conn: &Connection, sql: &str) -> i64 {
    conn.query_row(sql, [], |row| row.get(0))
        .unwrap_or_else(|err| panic!("consulta falhou ({err}): {sql}"))
}

fn dates(conn: &Connection, table: &str) -> Vec<String> {
    let mut stmt = conn
        .prepare(&format!("SELECT DISTINCT date FROM {table} ORDER BY date"))
        .expect("consulta válida");
    stmt.query_map([], |row| row.get::<_, String>(0))
        .expect("consulta executa")
        .collect::<Result<_, _>>()
        .expect("linhas legíveis")
}

// ------------------------------------------------------------------ matriz de triggers

/// Seed e duas datas em cache (`2026-11-18` e `2026-11-19`) nas duas tabelas.
fn conn_with_cache() -> Connection {
    let mut conn = open_in_memory().expect("banco em memória");
    seed::seed(&mut conn, REFERENCE_DATE).expect("seed");
    conn.execute_batch(
        "INSERT INTO day_aggregate (date, scheduled, done, min_reached, perfect, goals_met, \
             neutral, percent) VALUES \
             ('2026-11-18', 3, 3, 3, 1, 1, 0, 100.0), ('2026-11-19', 3, 2, 3, 0, 1, 0, 66.6);
         INSERT INTO habit_day_aggregate (habit_id, date, state, min_reached) VALUES \
             (1, '2026-11-18', 'done', 1), (1, '2026-11-19', 'partial', 1);",
    )
    .expect("cache de teste");
    assert_eq!(count(&conn, "SELECT COUNT(*) FROM day_aggregate"), 2);
    conn
}

const BOTH: &[&str] = &["2026-11-18", "2026-11-19"];
const ONLY_19: &[&str] = &["2026-11-19"];
const NONE: &[&str] = &[];

/// Cada escrita e as datas que sobram no cache das duas tabelas.
const TRIGGER_CASES: &[(&str, &str, &[&str])] = &[
    // habit_log: só a data do registro.
    (
        "habit_log insert",
        "INSERT INTO habit_log (habit_id, date, value) VALUES (11, '2026-11-18', 30)",
        ONLY_19,
    ),
    (
        "habit_log update",
        "UPDATE habit_log SET value = 2 WHERE habit_id = 1 AND date = '2026-11-18'",
        ONLY_19,
    ),
    (
        "habit_log delete",
        "DELETE FROM habit_log WHERE habit_id = 1 AND date = '2026-11-18'",
        ONLY_19,
    ),
    // subtask_log.
    (
        "subtask_log insert",
        "INSERT INTO subtask_log (subtask_id, date, done_at) \
         VALUES (4, '2026-11-18', '2026-11-18T19:00:00')",
        ONLY_19,
    ),
    (
        "subtask_log update",
        "UPDATE subtask_log SET done_at = '2026-11-18T19:30:00' \
         WHERE subtask_id = 6 AND date = '2026-11-18'",
        ONLY_19,
    ),
    (
        "subtask_log delete",
        "DELETE FROM subtask_log WHERE subtask_id = 6 AND date = '2026-11-18'",
        ONLY_19,
    ),
    // water_entry.
    (
        "water_entry insert",
        "INSERT INTO water_entry (habit_id, date, time, ml) VALUES (9, '2026-11-18', '08:00', 250)",
        ONLY_19,
    ),
    (
        "water_entry update",
        "UPDATE water_entry SET ml = ml + 50 WHERE date = '2026-11-18'",
        ONLY_19,
    ),
    (
        "water_entry delete",
        "DELETE FROM water_entry WHERE date = '2026-11-18'",
        ONLY_19,
    ),
    (
        "water_entry moved to another date",
        "UPDATE water_entry SET date = '2026-11-19' WHERE id = \
         (SELECT MIN(id) FROM water_entry WHERE date = '2026-11-18')",
        NONE,
    ),
    // meal e meal_nutrient (a data é a da refeição).
    (
        "meal insert",
        "INSERT INTO meal (habit_id, date, time, name) VALUES (8, '2026-11-18', '22:00', 'Ceia')",
        ONLY_19,
    ),
    (
        "meal update",
        "UPDATE meal SET name = 'Outro' WHERE date = '2026-11-18'",
        ONLY_19,
    ),
    (
        "meal delete",
        "DELETE FROM meal WHERE date = '2026-11-18'",
        ONLY_19,
    ),
    (
        "meal_nutrient insert",
        "INSERT INTO meal_nutrient (meal_id, nutrient, amount) \
         SELECT MIN(id), 'sodium', 100 FROM meal WHERE date = '2026-11-18'",
        ONLY_19,
    ),
    (
        "meal_nutrient update",
        "UPDATE meal_nutrient SET amount = amount + 1 WHERE nutrient = 'kcal' AND meal_id = \
         (SELECT MIN(id) FROM meal WHERE date = '2026-11-18')",
        ONLY_19,
    ),
    (
        "meal_nutrient delete",
        "DELETE FROM meal_nutrient WHERE nutrient = 'kcal' AND meal_id = \
         (SELECT MIN(id) FROM meal WHERE date = '2026-11-18')",
        ONLY_19,
    ),
    // Configuração que define programação, metas ou estado: o cache todo.
    (
        "habit insert",
        "INSERT INTO habit (name, kind, category, icon, tracking, start_date) \
         VALUES ('Novo', 'generic', 'generic', 'cat-generic', 'checkbox', '2026-11-30')",
        NONE,
    ),
    (
        "habit goal changed",
        "UPDATE habit SET goal_min = 12 WHERE id = 10",
        NONE,
    ),
    (
        "habit weekdays changed",
        "UPDATE habit SET weekdays_mask = 62 WHERE id = 1",
        NONE,
    ),
    (
        "habit delete",
        "DELETE FROM habit WHERE id = 15",
        NONE,
    ),
    (
        "habit_status_period insert",
        "INSERT INTO habit_status_period (habit_id, status, from_date, to_date) \
         VALUES (4, 'paused', '2026-12-05', '2026-12-06')",
        NONE,
    ),
    (
        "habit_status_period update",
        "UPDATE habit_status_period SET from_date = '2026-08-17' WHERE habit_id = 4",
        NONE,
    ),
    (
        "habit_status_period delete",
        "DELETE FROM habit_status_period WHERE habit_id = 4",
        NONE,
    ),
    (
        "subtask insert",
        "INSERT INTO subtask (habit_id, position, name) VALUES (5, 6, 'Extra')",
        NONE,
    ),
    (
        "subtask update",
        "UPDATE subtask SET name = 'Outro nome' WHERE id = 1",
        NONE,
    ),
    (
        "subtask delete",
        "DELETE FROM subtask WHERE id = 18",
        NONE,
    ),
    (
        "nutrition_goal insert",
        "INSERT INTO nutrition_goal (nutrient, daily_target) VALUES ('sodium', 2000)",
        NONE,
    ),
    (
        "nutrition_goal update",
        "UPDATE nutrition_goal SET daily_target = 2500 WHERE nutrient = 'kcal'",
        NONE,
    ),
    (
        "nutrition_goal delete",
        "DELETE FROM nutrition_goal WHERE nutrient = 'fiber'",
        NONE,
    ),
    // O que não muda o resultado de nenhum dia não invalida nada.
    (
        "habit cosmetic fields",
        "UPDATE habit SET name = 'Outro nome', icon = 'cat-sleep', color_index = 3, \
         step_value = 2, time_of_day = '08:15', sort_order = 99, description = 'x', \
         unit = 'págs', updated_at = '2026-11-30T10:00:00' WHERE id = 1",
        BOTH,
    ),
    (
        "habit_dependency and reminder",
        "INSERT INTO habit_dependency (habit_id, depends_on_id) VALUES (2, 1); \
         UPDATE reminder SET enabled = 0 WHERE id = 1; \
         INSERT INTO setting (key, value) VALUES ('teste', '1')",
        BOTH,
    ),
];

#[test]
fn triggers_only_delete_what_a_write_made_stale() {
    for (name, sql, kept) in TRIGGER_CASES {
        let conn = conn_with_cache();
        conn.execute_batch(sql)
            .unwrap_or_else(|err| panic!("{name}: a escrita falhou ({err}): {sql}"));
        assert_eq!(dates(&conn, "day_aggregate"), *kept, "{name}: day_aggregate");
        assert_eq!(
            dates(&conn, "habit_day_aggregate"),
            *kept,
            "{name}: habit_day_aggregate"
        );
    }
}

#[test]
fn deleting_a_habit_cascades_to_its_aggregate_rows() {
    let conn = conn_with_cache();
    conn.execute_batch("DELETE FROM habit WHERE id = 1").expect("exclui");
    assert_eq!(count(&conn, "SELECT COUNT(*) FROM habit_day_aggregate"), 0);
}

#[test]
fn the_aggregate_tables_reject_impossible_rows() {
    let conn = conn_with_cache();
    let rejected = |sql: &str| {
        let result = conn.execute_batch(sql);
        assert!(result.is_err(), "deveria ser recusado: {sql}");
    };
    // concluídos acima da mínima atingida, e mínima acima dos programados.
    rejected(
        "INSERT INTO day_aggregate (date, scheduled, done, min_reached, perfect, goals_met, \
         neutral) VALUES ('2026-11-01', 3, 3, 2, 0, 0, 0)",
    );
    rejected(
        "INSERT INTO day_aggregate (date, scheduled, done, min_reached, perfect, goals_met, \
         neutral) VALUES ('2026-11-02', 2, 1, 3, 0, 0, 0)",
    );
    // hoje ("pending") e dias não programados não são gravados.
    rejected(
        "INSERT INTO habit_day_aggregate (habit_id, date, state, min_reached) \
         VALUES (1, '2026-11-03', 'pending', 0)",
    );
    // hábito inexistente.
    rejected(
        "INSERT INTO habit_day_aggregate (habit_id, date, state, min_reached) \
         VALUES (999, '2026-11-03', 'done', 1)",
    );
}

// ------------------------------------------------------------------ cache pela aplicação

fn cached_dates(app: &App) -> Vec<String> {
    app.store()
        .day_aggregates_between(date(2020, 1, 1), date(2030, 1, 1))
        .expect("lê")
        .iter()
        .map(|row| row.date.to_string())
        .collect()
}

#[test]
fn ensure_aggregates_fills_only_closed_days_and_matches_the_live_calculation() {
    let app = seeded_app();
    ensure_aggregates(&app, date(2026, 8, 16), date(2026, 12, 31)).expect("preenche");

    let cached = app
        .store()
        .day_aggregates_between(date(2026, 8, 16), date(2026, 12, 31))
        .expect("lê");
    // 16/08 a 29/11: 106 dias. Hoje (30/11) e o futuro nunca entram.
    assert_eq!(cached.len(), 106);
    assert_eq!(cached.last().map(|row| row.date), Some(date(2026, 11, 29)));

    // O cache devolve exatamente o que o cálculo ao vivo (domínio) dá.
    let live = day_summaries(&app, date(2026, 8, 16), date(2026, 11, 29)).expect("ao vivo");
    let from_cache: Vec<_> = cached.iter().map(|row| row.summary()).collect();
    assert_eq!(from_cache, live);

    // O resultado de cada hábito também: 8 programados numa segunda comum.
    let facts = app
        .store()
        .habit_day_aggregates_between(date(2026, 11, 23), date(2026, 11, 23))
        .expect("lê");
    assert_eq!(facts.len(), 8, "segunda 23/11: Corrida e Diário pausados");
    assert!(facts.iter().all(|fact| fact.date == date(2026, 11, 23)));
}

#[test]
fn ensure_aggregates_does_nothing_before_the_first_habit_and_is_idempotent() {
    let store = SqliteStore::open_in_memory().expect("banco em memória");
    let app = app_over(store);
    ensure_aggregates(&app, date(2026, 1, 1), date(2026, 11, 29)).expect("sem hábito");
    assert!(cached_dates(&app).is_empty());

    let app = seeded_app();
    ensure_aggregates(&app, date(2026, 1, 1), date(2026, 11, 29)).expect("preenche");
    let first = cached_dates(&app);
    // Do primeiro hábito (01/06, os arquivados) até ontem: 182 dias.
    assert_eq!(first.len(), 182);
    assert_eq!(first.first().map(String::as_str), Some("2026-06-01"));
    ensure_aggregates(&app, date(2026, 1, 1), date(2026, 11, 29)).expect("de novo");
    assert_eq!(cached_dates(&app), first);
}

#[test]
fn clear_aggregates_empties_the_cache_and_the_next_read_rebuilds_it() {
    let app = seeded_app();
    ensure_aggregates(&app, date(2026, 8, 16), date(2026, 11, 29)).expect("preenche");
    assert!(!cached_dates(&app).is_empty());
    clear_aggregates(&app).expect("limpa");
    assert!(cached_dates(&app).is_empty());
    assert!(app
        .store()
        .habit_day_aggregates_between(date(2020, 1, 1), date(2030, 1, 1))
        .expect("lê")
        .is_empty());
    ensure_aggregates(&app, date(2026, 8, 16), date(2026, 11, 29)).expect("refaz");
    assert!(cached_dates(&app).contains(&"2026-11-29".to_string()));
}

#[test]
fn a_log_written_on_a_past_day_invalidates_that_day_and_the_screen_recalculates_it() {
    let db = TempDb::new("log-invalidation");
    let store = SqliteStore::open(&db.0).expect("banco em arquivo");
    store.seed_reference(REFERENCE_DATE).expect("seed");
    let app = app_over(store);

    let before = load_analytics(&app, PeriodKind::Month).expect("lê");
    assert_eq!(before.completion.days, 29);
    let perfect_before = before.completion.perfect_days;
    assert_eq!(cached_dates(&app).len(), 182, "a leitura preencheu o cache");

    // 1) O cache é de fato lido: adulterar o dia 20/11 pela outra conexão muda a tela.
    let raw = Connection::open(&db.0).expect("segunda conexão");
    db::enable_foreign_keys(&raw).expect("foreign keys");
    let done_on_20 = count(
        &raw,
        "SELECT done FROM day_aggregate WHERE date = '2026-11-20'",
    );
    assert!(done_on_20 > 0, "20/11 tem hábitos concluídos no seed");
    raw.execute(
        "UPDATE day_aggregate SET done = 0, perfect = 0 WHERE date = '2026-11-20'",
        [],
    )
    .expect("adultera");
    let tampered = load_analytics(&app, PeriodKind::Month).expect("lê do cache");
    assert_eq!(
        i64::from(tampered.completion.done),
        i64::from(before.completion.done) - done_on_20,
        "o dia 20/11 veio do cache adulterado"
    );

    // 2) Gravar um registro naquele dia (pelo caso de uso) apaga só as linhas dele...
    toggle_checkbox(&app, HabitId(1), date(2026, 11, 20)).expect("desmarca Meditação");
    let left = cached_dates(&app);
    assert_eq!(left.len(), 181);
    assert!(!left.contains(&"2026-11-20".to_string()));
    assert!(left.contains(&"2026-11-19".to_string()));
    assert!(left.contains(&"2026-11-21".to_string()));

    // ...e a tela recalcula o dia a partir dos registros, sem o valor adulterado.
    let after = load_analytics(&app, PeriodKind::Month).expect("recalcula");
    assert_eq!(after.completion.days, 29);
    assert_eq!(cached_dates(&app).len(), 182);
    assert_eq!(
        after.completion.done,
        before.completion.done - 1,
        "o dia 20/11 foi recalculado dos registros, sem a Meditação e sem a adulteração"
    );
    assert!(after.completion.perfect_days <= perfect_before);
    assert_eq!(
        after.completion.goals_met_days,
        before.completion.goals_met_days - 1,
        "sem a Meditação, 20/11 deixa de cumprir as metas"
    );
}

#[test]
fn meals_goals_and_habit_edits_invalidate_through_the_use_cases() {
    let app = seeded_app();
    let reset = |app: &App| {
        ensure_aggregates(app, date(2026, 6, 1), date(2026, 11, 29)).expect("preenche");
        assert_eq!(cached_dates(app).len(), 182);
    };

    // Refeição num dia passado: só aquela data.
    reset(&app);
    let nutrients = NutrientAmounts::from_pairs(&[(Nutrient::Kcal, 500.0)]).expect("valores");
    add_meal(
        &app,
        date(2026, 11, 10),
        MealInput::new("Ceia", time(22, 0), nutrients),
    )
    .expect("refeição");
    assert_eq!(cached_dates(&app).len(), 181);
    assert!(!cached_dates(&app).contains(&"2026-11-10".to_string()));

    // Meta de kcal: define o estado da alimentação em todos os dias.
    reset(&app);
    set_nutrition_goal(&app, Nutrient::Kcal, Some(2600.0)).expect("meta");
    assert!(cached_dates(&app).is_empty());

    // Editar a meta mínima de um hábito: o histórico é recalculado (pendência 1 do banco).
    reset(&app);
    let leitura = get_habit(&app, HabitId(10)).expect("Leitura");
    assert_eq!(leitura.habit.kind, HabitKind::Reading);
    let mut write = leitura.to_write();
    write.config.goal_min = Some(15.0);
    update_habit(&app, HabitId(10), write).expect("edita");
    assert!(cached_dates(&app).is_empty());
}

// ------------------------------------------------------------------ a tela sobre o seed

#[test]
fn the_month_view_reproduces_the_seed() {
    let app = seeded_app();
    let view = load_analytics(&app, PeriodKind::Month).expect("lê");

    // Novembro até ontem: 29 dias, todos com hábito. Só 03/11 (Sono) e 17/11
    // (Estudos) abaixo da mínima.
    assert_eq!(view.closed.map(|c| c.days()), Some(29));
    assert_eq!(view.completion.days, 29);
    assert_eq!(view.completion.goals_met_days, 27);
    assert!(view.completion.perfect_days <= view.completion.goals_met_days);
    assert!(!view.empty);

    // Sequência e recorde do §7: 12 e 34.
    assert_eq!(
        (view.streaks.current, view.streaks.record),
        (12, 34),
        "sequência atual e recorde do seed"
    );

    // Taxa por hábito: do maior para o menor, com os pausados contando os dias que tiveram.
    let rates: Vec<f64> = view.habit_rates.iter().map(|h| h.rate.rate()).collect();
    assert!(rates.windows(2).all(|pair| pair[0] >= pair[1]), "{rates:?}");
    assert!(view.habit_rates.iter().any(|h| h.name == "Corrida 5 km"));
    assert!(view.habit_rates.iter().all(|h| h.name != "Duolingo"));

    // Metas quantitativas: Sono, Estudos e Leitura, na ordem de criação.
    let cards: Vec<&str> = view.quantities.iter().map(|c| c.name.as_str()).collect();
    assert_eq!(cards, ["Sono", "Estudos · Inglês", "Leitura"]);
    assert!(view.quantities.iter().all(|c| c.stats.average.is_some()));

    // Hidratação: meta de 3.000 ml; dias de novembro sem registro não existem no seed.
    let hydration = view.hydration.expect("hidratação");
    assert_eq!(hydration.goal_ml, Some(3000.0));
    assert_eq!(hydration.mean.days_informed, 29);
    assert_eq!(hydration.bars.len(), 30);
    assert!(hydration.bars[29].live, "hoje é a barra em andamento");

    // Alimentação: fibras informadas em 17 dos 29 dias fechados (o seed diz 18 de 30
    // contando hoje). O nutriente ausente nunca entrou como 0.
    let nutrition = view.nutrition.expect("alimentação");
    assert_eq!(nutrition.kcal_goal, Some(2400.0));
    assert_eq!(nutrition.kcal_mean.days_informed, 29);
    let fiber = nutrition
        .macros
        .iter()
        .find(|m| m.nutrient == Nutrient::Fiber)
        .expect("fibras");
    assert_eq!(fiber.mean.days_informed, 17);
    assert_eq!(fiber.mean.days_in_window, 29);
    assert!(fiber.mean.average.is_some_and(|avg| avg > 5.0));
}

#[test]
fn the_year_view_counts_the_habits_like_the_design() {
    let app = seeded_app();
    let view = load_analytics(&app, PeriodKind::Year).expect("lê");
    // "Hábitos criados 15, 3 arquivados" e 10 ativos.
    assert_eq!(view.habit_counts.created, 15);
    assert_eq!(view.habit_counts.archived_of_created, 3);
    assert_eq!(view.habit_counts.active, 10);
    assert_eq!(view.best_run.map(|run| run.length), Some(34));
    assert_eq!(view.heatmap.year, 2026);
    // 16/08 a 29/11 são 106 dias, 7 deles abaixo da mínima; antes disso só os hábitos
    // arquivados (não cumpridos) ou nenhum hábito.
    assert_eq!(view.heatmap.goals_met_days, 99);
}

#[test]
fn measure_the_screen_with_the_seed() {
    let app = seeded_app();
    for kind in PeriodKind::ALL {
        let cold = Instant::now();
        let view = load_analytics(&app, kind).expect("lê");
        let cold = cold.elapsed();
        let warm = Instant::now();
        let again = load_analytics(&app, kind).expect("lê de novo");
        let warm = warm.elapsed();
        assert_eq!(view, again, "o cache não muda o resultado");
        println!("analytics {kind:?}: frio {cold:?} (calcula e grava), quente {warm:?} (do cache)");
        // Teto grosseiro para pegar uma regressão absurda; a medição fica no println.
        assert!(warm.as_secs() < 5, "{kind:?} quente: {warm:?}");
    }
}
