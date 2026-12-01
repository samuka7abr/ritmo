//! Detalhe do hábito. Spec: docs/telas/detalhe-do-habito.md. Sessão C.
//!
//! Estado de cada dia, sequência, taxa, total, média, barras, mapa do mês e histórico vêm do caso
//! de uso (`ritmo_app::usecases::habit_detail`) e do domínio (`ritmo_domain::habit_stats`); os
//! textos são montados em [`text`]. O `.slint` só exibe. Voltar, Editar, ⋮ e Excluir navegam
//! direto pelo `Nav`, no `.slint`; Duplicar, Pausar e Arquivar (ou Retomar e Restaurar) agem
//! aqui e a tela recarrega.
//!
//! PROVISÓRIO (sessão C): P3 e P10 a P17 de docs/telas/detalhe-do-habito.md (Em aberto). Duas
//! delas mexem no fluxo:
//! - Pausar, Arquivar, Retomar e Restaurar ficam na tela, já atualizada (no `.dc.html`
//!   levariam a Hábitos);
//! - Duplicar copia direto, como o sheet Ações do hábito (DESIGN.md §6.8), e fica na tela
//!   (docs/pendencias.md#duplicar-copia-direta).

mod text;

use ritmo_app::usecases::habit_detail::{self, HabitDetailView};
use ritmo_app::usecases::habits;
use ritmo_app::usecases::settings::{self, AppSettings};
use ritmo_app::{App, AppError, AppResult};
use ritmo_domain::habit::{HabitKind, HabitStatus};
use ritmo_domain::habit_stats::{CHART_DAYS, DayMark, MonthMark};
use ritmo_domain::ids::HabitId;
use slint::{ComponentHandle, ModelRc, SharedString, VecModel};

use self::text::Tone;
use crate::ctx::UiCtx;
use crate::{
    BadgeTone, Category, DayStatus, DetalheBar, DetalheCell, DetalheConfig, DetalheDoHabitoState,
    DetalheHistory, DetalheMonthRow, DetalheTile,
};

/// Colunas do mapa do mês (HabitDetail.dc.html).
const MONTH_COLUMNS: usize = 10;

pub fn bind(ctx: &UiCtx) {
    let Some(ui) = ctx.ui.upgrade() else {
        return;
    };
    let state = ui.global::<DetalheDoHabitoState>();

    // Cópia direta, o mesmo caso de uso do sheet de ações; a tela fica no original
    // (PROVISÓRIO, docs/pendencias.md#duplicar-copia-direta).
    let c = ctx.clone();
    state.on_duplicate(move || {
        act(&c, "duplicar o hábito", |app, id| {
            habits::duplicate_habit(app, id).map(|_| ())
        });
    });

    // O botão mostra Pausar ou Retomar conforme o status; o que o toque faz vem do status de
    // agora (P17). Pausado arquiva direto (P2).
    let c = ctx.clone();
    state.on_pause(move || {
        act(&c, "pausar ou retomar o hábito", |app, id| {
            match habits::get_habit(app, id)?.habit.status {
                HabitStatus::Active => habits::pause_habit(app, id),
                HabitStatus::Paused => habits::resume_habit(app, id),
                // Pausar não vale para arquivado: o botão fica desabilitado.
                HabitStatus::Archived => Ok(()),
            }
        });
    });
    let c = ctx.clone();
    state.on_archive(move || {
        act(
            &c,
            "arquivar ou restaurar o hábito",
            |app, id| match habits::get_habit(app, id)?.habit.status {
                HabitStatus::Active | HabitStatus::Paused => habits::archive_habit(app, id),
                HabitStatus::Archived => habits::restore_habit(app, id),
            },
        );
    });
}

/// Roda a ação sobre o hábito da tela e recarrega o que está visível. Erro não derruba o app:
/// vai para o log e a tela mostra o estado que o banco tem.
fn act(ctx: &UiCtx, context: &str, action: impl FnOnce(&App, HabitId) -> AppResult<()>) {
    let Some(id) = ctx.with_ui(|ui| ui.global::<DetalheDoHabitoState>().get_habit_id()) else {
        return;
    };
    if let Err(error) = action(&ctx.app, HabitId(i64::from(id))) {
        eprintln!("detalhe do hábito: não foi possível {context}: {error}");
    }
    ctx.refresh_visible();
}

pub fn refresh(ctx: &UiCtx, id: HabitId) {
    let Some(ui) = ctx.ui.upgrade() else {
        return;
    };
    let state = ui.global::<DetalheDoHabitoState>();
    state.set_habit_id(i32::try_from(id.0).unwrap_or(0));
    if let Err(error) = fill(ctx, &state, id) {
        // Hábito que sumiu (excluído por baixo da tela): tela vazia, nada habilitado.
        if !matches!(error, AppError::NotFound { .. }) {
            eprintln!("detalhe do hábito: {error}");
        }
        clear(&state);
    }
}

fn model<T: Clone + 'static>(items: Vec<T>) -> ModelRc<T> {
    ModelRc::new(VecModel::from(items))
}

