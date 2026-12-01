//! Formulário de hábito (criar, editar, duplicar). Spec: docs/telas/formulario-de-habito.md.
//! Sessão S2.
//!
//! PLACEHOLDER (onda 1.5): título e resumo conforme o modo.

use slint::ComponentHandle;

use crate::FormularioDeHabitoState;
use crate::ctx::UiCtx;
use crate::nav::{FormMode, Tab};

pub fn bind(ctx: &UiCtx) {
    let Some(ui) = ctx.ui.upgrade() else {
        return;
    };

    // PROVISÓRIO: depois de salvar vai a Hábitos (.dc.html; navegacao.md).
    // TODO(S2): validar e gravar (ritmo-app usecases::habits) antes de navegar.
    let c = ctx.clone();
    ui.global::<FormularioDeHabitoState>()
        .on_save(move || c.navigate(|n| n.select_tab(Tab::Habits)));
}

pub fn refresh(ctx: &UiCtx, mode: &FormMode) {
    let Some(ui) = ctx.ui.upgrade() else {
        return;
    };
    let (title, detail) = match mode {
        FormMode::Create(kind) => ("Novo hábito".to_owned(), format!("Tipo: {kind}")),
        FormMode::Edit(id) => ("Editar hábito".to_owned(), format!("Hábito {}", id.0)),
        FormMode::Duplicate(id) => (
            "Duplicar hábito".to_owned(),
            format!("Cópia do hábito {}", id.0),
        ),
        FormMode::Template(Some(id)) => (
            "Novo hábito".to_owned(),
            format!("A partir do template {}", id.0),
        ),
        FormMode::Template(None) => ("Novo template".to_owned(), String::new()),
    };
    let state = ui.global::<FormularioDeHabitoState>();
    state.set_title(title.into());
    state.set_detail(detail.into());
}
