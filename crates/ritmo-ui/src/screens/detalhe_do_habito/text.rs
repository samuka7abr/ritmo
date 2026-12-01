//! Textos do Detalhe do hábito, derivados no Rust (o `.slint` só exibe). Spec:
//! docs/telas/detalhe-do-habito.md.
//!
//! Funções puras sobre a visão do caso de uso (`ritmo_app::usecases::habit_detail`), sem tipos do
//! Slint, para testar sem janela.
//!
//! PROVISÓRIO (sessão C): os formatos que extrapolam o exemplo de Leitura do
//! `HabitDetail.dc.html` (P12 a P16): tiles por mecanismo, rótulos do gráfico, texto do lembrete
//! e da dependência, selo do histórico.

use chrono::{Datelike, NaiveDate, NaiveTime, Timelike, Weekday};
use ritmo_app::usecases::habit_detail::{HabitDetailView, HistoryRow};
use ritmo_app::usecases::settings::AppSettings;
use ritmo_domain::habit::{Frequency, Habit, HabitKind, HabitStatus, Tracking, Weekdays};
use ritmo_domain::habit_stats::{DayMark, GoalComparison, MonthMark};
use ritmo_domain::reminders::{Reminder, ReminderSchedule};
use ritmo_domain::state::{DayTiming, Mechanism};
use ritmo_domain::units::{EnergyUnit, WaterUnit, kcal_to_kj, ml_to_oz};

use crate::format;

/// Cor do texto de apoio. O texto sempre diz o estado; o tom só reforça.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    Neutral,
    Accent,
    Partial,
    Missed,
}

/// Um dos quatro tiles.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tile {
    pub label: String,
    pub value: String,
    pub legend: String,
    pub tone: Tone,
}

// ---------- Números ----------

/// `1,50` vira `1,5` e `3,00` vira `3`: sem zeros à direita da vírgula.
fn trim_zeros(text: String) -> String {
    if text.contains(',') {
        text.trim_end_matches('0').trim_end_matches(',').to_owned()
    } else {
        text
    }
}

/// Valor de hábito (páginas, minutos, subtarefas): até uma casa, sem zero à direita.
fn amount(value: f64) -> String {
    trim_zeros(format::decimal(value, 1))
}

/// Litros com até duas casas (`1750` vira `1,75`) ou onças.
fn water_number(ml: f64, unit: WaterUnit) -> String {
    match unit {
        WaterUnit::Ml => trim_zeros(format::decimal(ml / 1000.0, 2)),
        WaterUnit::Oz => trim_zeros(format::decimal(ml_to_oz(ml), 1)),
    }
}

fn water_text(ml: f64, unit: WaterUnit) -> String {
    let suffix = match unit {
        WaterUnit::Ml => "L",
        WaterUnit::Oz => "oz",
    };
    format!("{} {suffix}", water_number(ml, unit))
}

/// Inteiro de kcal ou kJ com separador de milhar (o banco guarda kcal).
fn energy_number(kcal: f64, unit: EnergyUnit) -> String {
    let value = match unit {
        EnergyUnit::Kcal => kcal,
        EnergyUnit::Kj => kcal_to_kj(kcal),
    };
    format::thousands(value.round() as i64)
}

fn energy_text(kcal: f64, unit: EnergyUnit) -> String {
    format!("{} {}", energy_number(kcal, unit), unit.as_str())
}

fn days_text(days: u32) -> String {
    if days == 1 {
        "1 dia".to_owned()
    } else {
        format!("{days} dias")
    }
}

fn percent_text(percent: Option<u8>) -> String {
    percent.map_or_else(|| "—".to_owned(), |percent| format!("{percent}%"))
}

fn habit_unit(habit: &Habit) -> Option<&str> {
    habit
        .unit
        .as_deref()
        .map(str::trim)
        .filter(|unit| !unit.is_empty())
}

/// Unidade dos valores: `páginas` vira `págs`, como no design (a Configuração usa o nome inteiro).
fn short_unit(unit: &str) -> &str {
    match unit {
        "páginas" => "págs",
        "página" => "pág",
        other => other,
    }
}

/// Valor do hábito na unidade do mecanismo: `20 págs`, `3/5`, `1,75 L`, `1.480 kcal`. Checkbox
/// diz `Feito` e, sem progresso, `—`.
pub fn value_text(view: &HabitDetailView, value: f64, prefs: &AppSettings) -> String {
    match view.mechanism {
        Mechanism::Checkbox => {
            if value >= 1.0 {
                "Feito".to_owned()
            } else {
                "—".to_owned()
            }
        }
        Mechanism::Subtasks => {
            if view.subtasks_total > 0 {
                format!("{}/{}", amount(value), view.subtasks_total)
            } else {
                amount(value)
            }
        }
        Mechanism::LoggedValue => match habit_unit(&view.habit) {
            Some(unit) => format!("{} {}", amount(value), short_unit(unit)),
            None => amount(value),
        },
        Mechanism::Water => water_text(value, prefs.water_unit),
        Mechanism::Food => energy_text(value, prefs.energy_unit),
    }
}

/// Meta no rótulo das linhas do gráfico: sem unidade, exceto em água (L ou oz).
fn goal_number(view: &HabitDetailView, value: f64, prefs: &AppSettings) -> String {
    match view.mechanism {
        Mechanism::Water => water_text(value, prefs.water_unit),
        Mechanism::Food => energy_number(value, prefs.energy_unit),
        Mechanism::Checkbox | Mechanism::Subtasks | Mechanism::LoggedValue => amount(value),
    }
}

// ---------- Nomes ----------

pub fn category_label(category: HabitKind) -> &'static str {
    match category {
        HabitKind::Generic => "Genérico",
        HabitKind::Workout => "Treino",
        HabitKind::Food => "Alimentação",
        HabitKind::Water => "Hidratação",
        HabitKind::Reading => "Leitura",
        HabitKind::Study => "Estudos",
        HabitKind::Sleep => "Sono",
    }
}

