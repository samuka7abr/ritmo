//! Analytics: períodos, taxas e séries sobre os resumos diários
//! (docs/telas/analytics.md, docs/arquitetura/performance.md, decisões D1, D2
//! e D8).
//!
//! Só cálculo sobre resumos já prontos: sem SQL, sem UI e sem relógio ("hoje"
//! entra como parâmetro). Regras de base:
//!
//! - **Só dias fechados** (antes de hoje) entram em taxas, contagens e médias.
//!   Hoje em andamento nunca é denominador.
//! - **Dia neutro** (nenhum hábito programado, D8) fica fora de todo denominador.
//! - **Ausente nunca é 0**: média de nutriente ou de hábito considera só os dias
//!   com valor (`informed_mean`, `quantity_stats`).
//!
//! As regras que o handoff não define estão marcadas com `PROVISÓRIO` e listadas
//! em docs/telas/analytics.md.

use std::collections::BTreeMap;

use chrono::{Datelike, Days, Months, NaiveDate, Weekday};

use crate::day::{DaySummary, StreakResult};
use crate::habit::{Habit, HabitStatus};
use crate::ids::HabitId;
use crate::state::HabitDayState;

/// Dias do período personalizado. PROVISÓRIO: sem seletor desenhado, vale os
/// últimos 90 dias até hoje.
pub const CUSTOM_PERIOD_DAYS: u64 = 90;
/// Semanas do heatmap anual: dois blocos de 26 (DESIGN.md §5.5).
pub const HEATMAP_WEEKS: usize = 52;
/// Semanas da linha de evolução em `Semana` e `Mês`. PROVISÓRIO: 12, como o
/// `.dc.html` (`S1`..`S12`), para a linha ter pontos suficientes.
pub const EVOLUTION_WEEKS: usize = 12;
/// Rótulos do eixo da evolução (`S1`, `S3`, `S5`, `S7`, `S9`, `S12`).
pub const AXIS_LABELS: usize = 6;
/// Segunda a domingo, a ordem de "Melhores dias da semana". PROVISÓRIO: fixa,
/// como o `.dc.html`, sem seguir `week.first_day`.
pub const MON_TO_SUN: [Weekday; 7] = [
    Weekday::Mon,
    Weekday::Tue,
    Weekday::Wed,
    Weekday::Thu,
    Weekday::Fri,
    Weekday::Sat,
    Weekday::Sun,
];

// ------------------------------------------------------------------ períodos

/// Período escolhido no segmentado.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PeriodKind {
    Week,
    Month,
    Year,
    /// PROVISÓRIO: últimos [`CUSTOM_PERIOD_DAYS`] dias até hoje.
    Custom,
}

impl PeriodKind {
    pub const ALL: [PeriodKind; 4] = [
        PeriodKind::Week,
        PeriodKind::Month,
        PeriodKind::Year,
        PeriodKind::Custom,
    ];
}

/// Intervalo de datas, inclusivo nas duas pontas.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct DateRange {
    pub start: NaiveDate,
    pub end: NaiveDate,
}

impl DateRange {
    pub fn new(start: NaiveDate, end: NaiveDate) -> Self {
        DateRange { start, end }
    }

    /// Quantidade de dias. Intervalo invertido tem 0.
    pub fn days(&self) -> u32 {
        u32::try_from((self.end - self.start).num_days() + 1).unwrap_or(0)
    }

    pub fn contains(&self, date: NaiveDate) -> bool {
        self.start <= date && date <= self.end
    }

    pub fn iter(&self) -> impl Iterator<Item = NaiveDate> + use<> {
        let end = self.end;
        self.start.iter_days().take_while(move |date| *date <= end)
    }
}

/// O período escolhido e o anterior (mesma natureza: semana, mês, ano ou 90 dias).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PeriodPair {
    pub kind: PeriodKind,
    pub current: DateRange,
    pub previous: DateRange,
}

fn plus_days(date: NaiveDate, days: u64) -> NaiveDate {
    date.checked_add_days(Days::new(days)).unwrap_or(date)
}

fn minus_days(date: NaiveDate, days: u64) -> NaiveDate {
    date.checked_sub_days(Days::new(days)).unwrap_or(date)
}

/// Primeiro dia da semana de `date`, com a semana começando em `first`
/// (`week.first_day`).
pub fn week_start(date: NaiveDate, first: Weekday) -> NaiveDate {
    let back = (7 + date.weekday().num_days_from_sunday() - first.num_days_from_sunday()) % 7;
    minus_days(date, u64::from(back))
}

fn month_range(date: NaiveDate) -> DateRange {
    let start = date.with_day(1).unwrap_or(date);
    let next = start.checked_add_months(Months::new(1)).unwrap_or(start);
    DateRange {
        start,
        end: next.pred_opt().unwrap_or(start),
    }
}

fn year_range(year: i32, fallback: NaiveDate) -> DateRange {
    DateRange {
        start: NaiveDate::from_ymd_opt(year, 1, 1).unwrap_or(fallback),
        end: NaiveDate::from_ymd_opt(year, 12, 31).unwrap_or(fallback),
    }
}

/// O período de `kind` que contém `today` e o anterior.
///
/// `Semana` é a semana corrente (começa em `first`), `Mês` o mês corrente,
/// `Ano` o ano corrente e `Período` os últimos 90 dias até hoje (PROVISÓRIO).
/// O anterior é a semana, o mês, o ano ou os 90 dias imediatamente antes.
pub fn resolve_period(kind: PeriodKind, today: NaiveDate, first: Weekday) -> PeriodPair {
    let (current, previous) = match kind {
        PeriodKind::Week => {
            let start = week_start(today, first);
            (
                DateRange::new(start, plus_days(start, 6)),
                DateRange::new(minus_days(start, 7), minus_days(start, 1)),
            )
        }
        PeriodKind::Month => {
            let current = month_range(today);
            (
                current,
                month_range(current.start.pred_opt().unwrap_or(current.start)),
            )
        }
        PeriodKind::Year => (
            year_range(today.year(), today),
            year_range(today.year() - 1, today),
        ),
        PeriodKind::Custom => {
            let start = minus_days(today, CUSTOM_PERIOD_DAYS - 1);
            (
                DateRange::new(start, today),
                DateRange::new(minus_days(start, CUSTOM_PERIOD_DAYS), minus_days(start, 1)),
            )
        }
    };
    PeriodPair {
        kind,
        current,
        previous,
    }
}

/// Dias fechados do intervalo: do início até ontem (hoje nunca entra). `None`
/// quando não sobra nenhum.
pub fn closed_range(range: DateRange, today: NaiveDate) -> Option<DateRange> {
    let end = range.end.min(today.pred_opt()?);
    (range.start <= end).then_some(DateRange {
        start: range.start,
        end,
    })
}

