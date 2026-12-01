//! Analytics: agregados diários e os números da tela
//! (docs/telas/analytics.md, docs/arquitetura/performance.md).
//!
//! - **Agregados.** `ensure_aggregates` preenche o cache dos dias FECHADOS que
//!   faltam (resumo do dia e resultado de cada hábito no dia) calculando com o
//!   domínio (`RangeData`, o mesmo motor do Dashboard) e gravando pela porta
//!   `AggregateRepo`. Hoje nunca é gravado: é calculado ao vivo. A invalidação
//!   é dos triggers da migration 0400 (SQLite): nenhum caso de uso de escrita
//!   precisa avisar o cache. `clear_aggregates` apaga tudo (importar backup).
//! - **Tela.** `load_analytics` devolve todos os números de um período em
//!   unidades canônicas (ml, kcal), sem texto formatado. Só dias fechados entram
//!   em taxas e médias; o dia neutro (D8) fica fora de todo denominador.
//!
//! O cálculo roda na thread de UI, lendo os agregados (`App` não é `Sync`):
//! com o cache cheio leva menos de um quadro mesmo com anos de histórico. O
//! cache vazio é caro, e a composição o aquece numa thread própria com
//! `warm_up` (docs/arquitetura/performance.md, docs/pendencias.md#analytics-thread-da-ui).

use std::collections::{BTreeMap, BTreeSet};

use chrono::{Datelike, NaiveDate, Weekday};
use ritmo_domain::analytics::{
    BestRun, Bucket, CompletionStats, DateRange, EvolutionWindow, GoalDays, Granularity,
    HabitCounts, HabitDayFact, HabitRate, InformedMean, PeriodKind, PeriodPair, QuantityStats,
    WeekRate, WeekdayRate, bar_granularity, best_run, best_weekday, bucket_series, closed_range,
    comparison_window, completion_stats, days_reaching_goal, evolution_window, habit_counts,
    habit_rates, heatmap_start, informed_mean, quantity_stats, resolve_period, weekday_rates,
    weekly_rates,
};
use ritmo_domain::day::{DaySummary, Streaks, streaks as domain_streaks};
use ritmo_domain::habit::{Category, Habit, HabitKind, HabitStatus, Tracking};
use ritmo_domain::ids::HabitId;
use ritmo_domain::nutrition::Nutrient;
use ritmo_domain::state::HabitDayState;

use super::engine::RangeData;
use super::{settings, today};
use crate::app::App;
use crate::error::AppResult;
use crate::ports::aggregates::DayAggregate;

/// Cartões de "Metas quantitativas". PROVISÓRIO: até 3 hábitos ativos de
/// duração, quantidade ou contador, na ordem de criação, sem água e alimentação
/// (que têm seção própria).
pub const QUANTITY_CARDS: usize = 3;
/// Mini-barras de cada cartão.
pub const QUANTITY_RECENT_DAYS: usize = 10;
/// Macronutrientes de "Média vs meta", na ordem da tela.
pub const MACROS: [Nutrient; 4] = [
    Nutrient::Protein,
    Nutrient::Carbs,
    Nutrient::Fat,
    Nutrient::Fiber,
];

// ------------------------------------------------------------------ tipos da tela

/// Um hábito em "Taxa por hábito".
#[derive(Debug, Clone, PartialEq)]
pub struct HabitPerformance {
    pub habit_id: HabitId,
    pub name: String,
    pub category: Category,
    pub rate: HabitRate,
}

/// Um cartão de "Metas quantitativas".
#[derive(Debug, Clone, PartialEq)]
pub struct QuantityCard {
    pub habit_id: HabitId,
    pub name: String,
    pub category: Category,
    pub unit: Option<String>,
    pub goal_min: Option<f64>,
    pub goal_ideal: Option<f64>,
    pub stats: QuantityStats,
}

/// Heatmap do ano corrente (fixo, não segue o período escolhido).
#[derive(Debug, Clone, PartialEq)]
pub struct HeatmapView {
    pub year: i32,
    /// Primeiro dia da primeira coluna.
    pub start: NaiveDate,
    /// Resumos dos dias fechados do ano que têm resumo (antes do primeiro
    /// hábito não há).
    pub days: Vec<DaySummary>,
    /// Hoje, calculado ao vivo.
    pub today: DaySummary,
    /// Dias com metas cumpridas no ano (fechados e hoje, se já cumpriu).
    pub goals_met_days: u32,
}

/// Linha de evolução: o período atual e o anterior, em semanas.
#[derive(Debug, Clone, PartialEq)]
pub struct EvolutionView {
    pub window: EvolutionWindow,
    pub current: Vec<WeekRate>,
    pub previous: Vec<WeekRate>,
}

/// Macronutriente: média sobre os dias informados e a meta diária.
#[derive(Debug, Clone, PartialEq)]
pub struct MacroStat {
    pub nutrient: Nutrient,
    pub mean: InformedMean,
    pub goal: Option<f64>,
}

