//! Hábitos (gerenciamento). Spec: docs/telas/habitos.md. Sessão C.
//!
//! O `.slint` guarda só os índices escolhidos (aba, categoria, tipo e busca) e o Rust monta a
//! lista (`view::build`): recarrega a visão do caso de uso e aplica os filtros a cada mudança.
//! Navegar (Detalhe, ⋮, ⚙, Novo template) sai direto do `.slint` pelo `Nav`.
//!
//! - `Retomar` e `Restaurar` agem na hora, sem confirmação nem snackbar (P8).
//! - Tocar num card de template cria os hábitos pelo caso de uso (P9). PROVISÓRIO (sessão C):
//!   se não der (por exemplo, o template tem hidratação e ela já existe), cai no Formulário a
//!   partir do template; depois de criar, a tela vai à aba Ativos, sem filtros, para os hábitos
//!   novos aparecerem.

pub mod labels;
mod view;

use ritmo_app::AppError;
use ritmo_app::usecases::habits;
use ritmo_domain::habit::{HabitKind, HabitStatus, Tracking};
use ritmo_domain::ids::{HabitId, TemplateId};
use slint::{ComponentHandle, ModelRc, SharedString, VecModel};

use crate::ctx::UiCtx;
use crate::nav::FormMode;
use crate::{Category, HabitosItem, HabitosState, HabitosTemplate};

use view::{Filter, ItemView, ListView, TemplateView};

/// `HabitKind` do domínio para o enum do Slint.
pub(crate) fn ui_category(kind: HabitKind) -> Category {
    match kind {
        HabitKind::Generic => Category::Generic,
        HabitKind::Workout => Category::Workout,
        HabitKind::Food => Category::Food,
        HabitKind::Water => Category::Water,
        HabitKind::Reading => Category::Reading,
        HabitKind::Study => Category::Study,
        HabitKind::Sleep => Category::Sleep,
    }
}

/// Erro de caso de uso: sem snackbar (P18), vai para o log do aparelho.
pub(crate) fn report(context: &str, error: &AppError) {
    eprintln!("ritmo: {context}: {error}");
}

fn count(value: usize) -> i32 {
    i32::try_from(value).unwrap_or(i32::MAX)
}

fn habit_id(id: i32) -> HabitId {
    HabitId(i64::from(id))
}

pub fn bind(ctx: &UiCtx) {
    let Some(ui) = ctx.ui.upgrade() else {
        return;
    };
    let state = ui.global::<HabitosState>();

    // Trocar de aba volta o filtro de categoria para Todos (habitos.md).
    let c = ctx.clone();
    state.on_tab_selected(move |tab| {
        c.with_ui(|ui| {
            let state = ui.global::<HabitosState>();
            state.set_tab(tab);
            state.set_category_filter(0);
        });
        refresh(&c);
    });
    let c = ctx.clone();
    state.on_category_selected(move |index| {
        c.with_ui(|ui| ui.global::<HabitosState>().set_category_filter(index));
        refresh(&c);
    });
    let c = ctx.clone();
    state.on_type_selected(move |index| {
        c.with_ui(|ui| ui.global::<HabitosState>().set_type_filter(index));
        refresh(&c);
    });
    let c = ctx.clone();
    state.on_query_edited(move |query| {
        c.with_ui(|ui| ui.global::<HabitosState>().set_query(query));
        refresh(&c);
    });

    let c = ctx.clone();
    state.on_reactivate(move |id| {
        let id = habit_id(id);
        let result = habits::get_habit(&c.app, id).and_then(|detail| match detail.habit.status {
            HabitStatus::Paused => habits::resume_habit(&c.app, id),
            HabitStatus::Archived => habits::restore_habit(&c.app, id),
            HabitStatus::Active => Ok(()),
        });
        if let Err(error) = result {
            report("retomar ou restaurar o hábito", &error);
        }
        refresh(&c);
    });

    let c = ctx.clone();
    state.on_use_template(move |id| {
        let template = TemplateId(i64::from(id));
        match habits::use_template(&c.app, template) {
            Ok(_) => {
                c.with_ui(|ui| {
                    let state = ui.global::<HabitosState>();
                    state.set_tab(0);
                    state.set_category_filter(0);
                    state.set_type_filter(0);
                    state.set_query(SharedString::new());
                });
                refresh(&c);
            }
            Err(error) => {
                report("usar o template", &error);
                c.navigate(|n| n.open_form(FormMode::Template(Some(template))));
            }
        }
    });
}

