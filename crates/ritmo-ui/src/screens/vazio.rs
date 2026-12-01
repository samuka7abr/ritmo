//! Estado vazio (primeiro uso): variante do Dashboard sem hábitos.
//! Spec: docs/telas/estados-especiais.md. Sessão S1.
//!
//! PLACEHOLDER (onda 1.5): templates sugeridos fixos.

use slint::{ComponentHandle, ModelRc, VecModel};

use crate::ctx::UiCtx;
use crate::format;
use crate::{DashboardState, VazioState, VazioTemplate};

pub fn bind(ctx: &UiCtx) {
    let Some(ui) = ctx.ui.upgrade() else {
        return;
    };

    // Debug: volta ao Dashboard com hábitos de exemplo.
    let weak = ctx.ui.clone();
    ui.global::<VazioState>().on_preview_with_habits(move || {
        if let Some(ui) = weak.upgrade() {
            ui.global::<DashboardState>().set_empty(false);
        }
    });
}

pub fn refresh(ctx: &UiCtx) {
    let Some(ui) = ctx.ui.upgrade() else {
        return;
    };
    let state = ui.global::<VazioState>();
    state.set_date_label(format::full_date(ctx.today()).into());
    state.set_templates(ModelRc::new(VecModel::from(sample_templates())));
}

fn template(id: i32, name: &str, description: &str) -> VazioTemplate {
    VazioTemplate {
        id,
        name: name.into(),
        description: description.into(),
    }
}

/// PLACEHOLDER: os três templates do design (EmptyState.dc.html). TODO(S1): templates
/// embutidos (`template.builtin = 1`).
fn sample_templates() -> Vec<VazioTemplate> {
    vec![
        template(1, "Rotina matinal", "Água ao acordar, meditação e leitura"),
        template(2, "Treino ABC", "3 treinos com exercícios como subtarefas"),
        template(3, "Beber 3 L de água", "Lembretes a cada 2 horas"),
    ]
}
