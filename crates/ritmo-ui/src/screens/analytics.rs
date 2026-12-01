//! Analytics. Spec: docs/telas/analytics.md. Sessão S4.
//!
//! Os números saem de `ritmo_app::usecases::analytics::load_analytics` (agregados
//! diários e domínio puro, sempre em ml e kcal). Este módulo só formata (pt-BR,
//! ml/oz, kcal/kJ, plural, sinal da variação) e monta o `AnalyticsState`, que o
//! `.slint` apenas exibe. Nenhuma regra de negócio mora aqui.
//!
//! PROVISÓRIO (decisões do orquestrador, listadas em docs/telas/analytics.md): o
//! heatmap é fixo no ano corrente, o período `Período` são os últimos 90 dias e as
//! demais seções acompanham o período escolhido.

use std::collections::HashMap;

use chrono::{Datelike, Days, NaiveDate};
use ritmo_app::usecases::analytics::{
    AnalyticsView, HeatmapView, HydrationView, MacroStat, NutritionView, QUANTITY_RECENT_DAYS,
    QuantityCard, load_analytics,
};
use ritmo_app::usecases::settings::load_settings;
use ritmo_domain::analytics::{
    AXIS_LABELS, Bucket, DateRange, DayHeat, Granularity, HEATMAP_WEEKS, PeriodKind, Variation,
    WeekRate, axis_indices, heat_level, perfect_days_variation, rate_variation, rounded_percent,
};
use ritmo_domain::day::DaySummary;
use ritmo_domain::habit::HabitKind;
use ritmo_domain::nutrition::Nutrient;
use ritmo_domain::units::{EnergyUnit, WaterUnit, kcal_to_kj, ml_to_oz};
use slint::{ComponentHandle, ModelRc, SharedString, VecModel};

use crate::ctx::UiCtx;
use crate::format::{decimal, month_abbr, month_name, short_date, thousands};
use crate::{
    AnalyticsBar, AnalyticsBarKind, AnalyticsKpi, AnalyticsMacro, AnalyticsMacroKind,
    AnalyticsQuant, AnalyticsRate, AnalyticsState, AnalyticsTone, AnalyticsWeekday, Category,
    HeatCell, HeatKind,
};

/// O sinal de menos tipográfico (U+2212): a variação negativa mostra sinal e cor.
const MINUS: char = '−';
const NO_VALUE: &str = "—";
const NO_CHANGE: &str = "Sem alteração";
const COVERAGE_TAIL: &str =
    "As médias consideram apenas os dias em que cada nutriente foi informado.";

const HEAT_MONTHS_FIRST: [&str; 6] = ["Jan", "Fev", "Mar", "Abr", "Mai", "Jun"];
const HEAT_MONTHS_SECOND: [&str; 6] = ["Jul", "Ago", "Set", "Out", "Nov", "Dez"];
const WEEKDAY_LABELS: [&str; 7] = ["Seg", "Ter", "Qua", "Qui", "Sex", "Sáb", "Dom"];

/// Viewbox da linha de evolução, em px (o `.dc.html` desenha 318 × 150).
const VIEW_WIDTH: f32 = 318.0;
const VIEW_HEIGHT: f32 = 150.0;
/// Área do gráfico dentro do viewbox: linhas de grade em 10, 70 e 130.
const PLOT_TOP: f32 = 10.0;
const PLOT_BOTTOM: f32 = 130.0;
const PLOT_PAD_X: f32 = 5.0;

/// Folga das barras acima da meta: a meta cai a 6/7 (kcal) e 5/6 (água) da altura.
const ENERGY_HEADROOM: f64 = 7.0 / 6.0;
const WATER_HEADROOM: f64 = 1.2;
/// Altura mínima de uma barra com valor (fração do gráfico), para não sumir.
const MIN_BAR: f32 = 0.04;

/// Liga o segmentado de período. O restante da tela só navega pelo `Nav`.
pub fn bind(ctx: &UiCtx) {
    let Some(ui) = ctx.ui.upgrade() else {
        return;
    };
    let ctx = ctx.clone();
    ui.global::<AnalyticsState>()
        .on_select_period(move |index| {
            if let Some(ui) = ctx.ui.upgrade() {
                ui.global::<AnalyticsState>().set_period(index);
            }
            refresh(&ctx);
        });
}

pub fn refresh(ctx: &UiCtx) {
    let Some(ui) = ctx.ui.upgrade() else {
        return;
    };
    let state = ui.global::<AnalyticsState>();
    let kind = period_from_index(state.get_period());
    let (water_unit, energy_unit) = load_settings(&ctx.app)
        .map(|settings| (settings.water_unit, settings.energy_unit))
        .unwrap_or_default();
    match load_analytics(&ctx.app, kind) {
        Ok(view) => apply(&state, &view, Units::new(water_unit, energy_unit)),
        Err(error) => {
            eprintln!("ritmo: Analytics: {error}");
            state.set_empty(true);
            state.set_error_text("Não foi possível carregar as estatísticas.".into());
        }
    }
}

/// Índice do segmentado (`Semana`, `Mês`, `Ano`, `Período`).
pub(crate) fn period_from_index(index: i32) -> PeriodKind {
    match index {
        0 => PeriodKind::Week,
        2 => PeriodKind::Year,
        3 => PeriodKind::Custom,
        _ => PeriodKind::Month,
    }
}

/// Unidades de exibição (as configurações; o banco guarda ml e kcal).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Units {
    water: WaterUnit,
    energy: EnergyUnit,
}

impl Units {
    pub(crate) fn new(water: WaterUnit, energy: EnergyUnit) -> Self {
        Units { water, energy }
    }
}

fn model<T: Clone + 'static>(items: Vec<T>) -> ModelRc<T> {
    ModelRc::new(VecModel::from(items))
}

fn texts<S: AsRef<str>>(items: &[S]) -> ModelRc<SharedString> {
    model(
        items
            .iter()
            .map(|text| SharedString::from(text.as_ref()))
            .collect(),
    )
}

fn apply(state: &AnalyticsState, view: &AnalyticsView, units: Units) {
    let kind = view.period.kind;
    state.set_error_text(SharedString::new());
    state.set_empty(view.empty);
    state.set_range_text(range_text(kind, view.period.current, view.today).into());
    state.set_compare_text(
        format!("comparado a {}", compare_label(kind, view.period.previous)).into(),
    );
    state.set_kpis(model(kpis(view)));

    apply_heatmap(state, view);
    apply_evolution(state, view);

    state.set_weekdays(model(weekdays(view)));
    state.set_rates(model(rates(view)));
    state.set_quants(model(view.quantities.iter().map(quant).collect()));

    apply_nutrition(state, view, units);
    apply_hydration(state, view, units);
}

// ------------------------------------------------------------------ texto

/// "1 dia", "12 dias".
fn days_label(count: u32) -> String {
    format!("{count} {}", if count == 1 { "dia" } else { "dias" })
}

fn tone_of(variation: Variation) -> AnalyticsTone {
    match variation {
        Variation::Up(_) => AnalyticsTone::Positive,
        Variation::Down(_) => AnalyticsTone::Negative,
        Variation::Same => AnalyticsTone::Neutral,
    }
}

/// `+4 p.p.`, `−4 p.p.` ou `Sem alteração`: o sinal vai no texto, a cor só reforça.
fn points_text(variation: Variation) -> String {
    match variation {
        Variation::Up(n) => format!("+{n} p.p."),
        Variation::Down(n) => format!("{MINUS}{n} p.p."),
        Variation::Same => NO_CHANGE.to_owned(),
    }
}

/// `+5 dias`, `+1 dia`, `−2 dias` ou `Sem alteração`.
fn days_variation_text(variation: Variation) -> String {
    match variation {
        Variation::Up(n) => format!("+{}", days_label(n)),
        Variation::Down(n) => format!("{MINUS}{}", days_label(n)),
        Variation::Same => NO_CHANGE.to_owned(),
    }
}

/// `24 – 30 nov`, `29 nov – 5 dez` ou `30 nov`.
fn day_range(from: NaiveDate, to: NaiveDate) -> String {
    if from == to {
        short_date(from)
    } else if from.year() == to.year() && from.month() == to.month() {
        format!("{} – {}", from.day(), short_date(to))
    } else {
        format!("{} – {}", short_date(from), short_date(to))
    }
}

