//! Uma tela por módulo, cada uma com:
//!
//! - `pub fn bind(ctx: &UiCtx)`: liga os callbacks do `<Tela>State` (uma vez, na criação);
//! - `pub fn refresh(ctx: &UiCtx, ...)`: preenche o `<Tela>State` (a cada vez que a tela fica
//!   visível ou o app pede).
//!
//! Este arquivo é COMPARTILHADO e já despacha as 16 telas: as sessões da onda 2 não precisam
//! editá-lo (docs/convencoes/telas-paralelas.md). Mudar a assinatura de `refresh` de uma tela
//! é a única razão para mexer aqui.

use crate::ctx::UiCtx;
use crate::nav::{Dialog, Route, Sheet, StackScreen, Tab};

pub mod alimentacao;
pub mod analytics;
pub mod calendario;
pub mod configuracoes;
pub mod confirmar_exclusao;
pub mod dashboard;
pub mod detalhe_do_habito;
pub mod dia_completo;
pub mod formulario_de_habito;
pub mod habitos;
pub mod hidratacao;
pub mod menu_do_habito;
pub mod sheet_nova_refeicao;
pub mod sheet_novo_habito;
pub mod treino;
pub mod vazio;

/// Liga os callbacks de todas as telas.
pub fn bind_all(ctx: &UiCtx) {
    dashboard::bind(ctx);
    vazio::bind(ctx);
    calendario::bind(ctx);
    habitos::bind(ctx);
    analytics::bind(ctx);
    detalhe_do_habito::bind(ctx);
    configuracoes::bind(ctx);
    formulario_de_habito::bind(ctx);
    treino::bind(ctx);
    alimentacao::bind(ctx);
    hidratacao::bind(ctx);
    dia_completo::bind(ctx);
    sheet_novo_habito::bind(ctx);
    sheet_nova_refeicao::bind(ctx);
    menu_do_habito::bind(ctx);
    confirmar_exclusao::bind(ctx);
}

/// Preenche o estado da tela (ou sheet, ou diálogo) da camada `route`.
pub fn refresh(ctx: &UiCtx, route: &Route) {
    match route {
        // O Dashboard e o estado vazio compartilham a aba Início: quem aparece depende de
        // `DashboardState.empty`, então os dois ficam preenchidos.
        Route::Tab(Tab::Dashboard) => {
            dashboard::refresh(ctx);
            vazio::refresh(ctx);
        }
        Route::Tab(Tab::Calendar) => calendario::refresh(ctx),
        Route::Tab(Tab::Habits) => habitos::refresh(ctx),
        Route::Tab(Tab::Analytics) => analytics::refresh(ctx),

        Route::Screen(StackScreen::HabitDetail(id)) => detalhe_do_habito::refresh(ctx, *id),
        Route::Screen(StackScreen::Settings) => configuracoes::refresh(ctx),
        Route::Screen(StackScreen::Form(mode)) => formulario_de_habito::refresh(ctx, mode),
        Route::Screen(StackScreen::Workout(id)) => treino::refresh(ctx, *id),
        Route::Screen(StackScreen::Nutrition) => alimentacao::refresh(ctx),
        Route::Screen(StackScreen::Hydration) => hidratacao::refresh(ctx),
        Route::Screen(StackScreen::DayComplete) => dia_completo::refresh(ctx),

        Route::Sheet(Sheet::Create) => sheet_novo_habito::refresh(ctx),
        Route::Sheet(Sheet::Meal(meal)) => sheet_nova_refeicao::refresh(ctx, *meal),
        Route::Sheet(Sheet::HabitMenu(id)) => menu_do_habito::refresh(ctx, *id),

        Route::Dialog(Dialog::ConfirmDelete(id)) => confirmar_exclusao::refresh(ctx, *id),
    }
}