fn tracking_label(tracking: Tracking) -> &'static str {
    match tracking {
        Tracking::Checkbox => "Checkbox",
        Tracking::Subtasks => "Subtarefas",
        Tracking::Counter => "Contador",
        Tracking::Duration => "Duração",
        Tracking::Quantity => "Quantidade",
    }
}

fn capitalize(text: &str) -> String {
    let mut chars = text.chars();
    chars.next().map_or_else(String::new, |first| {
        first.to_uppercase().chain(chars).collect()
    })
}

/// Selo do mecanismo: `Quantidade · páginas`, `Subtarefas · 5`, `Contador · ml`. O tipo do hábito
/// vence o `tracking` (hidratação é Contador, alimentação é Quantidade).
pub fn mechanism_badge(view: &HabitDetailView, prefs: &AppSettings) -> String {
    match view.mechanism {
        Mechanism::Checkbox => "Checkbox".to_owned(),
        Mechanism::Subtasks => {
            if view.subtasks_total > 0 {
                format!("Subtarefas · {}", view.subtasks_total)
            } else {
                "Subtarefas".to_owned()
            }
        }
        Mechanism::LoggedValue => {
            let name = tracking_label(view.habit.tracking);
            match habit_unit(&view.habit) {
                Some(unit) => format!("{name} · {unit}"),
                None => name.to_owned(),
            }
        }
        Mechanism::Water => format!("Contador · {}", prefs.water_unit.as_str()),
        Mechanism::Food => format!("Quantidade · {}", prefs.energy_unit.as_str()),
    }
}

/// Selo de status. Só pausado e arquivado têm selo.
pub fn status_badge(status: HabitStatus) -> &'static str {
    match status {
        HabitStatus::Active => "",
        HabitStatus::Paused => "Pausado",
        HabitStatus::Archived => "Arquivado",
    }
}

// ---------- Recorrência ----------

const WEEK: [(Weekday, &str); 7] = [
    (Weekday::Mon, "Seg"),
    (Weekday::Tue, "Ter"),
    (Weekday::Wed, "Qua"),
    (Weekday::Thu, "Qui"),
    (Weekday::Fri, "Sex"),
    (Weekday::Sat, "Sáb"),
    (Weekday::Sun, "Dom"),
];

/// Dias marcados: `Seg a Sex`, `Sáb e Dom`, `Seg, Qua, Sex` ou um só.
fn weekdays_list(weekdays: Weekdays) -> String {
    let marked: Vec<usize> = WEEK
        .iter()
        .enumerate()
        .filter(|(_, (day, _))| weekdays.contains(*day))
        .map(|(position, _)| position)
        .collect();
    let name = |position: usize| WEEK[position].1;
    let contiguous = marked.windows(2).all(|pair| pair[1] == pair[0] + 1);
    match marked.as_slice() {
        [] => String::new(),
        [only] => name(*only).to_owned(),
        [first, last] if contiguous => format!("{} e {}", name(*first), name(*last)),
        [first, .., last] if contiguous => format!("{} a {}", name(*first), name(*last)),
        _ => marked
            .iter()
            .map(|position| name(*position))
            .collect::<Vec<_>>()
            .join(", "),
    }
}

fn monthly_days(days: &[u8]) -> String {
    match days {
        [] => String::new(),
        [only] => format!("dia {only}"),
        many => format!(
            "dias {}",
            many.iter()
                .map(u8::to_string)
                .collect::<Vec<_>>()
                .join(", ")
        ),
    }
}

fn clock(time: NaiveTime) -> String {
    format!("{:02}:{:02}", time.hour(), time.minute())
}

/// Linha `Frequência`: `Diária · todos os dias`, `Semanal · Seg a Sex`, `Mensal · dias 1, 15`.
pub fn frequency_text(habit: &Habit) -> String {
    match habit.frequency {
        Frequency::Monthly => match monthly_days(&habit.month_days).as_str() {
            "" => "Mensal".to_owned(),
            days => format!("Mensal · {days}"),
        },
        Frequency::Daily | Frequency::Weekly => {
            if habit.weekdays == Weekdays::ALL {
                "Diária · todos os dias".to_owned()
            } else {
                match weekdays_list(habit.weekdays).as_str() {
                    "" => "Semanal".to_owned(),
                    days => format!("Semanal · {days}"),
                }
            }
        }
    }
}

/// Selo de recorrência: `Diário · 21:30`, `Semanal · Seg a Sex · 08:00`.
pub fn recurrence_badge(habit: &Habit) -> String {
    let base = match habit.frequency {
        Frequency::Monthly => frequency_text(habit),
        Frequency::Daily | Frequency::Weekly => {
            if habit.weekdays == Weekdays::ALL {
                "Diário".to_owned()
            } else {
                frequency_text(habit)
            }
        }
    };
    match habit.time_of_day {
        Some(time) => format!("{base} · {}", clock(time)),
        None => base,
    }
}

/// Linha `Horário`.
pub fn time_text(habit: &Habit) -> String {
    habit
        .time_of_day
        .map_or_else(|| "Sem horário".to_owned(), clock)
}

// ---------- Datas ----------

/// `12 mar 2026`.
fn date_with_year(date: NaiveDate) -> String {
    format!("{} {}", format::short_date(date), date.year())
}

/// Linha `Período`: `12 mar 2026 · sem término` ou `12 mar 2026 – 30 nov 2026` (P16).
pub fn period_text(habit: &Habit) -> String {
    match habit.end_date {
        Some(end) => format!(
            "{} – {}",
            date_with_year(habit.start_date),
            date_with_year(end)
        ),
        None => format!("{} · sem término", date_with_year(habit.start_date)),
    }
}

// ---------- Lembrete e dependência (P16) ----------