/// Janela de comparação: os primeiros dias do período anterior, tantos quantos
/// os dias fechados do atual. Assim `+5 dias` compara períodos do mesmo tamanho
/// (um mês de 31 dias contra um mês corrente de 29 dias fechados).
pub fn comparison_window(
    previous: DateRange,
    current_closed: Option<DateRange>,
) -> Option<DateRange> {
    let length = u64::from(current_closed?.days());
    if length == 0 {
        return None;
    }
    let end = previous.end.min(plus_days(previous.start, length - 1));
    Some(DateRange {
        start: previous.start,
        end,
    })
}

// ------------------------------------------------------------------ taxas

/// Contagens dos dias fechados de uma janela. Dia neutro fica de fora (D8).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CompletionStats {
    /// Dias com ao menos um hábito programado: o denominador de "dias perfeitos".
    pub days: u32,
    /// Dias com todos os hábitos concluídos (meta ideal).
    pub perfect_days: u32,
    /// Dias com todas as metas mínimas atingidas (`goals_met`).
    pub goals_met_days: u32,
    /// Hábitos concluídos, somados dos dias.
    pub done: u32,
    /// Hábitos programados (sem os pulados), somados dos dias.
    pub scheduled: u32,
}

impl CompletionStats {
    /// Nenhum dia com hábito na janela: a tela mostra "—".
    pub fn is_empty(&self) -> bool {
        self.days == 0
    }

    /// Taxa de conclusão, de 0 a 1. PROVISÓRIO: concluídos sobre programados,
    /// somados na janela (a mesma conta da taxa por hábito). `None` sem dias.
    pub fn rate(&self) -> Option<f64> {
        (self.scheduled > 0).then(|| f64::from(self.done) / f64::from(self.scheduled))
    }
}

/// Estatísticas dos dias de `days` que caem em `window`.
pub fn completion_stats(days: &[DaySummary], window: DateRange) -> CompletionStats {
    let mut stats = CompletionStats::default();
    for day in days
        .iter()
        .filter(|day| window.contains(day.date) && !day.is_neutral())
    {
        stats.days += 1;
        stats.done += day.done;
        stats.scheduled += day.scheduled;
        stats.perfect_days += u32::from(day.is_perfect());
        stats.goals_met_days += u32::from(day.goals_met());
    }
    stats
}

/// Taxa como percentual inteiro (`0.844` vira `84`).
pub fn rounded_percent(rate: f64) -> i32 {
    (rate * 100.0).round() as i32
}

/// Diferença entre dois valores, com a direção separada do tamanho para a tela
/// mostrar sinal e cor (nunca só cor).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Variation {
    Up(u32),
    Down(u32),
    Same,
}

impl Variation {
    pub fn between(current: i64, previous: i64) -> Self {
        let diff = current - previous;
        match diff.signum() {
            1 => Variation::Up(u32::try_from(diff).unwrap_or(u32::MAX)),
            -1 => Variation::Down(u32::try_from(-diff).unwrap_or(u32::MAX)),
            _ => Variation::Same,
        }
    }
}

/// Variação da taxa em pontos percentuais, entre os percentuais já
/// arredondados (a conta bate com o que a tela mostra). `None` se um dos
/// períodos não tem dados.
pub fn rate_variation(current: &CompletionStats, previous: &CompletionStats) -> Option<Variation> {
    let current = rounded_percent(current.rate()?);
    let previous = rounded_percent(previous.rate()?);
    Some(Variation::between(i64::from(current), i64::from(previous)))
}

/// Variação de dias perfeitos. `None` se um dos períodos não tem dias.
pub fn perfect_days_variation(
    current: &CompletionStats,
    previous: &CompletionStats,
) -> Option<Variation> {
    if current.is_empty() || previous.is_empty() {
        return None;
    }
    Some(Variation::between(
        i64::from(current.perfect_days),
        i64::from(previous.perfect_days),
    ))
}

// ------------------------------------------------------------------ sequência

/// Maior corrida de dias com metas cumpridas dentro da janela.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BestRun {
    pub length: u32,
    /// Último dia cumprido da corrida (a tela mostra o mês e o ano: `mar 2026`).
    pub end: NaiveDate,
}

/// Maior corrida dentro de `window`, com as regras da sequência: cumprido soma,
/// neutro não muda, falhou zera. Em empate vale a mais recente. `None` sem
/// nenhum dia cumprido.
pub fn best_run(days: &[DaySummary], window: DateRange) -> Option<BestRun> {
    let mut inside: Vec<&DaySummary> = days
        .iter()
        .filter(|day| window.contains(day.date))
        .collect();
    inside.sort_by_key(|day| day.date);

    let mut run = 0;
    let mut best: Option<BestRun> = None;
    for day in inside {
        match day.streak_result() {
            StreakResult::Met => {
                run += 1;
                if best.is_none_or(|b| run >= b.length) {
                    best = Some(BestRun {
                        length: run,
                        end: day.date,
                    });
                }
            }
            StreakResult::Neutral => {}
            StreakResult::Failed => run = 0,
        }
    }
    best
}

// ------------------------------------------------------------------ dias da semana

/// Taxa de conclusão de um dia da semana na janela.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WeekdayRate {
    pub weekday: Weekday,
    /// `None` quando o dia da semana não teve nenhum dia com hábito.
    pub rate: Option<f64>,
    pub days: u32,
}

/// Taxa por dia da semana (segunda a domingo), com a mesma conta da taxa geral.
pub fn weekday_rates(days: &[DaySummary], window: DateRange) -> [WeekdayRate; 7] {
    MON_TO_SUN.map(|weekday| {
        let mut done = 0;
        let mut scheduled = 0;
        let mut counted = 0;
        for day in days.iter().filter(|day| {
            window.contains(day.date) && day.date.weekday() == weekday && !day.is_neutral()
        }) {
            done += day.done;
            scheduled += day.scheduled;
            counted += 1;
        }
        WeekdayRate {
            weekday,
            rate: (scheduled > 0).then(|| f64::from(done) / f64::from(scheduled)),
            days: counted,
        }
    })
}

/// O dia da semana de maior taxa (o primeiro, de segunda a domingo, em
/// empate). `None` sem dados ou com a melhor taxa em zero.
pub fn best_weekday(rates: &[WeekdayRate]) -> Option<Weekday> {
    let mut best: Option<(Weekday, f64)> = None;
    for entry in rates {
        if let Some(rate) = entry.rate
            && rate > 0.0
            && best.is_none_or(|(_, top)| rate > top)
        {
            best = Some((entry.weekday, rate));
        }
    }
    best.map(|(weekday, _)| weekday)
}

