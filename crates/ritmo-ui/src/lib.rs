//! Apoio à UI Slint: janela do app, navegação, formatação e, por tela, a ligação entre o
//! estado do `.slint` e os casos de uso.
//!
//! - `ui/app.slint` (compilado por `build.rs`) é a janela; `slint::include_modules!()` gera
//!   `AppWindow`, o global `Nav`, o `Theme` e um `<Tela>State` por tela na raiz deste crate.
//! - [`nav`]: `Navigator` (pilha, voltar) e a ligação com o global `Nav`.
//! - [`screens`]: um módulo por tela com `bind(ctx)` e `refresh(ctx, ...)`.
//! - [`ctx`], [`format`], [`theme`]: compartilhados.
//!
//! Quem monta o app (crate `ritmo`) chama [`Ui::new`] e [`Ui::run`], ou [`run`].
//! Divisão por tela em `docs/convencoes/telas-paralelas.md`.

slint::include_modules!();

pub mod ctx;
pub mod format;
pub mod nav;
pub mod screens;
pub mod theme;

use std::rc::Rc;

use ritmo_app::App;
use ritmo_app::usecases::settings::{self, HomeScreen};
use slint::ComponentHandle;

pub use ctx::UiCtx;
pub use nav::Navigator;
pub use theme::ThemePreference;

/// A janela do app já ligada ao `Navigator` e às telas.
pub struct Ui {
    window: AppWindow,
    ctx: UiCtx,
}

impl Ui {
    /// Cria a janela, liga a navegação e as telas, aplica o tema inicial e preenche a tela
    /// visível.
    pub fn new(app: Rc<App>) -> Result<Self, slint::PlatformError> {
        let window = AppWindow::new()?;
        let ctx = UiCtx::new(&window, app);

        nav::bind(&ctx);
        screens::bind_all(&ctx);

        // Tema salvo em `setting.theme` (`system` segue o do sistema).
        screens::configuracoes::apply_saved_theme(&ctx);

        // Aba inicial salva em `home.screen` (Configurações › Tela inicial).
        match settings::load_settings(&ctx.app) {
            Ok(saved) => ctx.nav.borrow_mut().select_tab(home_tab(saved.home())),
            Err(error) => eprintln!("ritmo: tela inicial: {error}"),
        }

        ctx.refresh_visible();
        ctx.sync_nav();
        Ok(Ui { window, ctx })
    }

    pub fn window(&self) -> &AppWindow {
        &self.window
    }

    pub fn ctx(&self) -> &UiCtx {
        &self.ctx
    }

    /// Mostra a janela e roda o loop de eventos até fechar.
    pub fn run(self) -> Result<(), slint::PlatformError> {
        self.window.run()
    }
}

fn home_tab(home: HomeScreen) -> nav::Tab {
    match home {
        HomeScreen::Dashboard => nav::Tab::Dashboard,
        HomeScreen::Calendar => nav::Tab::Calendar,
        HomeScreen::Habits => nav::Tab::Habits,
        HomeScreen::Analytics => nav::Tab::Analytics,
    }
}

/// Atalho: cria a [`Ui`] sobre o `app` e roda.
pub fn run(app: Rc<App>) -> Result<(), slint::PlatformError> {
    Ui::new(app)?.run()
}