/// `jan – nov` ou `nov`.
fn month_span(from: NaiveDate, to: NaiveDate) -> String {
    if from.year() == to.year() && from.month() == to.month() {
        month_abbr(from.month()).to_owned()
    } else {
        format!("{} – {}", month_abbr(from.month()), month_abbr(to.month()))
    }
}

/// O intervalo mostrado no botão, até hoje: `1 – 30 nov 2026`, `jan – nov 2026`,
/// `02/09 – 30/11/2026`.
pub(crate) fn range_text(kind: PeriodKind, current: DateRange, today: NaiveDate) -> String {
    let end = current.end.min(today);
    let start = current.start.min(end);
    match kind {
        PeriodKind::Week | PeriodKind::Month => {
            format!("{} {}", day_range(start, end), end.year())
        }
        PeriodKind::Year => format!("{} {}", month_span(start, end), end.year()),
        PeriodKind::Custom => format!(
            "{:02}/{:02} – {:02}/{:02}/{}",
            start.day(),
            start.month(),
            end.day(),
            end.month(),
            end.year()
        ),
    }
}

/// O período anterior em palavras: `17 – 23 nov`, `outubro`, `2025`, `jun – ago`.
pub(crate) fn compare_label(kind: PeriodKind, previous: DateRange) -> String {
    match kind {
        PeriodKind::Week => day_range(previous.start, previous.end),
        PeriodKind::Month => month_name(previous.start.month()).to_owned(),
        PeriodKind::Year => previous.start.year().to_string(),
        PeriodKind::Custom => month_span(previous.start, previous.end),
    }
}

fn kpi(label: &str, value: String, delta: String, tone: AnalyticsTone) -> AnalyticsKpi {
    AnalyticsKpi {
        label: label.into(),
        value: value.into(),
        delta: delta.into(),
        tone,
    }
}

/// Os quatro KPIs. Sem dias fechados com hábito, todos viram `—`.
pub(crate) fn kpis(view: &AnalyticsView) -> Vec<AnalyticsKpi> {
    let year = view.period.kind == PeriodKind::Year;
    let (third, fourth) = if year {
        ("Maior streak", "Hábitos criados")
    } else {
        ("Streak atual", "Hábitos ativos")
    };
    if view.empty {
        return ["Taxa de conclusão", "Dias perfeitos", third, fourth]
            .into_iter()
            .map(|label| {
                kpi(
                    label,
                    NO_VALUE.to_owned(),
                    String::new(),
                    AnalyticsTone::Neutral,
                )
            })
            .collect();
    }

    let rate_change = rate_variation(&view.completion, &view.previous_completion);
    let rate = view.completion.rate().map_or_else(
        || NO_VALUE.to_owned(),
        |rate| format!("{}%", rounded_percent(rate)),
    );
    let first = kpi(
        "Taxa de conclusão",
        rate,
        rate_change.map(points_text).unwrap_or_default(),
        rate_change.map_or(AnalyticsTone::Neutral, tone_of),
    );

    let perfect_change = perfect_days_variation(&view.completion, &view.previous_completion);
    let perfect_value = if year {
        view.completion.perfect_days.to_string()
    } else {
        format!(
            "{} de {}",
            view.completion.perfect_days, view.completion.days
        )
    };
    let second = kpi(
        "Dias perfeitos",
        perfect_value,
        perfect_change.map(days_variation_text).unwrap_or_default(),
        perfect_change.map_or(AnalyticsTone::Neutral, tone_of),
    );

    let counts = view.habit_counts;
    let (third_kpi, fourth_kpi) = if year {
        let streak = match view.best_run {
            Some(run) => kpi(
                third,
                days_label(run.length),
                format!("{} {}", month_abbr(run.end.month()), run.end.year()),
                AnalyticsTone::Neutral,
            ),
            None => kpi(
                third,
                NO_VALUE.to_owned(),
                String::new(),
                AnalyticsTone::Neutral,
            ),
        };
        let archived = match counts.archived_of_created {
            0 => "Nenhum arquivado".to_owned(),
            1 => "1 arquivado".to_owned(),
            n => format!("{n} arquivados"),
        };
        (
            streak,
            kpi(
                fourth,
                counts.created.to_string(),
                archived,
                AnalyticsTone::Neutral,
            ),
        )
    } else {
        let (news, tone) = if counts.created == 0 {
            (NO_CHANGE.to_owned(), AnalyticsTone::Neutral)
        } else {
            (
                format!(
                    "+{} {}",
                    counts.created,
                    if counts.created == 1 { "novo" } else { "novos" }
                ),
                AnalyticsTone::Positive,
            )
        };
        (
            kpi(
                third,
                days_label(view.streaks.current),
                format!("Recorde: {}", view.streaks.record),
                AnalyticsTone::Neutral,
            ),
            kpi(fourth, counts.active.to_string(), news, tone),
        )
    };
    vec![first, second, third_kpi, fourth_kpi]
}

// ------------------------------------------------------------------ heatmap

fn heat_cell(kind: HeatKind, level: i32, today: bool) -> HeatCell {
    HeatCell { kind, level, today }
}

fn cell_of(summary: &DaySummary, today: bool) -> HeatCell {
    match heat_level(summary) {
        DayHeat::Neutral => heat_cell(HeatKind::Neutral, 0, today),
        DayHeat::Level(level) => heat_cell(HeatKind::Level, i32::from(level), today),
    }
}

/// As 52 semanas × 7 dias do heatmap, coluna a coluna (índice = coluna × 7 + linha, a linha 0
/// é o primeiro dia da semana). Fora do ano e depois de hoje: tracejado (futuro). Hoje, calculado
/// ao vivo, com contorno. Dia fechado sem resumo (antes do primeiro hábito): não programado.
pub(crate) fn heat_cells(heatmap: &HeatmapView, today: NaiveDate) -> Vec<HeatCell> {
    let by_date: HashMap<NaiveDate, &DaySummary> = heatmap
        .days
        .iter()
        .map(|summary| (summary.date, summary))
        .collect();
    let year_start = NaiveDate::from_ymd_opt(heatmap.year, 1, 1).unwrap_or(today);
    let year_end = NaiveDate::from_ymd_opt(heatmap.year, 12, 31).unwrap_or(today);
    (0..HEATMAP_WEEKS * 7)
        .map(|index| {
            let date = heatmap
                .start
                .checked_add_days(Days::new(index as u64))
                .unwrap_or(heatmap.start);
            if date < year_start || date > year_end || date > today {
                heat_cell(HeatKind::Future, 0, false)
            } else if date == today {
                cell_of(&heatmap.today, true)
            } else {
                by_date.get(&date).map_or_else(
                    || heat_cell(HeatKind::Neutral, 0, false),
                    |summary| cell_of(summary, false),
                )
            }
        })
        .collect()
}

fn apply_heatmap(state: &AnalyticsState, view: &AnalyticsView) {
    let cells = heat_cells(&view.heatmap, view.today);
    let (first, second) = cells.split_at(HEATMAP_WEEKS / 2 * 7);
    state.set_heat_title(view.heatmap.year.to_string().into());
    state.set_heat_summary(
        format!(
            "{} com metas cumpridas",
            days_label(view.heatmap.goals_met_days)
        )
        .into(),
    );
    state.set_heat_first(model(first.to_vec()));
    state.set_heat_second(model(second.to_vec()));
    state.set_heat_months_first(texts(&HEAT_MONTHS_FIRST));
    state.set_heat_months_second(texts(&HEAT_MONTHS_SECOND));
    state.set_heat_label_first("Consistência de janeiro a junho".into());
    state.set_heat_label_second("Consistência de julho a dezembro".into());
}

// ------------------------------------------------------------------ evolução

/// Linha de evolução pronta para o `Path`: comandos em px do viewbox e posição do último ponto.
#[derive(Debug, Clone, PartialEq, Default)]
pub(crate) struct LineGeometry {
    pub(crate) current: String,
    pub(crate) previous: String,
    pub(crate) area: String,
    /// Último ponto do período atual, de 0 a 1 do gráfico (x, y).
    pub(crate) last: Option<(f32, f32)>,
    /// Há ao menos um ponto no período atual.
    pub(crate) has_data: bool,
}

