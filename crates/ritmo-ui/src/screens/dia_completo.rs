//! Dia completo. Spec: docs/telas/estados-especiais.md. Sessão S1.
//!
//! PLACEHOLDER (onda 1.5): textos fixos. Os botões navegam direto pelo `Nav`.

use slint::ComponentHandle;

use crate::DiaCompletoState;
use crate::ctx::UiCtx;
use crate::format;

/// Sem callbacks próprios por enquanto.
pub fn bind(_ctx: &UiCtx) {}

pub fn refresh(ctx: &UiCtx) {
    let Some(ui) = ctx.ui.upgrade() else {
        return;
    };
    let state = ui.global::<DiaCompletoState>();
    state.set_date_label(format::full_date_upper(ctx.today()).into());
    // TODO(S1): contagem real de hábitos do dia e sequência atual.
    state.set_message("Você concluiu todos os hábitos de hoje.".into());
    state.set_streak_label("Sequência em construção".into());
}
