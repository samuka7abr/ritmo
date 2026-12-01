//! Calendário (Dia, Semana, Mês). Spec: docs/telas/calendario.md.
//!
//! Estado de hábito, estado agregado do dia, programação, contagens e datas vêm dos casos de
//! uso (`ritmo_app::usecases::calendar`) e do domínio; aqui só se monta o texto e os modelos do
//! `CalendarioState`. O `.slint` apenas exibe.
//!
//! A seleção do dia mora no próprio `CalendarioState` (`selected-iso`): é uma só e vale nas três
//! visões (troca de visão mantém o dia, P30).
//!
//! PROVISÓRIO (sessão C): P21 a P31 do plano e as decisões marcadas abaixo estão listadas em
//! "Divergências / Em aberto" de docs/telas/calendario.md.

use chrono::{Datelike, NaiveDate, NaiveTime, Timelike};
use ritmo_app::AppResult;
use ritmo_app::usecases::calendar::{
    self, CalendarView, DayCard, MonthCell, MonthView, WeekRow, WeekView,
};
use ritmo_app::usecases::settings::{self, AppSettings};
use ritmo_app::usecases::today::TodayHabit;
use ritmo_domain::calendar::GoalsMetCount;
use ritmo_domain::day::DayState;
use ritmo_domain::habit::{HabitKind, Tracking};
use ritmo_domain::state::{DayTiming, HabitDayState};
use ritmo_domain::units::{EnergyUnit, WaterUnit, kcal_to_kj, ml_to_oz};
use slint::{ComponentHandle, ModelRc, SharedString, VecModel};

use crate::ctx::UiCtx;
use crate::format;
use crate::{
    BadgeTone, CalendarioDay, CalendarioEntry, CalendarioHead, CalendarioMark, CalendarioRow,
    CalendarioState, CalendarioWeek, Category, DayStatus, Nav, Tab,
};

/// Posições do segmentado de visão.
const VIEW_DAY: i32 = 0;
const VIEW_WEEK: i32 = 1;
const VIEW_MONTH: i32 = 2;

/// Formato da data trocada com o `.slint` (`NaiveDate::to_string` escreve o mesmo).
const ISO: &str = "%Y-%m-%d";

pub fn bind(ctx: &UiCtx) {
    let Some(ui) = ctx.ui.upgrade() else {
        return;
    };
    let state = ui.global::<CalendarioState>();

    let c = ctx.clone();
    state.on_select_view(move |index| {
        if let Some(ui) = c.ui.upgrade() {
            ui.global::<CalendarioState>().set_view(index);
        }
        render(&c);
    });

    let c = ctx.clone();
    state.on_select_day(move |iso| {
        let Ok(day) = NaiveDate::parse_from_str(iso.as_str(), ISO) else {
            return;
        };
        if let Some(ui) = c.ui.upgrade() {
            ui.global::<CalendarioState>()
                .set_selected_iso(day.to_string().into());
        }
        render(&c);
    });

    let c = ctx.clone();
    state.on_previous(move || shift(&c, -1));
    let c = ctx.clone();
    state.on_next(move || shift(&c, 1));
}

pub fn refresh(ctx: &UiCtx) {
    let Some(ui) = ctx.ui.upgrade() else {
        return;
    };
    let state = ui.global::<CalendarioState>();
    // `refresh` roda antes de `sync_nav`: o `Nav` ainda guarda a camada anterior. Chegando de
    // outra aba, a tela abre em hoje e na visão Mês (padrão do design), ou na visão Dia no dia
    // pedido ("Ver resumo do dia", faixa de 7 dias). Voltar de Configurações ou fechar um sheet
    // mantém visão e dia. PROVISÓRIO (sessão C): reinicia a cada chegada de outra aba.
    let arriving = ui.global::<Nav>().get_tab() != Tab::Calendar;
    if arriving || state.get_selected_iso().is_empty() {
        match ctx.nav.borrow().calendar_day() {
            Some(day) => {
                state.set_view(VIEW_DAY);
                state.set_selected_iso(day.to_string().into());
            }
            None => {
                state.set_view(VIEW_MONTH);
                state.set_selected_iso(ctx.today().to_string().into());
            }
        }
    }
    render(ctx);
}