// ------------------------------------------------------------------ evolução semanal

/// Taxa de uma semana (de `start` a `start + 6`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WeekRate {
    pub start: NaiveDate,
    /// `None` quando a semana não teve dias com hábito na janela.
    pub rate: Option<f64>,
}

/// Taxa de `weeks` semanas seguidas a partir de `first_week_start`. Só contam
/// os dias que caem em `eligible` (dias fechados e, no ano, só os do período).
pub fn weekly_rates(
    days: &[DaySummary],
    first_week_start: NaiveDate,
    weeks: usize,
    eligible: DateRange,
) -> Vec<WeekRate> {
    (0..weeks)
        .map(|index| {
            let start = plus_days(first_week_start, 7 * index as u64);
            let week = DateRange::new(start, plus_days(start, 6));
            let mut done = 0;
            let mut scheduled = 0;
            for day in days.iter().filter(|day| {
                week.contains(day.date) && eligible.contains(day.date) && !day.is_neutral()
            }) {
                done += day.done;
                scheduled += day.scheduled;
            }
            WeekRate {
                start,
                rate: (scheduled > 0).then(|| f64::from(done) / f64::from(scheduled)),
            }
        })
        .collect()
}

/// As semanas da linha de evolução: a janela atual e a anterior, do mesmo
/// tamanho, ambas alinhadas ao começo da semana.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EvolutionWindow {
    pub current_start: NaiveDate,
    pub previous_start: NaiveDate,
    pub weeks: usize,
}

/// PROVISÓRIO. `Semana` e `Mês`: as últimas 12 semanas terminando na semana do
/// fim do período (ou de hoje, se o período ainda não acabou), contra as 12
/// anteriores. `Ano` e `Período`: as semanas do próprio período, contra as
/// anteriores do mesmo número.
pub fn evolution_window(
    kind: PeriodKind,
    period: DateRange,
    today: NaiveDate,
    first: Weekday,
) -> EvolutionWindow {
    let last_week = week_start(period.end.min(today), first);
    let weeks = match kind {
        PeriodKind::Week | PeriodKind::Month => EVOLUTION_WEEKS,
        PeriodKind::Year | PeriodKind::Custom => {
            let span = (last_week - week_start(period.start, first)).num_days() / 7 + 1;
            usize::try_from(span).unwrap_or(1).max(1)
        }
    };
    let current_start = minus_days(last_week, 7 * (weeks as u64 - 1));
    EvolutionWindow {
        current_start,
        previous_start: minus_days(current_start, 7 * weeks as u64),
        weeks,
    }
}

/// Posições (0-based) dos rótulos do eixo: o primeiro, depois de `step` em
/// `step` e o último (`S1`, `S3`, `S5`, `S7`, `S9`, `S12` para 12 pontos).
pub fn axis_indices(count: usize, labels: usize) -> Vec<usize> {
    if count == 0 || labels == 0 {
        return Vec::new();
    }
    if count <= labels {
        return (0..count).collect();
    }
    if labels == 1 {
        return vec![0];
    }
    let step = ((count - 1) / (labels - 1)).max(1);
    let mut indices: Vec<usize> = (0..labels - 1).map(|i| i * step).collect();
    indices.push(count - 1);
    indices
}

// ------------------------------------------------------------------ heatmap

/// Intensidade de um dia no heatmap.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DayHeat {
    /// Sem hábito programado (D8): desenhado como não programado.
    Neutral,
    /// Nível de 0 (vazio) a 4 (dia perfeito).
    Level(u8),
}

/// Nível do dia. PROVISÓRIO (dia-e-sequencia.md, Em aberto 2): 4 = dia perfeito,
/// 3 = metas cumpridas (todos na mínima), 2 = metade ou mais dos hábitos na
/// mínima, 1 = algum hábito na mínima, 0 = nenhum. Assim os níveis 3 e 4 são
/// exatamente os "dias com metas cumpridas".
pub fn heat_level(summary: &DaySummary) -> DayHeat {
    if summary.is_neutral() {
        return DayHeat::Neutral;
    }
    DayHeat::Level(if summary.is_perfect() {
        4
    } else if summary.goals_met() {
        3
    } else if summary.min_reached * 2 >= summary.scheduled {
        2
    } else if summary.min_reached > 0 {
        1
    } else {
        0
    })
}

/// Primeiro dia (a primeira coluna) do heatmap de [`HEATMAP_WEEKS`] semanas do
/// ano: a semana do 1º de janeiro. PROVISÓRIO: nos últimos dias do ano, em que
/// hoje cairia fora das 52 semanas, a janela avança uma semana.
pub fn heatmap_start(year: i32, today: NaiveDate, first: Weekday) -> NaiveDate {
    let jan_first = NaiveDate::from_ymd_opt(year, 1, 1).unwrap_or(today);
    let start = week_start(jan_first, first);
    let end = plus_days(start, 7 * HEATMAP_WEEKS as u64 - 1);
    if today.year() == year && today > end {
        plus_days(start, 7)
    } else {
        start
    }
}

// ------------------------------------------------------------------ por hábito

/// Resultado de um hábito num dia fechado, como o agregado hábito × dia guarda.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HabitDayFact {
    pub habit_id: HabitId,
    pub date: NaiveDate,
    pub state: HabitDayState,
    pub min_reached: bool,
    /// Progresso na unidade das metas. `None` = nenhum registro alimentou o dia.
    pub progress: Option<f64>,
    /// Metas efetivas do dia (alimentação: da meta de kcal, D5).
    pub goal_min: Option<f64>,
    pub goal_ideal: Option<f64>,
}

impl HabitDayFact {
    /// O dia conta no denominador do hábito: programado e não pulado.
    fn counts(&self) -> bool {
        matches!(
            self.state,
            HabitDayState::Done | HabitDayState::Partial | HabitDayState::Missed
        )
    }
}

/// Dias concluídos e programados de um hábito na janela.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HabitRate {
    pub habit_id: HabitId,
    pub done: u32,
    pub scheduled: u32,
}

impl HabitRate {
    /// De 0 a 1. Só existe para hábito com ao menos um dia programado.
    pub fn rate(&self) -> f64 {
        if self.scheduled == 0 {
            0.0
        } else {
            f64::from(self.done) / f64::from(self.scheduled)
        }
    }
}

