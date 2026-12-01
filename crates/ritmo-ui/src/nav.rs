//! Navegação: a pilha de verdade (aba atual, telas empilhadas, sheet e diálogo), as regras de
//! voltar de docs/telas/navegacao.md e a ligação com o global `Nav` do Slint.
//!
//! A lógica (`Navigator`) é pura: não conhece o Slint e é coberta por testes unitários. A
//! parte que fala com a UI é só [`Navigator::sync`] (escreve o `Nav`) e [`bind`] (liga os
//! callbacks de intenção do `Nav` ao `Navigator`).
//!
//! Arquivo COMPARTILHADO (docs/convencoes/telas-paralelas.md).
//!
//! PROVISÓRIO (onda 1.5), conforme as pendências de navegacao.md:
//! - voltar na raiz do Dashboard devolve [`BackOutcome::Exit`] ("sair"): o callback
//!   `Nav.back()` devolve `false`, o `app.slint` rejeita a tecla e o backend Android do Slint
//!   encerra a Activity (no desktop não acontece nada);
//! - voltar na raiz de uma aba que não é o Dashboard vai ao Dashboard;
//! - sheet que leva a outra tela fecha e a tela entra na pilha sobre a aba de origem, então
//!   voltar cai na aba de origem do (+);
//! - toque no scrim fecha sheet e diálogo (`Nav.close-sheet` / `Nav.close-dialog`).

use chrono::NaiveDate;
use ritmo_domain::ids::{HabitId, MealId, TemplateId};

use crate::ctx::UiCtx;
use crate::{
    AppWindow, Dialog as UiDialog, Nav, Screen as UiScreen, Sheet as UiSheet, Tab as UiTab,
};
use slint::ComponentHandle;

/// As quatro abas da barra inferior.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Tab {
    #[default]
    Dashboard,
    Calendar,
    Habits,
    Analytics,
}

/// Como o Formulário de hábito foi aberto.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FormMode {
    /// Criar, pré-preenchido com o tipo (`generic`, `workout`, `food`, `water`, `reading`,
    /// `study`, `sleep`).
    Create(String),
    /// Editar o hábito.
    Edit(HabitId),
    /// PROVISÓRIO: duplicar abre o Formulário (como no .dc.html; "Em aberto").
    Duplicate(HabitId),
    /// PROVISÓRIO: a partir de um template (`None` = novo template). "Em aberto".
    Template(Option<TemplateId>),
}

/// Telas empilhadas (sem barra inferior). "Dia completo" é tela cheia e entra aqui também.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StackScreen {
    HabitDetail(HabitId),
    Settings,
    Form(FormMode),
    Workout(HabitId),
    Nutrition,
    Hydration,
    DayComplete,
}

/// Sheets (painel por cima da tela, com scrim). Só um por vez.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Sheet {
    /// Novo hábito (+).
    Create,
    /// Nova refeição (`None`) ou edição de uma refeição.
    Meal(Option<MealId>),
    /// Ações do hábito (⋮).
    HabitMenu(HabitId),
}

/// Diálogos centrais (com scrim). Só um por vez.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Dialog {
    ConfirmDelete(HabitId),
}

/// Uma camada visível, para o despacho de `screens::refresh`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Route {
    Tab(Tab),
    Screen(StackScreen),
    Sheet(Sheet),
    Dialog(Dialog),
}

/// O que um `back()` fez.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BackOutcome {
    ClosedSheet,
    ClosedDialog,
    PoppedScreen,
    /// Estava na raiz de uma aba que não é o Dashboard e foi para o Dashboard.
    WentToDashboard,
    /// Raiz do Dashboard, nada aberto: quem chamou decide (PROVISÓRIO: "sair").
    Exit,
}

/// Aba atual, pilha de telas, sheet e diálogo.
#[derive(Debug, Clone, Default)]
pub struct Navigator {
    tab: Tab,
    stack: Vec<StackScreen>,
    sheet: Option<Sheet>,
    dialog: Option<Dialog>,
    calendar_day: Option<NaiveDate>,
}

impl Navigator {
    /// Começa no Dashboard, sem nada aberto.
    pub fn new() -> Self {
        Self::default()
    }

    // ---------- Leitura ----------

    pub fn tab(&self) -> Tab {
        self.tab
    }