/// ‹ (`steps` = -1) e › (`steps` = 1): move o dia selecionado um período na visão atual.
fn shift(ctx: &UiCtx, steps: i32) {
    let Some(ui) = ctx.ui.upgrade() else {
        return;
    };
    let state = ui.global::<CalendarioState>();
    let moved = view_of(state.get_view()).shift(selected_day(&state, ctx.today()), steps);
    state.set_selected_iso(moved.to_string().into());
    render(ctx);
}

fn view_of(index: i32) -> CalendarView {
    match index {
        VIEW_DAY => CalendarView::Day,
        VIEW_WEEK => CalendarView::Week,
        _ => CalendarView::Month,
    }
}

/// Dia selecionado; sem seleção válida, hoje.
fn selected_day(state: &CalendarioState<'_>, today: NaiveDate) -> NaiveDate {
    NaiveDate::parse_from_str(state.get_selected_iso().as_str(), ISO).unwrap_or(today)
}

/// Recalcula e preenche tudo que a tela mostra. Erro de leitura não derruba o app: a tela
/// fica vazia e o motivo vai para o log.
fn render(ctx: &UiCtx) {
    let Some(ui) = ctx.ui.upgrade() else {
        return;
    };
    let state = ui.global::<CalendarioState>();
    if let Err(error) = fill(ctx, &state) {
        eprintln!("calendário: {error}");
        clear(&state);
    }
}

fn fill(ctx: &UiCtx, state: &CalendarioState<'_>) -> AppResult<()> {
    let app = &*ctx.app;
    let today = ctx.today();
    let view = state.get_view();
    let selected = selected_day(state, today);
    state.set_selected_iso(selected.to_string().into());

    let prefs = settings::load_settings(app)?;
    let card = calendar::day_card(app, selected)?;

    clear_grids(state);
    let (title, subtitle) = match view {
        VIEW_MONTH => {
            let month = calendar::month_view(app, selected)?;
            fill_month(state, &month, selected);
            (month_title(&month), goals_text(month.goals))
        }
        VIEW_WEEK => {
            let week = calendar::week_view(app, selected)?;
            fill_week(state, &week, selected, today);
            (week_title(&week), habits_in_day_text(&card))
        }
        _ => (format::full_date(selected), day_subtitle(card.timing)),
    };
    state.set_period_title(title.into());
    state.set_period_subtitle(subtitle.into());

    let (badge, tone) = badge_of(card.state);
    state.set_selected_label(format::full_date(selected).into());
    state.set_card_kicker(kicker(view, card.timing).to_uppercase().into());
    state.set_card_badge(badge.into());
    state.set_card_badge_tone(tone);
    state.set_tile_habits(habits_tile(&card).into());
    state.set_tile_calories(calories_text(card.kcal, prefs.energy_unit).into());
    state.set_tile_water(water_tile(card.water_ml, prefs.water_unit).into());

    let entries: Vec<CalendarioEntry> = card
        .habits
        .iter()
        .map(|habit| entry_of(habit, card.timing, &prefs))
        .collect();
    state.set_entries_empty(if entries.is_empty() {
        SharedString::from("Nenhum hábito programado")
    } else {
        SharedString::new()
    });
    state.set_entries(model(entries));
    Ok(())
}

fn model<T: Clone + 'static>(items: Vec<T>) -> ModelRc<T> {
    ModelRc::new(VecModel::from(items))
}

fn clear_grids(state: &CalendarioState<'_>) {
    state.set_weekdays(model(Vec::new()));
    state.set_weeks(model(Vec::new()));
    state.set_heads(model(Vec::new()));
    state.set_rows(model(Vec::new()));
}

fn clear(state: &CalendarioState<'_>) {
    clear_grids(state);
    state.set_period_title(SharedString::new());
    state.set_period_subtitle(SharedString::new());
    state.set_entries(model(Vec::new()));
    state.set_entries_empty(SharedString::new());
}

// ---------- Mês ----------

