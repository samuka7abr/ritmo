//! Sheet Novo hábito (+). Spec: docs/telas/sheet-novo-habito.md. Sessão S2.
//!
//! PLACEHOLDER (onda 1.5): o Registro rápido vai direto ao sheet de refeição e à Hidratação.
//! TODO(S2): sem o hábito de Alimentação (ou de Hidratação) cadastrado, abrir o Formulário de
//! criação pré-preenchido com o tipo (decisão D4; água com meta de 3.000 ml).

use slint::ComponentHandle;

use crate::SheetNovoHabitoState;
use crate::ctx::UiCtx;
use crate::nav::Navigator;

pub fn bind(ctx: &UiCtx) {
    let Some(ui) = ctx.ui.upgrade() else {
        return;
    };
    let state = ui.global::<SheetNovoHabitoState>();

    let c = ctx.clone();
    state.on_quick_meal(move || c.navigate(|n| n.open_meal_sheet(None)));
    let c = ctx.clone();
    state.on_quick_water(move || c.navigate(Navigator::open_hydration));
}

/// Conteúdo estático: nada a preencher.
pub fn refresh(_ctx: &UiCtx) {}