/// Seção Alimentação. Energia sempre em kcal (kJ é só exibição).
#[derive(Debug, Clone, PartialEq)]
pub struct NutritionView {
    pub kcal_goal: Option<f64>,
    pub kcal_mean: InformedMean,
    pub granularity: Granularity,
    pub kcal_bars: Vec<Bucket>,
    pub macros: Vec<MacroStat>,
}

/// Seção Hidratação. Água sempre em ml (oz é só exibição).
#[derive(Debug, Clone, PartialEq)]
pub struct HydrationView {
    pub goal_ml: Option<f64>,
    pub mean: InformedMean,
    pub previous_mean: InformedMean,
    /// Dias com a meta ideal atingida. `None` sem meta ou sem dias fechados.
    pub met: Option<GoalDays>,
    pub granularity: Granularity,
    pub bars: Vec<Bucket>,
}

/// Tudo que a tela Analytics mostra para um período.
#[derive(Debug, Clone, PartialEq)]
pub struct AnalyticsView {
    pub period: PeriodPair,
    pub today: NaiveDate,
    pub first_weekday: Weekday,
    /// Dias fechados do período (sem hoje). `None` se não há nenhum.
    pub closed: Option<DateRange>,
    /// Os primeiros dias do período anterior, do tamanho de `closed`.
    pub comparison: Option<DateRange>,
    /// Nenhum dia fechado com hábito programado: a tela mostra "—".
    pub empty: bool,
    pub completion: CompletionStats,
    pub previous_completion: CompletionStats,
    pub streaks: Streaks,
    /// Maior corrida dentro dos dias fechados do período (KPI `Maior streak` do Ano).
    pub best_run: Option<BestRun>,
    pub habit_counts: HabitCounts,
    pub heatmap: HeatmapView,
    pub evolution: EvolutionView,
    /// Segunda a domingo.
    pub weekdays: [WeekdayRate; 7],
    pub best_weekday: Option<Weekday>,
    pub habit_rates: Vec<HabitPerformance>,
    pub quantities: Vec<QuantityCard>,
    /// `None` sem hábito de alimentação.
    pub nutrition: Option<NutritionView>,
    /// `None` sem hábito de hidratação.
    pub hydration: Option<HydrationView>,
}

// ------------------------------------------------------------------ agregados

/// Garante o cache dos dias fechados de `from` a `to` (hoje e depois ficam de
/// fora): calcula e grava só os que faltam. Antes do primeiro hábito não há
/// nada a calcular. Idempotente.
pub fn ensure_aggregates(app: &App, from: NaiveDate, to: NaiveDate) -> AppResult<()> {
    let habits = app.store().habits()?;
    let Some(earliest) = habits.iter().map(|habit| habit.start_date).min() else {
        return Ok(());
    };
    load_closed(app, from.max(earliest), to, None).map(|_| ())
}

/// Garante o cache do que a tela lê com mais histórico: os dias fechados desde 1º de janeiro do
/// ano anterior (período Ano e a comparação com o ano anterior). Com o cache vazio é a leitura
/// mais cara (docs/arquitetura/performance.md); a composição roda isto numa thread própria ao
/// abrir o app.
///
/// Rodando numa conexão própria, uma escrita da UI pode cair entre a leitura do cache e a
/// gravação: o trigger apaga linhas que ainda não existem e o aquecimento grava por cima a linha
/// velha. Por isso a marca de escrita alheia (`foreign_write_marker`) é lida antes e depois; se
/// mudou, o cache todo é apagado e a tela recalcula o que precisar.
pub fn warm_up(app: &App) -> AppResult<()> {
    warm_up_observed(app, || {})
}

/// `warm_up` com `between` rodando depois de gravar o cache e antes de reler a marca. Só para
/// testes simularem a escrita de outra conexão nesse intervalo.
#[doc(hidden)]
pub fn warm_up_observed(app: &App, between: impl FnOnce()) -> AppResult<()> {
    let before = app.store().foreign_write_marker()?;
    let today = app.today();
    let from = NaiveDate::from_ymd_opt(today.year() - 1, 1, 1).unwrap_or(today);
    ensure_aggregates(app, from, today)?;
    between();
    if app.store().foreign_write_marker()? != before {
        clear_aggregates(app)?;
    }
    Ok(())
}

/// Apaga todo o cache de agregados. Quem substitui os dados (importar backup)
/// chama; o próximo acesso recalcula.
pub fn clear_aggregates(app: &App) -> AppResult<()> {
    app.store().clear_aggregates()
}

#[derive(Debug, Default)]
struct Closed {
    /// Resumo de cada dia fechado do intervalo, por data.
    days: Vec<DaySummary>,
    /// Resultado de cada hábito programado nos dias de `facts_window`.
    facts: Vec<HabitDayFact>,
}