/// Taxa por hábito, da maior para a menor (empate: mais dias programados, depois
/// id). Pulado e não programado não contam; hábito sem nenhum dia contado some.
/// Hábito arquivado ou pausado entra pelos dias que teve (D1).
pub fn habit_rates(facts: &[HabitDayFact], window: DateRange) -> Vec<HabitRate> {
    let mut totals: BTreeMap<HabitId, (u32, u32)> = BTreeMap::new();
    for fact in facts
        .iter()
        .filter(|fact| window.contains(fact.date) && fact.counts())
    {
        let entry = totals.entry(fact.habit_id).or_insert((0, 0));
        entry.1 += 1;
        if fact.state == HabitDayState::Done {
            entry.0 += 1;
        }
    }
    let mut rates: Vec<HabitRate> = totals
        .into_iter()
        .map(|(habit_id, (done, scheduled))| HabitRate {
            habit_id,
            done,
            scheduled,
        })
        .collect();
    rates.sort_by(|a, b| {
        b.rate()
            .total_cmp(&a.rate())
            .then(b.scheduled.cmp(&a.scheduled))
            .then(a.habit_id.cmp(&b.habit_id))
    });
    rates
}

/// Média e últimos valores de um hábito quantitativo.
#[derive(Debug, Clone, PartialEq)]
pub struct QuantityStats {
    /// Média só sobre os dias com registro. `None` sem nenhum.
    pub average: Option<f64>,
    pub recorded_days: u32,
    /// Os últimos dias programados da janela, do mais antigo para o mais novo:
    /// `None` é um dia sem registro (lacuna, nunca barra zero).
    pub recent: Vec<Option<f64>>,
}

/// Média e mini-barras de um hábito. PROVISÓRIO: a média ignora os dias sem
/// registro (ausente nunca é 0) e as mini-barras mostram os últimos `recent`
/// dias programados.
pub fn quantity_stats(
    facts: &[HabitDayFact],
    habit_id: HabitId,
    window: DateRange,
    recent: usize,
) -> QuantityStats {
    let mut days: Vec<&HabitDayFact> = facts
        .iter()
        .filter(|fact| fact.habit_id == habit_id && window.contains(fact.date) && fact.counts())
        .collect();
    days.sort_by_key(|fact| fact.date);

    let recorded: Vec<f64> = days.iter().filter_map(|fact| fact.progress).collect();
    let average = if recorded.is_empty() {
        None
    } else {
        Some(recorded.iter().sum::<f64>() / recorded.len() as f64)
    };
    let skip = days.len().saturating_sub(recent);
    QuantityStats {
        average,
        recorded_days: u32::try_from(recorded.len()).unwrap_or(u32::MAX),
        recent: days.iter().skip(skip).map(|fact| fact.progress).collect(),
    }
}

/// Contagem de hábitos para o quarto KPI.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HabitCounts {
    /// Hábitos ativos agora.
    pub active: u32,
    /// Hábitos que começam no período, até hoje (PROVISÓRIO: `start_date` faz o
    /// papel de data de criação).
    pub created: u32,
    /// Dos criados no período, quantos estão arquivados.
    pub archived_of_created: u32,
}

pub fn habit_counts(habits: &[Habit], period: DateRange, today: NaiveDate) -> HabitCounts {
    let window = DateRange::new(period.start, period.end.min(today));
    let created: Vec<&Habit> = habits
        .iter()
        .filter(|habit| window.contains(habit.start_date))
        .collect();
    HabitCounts {
        active: count(habits.iter().filter(|h| h.status == HabitStatus::Active)),
        created: count(created.iter()),
        archived_of_created: count(
            created
                .iter()
                .filter(|habit| habit.status == HabitStatus::Archived),
        ),
    }
}

fn count<T>(items: impl Iterator<Item = T>) -> u32 {
    u32::try_from(items.count()).unwrap_or(u32::MAX)
}

// ------------------------------------------------------------------ água e nutrientes

/// Média de uma série diária só sobre os dias informados.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct InformedMean {
    /// `None` quando nenhum dia da janela informou o valor.
    pub average: Option<f64>,
    /// "registradas em X ..." dias.
    pub days_informed: u32,
    /// "... de Y dias": os dias da janela.
    pub days_in_window: u32,
}

/// Média de `values` (data, total do dia) dentro de `window`. Dia sem valor não
/// entra, nem como zero; um zero digitado entra como 0. `window` `None` é uma
/// janela sem dias.
pub fn informed_mean(values: &[(NaiveDate, f64)], window: Option<DateRange>) -> InformedMean {
    let Some(window) = window else {
        return InformedMean {
            average: None,
            days_informed: 0,
            days_in_window: 0,
        };
    };
    let mut by_day: BTreeMap<NaiveDate, f64> = BTreeMap::new();
    for &(date, value) in values.iter().filter(|(date, _)| window.contains(*date)) {
        *by_day.entry(date).or_insert(0.0) += value;
    }
    let informed = by_day.len();
    InformedMean {
        average: (informed > 0).then(|| by_day.values().sum::<f64>() / informed as f64),
        days_informed: u32::try_from(informed).unwrap_or(u32::MAX),
        days_in_window: window.days(),
    }
}

/// Dias da janela em que a meta foi atingida.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GoalDays {
    pub reached: u32,
    pub days_in_window: u32,
}

/// Dias com `total >= goal` na janela. Dia sem registro não atinge a meta, mas
/// segue contando nos dias da janela ("63% do período").
pub fn days_reaching_goal(values: &[(NaiveDate, f64)], goal: f64, window: DateRange) -> GoalDays {
    let mut totals: BTreeMap<NaiveDate, f64> = BTreeMap::new();
    for &(date, value) in values.iter().filter(|(date, _)| window.contains(*date)) {
        *totals.entry(date).or_insert(0.0) += value;
    }
    GoalDays {
        reached: count(totals.values().filter(|total| **total >= goal)),
        days_in_window: window.days(),
    }
}

/// Granularidade das barras diárias de alimentação e hidratação.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Granularity {
    Day,
    Week,
    Month,
}

/// PROVISÓRIO: `Semana` e `Mês` têm uma barra por dia (até 31); `Período`
/// (90 dias) uma por semana; `Ano` uma por mês. Mais barras não cabem na largura.
pub fn bar_granularity(kind: PeriodKind) -> Granularity {
    match kind {
        PeriodKind::Week | PeriodKind::Month => Granularity::Day,
        PeriodKind::Custom => Granularity::Week,
        PeriodKind::Year => Granularity::Month,
    }
}

/// Uma barra: um dia, uma semana ou um mês.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bucket {
    /// Primeiro dia da barra dentro da janela.
    pub start: NaiveDate,
    /// `None` = nenhum dia informado: lacuna, nunca barra zero.
    pub value: Option<f64>,
    /// Barra do dia em andamento (só na granularidade diária).
    pub live: bool,
}