    /// Telas empilhadas, da base para o topo.
    pub fn stack(&self) -> &[StackScreen] {
        &self.stack
    }

    /// Topo da pilha; `None` = a aba está visível.
    pub fn top(&self) -> Option<&StackScreen> {
        self.stack.last()
    }

    pub fn sheet(&self) -> Option<&Sheet> {
        self.sheet.as_ref()
    }

    pub fn dialog(&self) -> Option<&Dialog> {
        self.dialog.as_ref()
    }

    /// Dia em foco do Calendário, quando ele foi aberto por `open_calendar_day`. Vale até a
    /// próxima troca de aba. A visão do Calendário nesse caso é Dia (`calendario.rs` decide).
    pub fn calendar_day(&self) -> Option<NaiveDate> {
        self.calendar_day
    }

    /// Camada de baixo: a tela empilhada do topo ou, sem pilha, a aba.
    pub fn base_route(&self) -> Route {
        match self.top() {
            Some(screen) => Route::Screen(screen.clone()),
            None => Route::Tab(self.tab),
        }
    }

    /// Camadas visíveis, de baixo para cima: base, sheet, diálogo.
    pub fn visible_routes(&self) -> Vec<Route> {
        let mut routes = vec![self.base_route()];
        if let Some(sheet) = &self.sheet {
            routes.push(Route::Sheet(sheet.clone()));
        }
        if let Some(dialog) = &self.dialog {
            routes.push(Route::Dialog(dialog.clone()));
        }
        routes
    }

    // ---------- Abas ----------

    /// Troca de aba: limpa a pilha, o sheet, o diálogo e o foco do Calendário.
    pub fn select_tab(&mut self, tab: Tab) {
        self.tab = tab;
        self.stack.clear();
        self.sheet = None;
        self.dialog = None;
        self.calendar_day = None;
    }

    /// Calendário com um dia em foco (faixa de 7 dias do Dashboard, "Ver resumo do dia").
    pub fn open_calendar_day(&mut self, day: NaiveDate) {
        self.select_tab(Tab::Calendar);
        self.calendar_day = Some(day);
    }

    // ---------- Telas empilhadas ----------

    /// Empilha uma tela. Fecha sheet e diálogo (a ação que levou à tela os encerra). Se a
    /// tela já é o topo, não empilha de novo (ex.: "Ver histórico" no Detalhe do mesmo hábito).
    pub fn push(&mut self, screen: StackScreen) {
        self.sheet = None;
        self.dialog = None;
        if self.stack.last() != Some(&screen) {
            self.stack.push(screen);
        }
    }

    pub fn open_settings(&mut self) {
        self.push(StackScreen::Settings);
    }

    pub fn open_habit(&mut self, id: HabitId) {
        self.push(StackScreen::HabitDetail(id));
    }

    pub fn open_workout(&mut self, id: HabitId) {
        self.push(StackScreen::Workout(id));
    }

    pub fn open_nutrition(&mut self) {
        self.push(StackScreen::Nutrition);
    }

    pub fn open_hydration(&mut self) {
        self.push(StackScreen::Hydration);
    }

    pub fn open_form(&mut self, mode: FormMode) {
        self.push(StackScreen::Form(mode));
    }

    /// "Dia completo". Quem decide quando abrir (uma vez por dia, só para hoje) é o chamador.
    /// PROVISÓRIO: sem restrição de origem; "Em aberto" se vale fora do Dashboard.
    pub fn show_day_complete(&mut self) {
        self.push(StackScreen::DayComplete);
    }

    // ---------- Sheet e diálogo ----------

    /// Abre um sheet no lugar do atual (se houver). Um diálogo aberto é descartado.
    pub fn open_sheet(&mut self, sheet: Sheet) {
        self.dialog = None;
        self.sheet = Some(sheet);
    }

    pub fn open_create_sheet(&mut self) {
        self.open_sheet(Sheet::Create);
    }

    pub fn open_meal_sheet(&mut self, meal: Option<MealId>) {
        self.open_sheet(Sheet::Meal(meal));
    }

    pub fn open_habit_menu(&mut self, id: HabitId) {
        self.open_sheet(Sheet::HabitMenu(id));
    }

    pub fn close_sheet(&mut self) {
        self.sheet = None;
    }