/// Dias fechados de `from` a `to`: do cache, calculando e gravando os que
/// faltam. `facts_window` pede também o resultado por hábito nesses dias.
fn load_closed(
    app: &App,
    from: NaiveDate,
    to: NaiveDate,
    facts_window: Option<DateRange>,
) -> AppResult<Closed> {
    let today = app.today();
    let to = to.min(today.pred_opt().unwrap_or(today));
    if from > to {
        return Ok(Closed::default());
    }
    let store = app.store();
    let span = DateRange::new(from, to);

    let cached = store.day_aggregates_between(from, to)?;
    let present: BTreeSet<NaiveDate> = cached.iter().map(|row| row.date).collect();
    let missing: BTreeSet<NaiveDate> = span.iter().filter(|d| !present.contains(d)).collect();

    let mut days: BTreeMap<NaiveDate, DaySummary> =
        cached.iter().map(|row| (row.date, row.summary())).collect();
    let mut computed_facts = Vec::new();
    if let (Some(&first), Some(&last)) = (missing.first(), missing.last()) {
        let (rows, facts) = compute_days(app, first, last)?;
        let rows: Vec<DayAggregate> = rows
            .into_iter()
            .filter(|row| missing.contains(&row.date))
            .collect();
        let facts: Vec<HabitDayFact> = facts
            .into_iter()
            .filter(|fact| missing.contains(&fact.date))
            .collect();
        store.save_aggregates(&rows, &facts)?;
        for row in &rows {
            days.insert(row.date, row.summary());
        }
        computed_facts = facts;
    }

    let facts = match facts_window.and_then(|window| clip(window, span)) {
        Some(window) => {
            let mut facts = store.habit_day_aggregates_between(window.start, window.end)?;
            facts.retain(|fact| !missing.contains(&fact.date));
            facts.extend(
                computed_facts
                    .into_iter()
                    .filter(|fact| window.contains(fact.date)),
            );
            facts
        }
        None => Vec::new(),
    };
    Ok(Closed {
        days: days.into_values().collect(),
        facts,
    })
}

fn clip(window: DateRange, within: DateRange) -> Option<DateRange> {
    let start = window.start.max(within.start);
    let end = window.end.min(within.end);
    (start <= end).then_some(DateRange::new(start, end))
}

/// Calcula, com o domínio, o resumo de cada dia fechado de `from` a `to` e o
/// resultado de cada hábito programado. Nenhuma regra de estado é reescrita
/// aqui: tudo vem de `RangeData`.
fn compute_days(
    app: &App,
    from: NaiveDate,
    to: NaiveDate,
) -> AppResult<(Vec<DayAggregate>, Vec<HabitDayFact>)> {
    let today = app.today();
    let data = RangeData::load(app, from, to)?;
    let mut rows = Vec::new();
    let mut facts = Vec::new();
    for date in DateRange::new(from, to)
        .iter()
        .take_while(|date| *date < today)
    {
        let mut outcomes = Vec::new();
        for habit in data.habits() {
            let eval = data.evaluate(habit, date, today);
            if eval.outcome.state == HabitDayState::Unscheduled {
                continue;
            }
            outcomes.push(eval.outcome);
            facts.push(HabitDayFact {
                habit_id: habit.id,
                date,
                state: eval.outcome.state,
                min_reached: eval.outcome.min_reached,
                progress: (eval.progress.value > 0.0).then_some(eval.progress.value),
                goal_min: eval.goals.min,
                goal_ideal: eval.goals.ideal,
            });
        }
        rows.push(DayAggregate::from_summary(&DaySummary::from_outcomes(
            date, outcomes,
        )));
    }
    Ok((rows, facts))
}

// ------------------------------------------------------------------ a tela

/// `week.first_day` (0 = domingo ... 6 = sábado) como `Weekday`.
pub fn week_first_weekday(index: u8) -> Weekday {
    match index {
        1 => Weekday::Mon,
        2 => Weekday::Tue,
        3 => Weekday::Wed,
        4 => Weekday::Thu,
        5 => Weekday::Fri,
        6 => Weekday::Sat,
        _ => Weekday::Sun,
    }
}

/// Contexto comum às seções.
struct Ctx<'a> {
    app: &'a App,
    today: NaiveDate,
    first_weekday: Weekday,
    kind: PeriodKind,
    period: PeriodPair,
    closed: Option<DateRange>,
    comparison: Option<DateRange>,
}

