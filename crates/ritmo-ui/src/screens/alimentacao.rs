//! Alimentação. Spec: docs/telas/alimentacao.md. Sessão S3.
//!
//! PLACEHOLDER (onda 1.5): refeições fictícias.

use ritmo_domain::ids::HabitId;
use slint::{ComponentHandle, ModelRc, VecModel};

use crate::ctx::UiCtx;
use crate::format;
use crate::nav::FormMode;
use crate::{AlimentacaoMeal, AlimentacaoState};

/// Id do hábito de Alimentação do Dashboard fictício.
/// TODO(S3): buscar o hábito `kind = food` (um só, decisão D4).
const PLACEHOLDER_FOOD_HABIT: HabitId = HabitId(4);

pub fn bind(ctx: &UiCtx) {
    let Some(ui) = ctx.ui.upgrade() else {
        return;
    };

    // PROVISÓRIO: "Editar metas" abre o Formulário (.dc.html; navegacao.md "Em aberto").
    let c = ctx.clone();
    ui.global::<AlimentacaoState>().on_edit_goals(move || {
        c.navigate(|n| n.open_form(FormMode::Edit(PLACEHOLDER_FOOD_HABIT)));
    });
}

pub fn refresh(ctx: &UiCtx) {
    let Some(ui) = ctx.ui.upgrade() else {
        return;
    };
    let state = ui.global::<AlimentacaoState>();
    state.set_date_label(format!("Hoje, {}", format::short_date(ctx.today())).into());
    state.set_meals(ModelRc::new(VecModel::from(sample_meals())));
}

fn meal(id: i32, name: &str, summary: &str) -> AlimentacaoMeal {
    AlimentacaoMeal {
        id,
        name: name.into(),
        summary: summary.into(),
    }
}

/// PLACEHOLDER: refeições de exemplo (Nutrition.dc.html).
fn sample_meals() -> Vec<AlimentacaoMeal> {
    vec![
        meal(1, "Café da manhã", "420 kcal"),
        meal(2, "Almoço", "710 kcal"),
        meal(3, "Lanche", "350 kcal"),
    ]
}