fn minutes_of_day(time: NaiveTime) -> i64 {
    i64::from(time.hour() * 60 + time.minute())
}

fn interval_text(minutes: u32) -> String {
    if minutes > 0 && minutes.is_multiple_of(60) {
        format!("{} h", minutes / 60)
    } else {
        format!("{minutes} min")
    }
}

fn reminder_text(reminder: &Reminder, habit_time: Option<NaiveTime>) -> String {
    match reminder.schedule {
        ReminderSchedule::At(time) => {
            let before = habit_time
                .map(|at| minutes_of_day(at) - minutes_of_day(time))
                .filter(|minutes| *minutes > 0);
            match before {
                Some(minutes) => format!("{} · {minutes} min antes", clock(time)),
                None => clock(time),
            }
        }
        ReminderSchedule::Interval {
            minutes,
            window_start,
            window_end,
        } => format!(
            "A cada {} · {}–{}",
            interval_text(minutes),
            clock(window_start),
            clock(window_end)
        ),
    }
}

/// Linha `Lembrete local`: os lembretes ligados, ou `Desligado`.
pub fn reminders_text(reminders: &[Reminder], habit_time: Option<NaiveTime>) -> String {
    let active: Vec<String> = reminders
        .iter()
        .filter(|reminder| reminder.enabled)
        .map(|reminder| reminder_text(reminder, habit_time))
        .collect();
    if active.is_empty() {
        "Desligado".to_owned()
    } else {
        active.join(", ")
    }
}

/// Linha `Dependência`: `Depois de <nome>` ou `Nenhuma`.
pub fn dependency_text(names: &[String]) -> String {
    if names.is_empty() {
        "Nenhuma".to_owned()
    } else {
        format!("Depois de {}", names.join(", "))
    }
}

// ---------- Metas (linha de Configuração) ----------

/// Linha `Meta mínima / ideal`. `None` em checkbox: não há meta a configurar.
pub fn goals_text(view: &HabitDetailView, prefs: &AppSettings) -> Option<String> {
    let (min, ideal) = (view.goals.min, view.goals.ideal);
    let (number, suffix): (Box<dyn Fn(f64) -> String>, String) = match view.mechanism {
        Mechanism::Checkbox => return None,
        Mechanism::Subtasks => (Box::new(amount), "subtarefas".to_owned()),
        Mechanism::LoggedValue => (
            Box::new(amount),
            habit_unit(&view.habit).unwrap_or_default().to_owned(),
        ),
        Mechanism::Water => {
            let unit = prefs.water_unit;
            (
                Box::new(move |ml| water_number(ml, unit)),
                match unit {
                    WaterUnit::Ml => "L".to_owned(),
                    WaterUnit::Oz => "oz".to_owned(),
                },
            )
        }
        Mechanism::Food => {
            let unit = prefs.energy_unit;
            (
                Box::new(move |kcal| energy_number(kcal, unit)),
                unit.as_str().to_owned(),
            )
        }
    };
    let numbers = match (min, ideal) {
        (Some(min), Some(ideal)) if (min - ideal).abs() < f64::EPSILON => number(ideal),
        (Some(min), Some(ideal)) => format!("{} / {}", number(min), number(ideal)),
        (None, Some(ideal)) => number(ideal),
        (Some(min), None) => format!("mín. {}", number(min)),
        (None, None) => return Some("Sem meta".to_owned()),
    };
    Some(if suffix.is_empty() {
        numbers
    } else {
        format!("{numbers} {suffix}")
    })
}

// ---------- Tiles (P11, P12) ----------

fn tone_of_delta(delta: i32) -> Tone {
    match delta {
        d if d > 0 => Tone::Accent,
        0 => Tone::Neutral,
        _ => Tone::Missed,
    }
}

/// `+5`, `-3` e `0`: o sinal só aparece quando há diferença.
fn signed(delta: i32) -> String {
    if delta == 0 {
        "0".to_owned()
    } else {
        format!("{delta:+}")
    }
}

fn rate_tile(view: &HabitDetailView) -> Tile {
    let (legend, tone) = match view.rate.delta {
        Some(delta) => (
            format!(
                "{} p.p. vs {}",
                signed(delta),
                format::month_name(view.rate.previous_month.month())
            ),
            tone_of_delta(delta),
        ),
        None => (String::new(), Tone::Neutral),
    };
    Tile {
        label: "Taxa de conclusão".to_owned(),
        value: percent_text(view.rate.percent),
        legend,
        tone,
    }
}

fn streak_tile(view: &HabitDetailView) -> Tile {
    Tile {
        label: "Sequência atual".to_owned(),
        value: days_text(view.streaks.current),
        legend: format!("Recorde: {}", days_text(view.streaks.record)),
        tone: Tone::Neutral,
    }
}

/// `Total lido` para páginas; os demais usam o rótulo genérico (§5.4).
fn total_label(habit: &Habit) -> &'static str {
    if habit_unit(habit).is_some_and(|unit| unit.starts_with("pág")) {
        "Total lido"
    } else {
        "Total acumulado"
    }
}

fn total_tile(view: &HabitDetailView, prefs: &AppSettings) -> Tile {
    let since = format!("Desde {}", date_with_year(view.habit.start_date));
    match view.mechanism {
        Mechanism::Checkbox | Mechanism::Subtasks => Tile {
            label: "Dias concluídos".to_owned(),
            value: days_text(view.totals.done_days),
            legend: since,
            tone: Tone::Neutral,
        },
        Mechanism::LoggedValue | Mechanism::Water | Mechanism::Food => Tile {
            label: total_label(&view.habit).to_owned(),
            value: value_text(view, view.totals.total, prefs),
            legend: since,
            tone: Tone::Neutral,
        },
    }
}