fn fill(ctx: &UiCtx, state: &DetalheDoHabitoState<'_>, id: HabitId) -> AppResult<()> {
    let prefs = settings::load_settings(&ctx.app)?;
    let view = habit_detail::load(&ctx.app, id, ctx.today())?;
    let habit = &view.habit;

    state.set_name(habit.name.as_str().into());
    state.set_description(
        habit
            .description
            .as_deref()
            .map(str::trim)
            .unwrap_or_default()
            .into(),
    );
    state.set_icon(habit.icon.as_str().into());
    state.set_category(ui_category(habit.category));
    state.set_mechanism_badge(text::mechanism_badge(&view, &prefs).into());
    state.set_recurrence_badge(text::recurrence_badge(habit).into());
    state.set_category_badge(text::category_label(habit.category).into());
    state.set_status_badge(text::status_badge(habit.status).into());

    state.set_tiles(model(
        text::tiles(&view, &prefs)
            .into_iter()
            .map(|tile| DetalheTile {
                label: tile.label.into(),
                value: tile.value.into(),
                legend: tile.legend.into(),
                legend_tone: badge_tone(tile.tone),
            })
            .collect(),
    ));

    fill_chart(state, &view, &prefs);
    fill_month(state, &view);
    fill_history(state, &view, &prefs);
    fill_config(state, &view, &prefs);
    fill_actions(state, &view);
    Ok(())
}

/// Tela de hábito ausente: sem texto, sem lista e com as ações desligadas.
fn clear(state: &DetalheDoHabitoState<'_>) {
    state.set_name(SharedString::new());
    state.set_description(SharedString::new());
    state.set_icon(SharedString::new());
    state.set_mechanism_badge(SharedString::new());
    state.set_recurrence_badge(SharedString::new());
    state.set_category_badge(SharedString::new());
    state.set_status_badge(SharedString::new());
    state.set_tiles(model(Vec::new()));
    state.set_chart_title(SharedString::new());
    state.set_chart_range(SharedString::new());
    state.set_chart_label(SharedString::new());
    state.set_bars(model(Vec::new()));
    state.set_ideal_ratio(-1.0);
    state.set_minimum_ratio(-1.0);
    state.set_ideal_label(SharedString::new());
    state.set_minimum_label(SharedString::new());
    state.set_month_title(SharedString::new());
    state.set_month_subtitle(SharedString::new());
    state.set_month_rows(model(Vec::new()));
    state.set_history(model(Vec::new()));
    state.set_history_empty(SharedString::new());
    state.set_config(model(Vec::new()));
    state.set_can_duplicate(false);
    state.set_pause_enabled(false);
    state.set_archive_enabled(false);
}

// ---------- Gráfico ----------

fn fill_chart(state: &DetalheDoHabitoState<'_>, view: &HabitDetailView, prefs: &AppSettings) {
    state.set_chart_title(text::chart_title(view, prefs).into());
    state.set_chart_range(format!("Últimos {CHART_DAYS} dias").into());
    state.set_chart_label(text::chart_summary(view, prefs).into());
    let bars = view
        .chart
        .bars
        .iter()
        .map(|bar| DetalheBar {
            ratio: bar.ratio as f32,
            status: day_status(bar.mark),
            day: bar.date.format("%-d").to_string().into(),
            label: text::bar_label(view, bar.date, bar.mark, bar.value, prefs).into(),
        })
        .collect();
    state.set_bars(model(bars));
    state.set_ideal_ratio(view.chart.ideal_ratio.map_or(-1.0, |ratio| ratio as f32));
    state.set_ideal_label(text::ideal_label(view, prefs).into());
    state.set_minimum_ratio(view.chart.minimum_ratio.map_or(-1.0, |ratio| ratio as f32));
    state.set_minimum_label(text::minimum_label(view, prefs).into());
}

// ---------- Mapa do mês ----------

fn fill_month(state: &DetalheDoHabitoState<'_>, view: &HabitDetailView) {
    state.set_month_title(text::month_title(view.month.month).into());
    state.set_month_subtitle(
        text::month_subtitle(view.month.goals.met, view.month.goals.total).into(),
    );
    let mut cells: Vec<DetalheCell> = view
        .month
        .cells
        .iter()
        .map(|cell| DetalheCell {
            day: i32::try_from(chrono::Datelike::day(&cell.date)).unwrap_or(0),
            status: month_status(cell.mark),
            label: text::cell_label(cell.date, cell.mark).into(),
        })
        .collect();
    // Vagas vazias completam a última linha para as células não esticarem.
    while !cells.len().is_multiple_of(MONTH_COLUMNS) {
        cells.push(DetalheCell {
            day: 0,
            status: DayStatus::Unscheduled,
            label: SharedString::new(),
        });
    }
    let rows = cells
        .chunks(MONTH_COLUMNS)
        .map(|chunk| DetalheMonthRow {
            cells: model(chunk.to_vec()),
        })
        .collect();
    state.set_month_rows(model(rows));
}

// ---------- Histórico e configuração ----------