/// Faixa de percentuais do eixo vertical: 30 pontos que contêm todos os valores (o `.dc.html`
/// usa 60–90). Quando o dado passa disso, a faixa cresce até 100.
fn y_range(values: &[f64]) -> (f64, f64) {
    let min = values.iter().copied().fold(f64::INFINITY, f64::min);
    let max = values.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    if !min.is_finite() || !max.is_finite() {
        return (0.0, 100.0);
    }
    let low = (((min - 5.0) / 10.0).floor() * 10.0).clamp(0.0, 70.0);
    let high = (low + 30.0).max((max / 10.0).ceil() * 10.0).min(100.0);
    (low, high)
}

fn x_of(index: usize, count: usize) -> f32 {
    if count <= 1 {
        VIEW_WIDTH / 2.0
    } else {
        PLOT_PAD_X + index as f32 * (VIEW_WIDTH - 2.0 * PLOT_PAD_X) / (count - 1) as f32
    }
}

fn y_of(percent: f64, range: (f64, f64)) -> f32 {
    let span = (range.1 - range.0).max(1.0);
    let fraction = ((percent - range.0) / span).clamp(0.0, 1.0) as f32;
    PLOT_BOTTOM - fraction * (PLOT_BOTTOM - PLOT_TOP)
}

/// `M x y L x y ...`; um ponto ausente quebra a linha (nunca liga por cima da lacuna).
fn polyline(points: &[Option<(f32, f32)>]) -> String {
    let mut out = String::new();
    let mut connected = false;
    for point in points {
        match point {
            Some((x, y)) => {
                if !out.is_empty() {
                    out.push(' ');
                }
                out.push_str(if connected { "L" } else { "M" });
                out.push_str(&format!(" {x:.1} {y:.1}"));
                connected = true;
            }
            None => connected = false,
        }
    }
    out
}