fn fill_month(state: &CalendarioState<'_>, month: &MonthView, selected: NaiveDate) {
    // A grade começa no primeiro dia da semana configurado (P29): as letras seguem a primeira
    // linha.
    let letters: Vec<SharedString> = month
        .cells
        .iter()
        .take(7)
        .map(|cell| SharedString::from(format::weekday_initial(cell.date.weekday()).to_string()))
        .collect();
    state.set_weekdays(model(letters));

    let weeks: Vec<CalendarioWeek> = month
        .cells
        .chunks(7)
        .map(|chunk| CalendarioWeek {
            cells: model(
                chunk
                    .iter()
                    .map(|cell| day_of(cell, selected))
                    .collect::<Vec<_>>(),
            ),
        })
        .collect();
    state.set_weeks(model(weeks));
}

fn day_of(cell: &MonthCell, selected: NaiveDate) -> CalendarioDay {
    let today = if cell.is_today { ", hoje" } else { "" };
    CalendarioDay {
        day: i32::try_from(cell.date.day()).unwrap_or(0),
        iso: cell.date.to_string().into(),
        status: day_status(cell.state),
        in_month: cell.in_month,
        today: cell.is_today,
        selected: cell.date == selected,
        label: format!(
            "{}, {}{today}",
            format::short_date(cell.date),
            day_state_label(cell.state)
        )
        .into(),
    }
}

/// `Novembro 2026`.
fn month_title(month: &MonthView) -> String {
    format!(
        "{} {}",
        capitalize(format::month_name(month.month.month())),
        month.month.year()
    )
}

/// `22 de 29 dias com metas cumpridas` (P22). PROVISÓRIO (sessão C): sem nenhum dia fechado
/// com hábito (mês futuro, mês que ainda não fechou o primeiro dia) o texto é "Sem dias
/// fechados", e "1 de 1 dia" vai no singular.
fn goals_text(goals: GoalsMetCount) -> String {
    if goals.total == 0 {
        return "Sem dias fechados".to_owned();
    }
    let days = if goals.total == 1 { "dia" } else { "dias" };
    format!(
        "{} de {} {days} com metas cumpridas",
        goals.met, goals.total
    )
}

// ---------- Semana ----------

fn fill_week(state: &CalendarioState<'_>, week: &WeekView, selected: NaiveDate, today: NaiveDate) {
    let heads: Vec<CalendarioHead> = week
        .days
        .iter()
        .map(|day| CalendarioHead {
            letter: format::weekday_initial(day.weekday()).to_string().into(),
            number: i32::try_from(day.day()).unwrap_or(0),
            iso: day.to_string().into(),
            selected: *day == selected,
            today: *day == today,
            label: format::short_date(*day).into(),
        })
        .collect();
    state.set_heads(model(heads));

    let rows: Vec<CalendarioRow> = week.rows.iter().map(|row| row_of(row, week)).collect();
    state.set_rows(model(rows));
}

fn row_of(row: &WeekRow, week: &WeekView) -> CalendarioRow {
    let marks: Vec<CalendarioMark> = row
        .states
        .iter()
        .zip(week.days)
        .map(|(state, day)| CalendarioMark {
            status: habit_status(*state),
            label: format!(
                "{}, {}: {}",
                row.name,
                format::short_date(day),
                habit_state_label(*state)
            )
            .into(),
        })
        .collect();
    CalendarioRow {
        name: row.name.clone().into(),
        category: ui_category(row.category),
        marks: model(marks),
    }
}

/// `29 nov – 5 dez`.
fn week_title(week: &WeekView) -> String {
    format!(
        "{} – {}",
        format::short_date(week.days[0]),
        format::short_date(week.days[6])
    )
}

/// `3 de 8 hábitos no dia selecionado`. PROVISÓRIO (sessão C): dia neutro diz "Sem hábitos no
/// dia selecionado".
fn habits_in_day_text(card: &DayCard) -> String {
    if card.summary.is_neutral() {
        return "Sem hábitos no dia selecionado".to_owned();
    }
    let habits = if card.summary.scheduled == 1 {
        "hábito"
    } else {
        "hábitos"
    };
    format!(
        "{} de {} {habits} no dia selecionado",
        card.summary.done, card.summary.scheduled
    )
}

// ---------- Dia e card ----------

