//! Treino (subtarefas). Spec: docs/telas/treino.md. Sessão S3.
//!
//! A tela é só para hoje (`ctx.today()`). Toda leitura vem de um caso de uso
//! (`workout::workout_view`) e toda escrita passa por `checkin` (que também vibra ao
//! concluir e reagenda os alarmes). Depois de cada ação o estado é recarregado; o Dashboard
//! e o resto do app atualizam ao voltar (`UiCtx::back` preenche a camada visível).
//!
//! Decisões PROVISÓRIAS (docs/telas/treino.md, "Divergências / Em aberto"):
//! - T1: `Sequência mantida · N dias` mostra a sequência atual calculada pelo domínio (inclui
//!   hoje só se hoje cumpriu). Com N = 0 a linha some; N = 1 vira `1 dia`.
//! - T2: com `auto_complete` desligado marcar todos não conclui (o estado vem do domínio) e o
//!   texto auxiliar `O hábito conclui sozinho…` some.
//! - T3: marcadores de séries só visuais (quantidade do `N séries` do detalhe, no domínio).
//! - T4: Observações = `habit_log.note` de hoje, só leitura; sem nota o card some.
//! - T5: Sessões anteriores = até 4 dias anteriores com ao menos uma subtarefa marcada.
//! - T6: bloqueio por dependência não é tratado aqui.
//! - T7: selo `Em andamento` também com 0/N.

use chrono::{Datelike, NaiveDate, NaiveTime, Weekday};
use ritmo_app::App;
use ritmo_app::AppResult;
use ritmo_app::usecases::checkin::{self, CheckinResult};
use ritmo_app::usecases::workout::{self, WorkoutView};
use ritmo_domain::ids::{HabitId, SubtaskId};
use ritmo_domain::subtasks::{CompletionKind, SessionSummary};
use slint::{ComponentHandle, ModelRc, SharedString, VecModel};

use crate::ctx::UiCtx;
use crate::format;
use crate::{TreinoExercise, TreinoSession, TreinoState};

const LOAD_ERROR: &str = "Não foi possível carregar o treino.";
const ACTION_ERROR: &str = "Não foi possível atualizar o treino. Tente de novo.";

pub fn bind(ctx: &UiCtx) {
    let Some(ui) = ctx.ui.upgrade() else {
        return;
    };
    let state = ui.global::<TreinoState>();

    let c = ctx.clone();
    state.on_toggle_exercise(move |id| {
        let subtask = SubtaskId(i64::from(id));
        act(&c, |app, _habit, today| {
            checkin::toggle_subtask(app, subtask, today)
        });
    });
    let c = ctx.clone();
    state.on_complete_manually(move || act(&c, checkin::complete_manually));
    let c = ctx.clone();
    state.on_undo_manual(move || act(&c, checkin::undo_manual_completion));
}

pub fn refresh(ctx: &UiCtx, id: HabitId) {
    let Some(ui) = ctx.ui.upgrade() else {
        return;
    };
    let state = ui.global::<TreinoState>();
    state.set_habit_id(i32::try_from(id.0).unwrap_or(0));
    match workout::workout_view(&ctx.app, id) {
        Ok(view) => {
            apply(&state, &view);
            state.set_error(SharedString::new());
        }
        Err(_) => {
            clear(&state);
            state.set_error(LOAD_ERROR.into());
        }
    }
}

/// Roda a escrita no hábito aberto, hoje, e recarrega a tela. Se a escrita falhar, a tela é
/// recarregada do mesmo jeito (o estado real do banco) e mostra a mensagem.
fn act(ctx: &UiCtx, action: impl FnOnce(&App, HabitId, NaiveDate) -> AppResult<CheckinResult>) {
    let Some(habit) =
        ctx.with_ui(|ui| HabitId(i64::from(ui.global::<TreinoState>().get_habit_id())))
    else {
        return;
    };
    let failed = action(&ctx.app, habit, ctx.today()).is_err();
    refresh(ctx, habit);
    if failed {
        ctx.with_ui(|ui| ui.global::<TreinoState>().set_error(ACTION_ERROR.into()));
    }
}

