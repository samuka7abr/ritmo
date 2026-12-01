//! Calendário (Dia, Semana, Mês). Spec: docs/telas/calendario.md. Sessão S4.
//!
//! PLACEHOLDER (onda 1.5): só o dia em foco e a troca de visão.

use slint::ComponentHandle;

use crate::CalendarioState;
use crate::ctx::UiCtx;
use crate::format;

/// Posições do segmentado de visão.
const VIEW_DAY: i32 = 0;

pub fn bind(ctx: &UiCtx) {
    let Some(ui) = ctx.ui.upgrade() else {
        return;
    };

    let weak = ctx.ui.clone();
    ui.global::<CalendarioState>().on_select_view(move |view| {
        if let Some(ui) = weak.upgrade() {
            ui.global::<CalendarioState>().set_view(view);
        }
    });
}

pub fn refresh(ctx: &UiCtx) {
    let Some(ui) = ctx.ui.upgrade() else {
        return;
    };
    let state = ui.global::<CalendarioState>();
    // Aberto com um dia em foco (faixa de 7 dias, "Ver resumo do dia"): visão Dia nesse dia.
    let focus = ctx.nav.borrow().calendar_day();
    if focus.is_some() {
        state.set_view(VIEW_DAY);
    }
    let day = focus.unwrap_or_else(|| ctx.today());
    state.set_selected_label(format::full_date(day).into());
}