fn comparison_legend(comparison: Option<GoalComparison>) -> (&'static str, Tone) {
    match comparison {
        Some(GoalComparison::AboveIdeal) => ("Acima da meta ideal", Tone::Accent),
        Some(GoalComparison::AtIdeal) => ("Na meta ideal", Tone::Accent),
        Some(GoalComparison::BelowIdeal) => ("Abaixo da meta ideal", Tone::Neutral),
        Some(GoalComparison::BelowMinimum) => ("Abaixo da meta mínima", Tone::Missed),
        None => ("", Tone::Neutral),
    }
}

/// Média diária. Checkbox e subtarefas mostram a % de dias com a mínima (P12). Sem dia
/// contado, `—`.
fn average_tile(view: &HabitDetailView, prefs: &AppSettings) -> Tile {
    match view.mechanism {
        Mechanism::Checkbox | Mechanism::Subtasks => Tile {
            label: "Dias na meta".to_owned(),
            value: percent_text(view.totals.minimum_percent()),
            legend: "dos dias programados".to_owned(),
            tone: Tone::Neutral,
        },
        Mechanism::LoggedValue | Mechanism::Water | Mechanism::Food => {
            let (legend, tone) = comparison_legend(view.average_vs_goals);
            Tile {
                label: "Média diária".to_owned(),
                value: view.totals.average().map_or_else(
                    || "—".to_owned(),
                    |average| value_text(view, average, prefs),
                ),
                legend: legend.to_owned(),
                tone,
            }
        }
    }
}

/// Os quatro tiles na ordem 2×2.
pub fn tiles(view: &HabitDetailView, prefs: &AppSettings) -> [Tile; 4] {
    [
        rate_tile(view),
        streak_tile(view),
        total_tile(view, prefs),
        average_tile(view, prefs),
    ]
}

// ---------- Gráfico (P13) ----------

fn unit_title(unit: &str) -> String {
    match unit {
        "min" => "Minutos".to_owned(),
        "h" => "Horas".to_owned(),
        other => capitalize(other),
    }
}

/// `Páginas por dia`, `Minutos por dia`, `Conclusão por dia`.
pub fn chart_title(view: &HabitDetailView, prefs: &AppSettings) -> String {
    match view.mechanism {
        Mechanism::Checkbox => "Conclusão por dia".to_owned(),
        Mechanism::Subtasks => "Subtarefas por dia".to_owned(),
        Mechanism::LoggedValue => match habit_unit(&view.habit) {
            Some(unit) => format!("{} por dia", unit_title(unit)),
            None => "Progresso por dia".to_owned(),
        },
        Mechanism::Water => "Água por dia".to_owned(),
        Mechanism::Food => match prefs.energy_unit {
            EnergyUnit::Kcal => "Calorias por dia".to_owned(),
            EnergyUnit::Kj => "Energia por dia".to_owned(),
        },
    }
}

/// `ideal 20` e `mín. 10`.
pub fn ideal_label(view: &HabitDetailView, prefs: &AppSettings) -> String {
    view.chart.ideal.map_or_else(String::new, |v| {
        format!("ideal {}", goal_number(view, v, prefs))
    })
}

pub fn minimum_label(view: &HabitDetailView, prefs: &AppSettings) -> String {
    view.chart.minimum.map_or_else(String::new, |v| {
        format!("mín. {}", goal_number(view, v, prefs))
    })
}

/// Texto do dia para leitor de tela e legenda: `Ideal`, `Mínima`, `Não cumprido`...
pub fn mark_label(mark: DayMark) -> &'static str {
    match mark {
        DayMark::Ideal => "Ideal",
        DayMark::Minimum => "Mínima",
        DayMark::NotMet => "Não cumprido",
        DayMark::Pending => "Pendente",
        DayMark::Skipped => "Pulado",
        DayMark::Unscheduled => "Não programado",
    }
}

/// Rótulo acessível de uma barra: `17 nov: 22 págs, Ideal`.
pub fn bar_label(
    view: &HabitDetailView,
    date: NaiveDate,
    mark: DayMark,
    value: f64,
    prefs: &AppSettings,
) -> String {
    match mark {
        DayMark::Skipped | DayMark::Unscheduled => {
            format!("{}: {}", format::short_date(date), mark_label(mark))
        }
        DayMark::Ideal | DayMark::Minimum | DayMark::NotMet | DayMark::Pending => format!(
            "{}: {}, {}",
            format::short_date(date),
            value_text(view, value, prefs),
            mark_label(mark)
        ),
    }
}

/// Resumo do gráfico para leitor de tela.
pub fn chart_summary(view: &HabitDetailView, prefs: &AppSettings) -> String {
    let mut text = format!(
        "Gráfico de barras, {}, últimos 14 dias",
        chart_title(view, prefs)
    );
    for label in [ideal_label(view, prefs), minimum_label(view, prefs)] {
        if !label.is_empty() {
            text.push_str(", ");
            text.push_str(&label);
        }
    }
    text
}

// ---------- Mapa do mês (P14) ----------

/// `Novembro`.
pub fn month_title(month: NaiveDate) -> String {
    capitalize(format::month_name(month.month()))
}

/// `27 de 30 dias na meta` (P22). Sem dia fechado, `Sem dias fechados`.
pub fn month_subtitle(met: u32, total: u32) -> String {
    if total == 0 {
        return "Sem dias fechados".to_owned();
    }
    let days = if total == 1 { "dia" } else { "dias" };
    format!("{met} de {total} {days} na meta")
}

/// Rótulo acessível da célula: `12 de novembro: meta ideal`.
pub fn cell_label(date: NaiveDate, mark: MonthMark) -> String {
    let state = match mark {
        MonthMark::Ideal => "meta ideal",
        MonthMark::Minimum => "meta mínima",
        MonthMark::NotMet => "não cumprido",
        MonthMark::TodayPending => "hoje, pendente",
        MonthMark::Dashed => "não programado",
    };
    format!(
        "{} de {}: {state}",
        date.day(),
        format::month_name(date.month())
    )
}

