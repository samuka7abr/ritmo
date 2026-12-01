//! Estado vazio (primeiro uso): variante do Dashboard sem hábitos.
//! Spec: docs/telas/estados-especiais.md.
//!
//! Os templates sugeridos vêm dos templates embutidos do banco
//! (`usecases::day_complete::empty_state_templates`). Os botões navegam direto pelo `Nav`
//! (`Criar primeiro hábito`, `Usar`, ⚙), então não há callback próprio.
//!
//! Quem decide mostrar esta tela é `DashboardState.empty`, do Dashboard: com o caso de uso
//! `day_complete::is_first_use(app)` (nenhum hábito).

use ritmo_app::usecases::day_complete::{self, EmptyStateTemplate};
use ritmo_domain::habit::HabitKind;
use slint::{ComponentHandle, ModelRc, VecModel};

use crate::ctx::UiCtx;
use crate::format;
use crate::{Category, VazioState, VazioTemplate};

pub fn bind(_ctx: &UiCtx) {}

pub fn refresh(ctx: &UiCtx) {
    let Some(ui) = ctx.ui.upgrade() else {
        return;
    };
    let state = ui.global::<VazioState>();
    state.set_date_label(format::full_date(ctx.today()).into());
    // Sem estado de erro: se o banco não responder, a seção de templates some.
    let rows: Vec<VazioTemplate> = day_complete::empty_state_templates(&ctx.app)
        .unwrap_or_default()
        .iter()
        .map(row)
        .collect();
    state.set_templates(ModelRc::new(VecModel::from(rows)));
}

fn category(kind: HabitKind) -> Category {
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

fn row(template: &EmptyStateTemplate) -> VazioTemplate {
    VazioTemplate {
        id: i32::try_from(template.id.0).unwrap_or(0),
        name: template.name.as_str().into(),
        description: template.description.clone().unwrap_or_default().into(),
        category: category(template.category),
        icon: template.icon.as_str().into(),
    }
}

#[cfg(test)]
mod tests {
    use ritmo_domain::ids::TemplateId;

    use super::*;

    #[test]
    fn a_template_becomes_a_row_with_its_category_and_icon() {
        let template = EmptyStateTemplate {
            id: TemplateId(7),
            name: "Treino ABC".to_string(),
            description: Some("3 treinos com exercícios como subtarefas".to_string()),
            category: HabitKind::Workout,
            icon: "cat-workout".to_string(),
        };
        let row = row(&template);
        assert_eq!(row.id, 7);
        assert_eq!(row.name, "Treino ABC");
        assert_eq!(row.description, "3 treinos com exercícios como subtarefas");
        assert_eq!(row.category, Category::Workout);
        assert_eq!(row.icon, "cat-workout");
    }

    #[test]
    fn a_template_without_description_has_an_empty_one() {
        let template = EmptyStateTemplate {
            id: TemplateId(1),
            name: "Rotina".to_string(),
            description: None,
            category: HabitKind::Generic,
            icon: "cat-generic".to_string(),
        };
        assert_eq!(row(&template).description, "");
    }
}