/// `Hoje` ou `Histórico do dia`. PROVISÓRIO (sessão C): dia futuro diz "Programação do dia".
fn day_subtitle(timing: DayTiming) -> String {
    match timing {
        DayTiming::Today => "Hoje",
        DayTiming::Past => "Histórico do dia",
        DayTiming::Future => "Programação do dia",
    }
    .to_owned()
}

/// Rótulo do card (a UI põe em caixa alta).
fn kicker(view: i32, timing: DayTiming) -> &'static str {
    if view == VIEW_DAY {
        "Linha do tempo"
    } else if timing == DayTiming::Today {
        "Hoje"
    } else {
        "Dia selecionado"
    }
}

/// Selo do card (§3 com D8). PROVISÓRIO (sessão C): P22 "Metas cumpridas" = dia concluído;
/// hoje sem progresso também diz "Programado"; dia neutro diz "Sem hábitos" (P26).
fn badge_of(state: DayState) -> (&'static str, BadgeTone) {
    match state {
        DayState::Done => ("Metas cumpridas", BadgeTone::Accent),
        DayState::Partial => ("Parcial", BadgeTone::Partial),
        DayState::Missed => ("Não cumprido", BadgeTone::Missed),
        DayState::Pending => ("Programado", BadgeTone::Neutral),
        DayState::Neutral => ("Sem hábitos", BadgeTone::Neutral),
    }
}

/// Tile Hábitos: `X/Y`, pulados fora; dia neutro mostra "—" (P26).
fn habits_tile(card: &DayCard) -> String {
    if card.summary.is_neutral() {
        "—".to_owned()
    } else {
        format!("{}/{}", card.summary.done, card.summary.scheduled)
    }
}

/// Tile Calorias: ausência é "—", nunca 0 (P31).
fn calories_text(kcal: Option<f64>, unit: EnergyUnit) -> String {
    kcal.map_or_else(|| "—".to_owned(), |kcal| energy_text(kcal, unit))
}

/// Tile Água: `None` (dia futuro sem registro) é "—"; hoje e passado sem registro, "0 L" (P31).
fn water_tile(ml: Option<i64>, unit: WaterUnit) -> String {
    ml.map_or_else(|| "—".to_owned(), |ml| water_text(ml as f64, unit))
}

fn entry_of(habit: &TodayHabit, timing: DayTiming, prefs: &AppSettings) -> CalendarioEntry {
    let time = habit.time_of_day.map_or_else(|| "—".to_owned(), hhmm);
    let detail = habit_detail(habit, timing, prefs);
    let status_text = habit_state_label(habit.state);
    let spoken_time = if habit.time_of_day.is_some() {
        time.clone()
    } else {
        "sem horário".to_owned()
    };
    let mut label = format!("{spoken_time}, {}", habit.name);
    if !detail.is_empty() {
        label.push_str(", ");
        label.push_str(&detail);
    }
    label.push_str(", ");
    label.push_str(status_text);
    CalendarioEntry {
        time: time.into(),
        name: habit.name.clone().into(),
        detail: detail.into(),
        category: ui_category(habit.category),
        icon: habit.icon.clone().into(),
        status: habit_status(habit.state),
        status_text: status_text.into(),
        label: label.into(),
    }
}

/// Detalhe da linha, por mecanismo. Dia futuro mostra só a meta.
fn habit_detail(habit: &TodayHabit, timing: DayTiming, prefs: &AppSettings) -> String {
    let future = timing == DayTiming::Future;
    match habit.kind {
        HabitKind::Water => match (future, habit.goal_ideal) {
            (true, Some(goal)) => format!("Meta {}", water_text(goal, prefs.water_unit)),
            (true, None) => String::new(),
            (false, goal) => water_pair(habit.progress_value, goal, prefs.water_unit),
        },
        HabitKind::Food => match (future, habit.goal_ideal) {
            (true, Some(goal)) => format!("Meta {}", energy_text(goal, prefs.energy_unit)),
            (true, None) => String::new(),
            (false, goal) => energy_pair(habit.progress_value, goal, prefs.energy_unit),
        },
        HabitKind::Generic
        | HabitKind::Workout
        | HabitKind::Reading
        | HabitKind::Study
        | HabitKind::Sleep => tracked_detail(habit, future),
    }
}