/// Área sob a linha: um polígono fechado na base para cada trecho contínuo de ao menos dois
/// pontos (a lacuna quebra a área como quebra a linha).
fn area_under(points: &[Option<(f32, f32)>]) -> String {
    let mut runs: Vec<Vec<(f32, f32)>> = vec![Vec::new()];
    for point in points {
        match point {
            Some(point) => {
                if let Some(run) = runs.last_mut() {
                    run.push(*point);
                }
            }
            None => runs.push(Vec::new()),
        }
    }
    runs.iter()
        .filter(|run| run.len() >= 2)
        .map(|run| {
            let joined: Vec<Option<(f32, f32)>> = run.iter().copied().map(Some).collect();
            let first = run.first().map_or(0.0, |p| p.0);
            let last = run.last().map_or(0.0, |p| p.0);
            format!(
                "{} L {last:.1} {PLOT_BOTTOM:.1} L {first:.1} {PLOT_BOTTOM:.1} Z",
                polyline(&joined)
            )
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// A geometria das duas séries (taxas de 0 a 1 por semana, `None` = semana sem dado).
pub(crate) fn line_geometry(current: &[Option<f64>], previous: &[Option<f64>]) -> LineGeometry {
    let percents = |series: &[Option<f64>]| -> Vec<Option<f64>> {
        series.iter().map(|rate| rate.map(|r| r * 100.0)).collect()
    };
    let (current, previous) = (percents(current), percents(previous));
    let all: Vec<f64> = current.iter().chain(&previous).flatten().copied().collect();
    let range = y_range(&all);
    let points = |series: &[Option<f64>]| -> Vec<Option<(f32, f32)>> {
        series
            .iter()
            .enumerate()
            .map(|(index, value)| value.map(|v| (x_of(index, series.len()), y_of(v, range))))
            .collect()
    };
    let current_points = points(&current);
    let defined: Vec<(f32, f32)> = current_points.iter().flatten().copied().collect();
    LineGeometry {
        current: polyline(&current_points),
        previous: polyline(&points(&previous)),
        area: area_under(&current_points),
        last: defined
            .last()
            .map(|(x, y)| (x / VIEW_WIDTH, y / VIEW_HEIGHT)),
        has_data: !defined.is_empty(),
    }
}

fn rates_of(weeks: &[WeekRate]) -> Vec<Option<f64>> {
    weeks.iter().map(|week| week.rate).collect()
}

fn percent_range_text(series: &[Option<f64>]) -> Option<(i32, i32)> {
    let values: Vec<f64> = series.iter().flatten().copied().collect();
    let low = values.iter().copied().fold(f64::INFINITY, f64::min);
    let high = values.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    (low.is_finite() && high.is_finite()).then(|| (rounded_percent(low), rounded_percent(high)))
}

/// Descrição da linha para leitor de tela.
fn evolution_summary(current: &[Option<f64>], previous: &[Option<f64>]) -> String {
    let mut text = String::from("Linha da taxa de conclusão semanal");
    let first = current.iter().flatten().next();
    let last = current.iter().flatten().next_back();
    if let (Some(first), Some(last)) = (first, last) {
        text.push_str(&format!(
            ": período atual de {}% para {}%",
            rounded_percent(*first),
            rounded_percent(*last)
        ));
    }
    if let Some((low, high)) = percent_range_text(previous) {
        text.push_str(&format!("; período anterior entre {low}% e {high}%"));
    }
    text
}

fn apply_evolution(state: &AnalyticsState, view: &AnalyticsView) {
    let current = rates_of(&view.evolution.current);
    let previous = rates_of(&view.evolution.previous);
    let geometry = line_geometry(&current, &previous);
    let change = rate_variation(&view.completion, &view.previous_completion);

    state.set_evolution_has_data(geometry.has_data);
    state.set_evolution_delta(change.map(points_text).unwrap_or_default().into());
    state.set_evolution_tone(change.map_or(AnalyticsTone::Neutral, tone_of));
    state.set_evolution_line_current(geometry.current.into());
    state.set_evolution_line_previous(geometry.previous.into());
    state.set_evolution_area_current(geometry.area.into());
    state.set_evolution_view_width(VIEW_WIDTH);
    state.set_evolution_view_height(VIEW_HEIGHT);
    state.set_evolution_grid(model(vec![
        PLOT_TOP / VIEW_HEIGHT,
        (PLOT_TOP + PLOT_BOTTOM) / 2.0 / VIEW_HEIGHT,
        PLOT_BOTTOM / VIEW_HEIGHT,
    ]));
    state.set_evolution_has_last(geometry.last.is_some());
    let (x, y) = geometry.last.unwrap_or_default();
    state.set_evolution_last_x(x);
    state.set_evolution_last_y(y);
    let axis: Vec<String> = axis_indices(current.len(), AXIS_LABELS)
        .into_iter()
        .map(|index| format!("S{}", index + 1))
        .collect();
    state.set_evolution_axis(texts(&axis));
    state.set_evolution_summary(evolution_summary(&current, &previous).into());
}

// ------------------------------------------------------------------ dias da semana e hábitos

pub(crate) fn weekdays(view: &AnalyticsView) -> Vec<AnalyticsWeekday> {
    view.weekdays
        .iter()
        .enumerate()
        .map(|(index, entry)| AnalyticsWeekday {
            label: WEEKDAY_LABELS[index].into(),
            value: entry
                .rate
                .map_or_else(
                    || NO_VALUE.to_owned(),
                    |rate| format!("{}%", rounded_percent(rate)),
                )
                .into(),
            fraction: entry.rate.unwrap_or(0.0) as f32,
            best: view.best_weekday == Some(entry.weekday),
        })
        .collect()
}

pub(crate) fn ui_category(kind: HabitKind) -> Category {
    match kind {
        HabitKind::Generic => Category::Generic,
        HabitKind::Workout => Category::Workout,
        HabitKind::Food => Category::Food,
        HabitKind::Water => Category::Water,
        HabitKind::Reading => Category::Reading,
        HabitKind::Study => Category::Study,
        HabitKind::Sleep => Category::Sleep,
    }
}

pub(crate) fn rates(view: &AnalyticsView) -> Vec<AnalyticsRate> {
    view.habit_rates
        .iter()
        .map(|habit| AnalyticsRate {
            id: i32::try_from(habit.habit_id.0).unwrap_or_default(),
            name: habit.name.as_str().into(),
            rate: format!("{}%", rounded_percent(habit.rate.rate())).into(),
            frequency: format!("{}/{}", habit.rate.done, habit.rate.scheduled).into(),
            fraction: habit.rate.rate() as f32,
            category: ui_category(habit.category),
        })
        .collect()
}

// ------------------------------------------------------------------ metas quantitativas

fn trim_zero(text: String) -> String {
    text.strip_suffix(",0")
        .map_or_else(|| text.clone(), str::to_owned)
}

/// `7h12`.
fn hours_and_minutes(hours: f64) -> String {
    let total = (hours * 60.0).round() as i64;
    format!("{}h{:02}", total / 60, total % 60)
}

/// Média de um hábito na unidade dele: `7h12`, `41 min`, `21,4 págs`, `1,5 lição`.
pub(crate) fn quantity_text(value: f64, unit: Option<&str>) -> String {
    match unit {
        Some("h") => hours_and_minutes(value),
        Some("min") => format!("{} min", decimal(value.round(), 0)),
        Some("páginas") => format!("{} págs", trim_zero(decimal(value, 1))),
        Some(other) => format!("{} {other}", trim_zero(decimal(value, 1))),
        None => trim_zero(decimal(value, 1)),
    }
}

/// Espaço que não quebra linha: o card é estreito e a quebra cai antes do rótulo, não no meio
/// de `mín. 10` nem de `45 min`.
const NBSP: char = '\u{a0}';

/// Uma meta na unidade do hábito: `8h`, `45 min`, `20`.
fn goal_value(value: f64, unit: Option<&str>) -> String {
    match unit {
        Some("h") => {
            let minutes = (value * 60.0).round() as i64;
            if minutes % 60 == 0 {
                format!("{}h", minutes / 60)
            } else {
                hours_and_minutes(value)
            }
        }
        Some("min") => format!("{}{NBSP}min", decimal(value.round(), 0)),
        _ => trim_zero(decimal(value, 1)),
    }
}

/// `Ideal 20 · mín. 10`, `Ideal 45 min`, `Mín. 7h`. Mínima igual à ideal não repete. Os
/// espaços dentro de cada parte são não separáveis (`NBSP`).
pub(crate) fn goal_text(card: &QuantityCard) -> String {
    let unit = card.unit.as_deref();
    let ideal = card.goal_ideal;
    let min = card
        .goal_min
        .filter(|min| ideal.is_none_or(|ideal| *min < ideal));
    match (ideal, min) {
        (Some(ideal), Some(min)) => format!(
            "Ideal{NBSP}{} · mín.{NBSP}{}",
            goal_value(ideal, unit),
            goal_value(min, unit)
        ),
        (Some(ideal), None) => format!("Ideal{NBSP}{}", goal_value(ideal, unit)),
        (None, Some(min)) => format!("Mín.{NBSP}{}", goal_value(min, unit)),
        (None, None) => "Sem meta".to_owned(),
    }
}

/// As mini-barras: sempre [`QUANTITY_RECENT_DAYS`] posições (as mais antigas ficam em
/// lacuna quando há menos dias). Dia sem registro é lacuna, nunca barra zero.
fn quant_bars(card: &QuantityCard) -> Vec<AnalyticsBar> {
    let recent = &card.stats.recent;
    let top = recent
        .iter()
        .flatten()
        .copied()
        .chain(card.goal_ideal)
        .fold(0.0_f64, f64::max);
    let padding = QUANTITY_RECENT_DAYS.saturating_sub(recent.len());
    let gap = AnalyticsBar {
        height: 0.0,
        kind: AnalyticsBarKind::Gap,
    };
    std::iter::repeat_n(gap.clone(), padding)
        .chain(recent.iter().map(|value| match value {
            Some(value) if top > 0.0 => AnalyticsBar {
                height: ((value / top) as f32).clamp(MIN_BAR, 1.0),
                kind: AnalyticsBarKind::Base,
            },
            _ => gap.clone(),
        }))
        .collect()
}

pub(crate) fn quant(card: &QuantityCard) -> AnalyticsQuant {
    let value = card.stats.average.map_or_else(
        || NO_VALUE.to_owned(),
        |avg| quantity_text(avg, card.unit.as_deref()),
    );
    AnalyticsQuant {
        id: i32::try_from(card.habit_id.0).unwrap_or_default(),
        name: card.name.as_str().into(),
        value: value.into(),
        goal: goal_text(card).into(),
        category: ui_category(card.category),
        bars: model(quant_bars(card)),
    }
}

// ------------------------------------------------------------------ barras diárias

/// Como cada barra escolhe a cor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum BarStyle {
    /// Alimentação: acima da meta fica `alt`; o dia em andamento, `live`.
    Energy,
    /// Hidratação: meta atingida fica `alt` (cor cheia), as demais `base` (tom claro).
    Water,
}

/// Barras e posição da meta (da base, de 0 a 1). A escala vai do zero ao maior entre o valor
/// mais alto e a meta com folga; sem dado nenhum, tudo em lacuna.
pub(crate) fn bar_series(
    buckets: &[Bucket],
    goal: Option<f64>,
    style: BarStyle,
) -> (Vec<AnalyticsBar>, Option<f32>) {
    let headroom = match style {
        BarStyle::Energy => ENERGY_HEADROOM,
        BarStyle::Water => WATER_HEADROOM,
    };
    let top = buckets
        .iter()
        .filter_map(|bucket| bucket.value)
        .fold(0.0_f64, f64::max);
    let scale = top.max(goal.map_or(0.0, |goal| goal * headroom));
    if scale <= 0.0 {
        let empty = AnalyticsBar {
            height: 0.0,
            kind: AnalyticsBarKind::Gap,
        };
        return (vec![empty; buckets.len()], None);
    }
    let bars = buckets
        .iter()
        .map(|bucket| match bucket.value {
            None => AnalyticsBar {
                height: 0.0,
                kind: AnalyticsBarKind::Gap,
            },
            Some(value) => AnalyticsBar {
                height: ((value / scale) as f32).clamp(MIN_BAR, 1.0),
                kind: match style {
                    BarStyle::Energy if bucket.live => AnalyticsBarKind::Live,
                    BarStyle::Energy if goal.is_some_and(|goal| value > goal) => {
                        AnalyticsBarKind::Alt
                    }
                    BarStyle::Water if goal.is_some_and(|goal| value >= goal) => {
                        AnalyticsBarKind::Alt
                    }
                    BarStyle::Energy | BarStyle::Water => AnalyticsBarKind::Base,
                },
            },
        })
        .collect();
    (bars, goal.map(|goal| (goal / scale) as f32))
}

/// Primeiro, do meio e último rótulo do eixo: `1 nov`, `15 nov`, `30 nov` (barra por dia ou
/// semana) ou `jan`, `jun`, `nov` (barra por mês).
pub(crate) fn axis_labels(buckets: &[Bucket], granularity: Granularity) -> Vec<String> {
    if buckets.is_empty() {
        return Vec::new();
    }
    let last = buckets.len() - 1;
    let mut indices = vec![0, last / 2, last];
    indices.dedup();
    indices
        .into_iter()
        .map(|index| {
            let start = buckets[index].start;
            match granularity {
                Granularity::Month => month_abbr(start.month()).to_owned(),
                Granularity::Day | Granularity::Week => short_date(start),
            }
        })
        .collect()
}

// ------------------------------------------------------------------ alimentação

fn energy(kcal: f64, unit: EnergyUnit) -> f64 {
    match unit {
        EnergyUnit::Kcal => kcal,
        EnergyUnit::Kj => kcal_to_kj(kcal),
    }
}

fn energy_text(kcal: f64, unit: EnergyUnit) -> String {
    thousands(energy(kcal, unit).round() as i64)
}

fn macro_name(nutrient: Nutrient) -> &'static str {
    match nutrient {
        Nutrient::Protein => "Proteínas",
        Nutrient::Carbs => "Carboidratos",
        Nutrient::Fat => "Gorduras",
        Nutrient::Fiber => "Fibras",
        Nutrient::Kcal => "Calorias",
        Nutrient::Sodium => "Sódio",
        Nutrient::Sugar => "Açúcar",
    }
}

fn macro_kind(nutrient: Nutrient) -> AnalyticsMacroKind {
    match nutrient {
        Nutrient::Carbs => AnalyticsMacroKind::Carbs,
        Nutrient::Fat => AnalyticsMacroKind::Fat,
        Nutrient::Fiber => AnalyticsMacroKind::Fiber,
        Nutrient::Protein | Nutrient::Kcal | Nutrient::Sodium | Nutrient::Sugar => {
            AnalyticsMacroKind::Protein
        }
    }
}

/// `142 / 160 g · 89%`. Sem registro no período: `— / 160 g`.
pub(crate) fn macro_row(stat: &MacroStat) -> AnalyticsMacro {
    let average = stat.mean.average;
    let detail = match (average, stat.goal) {
        (Some(avg), Some(goal)) => format!(
            "{} / {} g · {}%",
            decimal(avg, 0),
            decimal(goal, 0),
            (avg / goal * 100.0).round() as i64
        ),
        (Some(avg), None) => format!("{} g", decimal(avg, 0)),
        (None, Some(goal)) => format!("{NO_VALUE} / {} g", decimal(goal, 0)),
        (None, None) => NO_VALUE.to_owned(),
    };
    AnalyticsMacro {
        name: macro_name(stat.nutrient).into(),
        detail: detail.into(),
        fraction: match (average, stat.goal) {
            (Some(avg), Some(goal)) => (avg / goal).clamp(0.0, 1.0) as f32,
            _ => 0.0,
        },
        kind: macro_kind(stat.nutrient),
    }
}

/// `Fibras foram registradas em 18 de 30 dias.` para cada nutriente informado em menos dias que
/// os do período, mais a frase fixa. Vazio quando todos cobrem o período.
pub(crate) fn coverage_note(macros: &[MacroStat]) -> String {
    let sentences: Vec<String> = macros
        .iter()
        .filter(|stat| {
            stat.mean.days_informed > 0 && stat.mean.days_informed < stat.mean.days_in_window
        })
        .map(|stat| {
            let participle = if stat.nutrient == Nutrient::Carbs {
                "registrados"
            } else {
                "registradas"
            };
            format!(
                "{} foram {participle} em {} de {} dias.",
                macro_name(stat.nutrient),
                stat.mean.days_informed,
                stat.mean.days_in_window
            )
        })
        .collect();
    if sentences.is_empty() {
        String::new()
    } else {
        format!("{} {COVERAGE_TAIL}", sentences.join(" "))
    }
}

fn apply_nutrition(state: &AnalyticsState, view: &AnalyticsView, units: Units) {
    let Some(nutrition) = view.nutrition.as_ref() else {
        state.set_has_nutrition(false);
        return;
    };
    let text = nutrition_text(nutrition, units.energy);
    let (bars, goal_position) =
        bar_series(&nutrition.kcal_bars, nutrition.kcal_goal, BarStyle::Energy);
    state.set_has_nutrition(true);
    state.set_kcal_average(text.average.into());
    state.set_kcal_unit(units.energy.as_str().into());
    state.set_kcal_goal(text.goal.into());
    state.set_kcal_bars(model(bars));
    state.set_has_kcal_goal(goal_position.is_some());
    state.set_kcal_goal_position(goal_position.unwrap_or_default());
    state.set_kcal_axis(texts(&axis_labels(
        &nutrition.kcal_bars,
        nutrition.granularity,
    )));
    state.set_kcal_summary(text.summary.into());
    state.set_macros(model(nutrition.macros.iter().map(macro_row).collect()));
    state.set_nutrition_note(coverage_note(&nutrition.macros).into());
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct NutritionText {
    pub(crate) average: String,
    pub(crate) goal: String,
    pub(crate) summary: String,
}

/// Média diária e `Meta 2.400 · 92%`, na unidade de energia escolhida.
pub(crate) fn nutrition_text(nutrition: &NutritionView, unit: EnergyUnit) -> NutritionText {
    let mean = nutrition.kcal_mean.average;
    let average = mean.map_or_else(|| NO_VALUE.to_owned(), |avg| energy_text(avg, unit));
    let goal = match (nutrition.kcal_goal, mean) {
        (Some(goal), Some(avg)) => format!(
            "Meta {} · {}%",
            energy_text(goal, unit),
            (avg / goal * 100.0).round() as i64
        ),
        (Some(goal), None) => format!("Meta {}", energy_text(goal, unit)),
        (None, _) => String::new(),
    };
    let summary = match nutrition.kcal_goal {
        Some(goal) => format!(
            "Barras de calorias por período com linha de meta em {} {}",
            energy_text(goal, unit),
            unit.as_str()
        ),
        None => "Barras de calorias por período".to_owned(),
    };
    NutritionText {
        average,
        goal,
        summary,
    }
}

// ------------------------------------------------------------------ hidratação

/// `2,6 L` ou `88 oz`.
pub(crate) fn volume_text(ml: f64, unit: WaterUnit) -> String {
    match unit {
        WaterUnit::Ml => format!("{} L", decimal(ml / 1000.0, 1)),
        WaterUnit::Oz => format!("{} oz", decimal(ml_to_oz(ml), 0)),
    }
}

/// `+0,3 L vs outubro`, `−0,3 L vs outubro` ou `Sem alteração`. `None` sem os dois períodos.
pub(crate) fn volume_change(
    current: Option<f64>,
    previous: Option<f64>,
    unit: WaterUnit,
    label: &str,
) -> Option<(String, AnalyticsTone)> {
    let diff = current? - previous?;
    let amount = match unit {
        WaterUnit::Ml => decimal(diff.abs() / 1000.0, 1),
        WaterUnit::Oz => decimal(ml_to_oz(diff.abs()), 0),
    };
    if amount.chars().all(|c| !c.is_ascii_digit() || c == '0') {
        return Some((NO_CHANGE.to_owned(), AnalyticsTone::Neutral));
    }
    let suffix = match unit {
        WaterUnit::Ml => "L",
        WaterUnit::Oz => "oz",
    };
    Some(if diff > 0.0 {
        (
            format!("+{amount} {suffix} vs {label}"),
            AnalyticsTone::Positive,
        )
    } else {
        (
            format!("{MINUS}{amount} {suffix} vs {label}"),
            AnalyticsTone::Negative,
        )
    })
}

fn apply_hydration(state: &AnalyticsState, view: &AnalyticsView, units: Units) {
    let Some(hydration) = view.hydration.as_ref() else {
        state.set_has_hydration(false);
        return;
    };
    let label = compare_label(view.period.kind, view.period.previous);
    let text = hydration_text(hydration, units.water, &label);
    let (bars, goal_position) = bar_series(&hydration.bars, hydration.goal_ml, BarStyle::Water);
    state.set_has_hydration(true);
    state.set_water_average(text.average.into());
    state.set_water_delta(text.delta.into());
    state.set_water_delta_tone(text.delta_tone);
    state.set_water_met(text.met.into());
    state.set_water_met_detail(text.met_detail.into());
    state.set_water_bars(model(bars));
    state.set_has_water_goal(goal_position.is_some());
    state.set_water_goal_position(goal_position.unwrap_or_default());
    state.set_water_axis(texts(&axis_labels(&hydration.bars, hydration.granularity)));
    state.set_water_summary(text.summary.into());
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct HydrationText {
    pub(crate) average: String,
    pub(crate) delta: String,
    pub(crate) delta_tone: AnalyticsTone,
    pub(crate) met: String,
    pub(crate) met_detail: String,
    pub(crate) summary: String,
}

pub(crate) fn hydration_text(
    hydration: &HydrationView,
    unit: WaterUnit,
    compare: &str,
) -> HydrationText {
    let average = hydration
        .mean
        .average
        .map_or_else(|| NO_VALUE.to_owned(), |ml| volume_text(ml, unit));
    let (delta, delta_tone) = volume_change(
        hydration.mean.average,
        hydration.previous_mean.average,
        unit,
        compare,
    )
    .unwrap_or_else(|| (String::new(), AnalyticsTone::Neutral));
    let (met, met_detail) = match hydration.met {
        Some(goal_days) => (
            days_label(goal_days.reached),
            if goal_days.days_in_window > 0 {
                format!(
                    "{}% do período",
                    (f64::from(goal_days.reached) * 100.0 / f64::from(goal_days.days_in_window))
                        .round() as i64
                )
            } else {
                String::new()
            },
        ),
        None => (NO_VALUE.to_owned(), String::new()),
    };
    let summary = match hydration.goal_ml {
        Some(goal) => format!(
            "Barras de consumo de água por período com linha de meta em {}",
            volume_text(goal, unit)
        ),
        None => "Barras de consumo de água por período".to_owned(),
    };
    HydrationText {
        average,
        delta,
        delta_tone,
        met,
        met_detail,
        summary,
    }
}

#[cfg(test)]
mod tests {
    use ritmo_app::testing::{TestEnv, checkbox, date, test_env, time};
    use ritmo_app::usecases::analytics::load_analytics;
    use ritmo_app::usecases::checkin::toggle_checkbox;
    use ritmo_app::usecases::habits::create_habit;
    use ritmo_domain::analytics::{GoalDays, InformedMean, QuantityStats, resolve_period};
    use ritmo_domain::ids::HabitId;
    use slint::Model;

    use super::*;

    const TODAY: NaiveDate = match NaiveDate::from_ymd_opt(2026, 11, 30) {
        Some(d) => d,
        None => panic!("data válida nos testes"),
    };

    fn view(env: &TestEnv, kind: PeriodKind) -> AnalyticsView {
        load_analytics(&env.app, kind).expect("lê")
    }

    fn bucket(start: NaiveDate, value: Option<f64>, live: bool) -> Bucket {
        Bucket { start, value, live }
    }

    fn mean(average: Option<f64>, informed: u32, window: u32) -> InformedMean {
        InformedMean {
            average,
            days_informed: informed,
            days_in_window: window,
        }
    }

    fn macro_stat(nutrient: Nutrient, informed: u32, average: Option<f64>) -> MacroStat {
        MacroStat {
            nutrient,
            mean: mean(average, informed, 30),
            goal: Some(160.0),
        }
    }

    fn card(
        unit: Option<&str>,
        min: Option<f64>,
        ideal: Option<f64>,
        recent: Vec<Option<f64>>,
        average: Option<f64>,
    ) -> QuantityCard {
        QuantityCard {
            habit_id: HabitId(10),
            name: "Leitura".to_owned(),
            category: HabitKind::Reading,
            unit: unit.map(str::to_owned),
            goal_min: min,
            goal_ideal: ideal,
            stats: QuantityStats {
                average,
                recorded_days: 0,
                recent,
            },
        }
    }

    // Variação e rótulos.

    #[test]
    fn a_variation_carries_a_sign_and_a_tone() {
        assert_eq!(points_text(Variation::Up(4)), "+4 p.p.");
        assert_eq!(points_text(Variation::Down(6)), "−6 p.p.");
        assert_eq!(points_text(Variation::Same), "Sem alteração");
        assert_eq!(days_variation_text(Variation::Up(1)), "+1 dia");
        assert_eq!(days_variation_text(Variation::Up(5)), "+5 dias");
        assert_eq!(days_variation_text(Variation::Down(2)), "−2 dias");
        assert_eq!(tone_of(Variation::Up(1)), AnalyticsTone::Positive);
        assert_eq!(tone_of(Variation::Down(1)), AnalyticsTone::Negative);
        assert_eq!(tone_of(Variation::Same), AnalyticsTone::Neutral);
    }

    #[test]
    fn the_period_range_and_the_comparison_read_like_the_design() {
        let pair = |kind| resolve_period(kind, TODAY, chrono::Weekday::Sun);
        let week = pair(PeriodKind::Week);
        assert_eq!(
            range_text(PeriodKind::Week, week.current, TODAY),
            "29 – 30 nov 2026"
        );
        assert_eq!(
            compare_label(PeriodKind::Week, week.previous),
            "22 – 28 nov"
        );
        let month = pair(PeriodKind::Month);
        assert_eq!(
            range_text(PeriodKind::Month, month.current, TODAY),
            "1 – 30 nov 2026"
        );
        assert_eq!(compare_label(PeriodKind::Month, month.previous), "outubro");
        let year = pair(PeriodKind::Year);
        assert_eq!(
            range_text(PeriodKind::Year, year.current, TODAY),
            "jan – nov 2026"
        );
        assert_eq!(compare_label(PeriodKind::Year, year.previous), "2025");
        let custom = pair(PeriodKind::Custom);
        assert_eq!(
            range_text(PeriodKind::Custom, custom.current, TODAY),
            "02/09 – 30/11/2026"
        );
        assert_eq!(
            compare_label(PeriodKind::Custom, custom.previous),
            "jun – set"
        );
    }

    #[test]
    fn a_week_that_crosses_months_names_both() {
        let range = DateRange::new(date(2026, 11, 29), date(2026, 12, 5));
        assert_eq!(
            range_text(PeriodKind::Week, range, date(2026, 12, 3)),
            "29 nov – 3 dez 2026"
        );
        assert_eq!(
            range_text(PeriodKind::Week, range, date(2026, 11, 29)),
            "29 nov 2026"
        );
    }

    #[test]
    fn the_segmented_index_picks_the_period() {
        assert_eq!(period_from_index(0), PeriodKind::Week);
        assert_eq!(period_from_index(1), PeriodKind::Month);
        assert_eq!(period_from_index(2), PeriodKind::Year);
        assert_eq!(period_from_index(3), PeriodKind::Custom);
        assert_eq!(period_from_index(9), PeriodKind::Month);
    }

    // KPIs.

    #[test]
    fn without_data_every_kpi_is_a_dash() {
        let env = test_env();
        let month = kpis(&view(&env, PeriodKind::Month));
        let labels: Vec<&str> = month.iter().map(|k| k.label.as_str()).collect();
        assert_eq!(
            labels,
            [
                "Taxa de conclusão",
                "Dias perfeitos",
                "Streak atual",
                "Hábitos ativos"
            ]
        );
        assert!(month.iter().all(|k| k.value == "—" && k.delta.is_empty()));
        let year = kpis(&view(&env, PeriodKind::Year));
        assert_eq!(year[2].label, "Maior streak");
        assert_eq!(year[3].label, "Hábitos criados");
    }

    #[test]
    fn the_month_kpis_show_rate_perfect_days_streak_and_habits() {
        let env = test_env();
        let habit = create_habit(&env.app, checkbox("Meditar")).expect("cria");
        for day in 1..=10 {
            toggle_checkbox(&env.app, habit, date(2026, 11, day)).expect("marca");
        }
        let items = kpis(&view(&env, PeriodKind::Month));
        // 10 dos 29 dias fechados.
        assert_eq!(items[0].value, "34%");
        assert_eq!(items[0].delta, "", "sem período anterior com dados");
        assert_eq!(items[1].value, "10 de 29");
        assert_eq!(items[2].value, "0 dias", "29/11 não foi cumprido");
        assert_eq!(items[2].delta, "Recorde: 10");
        assert_eq!(items[3].value, "1");
        assert_eq!(items[3].delta, "+1 novo");
        assert_eq!(items[3].tone, AnalyticsTone::Positive);
    }

    #[test]
    fn the_year_kpis_show_the_best_streak_and_created_habits() {
        let env = test_env();
        let habit = create_habit(&env.app, checkbox("Meditar")).expect("cria");
        for day in 1..=10 {
            toggle_checkbox(&env.app, habit, date(2026, 11, day)).expect("marca");
        }
        let items = kpis(&view(&env, PeriodKind::Year));
        // No Ano os dias perfeitos são só a contagem.
        assert_eq!(items[1].value, "10");
        assert_eq!(items[2].label, "Maior streak");
        assert_eq!(items[2].value, "10 dias");
        assert_eq!(items[2].delta, "nov 2026");
        assert_eq!(items[3].label, "Hábitos criados");
        assert_eq!(items[3].value, "1");
        assert_eq!(items[3].delta, "Nenhum arquivado");
    }

    // Heatmap.

    #[test]
    fn the_heatmap_has_52_weeks_with_future_today_and_levels() {
        let env = test_env();
        let habit = create_habit(&env.app, checkbox("Meditar")).expect("cria");
        for day in 1..=10 {
            toggle_checkbox(&env.app, habit, date(2026, 11, day)).expect("marca");
        }
        let data = view(&env, PeriodKind::Month);
        let cells = heat_cells(&data.heatmap, data.today);
        assert_eq!(cells.len(), 364);
        // A primeira coluna começa em 28/12/2025 (domingo): fora do ano, tracejado.
        assert_eq!(cells[0].kind, HeatKind::Future);
        // 1/1/2026 (quinta, linha 4): antes do primeiro hábito, não programado.
        assert_eq!(cells[4].kind, HeatKind::Neutral);
        // 5/11 (índice 312): dia perfeito, nível 4. 20/11 (índice 327): não cumprido, nível 0.
        assert_eq!((cells[312].kind, cells[312].level), (HeatKind::Level, 4));
        assert_eq!((cells[327].kind, cells[327].level), (HeatKind::Level, 0));
        // Hoje (30/11, índice 337) tem contorno; o dia seguinte já é futuro.
        assert!(cells[337].today);
        assert!(cells.iter().filter(|cell| cell.today).count() == 1);
        assert_eq!(cells[338].kind, HeatKind::Future);
    }

    // Linha de evolução.

    #[test]
    fn the_line_stays_inside_the_plot_and_ends_on_the_last_point() {
        let current = [Some(0.72), Some(0.80), Some(0.88)];
        let previous = [Some(0.70), None, Some(0.80)];
        let geometry = line_geometry(&current, &previous);
        assert!(geometry.has_data);
        assert!(geometry.current.starts_with("M 5.0 "));
        assert_eq!(geometry.current.matches('L').count(), 2);
        assert!(geometry.area.ends_with('Z'));
        assert!(geometry.area.contains("L 313.0 130.0 L 5.0 130.0"));
        // A lacuna da série anterior quebra a linha em vez de ligar por cima dela.
        assert_eq!(geometry.previous.matches('M').count(), 2);
        assert_eq!(geometry.previous.matches('L').count(), 0);
        let (x, y) = geometry.last.expect("último ponto");
        assert!((x - 313.0 / VIEW_WIDTH).abs() < 1e-4);
        assert!((0.0..=1.0).contains(&y));
        // 88% é o maior valor: fica no topo da faixa de 30 pontos (60–90): perto de y = 10.
        assert!(y * VIEW_HEIGHT < 20.0, "y = {}", y * VIEW_HEIGHT);
    }

    #[test]
    fn a_week_without_data_breaks_the_current_line_and_no_data_draws_nothing() {
        let broken = line_geometry(&[Some(0.5), None, Some(0.7)], &[]);
        assert_eq!(broken.current.matches('M').count(), 2);
        assert_eq!(broken.current.matches('L').count(), 0);
        assert_eq!(broken.area, "", "dois pontos soltos não formam área");

        let none = line_geometry(&[None, None], &[None]);
        assert!(!none.has_data);
        assert_eq!(none.current, "");
        assert_eq!(none.last, None);

        let single = line_geometry(&[Some(0.9)], &[]);
        assert!(single.has_data);
        assert!(single.last.is_some());
    }

    #[test]
    fn the_vertical_range_covers_every_value() {
        assert_eq!(y_range(&[72.0, 88.0]), (60.0, 90.0));
        assert_eq!(y_range(&[10.0, 95.0]), (0.0, 100.0));
        assert_eq!(y_range(&[100.0]), (70.0, 100.0));
        assert_eq!(y_range(&[]), (0.0, 100.0));
    }

    // Barras.

    #[test]
    fn energy_bars_mark_over_goal_live_and_gaps() {
        let buckets = [
            bucket(date(2026, 11, 27), Some(2000.0), false),
            bucket(date(2026, 11, 28), None, false),
            bucket(date(2026, 11, 29), Some(2800.0), false),
            bucket(date(2026, 11, 30), Some(1480.0), true),
        ];
        let (bars, goal) = bar_series(&buckets, Some(2400.0), BarStyle::Energy);
        let kinds: Vec<AnalyticsBarKind> = bars.iter().map(|b| b.kind).collect();
        assert_eq!(
            kinds,
            [
                AnalyticsBarKind::Base,
                AnalyticsBarKind::Gap,
                AnalyticsBarKind::Alt,
                AnalyticsBarKind::Live
            ]
        );
        assert_eq!(bars[1].height, 0.0, "lacuna, não barra zero");
        // A maior barra (2.800) define a escala: ocupa o gráfico todo; a meta fica abaixo.
        assert_eq!(bars[2].height, 1.0);
        assert!((goal.expect("meta") - 2400.0 / 2800.0).abs() < 1e-6);
    }

    #[test]
    fn water_bars_use_the_full_color_when_the_goal_is_reached() {
        let buckets = [
            bucket(date(2026, 11, 28), Some(3000.0), false),
            bucket(date(2026, 11, 29), Some(2999.0), false),
        ];
        let (bars, goal) = bar_series(&buckets, Some(3000.0), BarStyle::Water);
        assert_eq!(bars[0].kind, AnalyticsBarKind::Alt);
        assert_eq!(bars[1].kind, AnalyticsBarKind::Base);
        // Sem folga a escala seria a maior barra; a meta cai a 1 / 1,2 da altura.
        assert!((goal.expect("meta") - 1.0 / 1.2).abs() < 1e-6);
    }

    #[test]
    fn bars_without_any_value_are_all_gaps_and_have_no_goal_line() {
        let buckets = [bucket(date(2026, 11, 29), None, false)];
        let (bars, goal) = bar_series(&buckets, None, BarStyle::Energy);
        assert_eq!(bars.len(), 1);
        assert_eq!(bars[0].kind, AnalyticsBarKind::Gap);
        assert_eq!(goal, None);
        assert!(bar_series(&[], None, BarStyle::Water).0.is_empty());
    }

    #[test]
    fn the_axis_shows_first_middle_and_last() {
        let days: Vec<Bucket> = (1..=30)
            .map(|d| bucket(date(2026, 11, d), None, false))
            .collect();
        assert_eq!(
            axis_labels(&days, Granularity::Day),
            ["1 nov", "15 nov", "30 nov"]
        );
        let months = [
            bucket(date(2026, 1, 1), None, false),
            bucket(date(2026, 2, 1), None, false),
            bucket(date(2026, 3, 1), None, false),
        ];
        assert_eq!(
            axis_labels(&months, Granularity::Month),
            ["jan", "fev", "mar"]
        );
        assert_eq!(
            axis_labels(&months[..1], Granularity::Month),
            ["jan"],
            "uma barra só"
        );
        assert!(axis_labels(&[], Granularity::Day).is_empty());
    }

    // Metas quantitativas.

    #[test]
    fn quantity_values_use_the_unit_of_the_habit() {
        assert_eq!(quantity_text(7.2, Some("h")), "7h12");
        assert_eq!(quantity_text(7.0833, Some("h")), "7h05");
        assert_eq!(quantity_text(41.4, Some("min")), "41 min");
        assert_eq!(quantity_text(21.4, Some("páginas")), "21,4 págs");
        assert_eq!(quantity_text(20.0, Some("páginas")), "20 págs");
        assert_eq!(quantity_text(1.5, Some("lição")), "1,5 lição");
        assert_eq!(quantity_text(3.0, None), "3");
    }

    #[test]
    fn the_goal_text_names_ideal_and_minimum_once() {
        // Os espaços entre rótulo e valor são não separáveis (\u{a0}).
        let reading = card(Some("páginas"), Some(10.0), Some(20.0), vec![], None);
        assert_eq!(goal_text(&reading), "Ideal\u{a0}20 · mín.\u{a0}10");
        let study = card(Some("min"), None, Some(45.0), vec![], None);
        assert_eq!(goal_text(&study), "Ideal\u{a0}45\u{a0}min");
        let same = card(Some("min"), Some(45.0), Some(45.0), vec![], None);
        assert_eq!(
            goal_text(&same),
            "Ideal\u{a0}45\u{a0}min",
            "mínima igual à ideal não repete"
        );
        let sleep = card(Some("h"), Some(7.0), Some(8.0), vec![], None);
        assert_eq!(goal_text(&sleep), "Ideal\u{a0}8h · mín.\u{a0}7h");
        let none = card(None, None, None, vec![], None);
        assert_eq!(goal_text(&none), "Sem meta");
    }

    #[test]
    fn the_mini_bars_have_ten_slots_and_gaps_for_missing_days() {
        let item = card(
            Some("páginas"),
            Some(10.0),
            Some(20.0),
            vec![Some(20.0), None, Some(10.0)],
            Some(15.0),
        );
        let quant = quant(&item);
        let bars: Vec<AnalyticsBar> = quant.bars.iter().collect();
        assert_eq!(bars.len(), 10);
        // As sete mais antigas não existem; o dia sem registro é lacuna.
        assert!(bars[..7].iter().all(|b| b.kind == AnalyticsBarKind::Gap));
        assert_eq!(bars[7].height, 1.0);
        assert_eq!(bars[8].kind, AnalyticsBarKind::Gap);
        assert_eq!(bars[9].height, 0.5);
        assert_eq!(quant.value, "15 págs");
        assert_eq!(quant.goal, "Ideal\u{a0}20 · mín.\u{a0}10");

        let no_data = quant_of_none();
        assert_eq!(no_data.value, "—");
    }

    fn quant_of_none() -> AnalyticsQuant {
        quant(&card(Some("min"), None, Some(45.0), vec![None, None], None))
    }

    // Alimentação.

    #[test]
    fn a_macro_row_shows_average_goal_and_percent() {
        let row = macro_row(&macro_stat(Nutrient::Protein, 30, Some(142.0)));
        assert_eq!(row.name, "Proteínas");
        assert_eq!(row.detail, "142 / 160 g · 89%");
        assert!((row.fraction - 0.8875).abs() < 1e-4);
        assert_eq!(row.kind, AnalyticsMacroKind::Protein);

        let none = macro_row(&macro_stat(Nutrient::Fiber, 0, None));
        assert_eq!(none.detail, "— / 160 g");
        assert_eq!(none.fraction, 0.0);

        let over = macro_row(&macro_stat(Nutrient::Fat, 30, Some(200.0)));
        assert_eq!(over.fraction, 1.0, "a barra para na meta");
    }

    #[test]
    fn the_coverage_note_names_each_nutrient_informed_on_fewer_days() {
        let macros = [
            macro_stat(Nutrient::Protein, 30, Some(140.0)),
            macro_stat(Nutrient::Carbs, 30, Some(250.0)),
            macro_stat(Nutrient::Fat, 30, Some(70.0)),
            macro_stat(Nutrient::Fiber, 18, Some(24.0)),
        ];
        assert_eq!(
            coverage_note(&macros),
            "Fibras foram registradas em 18 de 30 dias. \
             As médias consideram apenas os dias em que cada nutriente foi informado."
        );

        let two = [
            macro_stat(Nutrient::Carbs, 29, Some(250.0)),
            macro_stat(Nutrient::Fiber, 18, Some(24.0)),
        ];
        assert_eq!(
            coverage_note(&two),
            "Carboidratos foram registrados em 29 de 30 dias. \
             Fibras foram registradas em 18 de 30 dias. \
             As médias consideram apenas os dias em que cada nutriente foi informado."
        );
        // Todos cobrem o período, ou ninguém informou: sem nota.
        assert_eq!(coverage_note(&macros[..3]), "");
        assert_eq!(coverage_note(&[macro_stat(Nutrient::Fiber, 0, None)]), "");
    }

    fn nutrition_view(average: Option<f64>, goal: Option<f64>) -> NutritionView {
        NutritionView {
            kcal_goal: goal,
            kcal_mean: mean(average, 29, 29),
            granularity: Granularity::Day,
            kcal_bars: Vec::new(),
            macros: Vec::new(),
        }
    }

    #[test]
    fn energy_is_shown_in_the_chosen_unit_only() {
        let view = nutrition_view(Some(2214.0), Some(2400.0));
        let kcal = nutrition_text(&view, EnergyUnit::Kcal);
        assert_eq!(kcal.average, "2.214");
        assert_eq!(kcal.goal, "Meta 2.400 · 92%");
        let kj = nutrition_text(&view, EnergyUnit::Kj);
        assert_eq!(kj.average, "9.263");
        assert_eq!(kj.goal, "Meta 10.042 · 92%");
        assert!(kj.summary.contains("kJ"));
    }

    #[test]
    fn energy_without_data_or_goal_stays_honest() {
        let no_data = nutrition_text(&nutrition_view(None, Some(2400.0)), EnergyUnit::Kcal);
        assert_eq!(no_data.average, "—");
        assert_eq!(no_data.goal, "Meta 2.400");
        let no_goal = nutrition_text(&nutrition_view(Some(2000.0), None), EnergyUnit::Kcal);
        assert_eq!(no_goal.goal, "");
    }

    // Hidratação.

    #[test]
    fn water_is_shown_in_liters_or_ounces() {
        assert_eq!(volume_text(2600.0, WaterUnit::Ml), "2,6 L");
        assert_eq!(volume_text(2600.0, WaterUnit::Oz), "88 oz");
        assert_eq!(volume_text(260.0, WaterUnit::Ml), "0,3 L");
    }

    #[test]
    fn the_water_change_has_sign_tone_and_label() {
        let up = volume_change(Some(2600.0), Some(2300.0), WaterUnit::Ml, "outubro");
        assert_eq!(
            up,
            Some(("+0,3 L vs outubro".to_owned(), AnalyticsTone::Positive))
        );
        let down = volume_change(Some(2300.0), Some(2600.0), WaterUnit::Ml, "outubro");
        assert_eq!(
            down,
            Some(("−0,3 L vs outubro".to_owned(), AnalyticsTone::Negative))
        );
        let same = volume_change(Some(2600.0), Some(2580.0), WaterUnit::Ml, "outubro");
        assert_eq!(
            same,
            Some(("Sem alteração".to_owned(), AnalyticsTone::Neutral))
        );
        assert_eq!(
            volume_change(Some(2600.0), None, WaterUnit::Ml, "outubro"),
            None
        );
        let oz = volume_change(Some(2600.0), Some(2300.0), WaterUnit::Oz, "2025");
        assert_eq!(
            oz,
            Some(("+10 oz vs 2025".to_owned(), AnalyticsTone::Positive))
        );
    }

    #[test]
    fn the_hydration_blocks_read_like_the_design() {
        let view = HydrationView {
            goal_ml: Some(3000.0),
            mean: mean(Some(2600.0), 30, 30),
            previous_mean: mean(Some(2300.0), 31, 31),
            met: Some(GoalDays {
                reached: 19,
                days_in_window: 30,
            }),
            granularity: Granularity::Day,
            bars: Vec::new(),
        };
        let text = hydration_text(&view, WaterUnit::Ml, "outubro");
        assert_eq!(text.average, "2,6 L");
        assert_eq!(text.delta, "+0,3 L vs outubro");
        assert_eq!(text.delta_tone, AnalyticsTone::Positive);
        assert_eq!(text.met, "19 dias");
        assert_eq!(text.met_detail, "63% do período");
        assert!(text.summary.contains("3,0 L"));

        let empty = HydrationView {
            goal_ml: None,
            mean: mean(None, 0, 0),
            previous_mean: mean(None, 0, 0),
            met: None,
            granularity: Granularity::Day,
            bars: Vec::new(),
        };
        let text = hydration_text(&empty, WaterUnit::Ml, "outubro");
        assert_eq!((text.average.as_str(), text.delta.as_str()), ("—", ""));
        assert_eq!((text.met.as_str(), text.met_detail.as_str()), ("—", ""));
    }

    // Dias da semana e hábitos.

    #[test]
    fn the_weekday_and_habit_rows_are_ready_to_show() {
        let env = test_env();
        let habit = create_habit(&env.app, checkbox("Meditar")).expect("cria");
        for day in [2, 9, 16, 23] {
            toggle_checkbox(&env.app, habit, date(2026, 11, day)).expect("marca");
        }
        let data = view(&env, PeriodKind::Month);
        let days = weekdays(&data);
        let labels: Vec<String> = days.iter().map(|d| d.label.to_string()).collect();
        assert_eq!(labels, ["Seg", "Ter", "Qua", "Qui", "Sex", "Sáb", "Dom"]);
        // As segundas de novembro (2, 9, 16, 23) foram feitas; as outras não.
        assert_eq!(days[0].value, "100%");
        assert!(days[0].best);
        assert_eq!(days[1].value, "0%");
        assert!(!days[1].best);

        let rows = rates(&data);
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].name, "Meditar");
        assert_eq!(rows[0].frequency, "4/29");
        assert_eq!(rows[0].rate, "14%");
        assert_eq!(rows[0].category, Category::Generic);
    }

    #[test]
    fn every_habit_kind_has_a_ui_category() {
        for kind in HabitKind::ALL {
            let expected = match kind {
                HabitKind::Generic => Category::Generic,
                HabitKind::Workout => Category::Workout,
                HabitKind::Food => Category::Food,
                HabitKind::Water => Category::Water,
                HabitKind::Reading => Category::Reading,
                HabitKind::Study => Category::Study,
                HabitKind::Sleep => Category::Sleep,
            };
            assert_eq!(ui_category(kind), expected);
        }
        let _ = time(0, 0);
    }
}