/// Recarrega a visão e preenche a lista segundo os filtros guardados no `HabitosState`.
pub fn refresh(ctx: &UiCtx) {
    let Some(ui) = ctx.ui.upgrade() else {
        return;
    };
    let state = ui.global::<HabitosState>();
    let filter = Filter::from_indices(
        state.get_tab(),
        state.get_category_filter(),
        state.get_type_filter(),
        state.get_query().as_str(),
    );
    let loaded = habits::habits_overview(&ctx.app, ctx.today()).and_then(|overview| {
        habits::templates(&ctx.app).map(|templates| view::build(&overview, &templates, &filter))
    });
    match loaded {
        Ok(view) => show(&state, &view),
        Err(error) => {
            report("carregar a lista de hábitos", &error);
            show_load_error(&state);
        }
    }
}

fn type_options() -> Vec<SharedString> {
    std::iter::once("Todos")
        .chain(Tracking::ALL.map(labels::tracking_label))
        .map(SharedString::from)
        .collect()
}

fn show(state: &HabitosState<'_>, view: &ListView) {
    state.set_subtitle(view.subtitle.as_str().into());
    state.set_active_count(count(view.counts.active));
    state.set_paused_count(count(view.counts.paused));
    state.set_archived_count(count(view.counts.archived));
    state.set_count_label(view.count_label.as_str().into());
    state.set_type_label(view.type_label.as_str().into());
    state.set_type_options(ModelRc::new(VecModel::from(type_options())));
    state.set_empty_text(view.empty_text.unwrap_or_default().into());
    state.set_items(ModelRc::new(VecModel::from(
        view.items.iter().map(slint_item).collect::<Vec<_>>(),
    )));
    state.set_templates(ModelRc::new(VecModel::from(
        view.templates
            .iter()
            .map(slint_template)
            .collect::<Vec<_>>(),
    )));
}

/// Erro de leitura: lista vazia com uma mensagem no lugar (nunca derruba o app).
fn show_load_error(state: &HabitosState<'_>) {
    state.set_items(ModelRc::new(VecModel::from(Vec::<HabitosItem>::new())));
    state.set_templates(ModelRc::new(VecModel::from(Vec::<HabitosTemplate>::new())));
    state.set_empty_text("Não foi possível carregar os hábitos.".into());
}

fn slint_item(item: &ItemView) -> HabitosItem {
    HabitosItem {
        id: i32::try_from(item.id).unwrap_or(0),
        name: item.name.as_str().into(),
        recurrence: item.recurrence.as_str().into(),
        badge: item.badge.as_str().into(),
        icon: item.icon.as_str().into(),
        category: ui_category(item.category),
        bars: ModelRc::new(VecModel::from(item.bars.to_vec())),
        rate: item.rate.as_str().into(),
        rate_caption: item.rate_caption.as_str().into(),
        action: item.action.into(),
        archived: item.archived,
    }
}

fn slint_template(template: &TemplateView) -> HabitosTemplate {
    HabitosTemplate {
        id: i32::try_from(template.id).unwrap_or(0),
        name: template.name.as_str().into(),
        description: template.subtitle.as_str().into(),
        categories: ModelRc::new(VecModel::from(
            template
                .categories
                .iter()
                .copied()
                .map(ui_category)
                .collect::<Vec<_>>(),
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_domain_category_has_a_slint_category() {
        let all: Vec<Category> = HabitKind::ALL.into_iter().map(ui_category).collect();
        assert_eq!(
            all,
            [
                Category::Generic,
                Category::Workout,
                Category::Food,
                Category::Water,
                Category::Reading,
                Category::Study,
                Category::Sleep,
            ]
        );
    }

    #[test]
    fn type_options_start_with_all_then_follow_the_tracking_order() {
        let options: Vec<String> = type_options().iter().map(ToString::to_string).collect();
        assert_eq!(
            options,
            [
                "Todos",
                "Checkbox",
                "Subtarefas",
                "Contador",
                "Duração",
                "Quantidade"
            ]
        );
    }
}
