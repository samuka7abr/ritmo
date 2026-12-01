//! Analytics. Spec: docs/telas/analytics.md. Sessão S4.
//!
//! PLACEHOLDER (onda 1.5): "Taxa por hábito" fictícia.

use slint::{ComponentHandle, ModelRc, VecModel};

use crate::ctx::UiCtx;
use crate::{AnalyticsRate, AnalyticsState, Category};

/// Sem callbacks próprios por enquanto (a linha abre o Detalhe direto pelo `Nav`).
pub fn bind(_ctx: &UiCtx) {}

pub fn refresh(ctx: &UiCtx) {
    let Some(ui) = ctx.ui.upgrade() else {
        return;
    };
    ui.global::<AnalyticsState>()
        .set_rates(ModelRc::new(VecModel::from(sample_rates())));
}

fn rate(id: i32, name: &str, rate: &str, category: Category) -> AnalyticsRate {
    AnalyticsRate {
        id,
        name: name.into(),
        rate: rate.into(),
        category,
    }
}

/// PLACEHOLDER: ids dos hábitos fictícios do Dashboard.
fn sample_rates() -> Vec<AnalyticsRate> {
    vec![
        rate(2, "Upper Body", "92%", Category::Workout),
        rate(3, "Hidratação", "81%", Category::Water),
        rate(5, "Leitura", "64%", Category::Reading),
    ]
}