fn tracked_detail(habit: &TodayHabit, future: bool) -> String {
    match habit.tracking {
        Tracking::Checkbox => habit.note.clone().unwrap_or_default(),
        Tracking::Subtasks => {
            let noun = if habit.kind == HabitKind::Workout {
                "exercícios"
            } else {
                "subtarefas"
            };
            match (habit.subtasks_total, future) {
                (0, _) => String::new(),
                (total, true) => format!("{total} {noun}"),
                (total, false) => format!("{}/{total} {noun}", habit.subtasks_done),
            }
        }
        Tracking::Counter | Tracking::Duration | Tracking::Quantity => {
            let unit = habit.unit.as_deref().unwrap_or("");
            let with_unit = |text: String| {
                if unit.is_empty() {
                    text
                } else {
                    format!("{text} {unit}")
                }
            };
            match (future, habit.goal_ideal) {
                (true, Some(goal)) => with_unit(amount(goal)),
                (true, None) => String::new(),
                (false, Some(goal)) => with_unit(format!(
                    "{} / {}",
                    amount(habit.progress_value),
                    amount(goal)
                )),
                (false, None) => with_unit(amount(habit.progress_value)),
            }
        }
    }
}

// ---------- Estados ----------

fn day_status(state: DayState) -> DayStatus {
    match state {
        DayState::Done => DayStatus::Done,
        DayState::Partial => DayStatus::Partial,
        DayState::Pending => DayStatus::Pending,
        DayState::Missed => DayStatus::Missed,
        // Dia neutro: visual de não programado, tracejado (D8).
        DayState::Neutral => DayStatus::Unscheduled,
    }
}

fn day_state_label(state: DayState) -> &'static str {
    match state {
        DayState::Done => "Concluído",
        DayState::Partial => "Parcial",
        DayState::Pending => "Pendente",
        DayState::Missed => "Não cumprido",
        DayState::Neutral => "Não programado",
    }
}

fn habit_status(state: HabitDayState) -> DayStatus {
    match state {
        HabitDayState::Done => DayStatus::Done,
        HabitDayState::Partial => DayStatus::Partial,
        HabitDayState::Pending => DayStatus::Pending,
        HabitDayState::Missed => DayStatus::Missed,
        // Pulado tem o visual de não programado (P27).
        HabitDayState::Unscheduled | HabitDayState::Skipped => DayStatus::Unscheduled,
    }
}

fn habit_state_label(state: HabitDayState) -> &'static str {
    match state {
        HabitDayState::Done => "Concluído",
        HabitDayState::Partial => "Parcial",
        HabitDayState::Pending => "Pendente",
        HabitDayState::Missed => "Não cumprido",
        HabitDayState::Skipped => "Pulado",
        HabitDayState::Unscheduled => "Não programado",
    }
}

