//! Sheet Ações do hábito (⋮). Spec: docs/telas/estados-especiais.md. Sessão S2.
//!
//! PLACEHOLDER (onda 1.5): cabeçalho genérico a partir do id; as ações só navegam.

use ritmo_domain::ids::HabitId;
use slint::ComponentHandle;

use crate::ctx::UiCtx;
use crate::nav::{Navigator, Tab};
use crate::{Category, MenuDoHabitoState};

pub fn bind(ctx: &UiCtx) {
    let Some(ui) = ctx.ui.upgrade() else {
        return;
    };
    let state = ui.global::<MenuDoHabitoState>();

    // Toda ação fecha o sheet. TODO(S2): chamar os casos de uso (ritmo-app usecases::habits).
    let c = ctx.clone();
    state.on_complete_today(move || c.navigate(Navigator::close_sheet));
    let c = ctx.clone();
    state.on_skip_today(move || c.navigate(Navigator::close_sheet));

    // PROVISÓRIO: Salvar como template, Pausar e Arquivar levam a Hábitos (.dc.html).
    let c = ctx.clone();
    state.on_save_as_template(move || c.navigate(|n| n.select_tab(Tab::Habits)));
    let c = ctx.clone();
    state.on_pause(move || c.navigate(|n| n.select_tab(Tab::Habits)));
    let c = ctx.clone();
    state.on_archive(move || c.navigate(|n| n.select_tab(Tab::Habits)));
}

pub fn refresh(ctx: &UiCtx, id: HabitId) {
    let Some(ui) = ctx.ui.upgrade() else {
        return;
    };
    let state = ui.global::<MenuDoHabitoState>();
    state.set_habit_id(i32::try_from(id.0).unwrap_or(0));
    state.set_name(format!("Hábito {}", id.0).into());
    state.set_detail("Quantidade · diário".into());
    state.set_category(Category::Generic);
}
