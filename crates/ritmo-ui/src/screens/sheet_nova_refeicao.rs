//! Sheet Nova refeição (criar ou editar). Spec: docs/telas/sheet-nova-refeicao.md. Sessão S3.
//!
//! PLACEHOLDER (onda 1.5): título conforme o modo; Adicionar só fecha o sheet.

use ritmo_domain::ids::MealId;
use slint::ComponentHandle;

use crate::SheetNovaRefeicaoState;
use crate::ctx::UiCtx;
use crate::nav::Navigator;

pub fn bind(ctx: &UiCtx) {
    let Some(ui) = ctx.ui.upgrade() else {
        return;
    };

    // PROVISÓRIO: depois de salvar o sheet fecha e o usuário fica onde estava
    // (navegacao.md "Em aberto"). TODO(S3): gravar a refeição (ritmo-app usecases::nutrition).
    let c = ctx.clone();
    ui.global::<SheetNovaRefeicaoState>()
        .on_save(move || c.navigate(Navigator::close_sheet));
}

pub fn refresh(ctx: &UiCtx, meal: Option<MealId>) {
    let Some(ui) = ctx.ui.upgrade() else {
        return;
    };
    let state = ui.global::<SheetNovaRefeicaoState>();
    state.set_meal_id(meal.map_or(0, |id| i32::try_from(id.0).unwrap_or(0)));
    state.set_title(
        if meal.is_some() {
            "Editar refeição"
        } else {
            "Nova refeição"
        }
        .into(),
    );
}
