//! Hidratação. Spec: docs/telas/hidratacao.md. Sessão S3.
//!
//! PLACEHOLDER (onda 1.5): total fictício e blocos de adição rápida fixos em ml.

use slint::{ComponentHandle, ModelRc, VecModel};

use crate::ctx::UiCtx;
use crate::format;
use crate::{HidratacaoState, QuickAmount};

pub fn bind(ctx: &UiCtx) {
    let Some(ui) = ctx.ui.upgrade() else {
        return;
    };
    let state = ui.global::<HidratacaoState>();

    // TODO(S3): gravar em `water_entry` (ritmo-app usecases::water) e recarregar o total.
    state.on_add_water(|_ml| {});
    // TODO(S3): editar a meta (destino não definido em navegacao.md).
    state.on_edit_goal(|| {});
}

pub fn refresh(ctx: &UiCtx) {
    let Some(ui) = ctx.ui.upgrade() else {
        return;
    };
    let state = ui.global::<HidratacaoState>();
    state.set_total_label(
        format!(
            "{} / {} ml",
            format::thousands(1_750),
            format::thousands(3_000)
        )
        .into(),
    );
    state.set_amounts(ModelRc::new(VecModel::from(quick_amounts())));
}

fn amount(label: &str, ml: i32) -> QuickAmount {
    QuickAmount {
        label: label.into(),
        ml,
    }
}

/// Blocos de adição rápida (rótulo já formatado, ml canônico).
/// TODO(S3): rótulos na unidade escolhida (ml/oz).
fn quick_amounts() -> Vec<QuickAmount> {
    vec![
        amount("+100", 100),
        amount("+250", 250),
        amount("+500", 500),
        amount("+1 L", 1_000),
    ]
}