/// Todos os números da tela para o período `kind`, lidos dos agregados.
pub fn load_analytics(app: &App, kind: PeriodKind) -> AppResult<AnalyticsView> {
    let today = app.today();
    let yesterday = today.pred_opt().unwrap_or(today);
    let first_weekday = week_first_weekday(settings::load_settings(app)?.week_first_day);
    let period = resolve_period(kind, today, first_weekday);
    let closed = closed_range(period.current, today);
    let comparison = comparison_window(period.previous, closed);
    let ctx = Ctx {
        app,
        today,
        first_weekday,
        kind,
        period,
        closed,
        comparison,
    };

    let habits = app.store().habits()?;
    let history = match habits.iter().map(|h| h.start_date).min() {
        Some(earliest) => load_closed(app, earliest, yesterday, closed)?,
        None => Closed::default(),
    };
    let today_summary = today::day_summary(app, today)?;

    let mut with_today = history.days.clone();
    with_today.push(today_summary);
    let streaks = domain_streaks(&with_today, today);

    let completion = closed
        .map(|window| completion_stats(&history.days, window))
        .unwrap_or_default();
    let previous_completion = comparison
        .map(|window| completion_stats(&history.days, window))
        .unwrap_or_default();

    let weekdays = match closed {
        Some(window) => weekday_rates(&history.days, window),
        None => weekday_rates(&[], DateRange::new(today, today)),
    };

    Ok(AnalyticsView {
        period,
        today,
        first_weekday,
        closed,
        comparison,
        empty: completion.is_empty(),
        completion,
        previous_completion,
        streaks,
        best_run: closed.and_then(|window| best_run(&history.days, window)),
        habit_counts: habit_counts(&habits, period.current, today),
        heatmap: heatmap(&ctx, &history, today_summary),
        evolution: evolution(&ctx, &history, yesterday),
        best_weekday: best_weekday(&weekdays),
        weekdays,
        habit_rates: performance(&habits, &history, closed),
        quantities: quantities(&habits, &history, closed),
        nutrition: nutrition(&ctx, &habits)?,
        hydration: hydration(&ctx, &habits)?,
    })
}

fn heatmap(ctx: &Ctx<'_>, history: &Closed, today_summary: DaySummary) -> HeatmapView {
    let year_period = resolve_period(PeriodKind::Year, ctx.today, ctx.first_weekday).current;
    let days: Vec<DaySummary> = history
        .days
        .iter()
        .filter(|day| year_period.contains(day.date))
        .copied()
        .collect();
    let goals_met = days
        .iter()
        .chain(std::iter::once(&today_summary))
        .filter(|day| day.goals_met())
        .count();
    HeatmapView {
        year: ctx.today.year(),
        start: heatmap_start(ctx.today.year(), ctx.today, ctx.first_weekday),
        days,
        today: today_summary,
        goals_met_days: u32::try_from(goals_met).unwrap_or(u32::MAX),
    }
}

fn evolution(ctx: &Ctx<'_>, history: &Closed, yesterday: NaiveDate) -> EvolutionView {
    let window = evolution_window(ctx.kind, ctx.period.current, ctx.today, ctx.first_weekday);
    let before = window
        .current_start
        .pred_opt()
        .unwrap_or(window.current_start);
    let current_eligible = match ctx.kind {
        PeriodKind::Week | PeriodKind::Month => DateRange::new(window.current_start, yesterday),
        PeriodKind::Year | PeriodKind::Custom => ctx
            .closed
            .unwrap_or(DateRange::new(window.current_start, before)),
    };
    EvolutionView {
        window,
        current: weekly_rates(
            &history.days,
            window.current_start,
            window.weeks,
            current_eligible,
        ),
        previous: weekly_rates(
            &history.days,
            window.previous_start,
            window.weeks,
            DateRange::new(window.previous_start, before),
        ),
        // o `previous` não passa de `before`: nenhuma semana se sobrepõe.
    }
}

fn performance(
    habits: &[Habit],
    history: &Closed,
    closed: Option<DateRange>,
) -> Vec<HabitPerformance> {
    let Some(window) = closed else {
        return Vec::new();
    };
    habit_rates(&history.facts, window)
        .into_iter()
        .filter_map(|rate| {
            let habit = habits.iter().find(|h| h.id == rate.habit_id)?;
            Some(HabitPerformance {
                habit_id: habit.id,
                name: habit.name.clone(),
                category: habit.category,
                rate,
            })
        })
        .collect()
}

fn quantities(habits: &[Habit], history: &Closed, closed: Option<DateRange>) -> Vec<QuantityCard> {
    let window = closed.unwrap_or(DateRange::new(NaiveDate::MAX, NaiveDate::MIN));
    let mut candidates: Vec<&Habit> = habits
        .iter()
        .filter(|habit| {
            habit.status == HabitStatus::Active
                && matches!(
                    habit.tracking,
                    Tracking::Counter | Tracking::Duration | Tracking::Quantity
                )
                && !matches!(habit.kind, HabitKind::Water | HabitKind::Food)
        })
        .collect();
    candidates.sort_by_key(|habit| habit.id);
    candidates
        .into_iter()
        .take(QUANTITY_CARDS)
        .map(|habit| QuantityCard {
            habit_id: habit.id,
            name: habit.name.clone(),
            category: habit.category,
            unit: habit.unit.clone(),
            goal_min: habit.goal_min,
            goal_ideal: habit.goal_ideal,
            stats: quantity_stats(&history.facts, habit.id, window, QUANTITY_RECENT_DAYS),
        })
        .collect()
}

/// A janela começando no mais tarde entre o início dela e o do hábito: antes do
/// hábito existir não há dia a contar.
fn tracked(range: Option<DateRange>, habit_start: NaiveDate) -> Option<DateRange> {
    let range = range?;
    let start = range.start.max(habit_start);
    (start <= range.end).then_some(DateRange::new(start, range.end))
}