fn apply(state: &TreinoState<'_>, view: &WorkoutView) {
    let labels = labels(view);
    state.set_loaded(true);
    state.set_name(view.name.as_str().into());
    state.set_schedule(labels.schedule.into());
    state.set_ring_label(labels.ring.into());
    state.set_progress(view.fraction as f32);
    state.set_completed(view.completion != CompletionKind::InProgress);
    state.set_status_label(labels.status.into());
    state.set_done_label(labels.done.into());
    state.set_min_label(labels.min.into());
    state.set_banner_title(labels.banner_title.into());
    state.set_banner_streak(labels.banner_streak.into());
    state.set_manual_label(labels.manual.into());
    state.set_manual_primary(labels.manual_primary);
    state.set_manual_undo(labels.manual_undo);
    state.set_show_helper(view.auto_complete);
    state.set_note(view.note.as_deref().unwrap_or_default().into());

    let exercises: Vec<TreinoExercise> = view
        .exercises
        .iter()
        .map(|exercise| TreinoExercise {
            id: i32::try_from(exercise.id.0).unwrap_or(0),
            name: exercise.name.as_str().into(),
            detail: exercise.detail.as_deref().unwrap_or_default().into(),
            done: exercise.done,
            series: i32::try_from(exercise.series).unwrap_or(0),
        })
        .collect();
    state.set_exercises(ModelRc::new(VecModel::from(exercises)));

    let sessions: Vec<TreinoSession> = view.sessions.iter().map(session_row).collect();
    state.set_sessions(ModelRc::new(VecModel::from(sessions)));
}

/// Estado sem dados (hábito não carregou): a tela só mostra a mensagem de erro.
fn clear(state: &TreinoState<'_>) {
    state.set_loaded(false);
    state.set_name(SharedString::new());
    state.set_schedule(SharedString::new());
    state.set_ring_label(SharedString::new());
    state.set_progress(0.0);
    state.set_completed(false);
    state.set_exercises(ModelRc::new(VecModel::from(Vec::new())));
    state.set_sessions(ModelRc::new(VecModel::from(Vec::new())));
    state.set_note(SharedString::new());
}

fn session_row(session: &SessionSummary) -> TreinoSession {
    TreinoSession {
        date: session_title(session.date).into(),
        summary: session_summary(session).into(),
        score: format!("{}/{}", session.done, session.total).into(),
        marks: ModelRc::new(VecModel::from(session.marks.clone())),
    }
}

/// Textos do hero, do banner e do botão manual, já formatados.
#[derive(Debug, PartialEq, Eq)]
struct Labels {
    schedule: String,
    ring: String,
    done: String,
    min: String,
    status: String,
    banner_title: String,
    banner_streak: String,
    manual: &'static str,
    /// Botão primário (em andamento, conclui) em vez de secundário.
    manual_primary: bool,
    /// O botão secundário desfaz a conclusão manual (senão, é só um rótulo).
    manual_undo: bool,
}

fn labels(view: &WorkoutView) -> Labels {
    let (status, banner_title, manual) = match view.completion {
        // T7: com 0/N o selo continua `Em andamento`.
        CompletionKind::InProgress => ("Em andamento", "", "Concluir treino manualmente"),
        CompletionKind::Automatic => (
            "Concluído",
            "Treino concluído automaticamente",
            "Treino concluído",
        ),
        CompletionKind::Manual => (
            "Concluído",
            "Treino concluído manualmente",
            "Desfazer conclusão manual",
        ),
    };
    Labels {
        schedule: schedule_label(view.date, view.time_of_day),
        ring: format!("{}/{}", view.done, view.total),
        done: format!("{} de {}", view.done, view.total),
        min: format!("Meta mínima: {}", view.min_goal),
        status: status.to_owned(),
        banner_title: banner_title.to_owned(),
        banner_streak: streak_label(view.streak),
        manual,
        manual_primary: view.completion == CompletionKind::InProgress,
        manual_undo: view.completion == CompletionKind::Manual,
    }
}

