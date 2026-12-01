//! Contexto compartilhado pelas telas: a janela (referência fraca), o `Navigator` e o `App`
//! (casos de uso, relógio, plataforma).
//!
//! Arquivo COMPARTILHADO (docs/convencoes/telas-paralelas.md).

use std::cell::RefCell;
use std::rc::Rc;

use chrono::{NaiveDate, Timelike};
use ritmo_app::App;
use slint::{ComponentHandle, Weak};

use crate::AppWindow;
use crate::nav::{BackOutcome, Navigator};
use crate::screens;

/// Tudo que `screens::<tela>::{bind, refresh}` precisa. Barato de clonar (cada callback
/// guarda o seu clone).
///
/// Casos de uso: `ritmo_app::usecases::<área>::função(&ctx.app, ...)`.
#[derive(Clone)]
pub struct UiCtx {
    pub ui: Weak<AppWindow>,
    pub nav: Rc<RefCell<Navigator>>,
    pub app: Rc<App>,
}

impl UiCtx {
    pub fn new(ui: &AppWindow, app: Rc<App>) -> Self {
        UiCtx {
            ui: ui.as_weak(),
            nav: Rc::new(RefCell::new(Navigator::new())),
            app,
        }
    }

    /// Roda `f` com a janela, se ela ainda existir.
    pub fn with_ui<R>(&self, f: impl FnOnce(&AppWindow) -> R) -> Option<R> {
        self.ui.upgrade().map(|ui| f(&ui))
    }

    /// Hoje, no dia local do aparelho (relógio do `App`).
    pub fn today(&self) -> NaiveDate {
        self.app.today()
    }

    /// Hora local (0..=23), para a saudação.
    pub fn hour(&self) -> u32 {
        self.app.clock().now().hour()
    }

    /// O tema do sistema é escuro? (porta de plataforma).
    pub fn system_theme_is_dark(&self) -> bool {
        self.app.platform().system_theme_is_dark()
    }

    /// Muda a navegação e atualiza a UI: aplica `change` no `Navigator`, preenche o estado das
    /// camadas visíveis (`screens::refresh`) e só então escreve o `Nav` (a tela já aparece
    /// preenchida).
    pub fn navigate(&self, change: impl FnOnce(&mut Navigator)) {
        change(&mut self.nav.borrow_mut());
        self.refresh_visible();
        self.sync_nav();
    }

    /// Voltar (seta, tecla). Devolve o que foi feito; na raiz do Dashboard, `Exit` (nada muda).
    pub fn back(&self) -> BackOutcome {
        let outcome = self.nav.borrow_mut().back();
        if outcome != BackOutcome::Exit {
            self.refresh_visible();
            self.sync_nav();
        }
        outcome
    }

    /// Preenche o estado de todas as camadas visíveis (base, sheet, diálogo).
    pub fn refresh_visible(&self) {
        let routes = self.nav.borrow().visible_routes();
        for route in &routes {
            screens::refresh(self, route);
        }
    }

    /// Escreve o estado do `Navigator` no global `Nav`.
    pub fn sync_nav(&self) {
        if let Some(ui) = self.ui.upgrade() {
            self.nav.borrow().sync(&ui);
        }
    }
}