/// Intervalo das barras: do início do período (ou do hábito) até hoje.
fn bars_window(ctx: &Ctx<'_>, habit_start: NaiveDate) -> Option<DateRange> {
    let start = ctx.period.current.start.max(habit_start);
    let end = ctx.period.current.end.min(ctx.today);
    (start <= end).then_some(DateRange::new(start, end))
}

/// De onde ler as séries diárias: do mais antigo entre o período e a comparação.
fn fetch_start(ctx: &Ctx<'_>) -> NaiveDate {
    ctx.comparison.map_or(ctx.period.current.start, |window| {
        window.start.min(ctx.period.current.start)
    })
}

fn series_of(rows: &[(NaiveDate, Nutrient, f64)], nutrient: Nutrient) -> Vec<(NaiveDate, f64)> {
    rows.iter()
        .filter(|(_, n, _)| *n == nutrient)
        .map(|(date, _, total)| (*date, *total))
        .collect()
}

fn nutrition(ctx: &Ctx<'_>, habits: &[Habit]) -> AppResult<Option<NutritionView>> {
    let Some(food) = habits.iter().find(|h| h.kind == HabitKind::Food) else {
        return Ok(None);
    };
    let store = ctx.app.store();
    let rows = store.nutrient_totals_between(fetch_start(ctx), ctx.today)?;
    let goals = store.nutrition_goals()?;
    let window = tracked(ctx.closed, food.start_date);

    let kcal = series_of(&rows, Nutrient::Kcal);
    let granularity = bar_granularity(ctx.kind);
    let kcal_bars = bars_window(ctx, food.start_date)
        .map(|bars| bucket_series(&kcal, bars, granularity, ctx.today, ctx.first_weekday))
        .unwrap_or_default();
    Ok(Some(NutritionView {
        kcal_goal: goals.target(Nutrient::Kcal),
        kcal_mean: informed_mean(&kcal, window),
        granularity,
        kcal_bars,
        macros: MACROS
            .iter()
            .map(|&nutrient| MacroStat {
                nutrient,
                mean: informed_mean(&series_of(&rows, nutrient), window),
                goal: goals.target(nutrient),
            })
            .collect(),
    }))
}

fn hydration(ctx: &Ctx<'_>, habits: &[Habit]) -> AppResult<Option<HydrationView>> {
    let Some(water) = habits.iter().find(|h| h.kind == HabitKind::Water) else {
        return Ok(None);
    };
    let values: Vec<(NaiveDate, f64)> = ctx
        .app
        .store()
        .water_totals_between(fetch_start(ctx), ctx.today)?
        .into_iter()
        .map(|(date, ml)| (date, ml as f64))
        .collect();
    let window = tracked(ctx.closed, water.start_date);
    let granularity = bar_granularity(ctx.kind);
    let goal = water.goal_ideal.filter(|goal| *goal > 0.0);
    Ok(Some(HydrationView {
        goal_ml: goal,
        mean: informed_mean(&values, window),
        previous_mean: informed_mean(&values, tracked(ctx.comparison, water.start_date)),
        met: goal
            .zip(window)
            .map(|(goal, window)| days_reaching_goal(&values, goal, window)),
        granularity,
        bars: bars_window(ctx, water.start_date)
            .map(|bars| bucket_series(&values, bars, granularity, ctx.today, ctx.first_weekday))
            .unwrap_or_default(),
    }))
}

#[cfg(test)]
mod tests {
    use chrono::TimeDelta;
    use ritmo_domain::nutrition::NutrientAmounts;
    use ritmo_domain::state::HabitDayState;

    use super::*;
    use crate::ports::NewWaterEntry;
    use crate::testing::{
        TestEnv, at, checkbox, counter, date, food_habit, test_env, time, water_habit,
    };
    use crate::usecases::checkin::{add_value, toggle_checkbox};
    use crate::usecases::habits::{create_habit, pause_habit};
    use crate::usecases::nutrition::{MealInput, add_meal, set_nutrition_goal};
    use crate::usecases::settings::update_settings;

    fn create(env: &TestEnv, write: crate::ports::habits::HabitWrite) -> HabitId {
        create_habit(&env.app, write).expect("cria o hábito")
    }

    fn month(env: &TestEnv) -> AnalyticsView {
        load_analytics(&env.app, PeriodKind::Month).expect("lê")
    }

    fn done_on(env: &TestEnv, habit: HabitId, days: &[u32]) {
        for day in days {
            toggle_checkbox(&env.app, habit, date(2026, 11, *day)).expect("marca");
        }
    }

    fn meal(env: &TestEnv, day: u32, pairs: &[(Nutrient, f64)]) {
        let nutrients = NutrientAmounts::from_pairs(pairs).expect("valores");
        add_meal(
            &env.app,
            date(2026, 11, day),
            MealInput::new("Refeição", time(12, 0), nutrients),
        )
        .expect("refeição");
    }