/// Dia da semana por extenso, como no `.dc.html` (`Segunda-feira`).
fn weekday_full(day: Weekday) -> &'static str {
    match day {
        Weekday::Mon => "Segunda-feira",
        Weekday::Tue => "Terça-feira",
        Weekday::Wed => "Quarta-feira",
        Weekday::Thu => "Quinta-feira",
        Weekday::Fri => "Sexta-feira",
        Weekday::Sat => "Sábado",
        Weekday::Sun => "Domingo",
    }
}

/// `Segunda-feira · 18:30`; sem horário, só o dia.
fn schedule_label(date: NaiveDate, time: Option<NaiveTime>) -> String {
    let day = weekday_full(date.weekday());
    match time {
        Some(time) => format!("{day} · {}", time.format("%H:%M")),
        None => day.to_owned(),
    }
}

/// T1: `Sequência mantida · 13 dias`. Vazio com sequência zero (a linha some).
fn streak_label(days: u32) -> String {
    match days {
        0 => String::new(),
        1 => "Sequência mantida · 1 dia".to_owned(),
        n => format!("Sequência mantida · {n} dias"),
    }
}

/// `Segunda, 23 nov`.
fn session_title(date: NaiveDate) -> String {
    format!(
        "{}, {}",
        format::weekday_name(date.weekday()),
        format::short_date(date)
    )
}

/// T5: `52 min · todas as séries` ou `— · 4 de 5 exercícios` (sem duração: `—`).
fn session_summary(session: &SessionSummary) -> String {
    let duration = session
        .minutes
        .map_or_else(|| "—".to_owned(), |minutes| format!("{minutes} min"));
    if session.all_done() {
        format!("{duration} · todas as séries")
    } else {
        format!(
            "{duration} · {} de {} exercícios",
            session.done, session.total
        )
    }
}

#[cfg(test)]
mod tests {
    use ritmo_domain::state::HabitDayState;

    use super::*;

    fn date(year: i32, month: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(year, month, day).expect("data válida")
    }

    fn time(hour: u32, minute: u32) -> NaiveTime {
        NaiveTime::from_hms_opt(hour, minute, 0).expect("hora válida")
    }

    fn view(completion: CompletionKind, done: usize, total: usize) -> WorkoutView {
        WorkoutView {
            habit_id: HabitId(5),
            name: "Upper Body".to_owned(),
            date: date(2026, 11, 30),
            time_of_day: Some(time(18, 30)),
            state: HabitDayState::Partial,
            completion,
            done,
            total,
            min_goal: 4,
            fraction: 0.6,
            auto_complete: true,
            streak: 13,
            exercises: Vec::new(),
            note: None,
            sessions: Vec::new(),
        }
    }

    fn session(minutes: Option<u32>, done: usize, total: usize) -> SessionSummary {
        SessionSummary {
            date: date(2026, 11, 23),
            minutes,
            done,
            total,
            marks: (0..total).map(|index| index < done).collect(),
        }
    }

    #[test]
    fn schedule_reads_day_and_time_like_the_design() {
        // 30/11/2026 é segunda-feira.
        assert_eq!(
            schedule_label(date(2026, 11, 30), Some(time(18, 30))),
            "Segunda-feira · 18:30"
        );
        assert_eq!(
            schedule_label(date(2026, 12, 5), Some(time(7, 5))),
            "Sábado · 07:05"
        );
        assert_eq!(schedule_label(date(2026, 11, 30), None), "Segunda-feira");
    }