/// Barras de `values` dentro de `window` (que pode terminar em hoje). Na barra
/// diária o valor é o do dia; na semanal e na mensal, a média dos dias fechados
/// informados dentro dela.
pub fn bucket_series(
    values: &[(NaiveDate, f64)],
    window: DateRange,
    granularity: Granularity,
    today: NaiveDate,
    first: Weekday,
) -> Vec<Bucket> {
    let by_day: BTreeMap<NaiveDate, f64> = values.iter().copied().collect();
    if granularity == Granularity::Day {
        return window
            .iter()
            .map(|date| Bucket {
                start: date,
                value: by_day.get(&date).copied(),
                live: date == today,
            })
            .collect();
    }

    let last_closed = today.pred_opt().unwrap_or(today);
    let mut buckets = Vec::new();
    let mut cursor = window.start;
    while cursor <= window.end {
        let unit_end = match granularity {
            Granularity::Week => plus_days(week_start(cursor, first), 6),
            Granularity::Day | Granularity::Month => month_range(cursor).end,
        };
        let end = unit_end.min(window.end);
        let closed_end = end.min(last_closed);
        let informed: Vec<f64> = if cursor <= closed_end {
            by_day.range(cursor..=closed_end).map(|(_, v)| *v).collect()
        } else {
            Vec::new()
        };
        buckets.push(Bucket {
            start: cursor,
            value: (!informed.is_empty())
                .then(|| informed.iter().sum::<f64>() / informed.len() as f64),
            live: false,
        });
        match end.checked_add_days(Days::new(1)) {
            Some(next) => cursor = next,
            None => break,
        }
    }
    buckets
}

#[cfg(test)]
mod tests {
    use super::*;

    const TODAY: NaiveDate = match NaiveDate::from_ymd_opt(2026, 11, 30) {
        Some(d) => d,
        None => panic!("data válida nos testes"),
    };