    /// Abre o diálogo. O sheet aberto fecha (Ações do hábito › Excluir).
    pub fn open_dialog(&mut self, dialog: Dialog) {
        self.sheet = None;
        self.dialog = Some(dialog);
    }

    pub fn confirm_delete(&mut self, id: HabitId) {
        self.open_dialog(Dialog::ConfirmDelete(id));
    }

    pub fn close_dialog(&mut self) {
        self.dialog = None;
    }

    /// Depois de excluir ou arquivar o hábito pelo diálogo (PROVISÓRIO sessão C, P20): fecha
    /// sheet e diálogo e tira da pilha as telas desse hábito (Detalhe, Treino). Sobra a
    /// aba ou a tela de onde o Detalhe foi aberto: Hábitos, se o fluxo começou lá.
    pub fn leave_habit(&mut self, id: HabitId) {
        self.sheet = None;
        self.dialog = None;
        self.stack.retain(|screen| {
            !matches!(screen, StackScreen::HabitDetail(habit) | StackScreen::Workout(habit) if *habit == id)
        });
    }

    // ---------- Voltar ----------

    /// Voltar (seta, tecla ou gesto): fecha, nesta ordem, sheet, diálogo, tela empilhada.
    /// Sem nada aberto, numa aba que não é o Dashboard, vai ao Dashboard. Na raiz do
    /// Dashboard devolve [`BackOutcome::Exit`] (PROVISÓRIO).
    pub fn back(&mut self) -> BackOutcome {
        if self.sheet.take().is_some() {
            return BackOutcome::ClosedSheet;
        }
        if self.dialog.take().is_some() {
            return BackOutcome::ClosedDialog;
        }
        if self.stack.pop().is_some() {
            return BackOutcome::PoppedScreen;
        }
        if self.tab != Tab::Dashboard {
            self.select_tab(Tab::Dashboard);
            return BackOutcome::WentToDashboard;
        }
        BackOutcome::Exit
    }

    // ---------- Slint ----------

    /// Escreve o estado no global `Nav`.
    pub fn sync(&self, ui: &AppWindow) {
        let nav = ui.global::<Nav>();
        nav.set_tab(self.tab.into());
        nav.set_screen(self.top().map_or(UiScreen::None, UiScreen::from));
        nav.set_sheet(self.sheet.as_ref().map_or(UiSheet::None, UiSheet::from));
        nav.set_dialog(self.dialog.as_ref().map_or(UiDialog::None, UiDialog::from));
    }
}

impl From<Tab> for UiTab {
    fn from(tab: Tab) -> Self {
        match tab {
            Tab::Dashboard => UiTab::Dashboard,
            Tab::Calendar => UiTab::Calendar,
            Tab::Habits => UiTab::Habits,
            Tab::Analytics => UiTab::Analytics,
        }
    }
}

impl From<UiTab> for Tab {
    fn from(tab: UiTab) -> Self {
        match tab {
            UiTab::Dashboard => Tab::Dashboard,
            UiTab::Calendar => Tab::Calendar,
            UiTab::Habits => Tab::Habits,
            UiTab::Analytics => Tab::Analytics,
        }
    }
}

impl From<&StackScreen> for UiScreen {
    fn from(screen: &StackScreen) -> Self {
        match screen {
            StackScreen::HabitDetail(_) => UiScreen::HabitDetail,
            StackScreen::Settings => UiScreen::Settings,
            StackScreen::Form(_) => UiScreen::HabitForm,
            StackScreen::Workout(_) => UiScreen::Workout,
            StackScreen::Nutrition => UiScreen::Nutrition,
            StackScreen::Hydration => UiScreen::Hydration,
            StackScreen::DayComplete => UiScreen::DayComplete,
        }
    }
}

impl From<&Sheet> for UiSheet {
    fn from(sheet: &Sheet) -> Self {
        match sheet {
            Sheet::Create => UiSheet::Create,
            Sheet::Meal(_) => UiSheet::Meal,
            Sheet::HabitMenu(_) => UiSheet::HabitMenu,
        }
    }
}

impl From<&Dialog> for UiDialog {
    fn from(dialog: &Dialog) -> Self {
        match dialog {
            Dialog::ConfirmDelete(_) => UiDialog::ConfirmDelete,
        }
    }
}

/// `Id` do Slint (`int`) para o id do domínio.
fn habit_id(id: i32) -> HabitId {
    HabitId(i64::from(id))
}