fn ui_category(kind: HabitKind) -> Category {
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

// ---------- Texto ----------

fn capitalize(text: &str) -> String {
    let mut chars = text.chars();
    chars.next().map_or_else(String::new, |first| {
        first.to_uppercase().chain(chars).collect()
    })
}

fn hhmm(time: NaiveTime) -> String {
    format!("{:02}:{:02}", time.hour(), time.minute())
}

/// `1,50` vira `1,5` e `3,00` vira `3`: sem zeros à direita da vírgula.
fn trim_zeros(text: String) -> String {
    if text.contains(',') {
        text.trim_end_matches('0').trim_end_matches(',').to_owned()
    } else {
        text
    }
}

/// Valor de hábito (páginas, minutos, g): até uma casa, sem zero à direita.
fn amount(value: f64) -> String {
    trim_zeros(format::decimal(value, 1))
}

/// Litros com até duas casas: `1750` vira `1,75`, `3000` vira `3`.
fn liters(ml: f64) -> String {
    trim_zeros(format::decimal(ml / 1000.0, 2))
}

fn ounces(ml: f64) -> String {
    trim_zeros(format::decimal(ml_to_oz(ml), 1))
}

/// `1,75 L` ou, na unidade em oz, `59,2 oz` (o banco guarda ml).
fn water_text(ml: f64, unit: WaterUnit) -> String {
    match unit {
        WaterUnit::Ml => format!("{} L", liters(ml)),
        WaterUnit::Oz => format!("{} oz", ounces(ml)),
    }
}

/// `1,75 / 3 L`: progresso e meta com a unidade uma vez só.
fn water_pair(progress_ml: f64, goal_ml: Option<f64>, unit: WaterUnit) -> String {
    let (progress, goal, suffix) = match unit {
        WaterUnit::Ml => (liters(progress_ml), goal_ml.map(liters), "L"),
        WaterUnit::Oz => (ounces(progress_ml), goal_ml.map(ounces), "oz"),
    };
    match goal {
        Some(goal) => format!("{progress} / {goal} {suffix}"),
        None => format!("{progress} {suffix}"),
    }
}

/// Número inteiro de kcal ou kJ com separador de milhar (o banco guarda kcal).
fn energy_value(kcal: f64, unit: EnergyUnit) -> String {
    let value = match unit {
        EnergyUnit::Kcal => kcal,
        EnergyUnit::Kj => kcal_to_kj(kcal),
    };
    format::thousands(value.round() as i64)
}

/// `1.480 kcal` ou `6.192 kJ`.
fn energy_text(kcal: f64, unit: EnergyUnit) -> String {
    format!("{} {}", energy_value(kcal, unit), unit.as_str())
}

/// `1.480 / 2.400 kcal`.
fn energy_pair(progress_kcal: f64, goal_kcal: Option<f64>, unit: EnergyUnit) -> String {
    match goal_kcal {
        Some(goal) => format!(
            "{} / {} {}",
            energy_value(progress_kcal, unit),
            energy_value(goal, unit),
            unit.as_str()
        ),
        None => energy_text(progress_kcal, unit),
    }
}

#[cfg(test)]
mod tests {
    use ritmo_domain::ids::HabitId;

    use super::*;

    fn date(y: i32, m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, d).expect("data válida nos testes")
    }

    fn habit(kind: HabitKind, tracking: Tracking) -> TodayHabit {
        TodayHabit {
            id: HabitId(1),
            name: "Hábito".to_owned(),
            kind,
            category: kind,
            icon: "cat-generic".to_owned(),
            color_index: 0,
            tracking,
            unit: None,
            time_of_day: None,
            step_value: None,
            state: HabitDayState::Pending,
            min_reached: false,
            fraction: 0.0,
            progress_value: 0.0,
            goal_ideal: None,
            goal_min: None,
            subtasks_done: 0,
            subtasks_total: 0,
            meals_count: 0,
            manual_done: None,
            note: None,
            blocked_by: None,
            blocked_by_id: None,
        }
    }

    fn prefs() -> AppSettings {
        AppSettings::default()
    }

    #[test]
    fn month_goals_text_reads_like_the_design_and_handles_the_edges() {
        assert_eq!(
            goals_text(GoalsMetCount { met: 22, total: 29 }),
            "22 de 29 dias com metas cumpridas"
        );
        assert_eq!(
            goals_text(GoalsMetCount { met: 1, total: 1 }),
            "1 de 1 dia com metas cumpridas"
        );
        assert_eq!(
            goals_text(GoalsMetCount { met: 0, total: 0 }),
            "Sem dias fechados"
        );
    }

    #[test]
    fn titles_follow_the_design() {
        let month = MonthView {
            month: date(2026, 11, 1),
            cells: Vec::new(),
            goals: GoalsMetCount { met: 0, total: 0 },
        };
        assert_eq!(month_title(&month), "Novembro 2026");
        let week = WeekView {
            days: std::array::from_fn(|i| date(2026, 11, 29) + chrono::Days::new(i as u64)),
            rows: Vec::new(),
        };
        assert_eq!(week_title(&week), "29 nov – 5 dez");
    }

    #[test]
    fn day_subtitle_and_kicker_follow_the_timing_and_the_view() {
        assert_eq!(day_subtitle(DayTiming::Today), "Hoje");
        assert_eq!(day_subtitle(DayTiming::Past), "Histórico do dia");
        assert_eq!(day_subtitle(DayTiming::Future), "Programação do dia");
        assert_eq!(kicker(VIEW_DAY, DayTiming::Today), "Linha do tempo");
        assert_eq!(kicker(VIEW_MONTH, DayTiming::Today), "Hoje");
        assert_eq!(kicker(VIEW_WEEK, DayTiming::Past), "Dia selecionado");
        assert_eq!(kicker(VIEW_MONTH, DayTiming::Future), "Dia selecionado");
    }

    #[test]
    fn badge_covers_every_aggregate_state() {
        assert_eq!(
            badge_of(DayState::Done),
            ("Metas cumpridas", BadgeTone::Accent)
        );
        assert_eq!(badge_of(DayState::Partial), ("Parcial", BadgeTone::Partial));
        assert_eq!(
            badge_of(DayState::Missed),
            ("Não cumprido", BadgeTone::Missed)
        );
        assert_eq!(
            badge_of(DayState::Pending),
            ("Programado", BadgeTone::Neutral)
        );
        assert_eq!(
            badge_of(DayState::Neutral),
            ("Sem hábitos", BadgeTone::Neutral)
        );
    }

    #[test]
    fn water_is_liters_without_trailing_zeros_or_ounces() {
        assert_eq!(water_text(1750.0, WaterUnit::Ml), "1,75 L");
        assert_eq!(water_text(2300.0, WaterUnit::Ml), "2,3 L");
        assert_eq!(water_text(3000.0, WaterUnit::Ml), "3 L");
        assert_eq!(water_text(0.0, WaterUnit::Ml), "0 L");
        assert_eq!(water_text(250.0, WaterUnit::Oz), "8,5 oz");
        assert_eq!(water_text(0.0, WaterUnit::Oz), "0 oz");
        assert_eq!(
            water_pair(1750.0, Some(3000.0), WaterUnit::Ml),
            "1,75 / 3 L"
        );
        assert_eq!(water_pair(1750.0, None, WaterUnit::Ml), "1,75 L");
    }

    #[test]
    fn water_tile_is_a_dash_only_without_a_total() {
        assert_eq!(water_tile(None, WaterUnit::Ml), "—");
        assert_eq!(water_tile(Some(0), WaterUnit::Ml), "0 L");
        assert_eq!(water_tile(Some(1750), WaterUnit::Ml), "1,75 L");
    }

    #[test]
    fn calories_are_a_dash_when_absent_and_follow_the_energy_unit() {
        assert_eq!(calories_text(None, EnergyUnit::Kcal), "—");
        assert_eq!(calories_text(Some(1480.0), EnergyUnit::Kcal), "1.480 kcal");
        assert_eq!(calories_text(Some(0.0), EnergyUnit::Kcal), "0 kcal");
        assert_eq!(calories_text(Some(1000.0), EnergyUnit::Kj), "4.184 kJ");
        assert_eq!(
            energy_pair(1480.0, Some(2400.0), EnergyUnit::Kcal),
            "1.480 / 2.400 kcal"
        );
    }

    #[test]
    fn value_habits_show_progress_over_goal_and_only_the_goal_in_the_future() {
        let mut reading = habit(HabitKind::Reading, Tracking::Quantity);
        reading.unit = Some("páginas".to_owned());
        reading.goal_ideal = Some(20.0);
        reading.progress_value = 12.0;
        assert_eq!(
            habit_detail(&reading, DayTiming::Today, &prefs()),
            "12 / 20 páginas"
        );
        assert_eq!(
            habit_detail(&reading, DayTiming::Future, &prefs()),
            "20 páginas"
        );
        reading.goal_ideal = None;
        assert_eq!(
            habit_detail(&reading, DayTiming::Past, &prefs()),
            "12 páginas"
        );
    }

    #[test]
    fn subtask_habits_count_done_over_total() {
        let mut workout = habit(HabitKind::Workout, Tracking::Subtasks);
        workout.subtasks_done = 3;
        workout.subtasks_total = 5;
        assert_eq!(
            habit_detail(&workout, DayTiming::Today, &prefs()),
            "3/5 exercícios"
        );
        assert_eq!(
            habit_detail(&workout, DayTiming::Future, &prefs()),
            "5 exercícios"
        );
        let mut routine = habit(HabitKind::Generic, Tracking::Subtasks);
        routine.subtasks_done = 1;
        routine.subtasks_total = 2;
        assert_eq!(
            habit_detail(&routine, DayTiming::Today, &prefs()),
            "1/2 subtarefas"
        );
    }

    #[test]
    fn water_and_food_habits_use_the_unit_settings() {
        let mut water = habit(HabitKind::Water, Tracking::Counter);
        water.progress_value = 1750.0;
        water.goal_ideal = Some(3000.0);
        assert_eq!(
            habit_detail(&water, DayTiming::Today, &prefs()),
            "1,75 / 3 L"
        );
        assert_eq!(
            habit_detail(&water, DayTiming::Future, &prefs()),
            "Meta 3 L"
        );

        let mut food = habit(HabitKind::Food, Tracking::Quantity);
        food.progress_value = 1480.0;
        food.goal_ideal = Some(2400.0);
        assert_eq!(
            habit_detail(&food, DayTiming::Past, &prefs()),
            "1.480 / 2.400 kcal"
        );
        assert_eq!(
            habit_detail(&food, DayTiming::Future, &prefs()),
            "Meta 2.400 kcal"
        );
        food.goal_ideal = None;
        assert_eq!(habit_detail(&food, DayTiming::Future, &prefs()), "");
    }

    #[test]
    fn checkbox_habit_detail_is_the_note_of_the_day() {
        let mut meditate = habit(HabitKind::Generic, Tracking::Checkbox);
        assert_eq!(habit_detail(&meditate, DayTiming::Today, &prefs()), "");
        meditate.note = Some("Após o almoço".to_owned());
        assert_eq!(
            habit_detail(&meditate, DayTiming::Today, &prefs()),
            "Após o almoço"
        );
    }

    #[test]
    fn entry_shows_the_time_or_a_dash_and_the_state_text() {
        let mut meditate = habit(HabitKind::Generic, Tracking::Checkbox);
        meditate.name = "Meditar".to_owned();
        meditate.state = HabitDayState::Done;
        meditate.time_of_day = NaiveTime::from_hms_opt(7, 0, 0);
        let entry = entry_of(&meditate, DayTiming::Today, &prefs());
        assert_eq!(entry.time, "07:00");
        assert_eq!(entry.status_text, "Concluído");
        assert_eq!(entry.status, DayStatus::Done);
        assert_eq!(entry.label, "07:00, Meditar, Concluído");

        meditate.time_of_day = None;
        meditate.state = HabitDayState::Skipped;
        let entry = entry_of(&meditate, DayTiming::Today, &prefs());
        assert_eq!(entry.time, "—");
        assert_eq!(entry.status_text, "Pulado");
        assert_eq!(
            entry.status,
            DayStatus::Unscheduled,
            "pulado = não programado"
        );
        assert_eq!(entry.label, "sem horário, Meditar, Pulado");
    }

    #[test]
    fn neutral_day_and_skipped_habit_draw_as_unscheduled() {
        assert_eq!(day_status(DayState::Neutral), DayStatus::Unscheduled);
        assert_eq!(habit_status(HabitDayState::Skipped), DayStatus::Unscheduled);
        assert_eq!(
            habit_status(HabitDayState::Unscheduled),
            DayStatus::Unscheduled
        );
        assert_eq!(habit_status(HabitDayState::Missed), DayStatus::Missed);
    }

    #[test]
    fn month_cell_label_names_the_date_state_and_today() {
        let cell = MonthCell {
            date: date(2026, 11, 30),
            state: DayState::Pending,
            in_month: true,
            is_today: true,
        };
        let day = day_of(&cell, date(2026, 11, 30));
        assert_eq!(day.label, "30 nov, Pendente, hoje");
        assert!(day.selected && day.today && day.in_month);
        assert_eq!(day.iso, "2026-11-30");
        let other = day_of(&cell, date(2026, 11, 1));
        assert!(!other.selected);
    }

    #[test]
    fn capitalize_handles_accents_and_empty_text() {
        assert_eq!(capitalize("novembro"), "Novembro");
        assert_eq!(capitalize("março"), "Março");
        assert_eq!(capitalize(""), "");
    }
}
