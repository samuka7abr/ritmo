//! Hábitos (gerenciamento). Spec: docs/telas/habitos.md. Sessão S2.
//!
//! PLACEHOLDER (onda 1.5): lista e templates fictícios. A navegação (Detalhe, ⋮, template)
//! sai direto do `.slint` pelo `Nav`.

use slint::{ComponentHandle, ModelRc, VecModel};

use crate::ctx::UiCtx;
use crate::{Category, HabitosItem, HabitosState, HabitosTemplate};

/// Sem callbacks próprios por enquanto.
pub fn bind(_ctx: &UiCtx) {}

pub fn refresh(ctx: &UiCtx) {
    let Some(ui) = ctx.ui.upgrade() else {
        return;
    };
    let state = ui.global::<HabitosState>();
    state.set_subtitle("6 ativos · 0 pausados · 0 arquivados".into());
    state.set_items(ModelRc::new(VecModel::from(sample_items())));
    state.set_templates(ModelRc::new(VecModel::from(sample_templates())));
}

fn item(id: i32, name: &str, subtitle: &str, category: Category) -> HabitosItem {
    HabitosItem {
        id,
        name: name.into(),
        subtitle: subtitle.into(),
        category,
    }
}

/// PLACEHOLDER: mesmos hábitos do Dashboard fictício (ids 1..=6).
fn sample_items() -> Vec<HabitosItem> {
    vec![
        item(1, "Creatina", "Checkbox · diário", Category::Generic),
        item(
            2,
            "Upper Body",
            "Subtarefas · seg, qua, sex",
            Category::Workout,
        ),
        item(3, "Hidratação", "Contador · 3.000 ml", Category::Water),
        item(4, "Alimentação", "Quantidade · 2.400 kcal", Category::Food),
        item(5, "Leitura", "Quantidade · 20 páginas", Category::Reading),
        item(6, "Alongamento", "Duração · 10 min", Category::Sleep),
    ]
}

/// PLACEHOLDER: templates do design (Habits.dc.html).
fn sample_templates() -> Vec<HabitosTemplate> {
    vec![
        HabitosTemplate {
            id: 1,
            name: "Rotina matinal".into(),
            description: "Água ao acordar, meditação e leitura".into(),
        },
        HabitosTemplate {
            id: 2,
            name: "Treino ABC".into(),
            description: "3 treinos com exercícios como subtarefas".into(),
        },
    ]
}