/// Id de refeição do Slint; 0 = nova.
fn meal_id(id: i32) -> Option<MealId> {
    (id != 0).then(|| MealId(i64::from(id)))
}

/// Id de template do Slint; 0 = novo template.
fn template_id(id: i32) -> Option<TemplateId> {
    (id != 0).then(|| TemplateId(i64::from(id)))
}

/// Liga os callbacks de intenção do `Nav` ao `Navigator` (via `UiCtx::navigate`).
pub fn bind(ctx: &UiCtx) {
    let Some(ui) = ctx.ui.upgrade() else {
        return;
    };
    let nav = ui.global::<Nav>();

    let c = ctx.clone();
    nav.on_select_tab(move |tab| c.navigate(|n| n.select_tab(tab.into())));
    let c = ctx.clone();
    nav.on_open_settings(move || c.navigate(Navigator::open_settings));
    let c = ctx.clone();
    nav.on_open_habit(move |id| c.navigate(|n| n.open_habit(habit_id(id))));
    let c = ctx.clone();
    nav.on_open_workout(move |id| c.navigate(|n| n.open_workout(habit_id(id))));
    let c = ctx.clone();
    nav.on_open_nutrition(move || c.navigate(Navigator::open_nutrition));
    let c = ctx.clone();
    nav.on_open_hydration(move || c.navigate(Navigator::open_hydration));
    let c = ctx.clone();
    nav.on_open_form_create(move |kind| {
        c.navigate(|n| n.open_form(FormMode::Create(kind.to_string())));
    });
    let c = ctx.clone();
    nav.on_open_form_edit(move |id| c.navigate(|n| n.open_form(FormMode::Edit(habit_id(id)))));
    let c = ctx.clone();
    nav.on_open_form_duplicate(move |id| {
        c.navigate(|n| n.open_form(FormMode::Duplicate(habit_id(id))));
    });
    let c = ctx.clone();
    nav.on_open_form_template(move |id| {
        c.navigate(|n| n.open_form(FormMode::Template(template_id(id))));
    });
    let c = ctx.clone();
    nav.on_open_create_sheet(move || c.navigate(Navigator::open_create_sheet));
    let c = ctx.clone();
    nav.on_open_meal_sheet(move |id| c.navigate(|n| n.open_meal_sheet(meal_id(id))));
    let c = ctx.clone();
    nav.on_open_habit_menu(move |id| c.navigate(|n| n.open_habit_menu(habit_id(id))));
    let c = ctx.clone();
    nav.on_confirm_delete(move |id| c.navigate(|n| n.confirm_delete(habit_id(id))));
    let c = ctx.clone();
    nav.on_show_day_complete(move || c.navigate(Navigator::show_day_complete));
    let c = ctx.clone();
    nav.on_open_calendar_day(move |iso| {
        // Vazio ou ilegível = hoje.
        let day = NaiveDate::parse_from_str(iso.as_str(), "%Y-%m-%d").unwrap_or_else(|_| c.today());
        c.navigate(|n| n.open_calendar_day(day));
    });
    let c = ctx.clone();
    nav.on_close_sheet(move || c.navigate(Navigator::close_sheet));
    let c = ctx.clone();
    nav.on_close_dialog(move || c.navigate(Navigator::close_dialog));
    let c = ctx.clone();
    // `false` na raiz do Dashboard: a tecla é rejeitada (ver `app.slint`).
    nav.on_back(move || c.back() != BackOutcome::Exit);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn id(n: i64) -> HabitId {
        HabitId(n)
    }

    // ---------- Exemplos da seção "Pilha de voltar" de navegacao.md ----------

    #[test]
    fn detail_with_delete_dialog_back_closes_dialog_then_leaves_detail() {
        let mut nav = Navigator::new();
        nav.select_tab(Tab::Habits);
        nav.open_habit(id(1));
        nav.confirm_delete(id(1));

        assert_eq!(nav.back(), BackOutcome::ClosedDialog);
        assert_eq!(nav.dialog(), None);
        assert_eq!(nav.top(), Some(&StackScreen::HabitDetail(id(1))));

        assert_eq!(nav.back(), BackOutcome::PoppedScreen);
        assert_eq!(nav.top(), None);
        assert_eq!(nav.tab(), Tab::Habits);
    }

    #[test]
    fn habits_with_menu_sheet_back_closes_sheet_and_stays_in_habits() {
        let mut nav = Navigator::new();
        nav.select_tab(Tab::Habits);
        nav.open_habit_menu(id(3));

        assert_eq!(nav.back(), BackOutcome::ClosedSheet);
        assert_eq!(nav.sheet(), None);
        assert_eq!(nav.tab(), Tab::Habits);
        assert_eq!(nav.top(), None);
    }

    #[test]
    fn nutrition_with_meal_sheet_back_closes_sheet_and_stays_in_nutrition() {
        let mut nav = Navigator::new();
        nav.open_nutrition();
        nav.open_meal_sheet(None);

        assert_eq!(nav.back(), BackOutcome::ClosedSheet);
        assert_eq!(nav.top(), Some(&StackScreen::Nutrition));
        assert_eq!(nav.sheet(), None);
    }

    // ---------- Regras gerais ----------

    #[test]
    fn starts_on_the_dashboard_with_nothing_open() {
        let nav = Navigator::new();
        assert_eq!(nav.tab(), Tab::Dashboard);
        assert!(nav.stack().is_empty());
        assert_eq!(nav.sheet(), None);
        assert_eq!(nav.dialog(), None);
        assert_eq!(nav.base_route(), Route::Tab(Tab::Dashboard));
        assert_eq!(nav.visible_routes(), vec![Route::Tab(Tab::Dashboard)]);
    }

    #[test]
    fn back_returns_to_where_the_user_came_from() {
        // Dashboard › Treino › Ações › Ver histórico (Detalhe) › voltar cai no Treino.
        let mut nav = Navigator::new();
        nav.open_workout(id(2));
        nav.open_habit_menu(id(2));
        nav.open_habit(id(5));
        assert_eq!(nav.sheet(), None, "ir a outra tela fecha o sheet");
        assert_eq!(nav.back(), BackOutcome::PoppedScreen);
        assert_eq!(nav.top(), Some(&StackScreen::Workout(id(2))));
        assert_eq!(nav.back(), BackOutcome::PoppedScreen);
        assert_eq!(nav.top(), None);
        assert_eq!(nav.tab(), Tab::Dashboard);
    }

    #[test]
    fn back_order_is_sheet_then_dialog_then_screen() {
        // Estado forçado: os três abertos ao mesmo tempo (a UI não deixa, o Navigator tolera).
        let mut nav = Navigator::new();
        nav.open_habit(id(1));
        nav.sheet = Some(Sheet::Create);
        nav.dialog = Some(Dialog::ConfirmDelete(id(1)));

        assert_eq!(nav.back(), BackOutcome::ClosedSheet);
        assert_eq!(nav.back(), BackOutcome::ClosedDialog);
        assert_eq!(nav.back(), BackOutcome::PoppedScreen);
        assert_eq!(nav.back(), BackOutcome::Exit);
    }

    #[test]
    fn selecting_a_tab_clears_stack_sheet_dialog_and_calendar_focus() {
        let mut nav = Navigator::new();
        nav.open_habit(id(1));
        nav.open_settings();
        nav.confirm_delete(id(1));
        nav.select_tab(Tab::Analytics);

        assert_eq!(nav.tab(), Tab::Analytics);
        assert!(nav.stack().is_empty());
        assert_eq!(nav.sheet(), None);
        assert_eq!(nav.dialog(), None);
        assert_eq!(nav.calendar_day(), None);
    }

    #[test]
    fn back_at_the_root_of_another_tab_goes_to_the_dashboard() {
        let mut nav = Navigator::new();
        nav.select_tab(Tab::Calendar);
        assert_eq!(nav.back(), BackOutcome::WentToDashboard);
        assert_eq!(nav.tab(), Tab::Dashboard);
    }

    #[test]
    fn back_at_the_root_of_the_dashboard_means_exit() {
        let mut nav = Navigator::new();
        assert_eq!(nav.back(), BackOutcome::Exit);
        // Continua no Dashboard, sem estado alterado.
        assert_eq!(nav.tab(), Tab::Dashboard);
        assert!(nav.stack().is_empty());
    }

    #[test]
    fn create_sheet_to_form_returns_to_the_origin_tab() {
        let mut nav = Navigator::new();
        nav.select_tab(Tab::Habits);
        nav.open_create_sheet();
        nav.open_form(FormMode::Create("workout".to_owned()));

        assert_eq!(
            nav.sheet(),
            None,
            "ação que leva a outra tela fecha o sheet"
        );
        assert_eq!(
            nav.top(),
            Some(&StackScreen::Form(FormMode::Create("workout".to_owned())))
        );
        assert_eq!(nav.back(), BackOutcome::PoppedScreen);
        assert_eq!(nav.tab(), Tab::Habits);
        assert_eq!(nav.top(), None);
    }

    #[test]
    fn create_sheet_quick_meal_replaces_the_sheet() {
        let mut nav = Navigator::new();
        nav.open_create_sheet();
        nav.open_meal_sheet(None);
        assert_eq!(nav.sheet(), Some(&Sheet::Meal(None)));
        assert_eq!(nav.back(), BackOutcome::ClosedSheet);
        assert_eq!(nav.tab(), Tab::Dashboard);
    }

    #[test]
    fn create_sheet_quick_water_opens_hydration_over_the_origin_tab() {
        let mut nav = Navigator::new();
        nav.select_tab(Tab::Analytics);
        nav.open_create_sheet();
        nav.open_hydration();
        assert_eq!(nav.sheet(), None);
        assert_eq!(nav.top(), Some(&StackScreen::Hydration));
        assert_eq!(nav.back(), BackOutcome::PoppedScreen);
        assert_eq!(nav.tab(), Tab::Analytics);
    }

    #[test]
    fn menu_sheet_delete_swaps_the_sheet_for_the_dialog() {
        let mut nav = Navigator::new();
        nav.select_tab(Tab::Habits);
        nav.open_habit_menu(id(4));
        nav.confirm_delete(id(4));
        assert_eq!(nav.sheet(), None);
        assert_eq!(nav.dialog(), Some(&Dialog::ConfirmDelete(id(4))));
        assert_eq!(nav.back(), BackOutcome::ClosedDialog);
        assert_eq!(nav.tab(), Tab::Habits);
    }

    #[test]
    fn delete_confirmed_goes_to_habits_clearing_everything() {
        // Dashboard › Detalhe › diálogo › "Excluir definitivamente" → Hábitos (PROVISÓRIO).
        let mut nav = Navigator::new();
        nav.open_habit(id(7));
        nav.confirm_delete(id(7));
        nav.select_tab(Tab::Habits);
        assert_eq!(nav.tab(), Tab::Habits);
        assert!(nav.stack().is_empty());
        assert_eq!(nav.dialog(), None);
    }

    #[test]
    fn opening_the_same_screen_twice_does_not_stack_duplicates() {
        let mut nav = Navigator::new();
        nav.open_habit(id(1));
        nav.open_habit_menu(id(1));
        nav.open_habit(id(1));
        assert_eq!(nav.stack().len(), 1);
        assert_eq!(nav.back(), BackOutcome::PoppedScreen);
        assert_eq!(nav.top(), None);
    }

    #[test]
    fn a_different_habit_detail_does_stack() {
        let mut nav = Navigator::new();
        nav.open_habit(id(1));
        nav.open_habit(id(2));
        assert_eq!(nav.stack().len(), 2);
        assert_eq!(nav.top(), Some(&StackScreen::HabitDetail(id(2))));
    }

    #[test]
    fn day_complete_back_returns_to_the_dashboard() {
        let mut nav = Navigator::new();
        nav.show_day_complete();
        assert_eq!(nav.top(), Some(&StackScreen::DayComplete));
        assert_eq!(nav.back(), BackOutcome::PoppedScreen);
        assert_eq!(nav.tab(), Tab::Dashboard);
        assert_eq!(nav.top(), None);
    }

    #[test]
    fn day_complete_summary_opens_the_calendar_on_that_day() {
        let day = NaiveDate::from_ymd_opt(2026, 11, 30).expect("data válida");
        let mut nav = Navigator::new();
        nav.show_day_complete();
        nav.open_calendar_day(day);
        assert_eq!(nav.tab(), Tab::Calendar);
        assert!(nav.stack().is_empty(), "a pilha é limpa");
        assert_eq!(nav.calendar_day(), Some(day));
        // Trocar de aba pela barra descarta o foco.
        nav.select_tab(Tab::Calendar);
        assert_eq!(nav.calendar_day(), None);
    }

    #[test]
    fn day_complete_back_to_start_clears_the_stack() {
        let mut nav = Navigator::new();
        nav.open_workout(id(2));
        nav.show_day_complete();
        nav.select_tab(Tab::Dashboard);
        assert!(nav.stack().is_empty());
        assert_eq!(nav.tab(), Tab::Dashboard);
    }

    #[test]
    fn visible_routes_list_base_sheet_and_dialog_in_order() {
        let mut nav = Navigator::new();
        nav.open_habit(id(1));
        nav.open_habit_menu(id(1));
        assert_eq!(
            nav.visible_routes(),
            vec![
                Route::Screen(StackScreen::HabitDetail(id(1))),
                Route::Sheet(Sheet::HabitMenu(id(1))),
            ]
        );
        nav.confirm_delete(id(1));
        assert_eq!(
            nav.visible_routes(),
            vec![
                Route::Screen(StackScreen::HabitDetail(id(1))),
                Route::Dialog(Dialog::ConfirmDelete(id(1))),
            ]
        );
    }

    #[test]
    fn closing_sheet_and_dialog_directly_does_not_touch_the_stack() {
        let mut nav = Navigator::new();
        nav.open_nutrition();
        nav.open_meal_sheet(Some(MealId(9)));
        nav.close_sheet();
        assert_eq!(nav.sheet(), None);
        assert_eq!(nav.top(), Some(&StackScreen::Nutrition));

        nav.confirm_delete(id(1));
        nav.close_dialog();
        assert_eq!(nav.dialog(), None);
        assert_eq!(nav.top(), Some(&StackScreen::Nutrition));
    }

    // P20 (sessão C): depois de excluir ou arquivar pelo diálogo.

    #[test]
    fn leaving_a_habit_from_the_habits_list_stays_in_habits() {
        let mut nav = Navigator::new();
        nav.select_tab(Tab::Habits);
        nav.open_habit_menu(id(4));
        nav.confirm_delete(id(4));
        nav.leave_habit(id(4));
        assert_eq!(nav.dialog(), None);
        assert_eq!(nav.sheet(), None);
        assert_eq!(nav.tab(), Tab::Habits);
        assert!(nav.stack().is_empty());
    }

    #[test]
    fn leaving_a_detail_opened_from_habits_returns_to_habits() {
        let mut nav = Navigator::new();
        nav.select_tab(Tab::Habits);
        nav.open_habit(id(4));
        nav.confirm_delete(id(4));
        nav.leave_habit(id(4));
        assert_eq!(nav.dialog(), None);
        assert_eq!(nav.tab(), Tab::Habits);
        assert_eq!(nav.top(), None);
    }

    #[test]
    fn leaving_a_detail_opened_from_another_screen_returns_to_that_screen() {
        // Dashboard › Treino › Detalhe (Ver histórico) › Excluir: volta ao Treino de outro hábito.
        let mut nav = Navigator::new();
        nav.open_workout(id(2));
        nav.open_habit(id(5));
        nav.confirm_delete(id(5));
        nav.leave_habit(id(5));
        assert_eq!(nav.top(), Some(&StackScreen::Workout(id(2))));
        assert_eq!(nav.tab(), Tab::Dashboard);

        // O Treino do próprio hábito também sai: Dashboard › Treino › ⋮ › Excluir.
        let mut nav = Navigator::new();
        nav.open_workout(id(2));
        nav.open_habit_menu(id(2));
        nav.confirm_delete(id(2));
        nav.leave_habit(id(2));
        assert_eq!(nav.top(), None);
        assert_eq!(nav.tab(), Tab::Dashboard);
    }

    #[test]
    fn leaving_a_habit_keeps_the_screens_of_other_habits() {
        let mut nav = Navigator::new();
        nav.open_habit(id(1));
        nav.open_habit(id(2));
        nav.confirm_delete(id(2));
        nav.leave_habit(id(2));
        assert_eq!(nav.stack(), &[StackScreen::HabitDetail(id(1))]);
    }

    #[test]
    fn slint_ids_map_to_domain_ids() {
        assert_eq!(habit_id(5), HabitId(5));
        assert_eq!(meal_id(0), None);
        assert_eq!(meal_id(3), Some(MealId(3)));
        assert_eq!(template_id(0), None);
        assert_eq!(template_id(2), Some(TemplateId(2)));
    }
}
