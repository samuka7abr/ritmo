//! Sheet Novo hábito (+). Spec: docs/telas/sheet-novo-habito.md.
//!
//! Os cartões de tipo comuns e `Usar template` navegam direto pelo `Nav`. Alimentação e
//! Hidratação (cartão ou Registro rápido) passam por aqui: com o hábito do tipo já cadastrado
//! abrem Nova refeição / Hidratação, sem ele o Formulário de criação pré-preenchido (decisão D4
//! e P-S1, `habit_form::new_habit_target`).

use ritmo_app::usecases::habit_form::{NewHabitTarget, new_habit_target};
use ritmo_domain::habit::HabitKind;
use slint::ComponentHandle;

use crate::SheetNovoHabitoState;
use crate::ctx::UiCtx;
use crate::nav::FormMode;

pub fn bind(ctx: &UiCtx) {
    let Some(ui) = ctx.ui.upgrade() else {
        return;
    };
    let state = ui.global::<SheetNovoHabitoState>();

    let c = ctx.clone();
    state.on_open_food(move || open_kind(&c, HabitKind::Food));
    let c = ctx.clone();
    state.on_open_water(move || open_kind(&c, HabitKind::Water));
}

/// Leva o toque em Alimentação ou Hidratação ao destino que o caso de uso decide. Se o banco
/// não responde, abre o formulário (o salvar mostra o erro).
fn open_kind(ctx: &UiCtx, kind: HabitKind) {
    let target = new_habit_target(&ctx.app, kind).unwrap_or(NewHabitTarget::Form(kind));
    ctx.navigate(|n| match target {
        NewHabitTarget::Form(kind) => n.open_form(FormMode::Create(kind.as_str().to_owned())),
        NewHabitTarget::MealSheet => n.open_meal_sheet(None),
        NewHabitTarget::Hydration => n.open_hydration(),
    });
}

/// Conteúdo estático: nada a preencher.
pub fn refresh(_ctx: &UiCtx) {}
