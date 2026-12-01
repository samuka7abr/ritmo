//! Detalhe do hábito. Spec: docs/telas/detalhe-do-habito.md. Sessão S2.
//!
//! PLACEHOLDER (onda 1.5): nome e subtítulo genéricos a partir do id.

use ritmo_domain::ids::HabitId;
use slint::ComponentHandle;

use crate::ctx::UiCtx;
use crate::nav::Tab;
use crate::{Category, DetalheDoHabitoState};

pub fn bind(ctx: &UiCtx) {
    let Some(ui) = ctx.ui.upgrade() else {
        return;
    };
    let state = ui.global::<DetalheDoHabitoState>();

    // PROVISÓRIO: Pausar e Arquivar levam a Hábitos (.dc.html; navegacao.md).
    // TODO(S2): chamar o caso de uso (ritmo-app usecases::habits) antes de navegar.
    let c = ctx.clone();
    state.on_pause(move || c.navigate(|n| n.select_tab(Tab::Habits)));
    let c = ctx.clone();
    state.on_archive(move || c.navigate(|n| n.select_tab(Tab::Habits)));
}

pub fn refresh(ctx: &UiCtx, id: HabitId) {
    let Some(ui) = ctx.ui.upgrade() else {
        return;
    };
    let state = ui.global::<DetalheDoHabitoState>();
    state.set_habit_id(i32::try_from(id.0).unwrap_or(0));
    state.set_name(format!("Hábito {}", id.0).into());
    state.set_subtitle("Detalhe em construção".into());
    state.set_category(Category::Generic);
}