    #[test]
    fn weekday_names_cover_the_week() {
        let week = [
            Weekday::Mon,
            Weekday::Tue,
            Weekday::Wed,
            Weekday::Thu,
            Weekday::Fri,
            Weekday::Sat,
            Weekday::Sun,
        ];
        let names: Vec<&str> = week.into_iter().map(weekday_full).collect();
        assert_eq!(
            names,
            [
                "Segunda-feira",
                "Terça-feira",
                "Quarta-feira",
                "Quinta-feira",
                "Sexta-feira",
                "Sábado",
                "Domingo"
            ]
        );
    }

    #[test]
    fn streak_line_uses_the_current_streak_and_hides_at_zero() {
        assert_eq!(streak_label(13), "Sequência mantida · 13 dias");
        assert_eq!(streak_label(1), "Sequência mantida · 1 dia");
        assert_eq!(streak_label(0), "");
    }

    #[test]
    fn session_title_is_weekday_comma_short_date() {
        assert_eq!(session_title(date(2026, 11, 23)), "Segunda, 23 nov");
        assert_eq!(session_title(date(2026, 11, 2)), "Segunda, 2 nov");
    }

    #[test]
    fn complete_session_says_every_series_with_its_duration() {
        assert_eq!(
            session_summary(&session(Some(52), 5, 5)),
            "52 min · todas as séries"
        );
    }

    #[test]
    fn incomplete_session_counts_the_exercises() {
        assert_eq!(
            session_summary(&session(Some(47), 4, 5)),
            "47 min · 4 de 5 exercícios"
        );
    }

    #[test]
    fn session_without_duration_shows_a_dash() {
        assert_eq!(
            session_summary(&session(None, 1, 5)),
            "— · 1 de 5 exercícios"
        );
        assert_eq!(session_summary(&session(None, 5, 5)), "— · todas as séries");
    }

    #[test]
    fn session_row_has_score_and_one_dot_per_exercise() {
        let row = session_row(&session(Some(47), 4, 5));
        assert_eq!(row.score, "4/5");
        assert_eq!(row.date, "Segunda, 23 nov");
        let marks: Vec<bool> = slint::Model::iter(&row.marks).collect();
        assert_eq!(marks, vec![true, true, true, true, false]);
    }

    #[test]
    fn in_progress_shows_the_primary_manual_button_and_no_banner() {
        let labels = labels(&view(CompletionKind::InProgress, 3, 5));
        assert_eq!(labels.schedule, "Segunda-feira · 18:30");
        assert_eq!(labels.ring, "3/5");
        assert_eq!(labels.done, "3 de 5");
        assert_eq!(labels.min, "Meta mínima: 4");
        assert_eq!(labels.status, "Em andamento");
        assert_eq!(labels.banner_title, "");
        assert_eq!(labels.manual, "Concluir treino manualmente");
        assert!(labels.manual_primary);
        assert!(!labels.manual_undo);
    }

    #[test]
    fn nothing_marked_keeps_the_in_progress_badge() {
        let labels = labels(&view(CompletionKind::InProgress, 0, 5));
        assert_eq!(labels.ring, "0/5");
        assert_eq!(labels.status, "Em andamento");
    }

    #[test]
    fn automatic_completion_has_a_banner_and_an_inert_secondary_button() {
        let labels = labels(&view(CompletionKind::Automatic, 5, 5));
        assert_eq!(labels.status, "Concluído");
        assert_eq!(labels.banner_title, "Treino concluído automaticamente");
        assert_eq!(labels.banner_streak, "Sequência mantida · 13 dias");
        assert_eq!(labels.manual, "Treino concluído");
        assert!(!labels.manual_primary);
        assert!(!labels.manual_undo);
    }

    #[test]
    fn manual_completion_keeps_the_count_and_offers_to_undo() {
        let labels = labels(&view(CompletionKind::Manual, 3, 5));
        assert_eq!(labels.ring, "3/5", "o 3/5 continua mostrando o marcado");
        assert_eq!(labels.status, "Concluído");
        assert_eq!(labels.banner_title, "Treino concluído manualmente");
        assert_eq!(labels.manual, "Desfazer conclusão manual");
        assert!(!labels.manual_primary);
        assert!(labels.manual_undo);
    }
}
