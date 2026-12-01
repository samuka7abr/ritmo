//! Sheet Ações do hábito (⋮). Spec: docs/telas/estados-especiais.md. Sessão C.
//!
//! Toda ação fecha o sheet e a tela de baixo recarrega (`UiCtx::navigate` preenche as camadas
//! visíveis). Editar, Ver histórico e Excluir navegam direto pelo `Nav`, no `.slint`.
//!
//! PROVISÓRIO (sessão C): P3 (Duplicar copia direto, sem Formulário; indisponível para água e
//! alimentação, D4), P17 (Pausar vira Retomar e Arquivar vira Restaurar conforme o status;
//! Concluir e Pular hoje desligados se o hábito não é programado hoje), P18 (Salvar como
//! template usa o nome do hábito; sem snackbar em nenhuma ação).

use ritmo_app::usecases::{checkin, habits};
use ritmo_app::{AppError, AppResult};
use ritmo_domain::ids::HabitId;
use ritmo_domain::lifecycle::{LifecycleAction, available_actions, is_singleton_kind};
use ritmo_domain::schedule::is_scheduled;
use slint::ComponentHandle;

use super::habitos::{labels, report, ui_category};
use crate::MenuDoHabitoState;
use crate::ctx::UiCtx;
use crate::nav::Navigator;

/// Roda o caso de uso sobre o hábito do sheet; com ou sem erro, o sheet fecha.
fn act(ctx: &UiCtx, context: &str, action: impl FnOnce(&UiCtx, HabitId) -> AppResult<()>) {
    let Some(id) = ctx.with_ui(|ui| ui.global::<MenuDoHabitoState>().get_habit_id()) else {
        return;
    };
    if let Err(error) = action(ctx, HabitId(i64::from(id))) {
        report(context, &error);
    }
    ctx.navigate(Navigator::close_sheet);
}

pub fn bind(ctx: &UiCtx) {
    let Some(ui) = ctx.ui.upgrade() else {
        return;
    };
    let state = ui.global::<MenuDoHabitoState>();

    let c = ctx.clone();
    state.on_complete_today(move || {
        act(&c, "concluir o hábito hoje", |ctx, id| {
            checkin::complete_manually(&ctx.app, id, ctx.today()).map(|_| ())
        });
    });
    let c = ctx.clone();
    state.on_skip_today(move || {
        act(&c, "pular o hábito hoje", |ctx, id| {
            checkin::skip_habit(&ctx.app, id, ctx.today()).map(|_| ())
        });
    });
    let c = ctx.clone();
    state.on_duplicate(move || {
        act(&c, "duplicar o hábito", |ctx, id| {
            habits::duplicate_habit(&ctx.app, id).map(|_| ())
        });
    });
    let c = ctx.clone();
    state.on_save_as_template(move || {
        let name = c
            .with_ui(|ui| ui.global::<MenuDoHabitoState>().get_name())
            .unwrap_or_default();
        act(&c, "salvar o hábito como template", |ctx, id| {
            habits::save_as_template(&ctx.app, id, name.as_str(), None).map(|_| ())
        });
    });
    let c = ctx.clone();
    state.on_pause(move || {
        act(&c, "pausar o hábito", |ctx, id| {
            habits::pause_habit(&ctx.app, id)
        });
    });
    let c = ctx.clone();
    state.on_resume(move || {
        act(&c, "retomar o hábito", |ctx, id| {
            habits::resume_habit(&ctx.app, id)
        });
    });
    let c = ctx.clone();
    state.on_archive(move || {
        act(&c, "arquivar o hábito", |ctx, id| {
            habits::archive_habit(&ctx.app, id)
        });
    });
    let c = ctx.clone();
    state.on_restore(move || {
        act(&c, "restaurar o hábito", |ctx, id| {
            habits::restore_habit(&ctx.app, id)
        });
    });
}

pub fn refresh(ctx: &UiCtx, id: HabitId) {
    let Some(ui) = ctx.ui.upgrade() else {
        return;
    };
    let state = ui.global::<MenuDoHabitoState>();
    state.set_habit_id(i32::try_from(id.0).unwrap_or(0));

    let detail = match habits::get_habit(&ctx.app, id) {
        Ok(detail) => detail,
        Err(error) => {
            // Hábito que sumiu (excluído por baixo do sheet): cabeçalho vazio, nada habilitado.
            if !matches!(error, AppError::NotFound { .. }) {
                report("carregar o hábito do sheet", &error);
            }
            state.set_name("".into());
            state.set_detail("".into());
            state.set_icon("".into());
            state.set_can_act_today(false);
            state.set_can_duplicate(false);
            state.set_can_pause(false);
            state.set_can_resume(false);
            state.set_can_archive(false);
            state.set_can_restore(false);
            return;
        }
    };
    let habit = &detail.habit;
    let actions = available_actions(habit.status);
    state.set_name(habit.name.as_str().into());
    state.set_detail(labels::menu_detail(habit).into());
    state.set_category(ui_category(habit.category));
    state.set_icon(habit.icon.as_str().into());
    // Concluir e Pular hoje só valem se o hábito é programado hoje (P17): pausado, arquivado,
    // fora do início ou do fim e dia fora da recorrência não são.
    state.set_can_act_today(is_scheduled(habit, &detail.periods, ctx.today()));
    state.set_can_duplicate(!is_singleton_kind(habit.kind));
    state.set_can_pause(actions.contains(&LifecycleAction::Pause));
    state.set_can_resume(actions.contains(&LifecycleAction::Resume));
    state.set_can_archive(actions.contains(&LifecycleAction::Archive));
    state.set_can_restore(actions.contains(&LifecycleAction::Restore));
}