fn fill_history(state: &DetalheDoHabitoState<'_>, view: &HabitDetailView, prefs: &AppSettings) {
    let rows = view
        .history
        .iter()
        .map(|row| {
            let date = text::history_date(row.date, row.timing);
            let time = text::history_time(row.recorded_at);
            let value = text::history_value(view, row, prefs);
            let (seal, tone) = text::seal(row.mark);
            DetalheHistory {
                label: text::history_summary(&date, &time, &value, seal).into(),
                date: date.into(),
                time: time.into(),
                value: value.into(),
                seal: seal.into(),
                tone: badge_tone(tone),
            }
        })
        .collect::<Vec<_>>();
    state.set_history_empty(if rows.is_empty() {
        "Nenhum dia programado ainda".into()
    } else {
        SharedString::new()
    });
    state.set_history(model(rows));
}

fn fill_config(state: &DetalheDoHabitoState<'_>, view: &HabitDetailView, prefs: &AppSettings) {
    let habit = &view.habit;
    let row = |key: &str, value: String| DetalheConfig {
        key: key.into(),
        value: value.into(),
    };
    let mut rows = vec![
        row("Frequência", text::frequency_text(habit)),
        row("Horário", text::time_text(habit)),
        row(
            "Lembrete local",
            text::reminders_text(&view.reminders, habit.time_of_day),
        ),
    ];
    // Checkbox não tem meta a configurar: a linha não aparece.
    if let Some(goals) = text::goals_text(view, prefs) {
        rows.push(row("Meta mínima / ideal", goals));
    }
    rows.push(row(
        "Dependência",
        text::dependency_text(&view.dependency_names),
    ));
    rows.push(row("Período", text::period_text(habit)));
    state.set_config(model(rows));
}

// ---------- Ações ----------

fn fill_actions(state: &DetalheDoHabitoState<'_>, view: &HabitDetailView) {
    let actions = view.actions;
    state.set_can_duplicate(actions.can_duplicate);
    // Pausar vira Retomar e Arquivar vira Restaurar conforme o status (P17).
    if actions.can_resume {
        state.set_pause_label("Retomar".into());
        state.set_pause_enabled(true);
    } else {
        state.set_pause_label("Pausar".into());
        state.set_pause_enabled(actions.can_pause);
    }
    if actions.can_restore {
        state.set_archive_label("Restaurar".into());
        state.set_archive_enabled(true);
    } else {
        state.set_archive_label("Arquivar".into());
        state.set_archive_enabled(actions.can_archive);
    }
}

// ---------- Estados ----------

fn badge_tone(tone: Tone) -> BadgeTone {
    match tone {
        Tone::Neutral => BadgeTone::Neutral,
        Tone::Accent => BadgeTone::Accent,
        Tone::Partial => BadgeTone::Partial,
        Tone::Missed => BadgeTone::Missed,
    }
}

/// Estado visual da barra: forma e cor dos cinco estados. Pulado e não programado não têm
/// barra (P13).
fn day_status(mark: DayMark) -> DayStatus {
    match mark {
        DayMark::Ideal => DayStatus::Done,
        DayMark::Minimum => DayStatus::Partial,
        DayMark::NotMet => DayStatus::Missed,
        DayMark::Pending => DayStatus::Pending,
        DayMark::Skipped | DayMark::Unscheduled => DayStatus::Unscheduled,
    }
}

/// Estado visual da célula do mapa (P14): hoje pendente só com borda, não programado, pulado e
/// futuro tracejados.
fn month_status(mark: MonthMark) -> DayStatus {
    match mark {
        MonthMark::Ideal => DayStatus::Done,
        MonthMark::Minimum => DayStatus::Partial,
        MonthMark::NotMet => DayStatus::Missed,
        MonthMark::TodayPending => DayStatus::Pending,
        MonthMark::Dashed => DayStatus::Unscheduled,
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_mark_has_a_visual_state() {
        assert_eq!(day_status(DayMark::Ideal), DayStatus::Done);
        assert_eq!(day_status(DayMark::Minimum), DayStatus::Partial);
        assert_eq!(day_status(DayMark::NotMet), DayStatus::Missed);
        assert_eq!(day_status(DayMark::Pending), DayStatus::Pending);
        assert_eq!(day_status(DayMark::Skipped), DayStatus::Unscheduled);
        assert_eq!(day_status(DayMark::Unscheduled), DayStatus::Unscheduled);
    }

    #[test]
    fn month_cells_draw_today_with_a_border_and_future_days_dashed() {
        assert_eq!(month_status(MonthMark::Ideal), DayStatus::Done);
        assert_eq!(month_status(MonthMark::Minimum), DayStatus::Partial);
        assert_eq!(month_status(MonthMark::NotMet), DayStatus::Missed);
        assert_eq!(month_status(MonthMark::TodayPending), DayStatus::Pending);
        assert_eq!(month_status(MonthMark::Dashed), DayStatus::Unscheduled);
    }

    #[test]
    fn tones_map_one_to_one() {
        assert_eq!(badge_tone(Tone::Neutral), BadgeTone::Neutral);
        assert_eq!(badge_tone(Tone::Accent), BadgeTone::Accent);
        assert_eq!(badge_tone(Tone::Partial), BadgeTone::Partial);
        assert_eq!(badge_tone(Tone::Missed), BadgeTone::Missed);
    }
}