// ---------- Histórico (P15) ----------

/// `Hoje, 30 nov` ou `Sábado, 21 nov`.
pub fn history_date(date: NaiveDate, timing: DayTiming) -> String {
    match timing {
        DayTiming::Today => format!("Hoje, {}", format::short_date(date)),
        DayTiming::Past | DayTiming::Future => format!(
            "{}, {}",
            format::weekday_name(date.weekday()),
            format::short_date(date)
        ),
    }
}

/// `Registrado às 21:48` ou `Sem registro`.
pub fn history_time(recorded_at: Option<NaiveTime>) -> String {
    recorded_at.map_or_else(
        || "Sem registro".to_owned(),
        |time| format!("Registrado às {}", clock(time)),
    )
}

/// Valor da linha. Sem registro e sem progresso é `—`, não zero.
pub fn history_value(view: &HabitDetailView, row: &HistoryRow, prefs: &AppSettings) -> String {
    if row.recorded_at.is_none() && row.value <= 0.0 {
        "—".to_owned()
    } else {
        value_text(view, row.value, prefs)
    }
}

/// Selo da linha: o texto diz o estado, o tom só reforça.
pub fn seal(mark: DayMark) -> (&'static str, Tone) {
    let tone = match mark {
        DayMark::Ideal => Tone::Accent,
        DayMark::Minimum => Tone::Partial,
        DayMark::NotMet => Tone::Missed,
        DayMark::Pending | DayMark::Skipped | DayMark::Unscheduled => Tone::Neutral,
    };
    (mark_label(mark), tone)
}

/// Rótulo acessível da linha inteira.
pub fn history_summary(date: &str, time: &str, value: &str, seal: &str) -> String {
    format!("{date}, {value}, {seal}, {time}")
}

#[cfg(test)]
mod tests {
    use ritmo_app::usecases::habit_detail::{ActionsView, Chart, ChartBar, MonthMap, RateView};
    use ritmo_domain::calendar::GoalsMetCount;
    use ritmo_domain::day::Streaks;
    use ritmo_domain::habit_stats::Totals;
    use ritmo_domain::ids::{HabitId, ReminderId};
    use ritmo_domain::state::EffectiveGoals;

    use super::*;

