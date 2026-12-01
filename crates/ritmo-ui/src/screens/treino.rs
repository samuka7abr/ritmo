//! Treino (subtarefas). Spec: docs/telas/treino.md. Sessão S3.
//!
//! PLACEHOLDER (onda 1.5): nome genérico a partir do id.

use ritmo_domain::ids::HabitId;
use slint::ComponentHandle;

use crate::TreinoState;
use crate::ctx::UiCtx;

/// Sem callbacks próprios por enquanto (⋮ abre o sheet de ações direto pelo `Nav`).
pub fn bind(_ctx: &UiCtx) {}

pub fn refresh(ctx: &UiCtx, id: HabitId) {
    let Some(ui) = ctx.ui.upgrade() else {
        return;
    };
    let state = ui.global::<TreinoState>();
    state.set_habit_id(i32::try_from(id.0).unwrap_or(0));
    state.set_name(format!("Treino (hábito {})", id.0).into());
    state.set_subtitle("Subtarefas em construção".into());
}
