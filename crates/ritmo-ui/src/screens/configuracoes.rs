//! Configurações. Spec: docs/telas/configuracoes.md. Sessão S4.
//!
//! PLACEHOLDER (onda 1.5): só a aparência. A escolha aplica o tema na hora (`theme::apply`),
//! sem persistir. TODO(S4): gravar/ler `setting.theme` e ligar o resto da tela.

use slint::ComponentHandle;

use crate::ConfiguracoesState;
use crate::ctx::UiCtx;
use crate::theme::{self, ThemePreference};

pub fn bind(ctx: &UiCtx) {
    let Some(ui) = ctx.ui.upgrade() else {
        return;
    };

    let c = ctx.clone();
    ui.global::<ConfiguracoesState>()
        .on_select_theme(move |index| {
            c.with_ui(|ui| {
                ui.global::<ConfiguracoesState>().set_theme_index(index);
                theme::apply(
                    ui,
                    ThemePreference::from_index(index),
                    c.system_theme_is_dark(),
                );
            });
        });
}

pub fn refresh(_ctx: &UiCtx) {
    // O índice do tema fica no próprio `ConfiguracoesState` até haver persistência.
}