    fn d(month: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, month, day).expect("data válida")
    }

    fn t(hour: u32, minute: u32) -> NaiveTime {
        NaiveTime::from_hms_opt(hour, minute, 0).expect("hora válida")
    }

    fn prefs() -> AppSettings {
        AppSettings::default()
    }

    /// Leitura: quantidade em páginas, mínima 10 e ideal 20, diária às 21:30.
    fn habit() -> Habit {
        Habit {
            id: HabitId(1),
            name: "Leitura".to_owned(),
            description: Some("Ler 20 páginas antes de dormir".to_owned()),
            kind: HabitKind::Reading,
            category: HabitKind::Reading,
            icon: "cat-reading".to_owned(),
            color_index: 0,
            tracking: Tracking::Quantity,
            unit: Some("páginas".to_owned()),
            step_value: None,
            goal_min: Some(10.0),
            goal_ideal: Some(20.0),
            frequency: Frequency::Daily,
            weekdays: Weekdays::ALL,
            month_days: Vec::new(),
            time_of_day: NaiveTime::from_hms_opt(21, 30, 0),
            start_date: NaiveDate::from_ymd_opt(2026, 3, 12).expect("data válida"),
            end_date: None,
            auto_complete: true,
            status: HabitStatus::Active,
            sort_order: 0,
        }
    }

    fn view() -> HabitDetailView {
        HabitDetailView {
            habit: habit(),
            mechanism: Mechanism::LoggedValue,
            goals: EffectiveGoals {
                ideal: Some(20.0),
                min: Some(10.0),
            },
            subtasks_total: 0,
            dependency_names: Vec::new(),
            reminders: Vec::new(),
            today: d(11, 30),
            streaks: Streaks {
                current: 9,
                record: 41,
            },
            rate: RateView {
                percent: Some(87),
                previous_percent: Some(82),
                delta: Some(5),
                previous_month: d(10, 1),
            },
            totals: Totals {
                total: 1240.0,
                counted_days: 58,
                done_days: 50,
                minimum_days: 54,
            },
            average_vs_goals: Some(GoalComparison::AboveIdeal),
            chart: Chart {
                bars: vec![ChartBar {
                    date: d(11, 30),
                    mark: DayMark::Ideal,
                    value: 20.0,
                    ratio: 0.9,
                }],
                ideal: Some(20.0),
                ideal_ratio: Some(0.9),
                minimum: Some(10.0),
                minimum_ratio: Some(0.45),
            },
            month: MonthMap {
                month: d(11, 1),
                cells: Vec::new(),
                goals: GoalsMetCount { met: 27, total: 29 },
            },
            history: Vec::new(),
            actions: ActionsView {
                can_duplicate: true,
                can_pause: true,
                can_resume: false,
                can_archive: true,
                can_restore: false,
            },
        }
    }

    fn reminder(schedule: ReminderSchedule, enabled: bool) -> Reminder {
        Reminder {
            id: ReminderId(1),
            schedule,
            only_if_pending: false,
            enabled,
        }
    }

    // Selos.

    #[test]
    fn badges_follow_the_design_example() {
        assert_eq!(mechanism_badge(&view(), &prefs()), "Quantidade · páginas");
        assert_eq!(recurrence_badge(&habit()), "Diário · 21:30");
        assert_eq!(category_label(HabitKind::Reading), "Leitura");
        assert_eq!(status_badge(HabitStatus::Active), "");
        assert_eq!(status_badge(HabitStatus::Paused), "Pausado");
        assert_eq!(status_badge(HabitStatus::Archived), "Arquivado");
    }

    #[test]
    fn the_mechanism_badge_names_each_mechanism_with_its_unit() {
        let mut checkbox = view();
        checkbox.mechanism = Mechanism::Checkbox;
        assert_eq!(mechanism_badge(&checkbox, &prefs()), "Checkbox");

        let mut subtasks = view();
        subtasks.mechanism = Mechanism::Subtasks;
        subtasks.subtasks_total = 5;
        assert_eq!(mechanism_badge(&subtasks, &prefs()), "Subtarefas · 5");

        let mut water = view();
        water.mechanism = Mechanism::Water;
        assert_eq!(mechanism_badge(&water, &prefs()), "Contador · ml");

        let mut food = view();
        food.mechanism = Mechanism::Food;
        assert_eq!(mechanism_badge(&food, &prefs()), "Quantidade · kcal");

        let mut duration = view();
        duration.habit.tracking = Tracking::Duration;
        duration.habit.unit = Some("min".to_owned());
        assert_eq!(mechanism_badge(&duration, &prefs()), "Duração · min");
        duration.habit.unit = None;
        assert_eq!(mechanism_badge(&duration, &prefs()), "Duração");
    }

    #[test]
    fn recurrence_names_the_days_like_the_list() {
        let weekly = |mask: u8| Habit {
            frequency: Frequency::Weekly,
            weekdays: Weekdays(mask),
            time_of_day: None,
            ..habit()
        };
        assert_eq!(frequency_text(&habit()), "Diária · todos os dias");
        assert_eq!(frequency_text(&weekly(62)), "Semanal · Seg a Sex");
        assert_eq!(frequency_text(&weekly(2)), "Semanal · Seg");
        assert_eq!(
            frequency_text(&weekly(2 + 8 + 32)),
            "Semanal · Seg, Qua, Sex"
        );
        assert_eq!(frequency_text(&weekly(64 + 1)), "Semanal · Sáb e Dom");
        assert_eq!(recurrence_badge(&weekly(62)), "Semanal · Seg a Sex");
        let monthly = Habit {
            frequency: Frequency::Monthly,
            month_days: vec![1, 15],
            ..habit()
        };
        assert_eq!(frequency_text(&monthly), "Mensal · dias 1, 15");
        assert_eq!(recurrence_badge(&monthly), "Mensal · dias 1, 15 · 21:30");
        assert_eq!(time_text(&habit()), "21:30");
        assert_eq!(time_text(&weekly(2)), "Sem horário");
    }

    // Configuração.

    #[test]
    fn period_has_the_year_and_the_end_when_there_is_one() {
        assert_eq!(period_text(&habit()), "12 mar 2026 · sem término");
        let ended = Habit {
            end_date: Some(d(11, 30)),
            ..habit()
        };
        assert_eq!(period_text(&ended), "12 mar 2026 – 30 nov 2026");
    }

    #[test]
    fn reminder_text_counts_the_minutes_before_the_habit_time() {
        let at = |h, m| reminder(ReminderSchedule::At(t(h, m)), true);
        assert_eq!(
            reminders_text(&[at(21, 0)], Some(t(21, 30))),
            "21:00 · 30 min antes"
        );
        assert_eq!(reminders_text(&[at(21, 30)], Some(t(21, 30))), "21:30");
        assert_eq!(reminders_text(&[at(22, 0)], Some(t(21, 30))), "22:00");
        assert_eq!(reminders_text(&[at(8, 0)], None), "08:00");
        // P16 à letra: todo lembrete anterior ao horário do hábito diz quantos minutos antes.
        assert_eq!(
            reminders_text(&[at(21, 0), at(8, 0)], Some(t(21, 30))),
            "21:00 · 30 min antes, 08:00 · 810 min antes"
        );
        assert_eq!(
            reminders_text(&[at(21, 0), at(8, 0)], None),
            "21:00, 08:00",
            "sem horário do hábito, só o horário do lembrete"
        );
    }

    #[test]
    fn reminder_text_covers_intervals_disabled_and_none() {
        let interval = |minutes| {
            reminder(
                ReminderSchedule::Interval {
                    minutes,
                    window_start: t(9, 0),
                    window_end: t(21, 0),
                },
                true,
            )
        };
        assert_eq!(
            reminders_text(&[interval(120)], None),
            "A cada 2 h · 09:00–21:00"
        );
        assert_eq!(
            reminders_text(&[interval(90)], None),
            "A cada 90 min · 09:00–21:00"
        );
        let off = reminder(ReminderSchedule::At(t(8, 0)), false);
        assert_eq!(reminders_text(&[off], None), "Desligado");
        assert_eq!(reminders_text(&[], None), "Desligado");
    }

    #[test]
    fn dependency_text_is_the_unified_depois_de() {
        assert_eq!(dependency_text(&[]), "Nenhuma");
        assert_eq!(
            dependency_text(&["Estudos · Inglês".to_owned()]),
            "Depois de Estudos · Inglês"
        );
        assert_eq!(
            dependency_text(&["A".to_owned(), "B".to_owned()]),
            "Depois de A, B"
        );
    }

    #[test]
    fn goals_row_shows_minimum_and_ideal_in_the_unit_of_the_mechanism() {
        assert_eq!(
            goals_text(&view(), &prefs()).as_deref(),
            Some("10 / 20 páginas")
        );

        let mut single = view();
        single.goals = EffectiveGoals {
            ideal: Some(45.0),
            min: Some(45.0),
        };
        single.habit.unit = Some("min".to_owned());
        assert_eq!(goals_text(&single, &prefs()).as_deref(), Some("45 min"));

        let mut water = view();
        water.mechanism = Mechanism::Water;
        water.goals = EffectiveGoals {
            ideal: Some(3000.0),
            min: Some(2400.0),
        };
        assert_eq!(goals_text(&water, &prefs()).as_deref(), Some("2,4 / 3 L"));

        let mut food = view();
        food.mechanism = Mechanism::Food;
        food.goals = EffectiveGoals {
            ideal: Some(2400.0),
            min: Some(1920.0),
        };
        assert_eq!(
            goals_text(&food, &prefs()).as_deref(),
            Some("1.920 / 2.400 kcal")
        );

        let mut subtasks = view();
        subtasks.mechanism = Mechanism::Subtasks;
        subtasks.goals = EffectiveGoals {
            ideal: Some(5.0),
            min: Some(4.0),
        };
        assert_eq!(
            goals_text(&subtasks, &prefs()).as_deref(),
            Some("4 / 5 subtarefas")
        );

        let mut none = view();
        none.goals = EffectiveGoals {
            ideal: None,
            min: None,
        };
        assert_eq!(goals_text(&none, &prefs()).as_deref(), Some("Sem meta"));

        let mut checkbox = view();
        checkbox.mechanism = Mechanism::Checkbox;
        assert_eq!(goals_text(&checkbox, &prefs()), None);
    }

    // Tiles.

    #[test]
    fn tiles_of_a_quantity_habit_read_like_the_design() {
        let [rate, streak, total, average] = tiles(&view(), &prefs());
        assert_eq!(
            rate,
            Tile {
                label: "Taxa de conclusão".to_owned(),
                value: "87%".to_owned(),
                legend: "+5 p.p. vs outubro".to_owned(),
                tone: Tone::Accent,
            }
        );
        assert_eq!(streak.value, "9 dias");
        assert_eq!(streak.legend, "Recorde: 41 dias");
        assert_eq!(total.label, "Total lido");
        assert_eq!(total.value, "1.240 págs");
        assert_eq!(total.legend, "Desde 12 mar 2026");
        assert_eq!(average.label, "Média diária");
        assert_eq!(average.value, "21,4 págs");
        assert_eq!(average.legend, "Acima da meta ideal");
        assert_eq!(average.tone, Tone::Accent);
    }

    #[test]
    fn the_rate_legend_has_the_sign_and_disappears_without_a_previous_month() {
        let mut v = view();
        v.rate.delta = Some(-3);
        let tile = rate_tile(&v);
        assert_eq!(tile.legend, "-3 p.p. vs outubro");
        assert_eq!(tile.tone, Tone::Missed);
        v.rate.delta = Some(0);
        assert_eq!(rate_tile(&v).legend, "0 p.p. vs outubro");
        assert_eq!(rate_tile(&v).tone, Tone::Neutral);
        v.rate.delta = None;
        assert_eq!(rate_tile(&v).legend, "");
        v.rate.percent = None;
        assert_eq!(rate_tile(&v).value, "—");
    }

    #[test]
    fn singular_days_and_a_zero_streak() {
        let mut v = view();
        v.streaks = Streaks {
            current: 1,
            record: 1,
        };
        let tile = streak_tile(&v);
        assert_eq!(
            (tile.value.as_str(), tile.legend.as_str()),
            ("1 dia", "Recorde: 1 dia")
        );
        v.streaks = Streaks {
            current: 0,
            record: 0,
        };
        assert_eq!(streak_tile(&v).value, "0 dias");
    }

    #[test]
    fn checkbox_and_subtasks_count_days_and_show_the_share_on_the_minimum() {
        let mut v = view();
        v.mechanism = Mechanism::Checkbox;
        let [_, _, total, average] = tiles(&v, &prefs());
        assert_eq!(total.label, "Dias concluídos");
        assert_eq!(total.value, "50 dias");
        assert_eq!(average.label, "Dias na meta");
        assert_eq!(average.value, "93%");
        assert_eq!(average.legend, "dos dias programados");
    }

    #[test]
    fn a_habit_without_counted_days_shows_dashes_in_the_average() {
        let mut v = view();
        v.totals = Totals {
            total: 0.0,
            counted_days: 0,
            done_days: 0,
            minimum_days: 0,
        };
        v.average_vs_goals = None;
        let [_, _, total, average] = tiles(&v, &prefs());
        assert_eq!(total.value, "0 págs");
        assert_eq!(average.value, "—");
        assert_eq!(average.legend, "");
        v.mechanism = Mechanism::Checkbox;
        assert_eq!(tiles(&v, &prefs())[3].value, "—");
    }

    #[test]
    fn the_average_legend_covers_every_comparison() {
        assert_eq!(
            comparison_legend(Some(GoalComparison::AtIdeal)),
            ("Na meta ideal", Tone::Accent)
        );
        assert_eq!(
            comparison_legend(Some(GoalComparison::BelowIdeal)),
            ("Abaixo da meta ideal", Tone::Neutral)
        );
        assert_eq!(
            comparison_legend(Some(GoalComparison::BelowMinimum)),
            ("Abaixo da meta mínima", Tone::Missed)
        );
        assert_eq!(comparison_legend(None), ("", Tone::Neutral));
    }

    #[test]
    fn the_total_label_is_generic_except_for_pages() {
        let mut v = view();
        v.habit.unit = Some("min".to_owned());
        v.habit.tracking = Tracking::Duration;
        assert_eq!(total_tile(&v, &prefs()).label, "Total acumulado");
        assert_eq!(total_tile(&v, &prefs()).value, "1.240 min");
    }

    #[test]
    fn water_and_food_totals_follow_the_unit_settings() {
        let mut water = view();
        water.mechanism = Mechanism::Water;
        water.totals.total = 62_500.0;
        assert_eq!(total_tile(&water, &prefs()).value, "62,5 L");
        let oz = AppSettings {
            water_unit: WaterUnit::Oz,
            ..prefs()
        };
        assert_eq!(value_text(&water, 250.0, &oz), "8,5 oz");

        let mut food = view();
        food.mechanism = Mechanism::Food;
        assert_eq!(value_text(&food, 1480.0, &prefs()), "1.480 kcal");
        let kj = AppSettings {
            energy_unit: EnergyUnit::Kj,
            ..prefs()
        };
        assert_eq!(value_text(&food, 1000.0, &kj), "4.184 kJ");
    }

    // Gráfico e mapa.

    #[test]
    fn chart_titles_follow_the_unit_of_the_mechanism() {
        assert_eq!(chart_title(&view(), &prefs()), "Páginas por dia");
        let mut minutes = view();
        minutes.habit.unit = Some("min".to_owned());
        assert_eq!(chart_title(&minutes, &prefs()), "Minutos por dia");
        minutes.habit.unit = Some("h".to_owned());
        assert_eq!(chart_title(&minutes, &prefs()), "Horas por dia");
        minutes.habit.unit = None;
        assert_eq!(chart_title(&minutes, &prefs()), "Progresso por dia");
        let mut checkbox = view();
        checkbox.mechanism = Mechanism::Checkbox;
        assert_eq!(chart_title(&checkbox, &prefs()), "Conclusão por dia");
        let mut water = view();
        water.mechanism = Mechanism::Water;
        assert_eq!(chart_title(&water, &prefs()), "Água por dia");
        let mut food = view();
        food.mechanism = Mechanism::Food;
        assert_eq!(chart_title(&food, &prefs()), "Calorias por dia");
    }

    #[test]
    fn goal_line_labels_say_ideal_and_minimum() {
        assert_eq!(ideal_label(&view(), &prefs()), "ideal 20");
        assert_eq!(minimum_label(&view(), &prefs()), "mín. 10");
        let mut none = view();
        none.chart.ideal = None;
        none.chart.minimum = None;
        assert_eq!(ideal_label(&none, &prefs()), "");
        assert_eq!(minimum_label(&none, &prefs()), "");
        assert_eq!(
            chart_summary(&none, &prefs()),
            "Gráfico de barras, Páginas por dia, últimos 14 dias"
        );
        assert_eq!(
            chart_summary(&view(), &prefs()),
            "Gráfico de barras, Páginas por dia, últimos 14 dias, ideal 20, mín. 10"
        );
    }

    #[test]
    fn bar_labels_name_the_day_value_and_state() {
        assert_eq!(
            bar_label(&view(), d(11, 17), DayMark::Ideal, 22.0, &prefs()),
            "17 nov: 22 págs, Ideal"
        );
        assert_eq!(
            bar_label(&view(), d(11, 18), DayMark::Skipped, 0.0, &prefs()),
            "18 nov: Pulado"
        );
    }

    #[test]
    fn month_title_and_subtitle() {
        assert_eq!(month_title(d(11, 1)), "Novembro");
        assert_eq!(month_title(d(3, 1)), "Março");
        assert_eq!(month_subtitle(27, 30), "27 de 30 dias na meta");
        assert_eq!(month_subtitle(1, 1), "1 de 1 dia na meta");
        assert_eq!(month_subtitle(0, 0), "Sem dias fechados");
    }

    #[test]
    fn month_cell_labels_do_not_depend_on_color() {
        assert_eq!(
            cell_label(d(11, 12), MonthMark::Ideal),
            "12 de novembro: meta ideal"
        );
        assert_eq!(
            cell_label(d(11, 12), MonthMark::Minimum),
            "12 de novembro: meta mínima"
        );
        assert_eq!(
            cell_label(d(11, 12), MonthMark::NotMet),
            "12 de novembro: não cumprido"
        );
        assert_eq!(
            cell_label(d(11, 30), MonthMark::TodayPending),
            "30 de novembro: hoje, pendente"
        );
        assert_eq!(
            cell_label(d(12, 1), MonthMark::Dashed),
            "1 de dezembro: não programado"
        );
    }

    // Histórico.

    #[test]
    fn history_dates_and_times_follow_the_design() {
        assert_eq!(history_date(d(11, 30), DayTiming::Today), "Hoje, 30 nov");
        assert_eq!(history_date(d(11, 29), DayTiming::Past), "Domingo, 29 nov");
        assert_eq!(history_date(d(11, 21), DayTiming::Past), "Sábado, 21 nov");
        assert_eq!(history_time(Some(t(21, 48))), "Registrado às 21:48");
        assert_eq!(history_time(Some(t(7, 5))), "Registrado às 07:05");
        assert_eq!(history_time(None), "Sem registro");
    }

    #[test]
    fn history_value_is_a_dash_without_record_and_without_progress() {
        let row = |value, recorded_at| HistoryRow {
            date: d(11, 28),
            timing: DayTiming::Past,
            mark: DayMark::NotMet,
            value,
            recorded_at,
        };
        let v = view();
        assert_eq!(history_value(&v, &row(0.0, None), &prefs()), "—");
        assert_eq!(
            history_value(&v, &row(8.0, Some(t(23, 40))), &prefs()),
            "8 págs"
        );
        let mut checkbox = view();
        checkbox.mechanism = Mechanism::Checkbox;
        assert_eq!(
            history_value(&checkbox, &row(1.0, Some(t(7, 5))), &prefs()),
            "Feito"
        );
    }

    #[test]
    fn the_seal_says_the_state_in_text_for_every_mark() {
        assert_eq!(seal(DayMark::Ideal), ("Ideal", Tone::Accent));
        assert_eq!(seal(DayMark::Minimum), ("Mínima", Tone::Partial));
        assert_eq!(seal(DayMark::NotMet), ("Não cumprido", Tone::Missed));
        assert_eq!(seal(DayMark::Pending), ("Pendente", Tone::Neutral));
        assert_eq!(seal(DayMark::Skipped), ("Pulado", Tone::Neutral));
    }

    #[test]
    fn subtasks_values_are_done_over_total() {
        let mut v = view();
        v.mechanism = Mechanism::Subtasks;
        v.subtasks_total = 5;
        assert_eq!(value_text(&v, 3.0, &prefs()), "3/5");
        v.subtasks_total = 0;
        assert_eq!(value_text(&v, 3.0, &prefs()), "3");
    }
}
