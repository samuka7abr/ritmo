//! Diálogo de exclusão de hábito. Spec: docs/telas/estados-especiais.md. Sessão S2.
//!
//! PLACEHOLDER (onda 1.5): título e texto genéricos. Excluir e Arquivar vão a Hábitos.

use ritmo_domain::ids::HabitId;
use slint::ComponentHandle;

use crate::ConfirmarExclusaoState;
use crate::ctx::UiCtx;
use crate::nav::Tab;

pub fn bind(ctx: &UiCtx) {
    let Some(ui) = ctx.ui.upgrade() else {
        return;
    };
    let state = ui.global::<ConfirmarExclusaoState>();

    // PROVISÓRIO: depois de excluir ou arquivar vai a Hábitos (.dc.html; navegacao.md
    // "Em aberto"). TODO(S2): chamar o caso de uso (ritmo-app usecases::habits) antes.
    let c = ctx.clone();
    state.on_confirm_delete(move || c.navigate(|n| n.select_tab(Tab::Habits)));
    let c = ctx.clone();
    state.on_archive(move || c.navigate(|n| n.select_tab(Tab::Habits)));
}

pub fn refresh(ctx: &UiCtx, id: HabitId) {
    let Some(ui) = ctx.ui.upgrade() else {
        return;
    };
    let state = ui.global::<ConfirmarExclusaoState>();
    state.set_habit_id(i32::try_from(id.0).unwrap_or(0));
    // TODO(S2): nome real do hábito e número de registros ("1 registro" / "N registros").
    state.set_title(format!("Excluir “Hábito {}”?", id.0).into());
    state.set_message(
        "O hábito e os registros do histórico serão apagados deste aparelho. Não é possível desfazer."
            .into(),
    );
}