    fn date(y: i32, m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, d).expect("data válida nos testes")
    }

    fn range(from: NaiveDate, to: NaiveDate) -> DateRange {
        DateRange::new(from, to)
    }

    fn day(date: NaiveDate, scheduled: u32, done: u32, min_reached: u32) -> DaySummary {
        DaySummary {
            date,
            scheduled,
            done,
            min_reached,
            pending: 0,
            missed: scheduled - min_reached,
        }
    }

    fn fact(
        habit: i64,
        date: NaiveDate,
        state: HabitDayState,
        progress: Option<f64>,
    ) -> HabitDayFact {
        HabitDayFact {
            habit_id: HabitId(habit),
            date,
            state,
            min_reached: state != HabitDayState::Missed,
            progress,
            goal_min: None,
            goal_ideal: None,
        }
    }

    // Períodos.

    #[test]
    fn week_start_follows_the_first_weekday_setting() {
        // 2026-11-30 é segunda.
        assert_eq!(week_start(TODAY, Weekday::Sun), date(2026, 11, 29));
        assert_eq!(week_start(TODAY, Weekday::Mon), date(2026, 11, 30));
        assert_eq!(week_start(TODAY, Weekday::Sat), date(2026, 11, 28));
        assert_eq!(
            week_start(date(2026, 12, 5), Weekday::Mon),
            date(2026, 11, 30)
        );
    }

    #[test]
    fn week_period_is_the_current_week_and_the_one_before() {
        let sunday_first = resolve_period(PeriodKind::Week, TODAY, Weekday::Sun);
        assert_eq!(
            sunday_first.current,
            range(date(2026, 11, 29), date(2026, 12, 5))
        );
        assert_eq!(
            sunday_first.previous,
            range(date(2026, 11, 22), date(2026, 11, 28))
        );

        let monday_first = resolve_period(PeriodKind::Week, TODAY, Weekday::Mon);
        assert_eq!(
            monday_first.current,
            range(date(2026, 11, 30), date(2026, 12, 6))
        );
        assert_eq!(
            monday_first.previous,
            range(date(2026, 11, 23), date(2026, 11, 29))
        );
    }

    #[test]
    fn month_period_is_the_current_month_and_the_previous_calendar_month() {
        let pair = resolve_period(PeriodKind::Month, TODAY, Weekday::Sun);
        assert_eq!(pair.current, range(date(2026, 11, 1), date(2026, 11, 30)));
        assert_eq!(pair.previous, range(date(2026, 10, 1), date(2026, 10, 31)));
    }

    #[test]
    fn month_period_crosses_the_year_boundary() {
        let pair = resolve_period(PeriodKind::Month, date(2026, 1, 15), Weekday::Sun);
        assert_eq!(pair.previous, range(date(2025, 12, 1), date(2025, 12, 31)));
    }

    #[test]
    fn year_period_is_the_current_year_and_the_one_before() {
        let pair = resolve_period(PeriodKind::Year, TODAY, Weekday::Sun);
        assert_eq!(pair.current, range(date(2026, 1, 1), date(2026, 12, 31)));
        assert_eq!(pair.previous, range(date(2025, 1, 1), date(2025, 12, 31)));
    }

    #[test]
    fn custom_period_is_the_last_90_days_ending_today() {
        let pair = resolve_period(PeriodKind::Custom, TODAY, Weekday::Sun);
        assert_eq!(pair.current, range(date(2026, 9, 2), TODAY));
        assert_eq!(pair.current.days(), 90);
        assert_eq!(pair.previous, range(date(2026, 6, 4), date(2026, 9, 1)));
        assert_eq!(pair.previous.days(), 90);
    }

    #[test]
    fn closed_range_never_includes_today() {
        let month = range(date(2026, 11, 1), date(2026, 11, 30));
        assert_eq!(
            closed_range(month, TODAY),
            Some(range(date(2026, 11, 1), date(2026, 11, 29)))
        );
        let past = range(date(2026, 10, 1), date(2026, 10, 31));
        assert_eq!(closed_range(past, TODAY), Some(past));
    }

    #[test]
    fn closed_range_is_none_when_the_period_starts_today_or_later() {
        let starts_today = range(TODAY, date(2026, 12, 6));
        assert_eq!(closed_range(starts_today, TODAY), None);
        let future = range(date(2026, 12, 1), date(2026, 12, 31));
        assert_eq!(closed_range(future, TODAY), None);
    }

    #[test]
    fn comparison_window_has_the_size_of_the_closed_current_days() {
        let pair = resolve_period(PeriodKind::Month, TODAY, Weekday::Sun);
        let closed = closed_range(pair.current, TODAY);
        assert_eq!(closed.map(|r| r.days()), Some(29));
        assert_eq!(
            comparison_window(pair.previous, closed),
            Some(range(date(2026, 10, 1), date(2026, 10, 29)))
        );
    }

    #[test]
    fn comparison_window_never_passes_the_previous_period() {
        let previous = range(date(2026, 2, 1), date(2026, 2, 28));
        let closed = Some(range(date(2026, 3, 1), date(2026, 3, 30)));
        assert_eq!(comparison_window(previous, closed), Some(previous));
        assert_eq!(comparison_window(previous, None), None);
    }

    // Taxas.

    #[test]
    fn completion_stats_skip_neutral_days_and_days_outside_the_window() {
        let november = range(date(2026, 11, 1), date(2026, 11, 29));
        let days = [
            day(date(2026, 11, 1), 4, 4, 4),  // perfeito
            day(date(2026, 11, 2), 4, 2, 4),  // metas cumpridas
            day(date(2026, 11, 3), 4, 1, 3),  // falhou
            day(date(2026, 11, 4), 0, 0, 0),  // neutro
            day(date(2026, 10, 31), 4, 4, 4), // fora da janela
        ];
        let stats = completion_stats(&days, november);
        assert_eq!(stats.days, 3);
        assert_eq!(stats.perfect_days, 1);
        assert_eq!(stats.goals_met_days, 2);
        assert_eq!((stats.done, stats.scheduled), (7, 12));
        assert_eq!(stats.rate(), Some(7.0 / 12.0));
    }

    #[test]
    fn completion_stats_without_days_have_no_rate() {
        let stats = completion_stats(&[], range(date(2026, 11, 1), date(2026, 11, 29)));
        assert!(stats.is_empty());
        assert_eq!(stats.rate(), None);
    }

    #[test]
    fn rate_variation_compares_rounded_percentages() {
        let current = CompletionStats {
            days: 29,
            done: 846,
            scheduled: 1000,
            ..CompletionStats::default()
        };
        let previous = CompletionStats {
            days: 31,
            done: 794,
            scheduled: 1000,
            ..CompletionStats::default()
        };
        // 84,6% e 79,4% aparecem como 85% e 79%: a variação é +6, não os 5,2 crus.
        assert_eq!(rate_variation(&current, &previous), Some(Variation::Up(6)));
        assert_eq!(
            rate_variation(&previous, &current),
            Some(Variation::Down(6))
        );
        assert_eq!(rate_variation(&current, &current), Some(Variation::Same));
    }

    #[test]
    fn variations_are_absent_when_a_period_has_no_data() {
        let some = CompletionStats {
            days: 5,
            done: 1,
            scheduled: 2,
            perfect_days: 1,
            goals_met_days: 1,
        };
        let none = CompletionStats::default();
        assert_eq!(rate_variation(&some, &none), None);
        assert_eq!(perfect_days_variation(&none, &some), None);
        assert_eq!(perfect_days_variation(&some, &none), None);
    }

    #[test]
    fn perfect_days_variation_counts_days() {
        let current = CompletionStats {
            days: 29,
            perfect_days: 22,
            ..CompletionStats::default()
        };
        let previous = CompletionStats {
            days: 29,
            perfect_days: 17,
            ..CompletionStats::default()
        };
        assert_eq!(
            perfect_days_variation(&current, &previous),
            Some(Variation::Up(5))
        );
    }

    // Sequência.

    #[test]
    fn best_run_is_the_longest_run_and_ends_on_its_last_met_day() {
        let mut days = Vec::new();
        // 5 cumpridos, um dia que falhou, 3 cumpridos.
        for offset in 0..5 {
            days.push(day(date(2026, 3, 1 + offset), 2, 2, 2));
        }
        days.push(day(date(2026, 3, 6), 2, 0, 1));
        for offset in 7..10 {
            days.push(day(date(2026, 3, offset), 2, 1, 2));
        }
        let best = best_run(&days, range(date(2026, 1, 1), date(2026, 12, 31)));
        assert_eq!(
            best,
            Some(BestRun {
                length: 5,
                end: date(2026, 3, 5)
            })
        );
    }

    #[test]
    fn best_run_ignores_neutral_days_and_days_outside_the_window() {
        let days = [
            day(date(2026, 3, 1), 2, 2, 2),
            day(date(2026, 3, 2), 0, 0, 0),
            day(date(2026, 3, 3), 2, 2, 2),
            day(date(2025, 12, 31), 2, 2, 2),
        ];
        let best = best_run(&days, range(date(2026, 1, 1), date(2026, 12, 31)));
        assert_eq!(best.map(|b| b.length), Some(2));
        assert_eq!(
            best_run(&[], range(date(2026, 1, 1), date(2026, 12, 31))),
            None
        );
    }

    #[test]
    fn best_run_prefers_the_most_recent_in_a_tie() {
        let days = [
            day(date(2026, 3, 1), 1, 1, 1),
            day(date(2026, 3, 2), 1, 0, 0),
            day(date(2026, 3, 3), 1, 1, 1),
        ];
        let best = best_run(&days, range(date(2026, 1, 1), date(2026, 12, 31)));
        assert_eq!(best.map(|b| b.end), Some(date(2026, 3, 3)));
    }

    // Dias da semana.

    #[test]
    fn weekday_rates_pool_each_weekday_and_leave_empty_ones_without_a_rate() {
        // 2026-11-02 e 2026-11-09 são segundas; 2026-11-03 é terça.
        let days = [
            day(date(2026, 11, 2), 4, 4, 4),
            day(date(2026, 11, 9), 4, 2, 4),
            day(date(2026, 11, 3), 0, 0, 0),
        ];
        let rates = weekday_rates(&days, range(date(2026, 11, 1), date(2026, 11, 29)));
        assert_eq!(rates[0].weekday, Weekday::Mon);
        assert_eq!(rates[0].rate, Some(0.75));
        assert_eq!(rates[0].days, 2);
        assert_eq!(rates[1].weekday, Weekday::Tue);
        assert_eq!(rates[1].rate, None, "dia neutro não vira 0%");
        assert_eq!(rates[6].weekday, Weekday::Sun);
    }

    #[test]
    fn best_weekday_is_the_highest_rate_and_the_first_in_a_tie() {
        let rate = |weekday, rate| WeekdayRate {
            weekday,
            rate,
            days: 1,
        };
        let rates = [
            rate(Weekday::Mon, Some(0.5)),
            rate(Weekday::Tue, Some(0.9)),
            rate(Weekday::Wed, Some(0.9)),
            rate(Weekday::Thu, None),
        ];
        assert_eq!(best_weekday(&rates), Some(Weekday::Tue));
        assert_eq!(best_weekday(&[rate(Weekday::Mon, Some(0.0))]), None);
        assert_eq!(best_weekday(&[rate(Weekday::Mon, None)]), None);
    }

    // Evolução semanal.

    #[test]
    fn weekly_rates_group_days_by_week_and_clip_to_the_eligible_days() {
        let days = [
            day(date(2026, 11, 1), 4, 2, 4),  // domingo, semana de 1/11
            day(date(2026, 11, 2), 4, 4, 4),  // segunda, semana de 1/11
            day(date(2026, 11, 9), 4, 4, 4),  // semana de 8/11
            day(date(2026, 11, 10), 4, 0, 0), // fora da janela elegível
        ];
        let eligible = range(date(2026, 11, 1), date(2026, 11, 9));
        let weeks = weekly_rates(&days, date(2026, 11, 1), 3, eligible);
        assert_eq!(weeks.len(), 3);
        assert_eq!(weeks[0].rate, Some(0.75));
        assert_eq!(weeks[1].rate, Some(1.0));
        assert_eq!(weeks[1].start, date(2026, 11, 8));
        assert_eq!(weeks[2].rate, None, "semana sem dias vira lacuna");
    }

    #[test]
    fn evolution_window_for_month_is_the_last_12_weeks_and_the_12_before() {
        let pair = resolve_period(PeriodKind::Month, TODAY, Weekday::Sun);
        let window = evolution_window(PeriodKind::Month, pair.current, TODAY, Weekday::Sun);
        assert_eq!(window.weeks, 12);
        // A última semana é a de 29/11; 11 semanas antes: 13/09.
        assert_eq!(window.current_start, date(2026, 9, 13));
        assert_eq!(window.previous_start, date(2026, 6, 21));
    }

    #[test]
    fn evolution_window_for_the_year_covers_the_weeks_up_to_today() {
        let pair = resolve_period(PeriodKind::Year, TODAY, Weekday::Sun);
        let window = evolution_window(PeriodKind::Year, pair.current, TODAY, Weekday::Sun);
        // Semana de 28/12/2025 até a de 29/11/2026: 49 semanas (336 dias depois, mais a primeira).
        assert_eq!(window.current_start, date(2025, 12, 28));
        assert_eq!(window.weeks, 49);
    }

    #[test]
    fn axis_indices_follow_the_design_for_12_points() {
        assert_eq!(axis_indices(12, 6), vec![0, 2, 4, 6, 8, 11]);
        assert_eq!(axis_indices(3, 6), vec![0, 1, 2]);
        assert_eq!(axis_indices(0, 6), Vec::<usize>::new());
        assert_eq!(axis_indices(13, 6), vec![0, 2, 4, 6, 8, 12]);
        assert_eq!(axis_indices(48, 6), vec![0, 9, 18, 27, 36, 47]);
    }

    // Heatmap.

    #[test]
    fn heat_level_ties_levels_3_and_4_to_goals_met_days() {
        let when = TODAY;
        assert_eq!(heat_level(&day(when, 4, 4, 4)), DayHeat::Level(4));
        assert_eq!(heat_level(&day(when, 4, 1, 4)), DayHeat::Level(3));
        assert_eq!(heat_level(&day(when, 4, 0, 2)), DayHeat::Level(2));
        assert_eq!(heat_level(&day(when, 4, 0, 1)), DayHeat::Level(1));
        assert_eq!(heat_level(&day(when, 4, 0, 0)), DayHeat::Level(0));
        assert_eq!(heat_level(&day(when, 0, 0, 0)), DayHeat::Neutral);
    }

    #[test]
    fn heatmap_starts_on_the_week_of_january_first() {
        // 1/1/2026 é quinta; com a semana começando no domingo, 28/12/2025.
        assert_eq!(heatmap_start(2026, TODAY, Weekday::Sun), date(2025, 12, 28));
        assert_eq!(heatmap_start(2026, TODAY, Weekday::Mon), date(2025, 12, 29));
    }

    #[test]
    fn heatmap_window_moves_a_week_when_today_would_fall_outside() {
        let late = date(2026, 12, 30);
        let start = heatmap_start(2026, late, Weekday::Sun);
        assert_eq!(start, date(2026, 1, 4));
        assert!(late <= plus_days(start, 7 * HEATMAP_WEEKS as u64 - 1));
        // Em 26/12 (sábado) ainda cabe na janela padrão.
        assert_eq!(
            heatmap_start(2026, date(2026, 12, 26), Weekday::Sun),
            date(2025, 12, 28)
        );
    }

    // Por hábito.

    #[test]
    fn habit_rates_are_sorted_from_highest_and_skip_skipped_days() {
        let window = range(date(2026, 11, 1), date(2026, 11, 29));
        let facts = [
            fact(1, date(2026, 11, 1), HabitDayState::Done, None),
            fact(1, date(2026, 11, 2), HabitDayState::Done, None),
            fact(2, date(2026, 11, 1), HabitDayState::Done, None),
            fact(2, date(2026, 11, 2), HabitDayState::Missed, None),
            fact(2, date(2026, 11, 3), HabitDayState::Partial, None),
            fact(3, date(2026, 11, 1), HabitDayState::Skipped, None),
            fact(4, date(2026, 11, 1), HabitDayState::Done, None),
            fact(4, date(2026, 10, 31), HabitDayState::Missed, None), // fora da janela
        ];
        let rates = habit_rates(&facts, window);
        let order: Vec<i64> = rates.iter().map(|r| r.habit_id.0).collect();
        // 1: 2/2, 4: 1/1 (empate de 100%: mais dias vence), 2: 1/3. O 3 só tem dia pulado.
        assert_eq!(order, vec![1, 4, 2]);
        assert_eq!((rates[2].done, rates[2].scheduled), (1, 3));
    }

    #[test]
    fn quantity_stats_average_only_the_recorded_days_and_keep_gaps() {
        let window = range(date(2026, 11, 1), date(2026, 11, 29));
        let facts = [
            fact(10, date(2026, 11, 1), HabitDayState::Done, Some(20.0)),
            fact(10, date(2026, 11, 2), HabitDayState::Missed, None),
            fact(10, date(2026, 11, 3), HabitDayState::Partial, Some(10.0)),
            fact(10, date(2026, 11, 4), HabitDayState::Skipped, Some(99.0)),
            fact(11, date(2026, 11, 1), HabitDayState::Done, Some(500.0)),
        ];
        let stats = quantity_stats(&facts, HabitId(10), window, 10);
        assert_eq!(stats.average, Some(15.0));
        assert_eq!(stats.recorded_days, 2);
        assert_eq!(stats.recent, vec![Some(20.0), None, Some(10.0)]);
    }

    #[test]
    fn quantity_stats_keep_only_the_last_days_and_have_no_average_without_records() {
        let window = range(date(2026, 11, 1), date(2026, 11, 29));
        let facts: Vec<HabitDayFact> = (1..=12)
            .map(|d| fact(10, date(2026, 11, d), HabitDayState::Missed, None))
            .collect();
        let stats = quantity_stats(&facts, HabitId(10), window, 10);
        assert_eq!(stats.average, None);
        assert_eq!(stats.recent.len(), 10);
    }

    #[test]
    fn habit_counts_use_status_and_start_date() {
        let habit = |id, start: NaiveDate, status| Habit {
            id: HabitId(id),
            name: "Hábito".to_string(),
            description: None,
            kind: crate::habit::HabitKind::Generic,
            category: crate::habit::HabitKind::Generic,
            icon: "cat-generic".to_string(),
            color_index: 0,
            tracking: crate::habit::Tracking::Checkbox,
            unit: None,
            step_value: None,
            goal_min: None,
            goal_ideal: None,
            frequency: crate::habit::Frequency::Daily,
            weekdays: crate::habit::Weekdays::ALL,
            month_days: Vec::new(),
            time_of_day: None,
            start_date: start,
            end_date: None,
            auto_complete: true,
            status,
            sort_order: 0,
        };
        let habits = [
            habit(1, date(2026, 8, 16), HabitStatus::Active),
            habit(2, date(2026, 11, 10), HabitStatus::Active),
            habit(3, date(2026, 11, 12), HabitStatus::Paused),
            habit(4, date(2026, 6, 1), HabitStatus::Archived),
            habit(5, date(2026, 12, 15), HabitStatus::Active), // começa depois de hoje
        ];
        let november = range(date(2026, 11, 1), date(2026, 11, 30));
        let counts = habit_counts(&habits, november, TODAY);
        assert_eq!(counts.active, 3);
        assert_eq!(counts.created, 2);
        assert_eq!(counts.archived_of_created, 0);

        let year = range(date(2026, 1, 1), date(2026, 12, 31));
        let counts = habit_counts(&habits, year, TODAY);
        assert_eq!(counts.created, 4);
        assert_eq!(counts.archived_of_created, 1);
    }

    // Água e nutrientes.

    #[test]
    fn informed_mean_skips_days_without_a_value_but_keeps_a_typed_zero() {
        let window = Some(range(date(2026, 11, 1), date(2026, 11, 10)));
        let values = [
            (date(2026, 11, 1), 24.0),
            (date(2026, 11, 2), 0.0),
            (date(2026, 11, 4), 30.0),
            (date(2026, 10, 31), 999.0),
        ];
        let mean = informed_mean(&values, window);
        assert_eq!(mean.average, Some(18.0));
        assert_eq!(mean.days_informed, 3);
        assert_eq!(mean.days_in_window, 10);
    }

    #[test]
    fn informed_mean_without_values_or_window_has_no_average() {
        let window = range(date(2026, 11, 1), date(2026, 11, 10));
        assert_eq!(informed_mean(&[], Some(window)).average, None);
        let none = informed_mean(&[(date(2026, 11, 1), 5.0)], None);
        assert_eq!(
            (none.average, none.days_informed, none.days_in_window),
            (None, 0, 0)
        );
    }

    #[test]
    fn days_reaching_goal_count_days_and_leave_missing_days_in_the_denominator() {
        let window = range(date(2026, 11, 1), date(2026, 11, 10));
        let values = [
            (date(2026, 11, 1), 3000.0),
            (date(2026, 11, 2), 2999.0),
            (date(2026, 11, 3), 3500.0),
        ];
        let goal = days_reaching_goal(&values, 3000.0, window);
        assert_eq!(goal.reached, 2);
        assert_eq!(goal.days_in_window, 10);
    }

    #[test]
    fn bar_granularity_groups_long_periods() {
        assert_eq!(bar_granularity(PeriodKind::Week), Granularity::Day);
        assert_eq!(bar_granularity(PeriodKind::Month), Granularity::Day);
        assert_eq!(bar_granularity(PeriodKind::Custom), Granularity::Week);
        assert_eq!(bar_granularity(PeriodKind::Year), Granularity::Month);
    }

    #[test]
    fn daily_buckets_leave_a_gap_for_days_without_data_and_mark_today_live() {
        let window = range(date(2026, 11, 28), TODAY);
        let values = [(date(2026, 11, 28), 2000.0), (TODAY, 1750.0)];
        let buckets = bucket_series(&values, window, Granularity::Day, TODAY, Weekday::Sun);
        assert_eq!(buckets.len(), 3);
        assert_eq!(buckets[0].value, Some(2000.0));
        assert_eq!(buckets[1].value, None, "sem registro: lacuna");
        assert_eq!(buckets[2].value, Some(1750.0));
        assert!(buckets[2].live);
        assert!(!buckets[0].live);
    }

    #[test]
    fn weekly_buckets_average_the_informed_closed_days() {
        // Semanas (domingo): 1-7, 8-14 e 15-21 de novembro.
        let window = range(date(2026, 11, 1), date(2026, 11, 21));
        let values = [
            (date(2026, 11, 2), 2000.0),
            (date(2026, 11, 4), 3000.0),
            (date(2026, 11, 16), 1000.0),
        ];
        let buckets = bucket_series(&values, window, Granularity::Week, TODAY, Weekday::Sun);
        // 1/11 é domingo: as semanas começam em 1, 8 e 15.
        assert_eq!(buckets.len(), 3);
        assert_eq!(buckets[0].start, date(2026, 11, 1));
        assert_eq!(buckets[0].value, Some(2500.0));
        assert_eq!(buckets[1].value, None);
        assert_eq!(buckets[2].value, Some(1000.0));
    }

    #[test]
    fn monthly_buckets_clip_the_first_and_exclude_today_from_the_average() {
        let window = range(date(2026, 10, 20), TODAY);
        let values = [
            (date(2026, 10, 25), 2000.0),
            (date(2026, 11, 3), 2600.0),
            (TODAY, 100.0),
        ];
        let buckets = bucket_series(&values, window, Granularity::Month, TODAY, Weekday::Sun);
        assert_eq!(buckets.len(), 2);
        assert_eq!(buckets[0].start, date(2026, 10, 20));
        assert_eq!(buckets[0].value, Some(2000.0));
        assert_eq!(buckets[1].start, date(2026, 11, 1));
        assert_eq!(buckets[1].value, Some(2600.0), "hoje não entra na média");
    }
}