    #[test]
    fn an_empty_app_has_no_data_and_no_section() {
        let env = test_env();
        let view = month(&env);
        assert!(view.empty);
        assert_eq!(view.completion, CompletionStats::default());
        assert_eq!((view.streaks.current, view.streaks.record), (0, 0));
        assert!(view.habit_rates.is_empty());
        assert!(view.quantities.is_empty());
        assert!(view.nutrition.is_none());
        assert!(view.hydration.is_none());
        assert_eq!(view.heatmap.goals_met_days, 0);
        assert!(view.weekdays.iter().all(|w| w.rate.is_none()));
    }

    #[test]
    fn the_month_rate_counts_closed_days_only_and_leaves_today_out() {
        let env = test_env();
        let habit = create(&env, checkbox("Meditar"));
        done_on(&env, habit, &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10]);
        let view = month(&env);
        assert_eq!(view.period.current.days(), 30);
        assert_eq!(view.closed.map(|c| c.days()), Some(29));
        assert_eq!(view.completion.days, 29);
        assert_eq!((view.completion.done, view.completion.scheduled), (10, 29));
        assert_eq!(view.completion.perfect_days, 10);
        assert!(!view.empty);

        // Marcar hoje não muda os denominadores: só a sequência.
        toggle_checkbox(&env.app, habit, env.app.today()).expect("marca hoje");
        let view = month(&env);
        assert_eq!((view.completion.done, view.completion.scheduled), (10, 29));
        assert_eq!(view.streaks.current, 1);
        assert!(view.heatmap.today.is_perfect());
    }

    #[test]
    fn the_previous_period_is_compared_over_the_same_number_of_days() {
        let env = test_env();
        let mut write = checkbox("Meditar");
        write.config.start_date = date(2026, 10, 1);
        let habit = create(&env, write);
        for day in 1..=15 {
            toggle_checkbox(&env.app, habit, date(2026, 10, day)).expect("marca");
        }
        let view = month(&env);
        // Outubro tem 31 dias; a janela de comparação tem os 29 de novembro.
        assert_eq!(
            view.comparison,
            Some(DateRange::new(date(2026, 10, 1), date(2026, 10, 29)))
        );
        assert_eq!(view.previous_completion.days, 29);
        assert_eq!(view.previous_completion.perfect_days, 15);
        assert_eq!(view.completion.perfect_days, 0);
    }

    #[test]
    fn neutral_days_stay_out_of_every_denominator() {
        let env = test_env();
        let mut tuesdays = checkbox("Terça");
        tuesdays.config.frequency = ritmo_domain::habit::Frequency::Weekly;
        tuesdays.config.weekdays = ritmo_domain::habit::Weekdays(4);
        create(&env, tuesdays);
        let view = month(&env);
        // Terças de novembro até o dia 29: 3, 10, 17 e 24.
        assert_eq!(view.completion.days, 4);
        assert!(view.weekdays[0].rate.is_none(), "segunda é sempre neutra");
        assert_eq!(view.weekdays[1].days, 4);
    }

    #[test]
    fn a_paused_habit_keeps_the_days_it_had_and_loses_the_ones_after() {
        let env = test_env();
        let habit = create(&env, checkbox("Meditar"));
        done_on(&env, habit, &[1, 2, 3, 4, 5]);
        env.clock.set(at(date(2026, 11, 10), 9, 0));
        pause_habit(&env.app, habit).expect("pausa");
        env.clock.set(at(date(2026, 11, 30), 10, 0));

        let view = month(&env);
        // Ativo de 1 a 9: 5 feitos e 4 não cumpridos; a partir do dia 10, neutro (D1).
        assert_eq!(view.completion.days, 9);
        assert_eq!(view.habit_rates.len(), 1);
        assert_eq!(
            (
                view.habit_rates[0].rate.done,
                view.habit_rates[0].rate.scheduled
            ),
            (5, 9)
        );
        assert_eq!(view.habit_counts.active, 0);
    }

    #[test]
    fn habits_are_listed_from_the_highest_rate() {
        let env = test_env();
        let often = create(&env, checkbox("Muito"));
        let rarely = create(&env, checkbox("Pouco"));
        done_on(&env, often, &[1, 2, 3, 4]);
        done_on(&env, rarely, &[1]);
        let view = month(&env);
        let names: Vec<&str> = view.habit_rates.iter().map(|h| h.name.as_str()).collect();
        assert_eq!(names, vec!["Muito", "Pouco"]);
        assert_eq!(view.habit_rates[0].category, HabitKind::Generic);
    }

    #[test]
    fn quantity_cards_skip_water_and_food_and_stop_at_three() {
        let env = test_env();
        let first = create(&env, counter("Leitura A", Some(10.0), 20.0));
        create(&env, water_habit());
        create(&env, food_habit());
        let second = create(&env, counter("Leitura B", None, 30.0));
        create(&env, counter("Leitura C", None, 5.0));
        create(&env, counter("Leitura D", None, 5.0));
        add_value(&env.app, first, date(2026, 11, 28), 12.0).expect("soma");
        add_value(&env.app, first, date(2026, 11, 27), 20.0).expect("soma");

        let view = month(&env);
        let names: Vec<&str> = view.quantities.iter().map(|c| c.name.as_str()).collect();
        assert_eq!(names, vec!["Leitura A", "Leitura B", "Leitura C"]);
        let card = &view.quantities[0];
        assert_eq!(card.habit_id, first);
        // Só os dois dias com registro entram na média; o resto é lacuna, não zero.
        assert_eq!(card.stats.average, Some(16.0));
        assert_eq!(card.stats.recorded_days, 2);
        assert_eq!(card.stats.recent.len(), 10);
        assert_eq!(card.stats.recent.iter().flatten().count(), 2);
        assert_eq!(view.quantities[1].habit_id, second);
        assert_eq!(view.quantities[1].stats.average, None);
    }

    #[test]
    fn a_nutrient_average_uses_only_the_days_it_was_informed() {
        let env = test_env();
        create(&env, food_habit());
        set_nutrition_goal(&env.app, Nutrient::Kcal, Some(2400.0)).expect("meta");
        set_nutrition_goal(&env.app, Nutrient::Fiber, Some(30.0)).expect("meta");
        meal(
            &env,
            20,
            &[(Nutrient::Kcal, 2000.0), (Nutrient::Fiber, 24.0)],
        );
        meal(
            &env,
            21,
            &[(Nutrient::Kcal, 2200.0), (Nutrient::Fiber, 0.0)],
        );
        meal(&env, 22, &[(Nutrient::Kcal, 1800.0)]);

        let view = month(&env);
        let nutrition = view.nutrition.expect("há hábito de alimentação");
        assert_eq!(nutrition.kcal_goal, Some(2400.0));
        assert_eq!(nutrition.kcal_mean.average, Some(2000.0));
        assert_eq!(nutrition.kcal_mean.days_informed, 3);
        // Os dias da janela são os fechados desde o início do hábito (1 a 29).
        assert_eq!(nutrition.kcal_mean.days_in_window, 29);

        let fiber = nutrition
            .macros
            .iter()
            .find(|m| m.nutrient == Nutrient::Fiber)
            .expect("fibras");
        // 24 e o zero digitado entram; o dia sem fibras não vira 0.
        assert_eq!(fiber.mean.average, Some(12.0));
        assert_eq!(fiber.mean.days_informed, 2);
        assert_eq!(fiber.goal, Some(30.0));
        let protein = nutrition
            .macros
            .iter()
            .find(|m| m.nutrient == Nutrient::Protein)
            .expect("proteínas");
        assert_eq!(protein.mean.average, None, "ninguém informou proteínas");
        assert_eq!(protein.mean.days_informed, 0);

        // Um dia sem refeição é lacuna, nunca barra zero.
        let bars = &nutrition.kcal_bars;
        assert_eq!(bars.len(), 30);
        assert_eq!(bars[19].value, Some(2000.0));
        assert_eq!(bars[22].value, None);
        assert!(bars[29].live);
    }

    #[test]
    fn hydration_counts_goal_days_and_marks_today_live() {
        let env = test_env();
        let water = create(&env, water_habit());
        let now = at(date(2026, 11, 30), 10, 0);
        for (day, ml) in [(27, 3000), (28, 3500), (29, 2000), (30, 1750)] {
            env.app
                .store()
                .add_water_entry(
                    water,
                    &NewWaterEntry {
                        date: date(2026, 11, day),
                        time: time(9, 0),
                        ml,
                    },
                    now,
                )
                .expect("água");
        }
        let view = month(&env);
        let hydration = view.hydration.expect("há hábito de hidratação");
        assert_eq!(hydration.goal_ml, Some(3000.0));
        // Média dos três dias fechados com registro (hoje fica de fora).
        assert_eq!(
            hydration.mean.average,
            Some((3000.0 + 3500.0 + 2000.0) / 3.0)
        );
        assert_eq!(hydration.mean.days_informed, 3);
        let met = hydration.met.expect("meta e dias fechados");
        assert_eq!((met.reached, met.days_in_window), (2, 29));
        assert_eq!(hydration.bars.len(), 30);
        assert_eq!(hydration.bars[28].value, Some(2000.0), "dia 29");
        assert_eq!(hydration.bars[29].value, Some(1750.0));
        assert!(hydration.bars[29].live);
        assert_eq!(hydration.bars[0].value, None, "sem registro: lacuna");
    }

    #[test]
    fn long_periods_group_the_bars() {
        let env = test_env();
        create(&env, water_habit());
        let year = load_analytics(&env.app, PeriodKind::Year).expect("lê");
        assert_eq!(
            year.hydration.expect("hidratação").granularity,
            Granularity::Month
        );
        let custom = load_analytics(&env.app, PeriodKind::Custom).expect("lê");
        assert_eq!(
            custom.hydration.expect("hidratação").granularity,
            Granularity::Week
        );
    }

    #[test]
    fn the_week_follows_the_first_day_setting() {
        let env = test_env();
        create(&env, checkbox("Meditar"));
        // Domingo primeiro: a semana é 29/11 a 5/12 e só 29/11 está fechado.
        let sunday = load_analytics(&env.app, PeriodKind::Week).expect("lê");
        assert_eq!(sunday.period.current.start, date(2026, 11, 29));
        assert_eq!(sunday.completion.days, 1);

        // Segunda primeiro: a semana começa hoje e ainda não tem dia fechado.
        update_settings(&env.app, |s| s.week_first_day = 1).expect("grava");
        let monday = load_analytics(&env.app, PeriodKind::Week).expect("lê");
        assert_eq!(monday.period.current.start, date(2026, 11, 30));
        assert!(monday.empty);
        assert_eq!(monday.closed, None);
    }

    #[test]
    fn the_heatmap_is_fixed_on_the_current_year_whatever_the_period() {
        let env = test_env();
        let habit = create(&env, checkbox("Meditar"));
        done_on(&env, habit, &[1, 2, 3]);
        let month = load_analytics(&env.app, PeriodKind::Month).expect("lê");
        let week = load_analytics(&env.app, PeriodKind::Week).expect("lê");
        assert_eq!(month.heatmap, week.heatmap);
        assert_eq!(month.heatmap.year, 2026);
        assert_eq!(month.heatmap.goals_met_days, 3);
        assert_eq!(month.heatmap.start, date(2025, 12, 28));
    }

    #[test]
    fn the_evolution_has_twelve_weeks_for_the_month_and_the_previous_twelve() {
        let env = test_env();
        create(&env, checkbox("Meditar"));
        let view = month(&env);
        assert_eq!(view.evolution.current.len(), 12);
        assert_eq!(view.evolution.previous.len(), 12);
        assert_eq!(view.evolution.window.current_start, date(2026, 9, 13));
        // O hábito começa em 1/11: só as semanas depois dele têm taxa.
        assert!(view.evolution.current[0].rate.is_none());
        assert_eq!(view.evolution.current[11].rate, Some(0.0));
    }

    #[test]
    fn the_best_run_of_the_year_names_the_month_it_ended() {
        let env = test_env();
        let habit = create(&env, checkbox("Meditar"));
        done_on(&env, habit, &[3, 4, 5, 6]);
        let view = load_analytics(&env.app, PeriodKind::Year).expect("lê");
        assert_eq!(
            view.best_run,
            Some(BestRun {
                length: 4,
                end: date(2026, 11, 6)
            })
        );
    }

    #[test]
    fn habit_counts_use_the_start_date_of_each_habit() {
        let env = test_env();
        create(&env, checkbox("Antigo"));
        let mut recent = checkbox("Novo");
        recent.config.start_date = date(2026, 11, 20);
        create(&env, recent);
        let view = month(&env);
        assert_eq!(view.habit_counts.active, 2);
        assert_eq!(view.habit_counts.created, 2);
        assert_eq!(view.habit_counts.archived_of_created, 0);
    }

    #[test]
    fn ensure_and_clear_aggregates_are_safe_on_the_memory_store() {
        let env = test_env();
        ensure_aggregates(&env.app, date(2026, 11, 1), date(2026, 11, 30)).expect("sem hábito");
        create(&env, checkbox("Meditar"));
        ensure_aggregates(&env.app, date(2026, 10, 1), date(2026, 12, 31)).expect("com hábito");
        clear_aggregates(&env.app).expect("limpa");
        // Sem cache, o resultado é o mesmo antes e depois.
        let before = month(&env);
        clear_aggregates(&env.app).expect("limpa");
        assert_eq!(before, month(&env));
    }

    #[test]
    fn closed_days_never_include_today_or_the_future() {
        let env = test_env();
        let habit = create(&env, checkbox("Meditar"));
        toggle_checkbox(&env.app, habit, env.app.today()).expect("marca hoje");
        let loaded = load_closed(
            &env.app,
            date(2026, 11, 28),
            date(2026, 12, 31),
            Some(DateRange::new(date(2026, 11, 28), date(2026, 12, 31))),
        )
        .expect("lê");
        let dates: Vec<NaiveDate> = loaded.days.iter().map(|d| d.date).collect();
        assert_eq!(dates, vec![date(2026, 11, 28), date(2026, 11, 29)]);
        assert!(loaded.facts.iter().all(|f| f.date < env.app.today()));
        assert!(
            loaded
                .facts
                .iter()
                .all(|f| f.state == HabitDayState::Missed),
            "o hábito não foi feito nos dias passados"
        );
        // Um dia depois, o dia de ontem é fechado com o valor marcado.
        env.clock.advance(TimeDelta::days(1));
        let loaded =
            load_closed(&env.app, date(2026, 11, 30), date(2026, 11, 30), None).expect("lê");
        assert_eq!(loaded.days.len(), 1);
        assert!(loaded.days[0].is_perfect());
    }
}
