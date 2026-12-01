//! Dashboard (Início). Spec: docs/telas/dashboard.md. Sessão S1.
//!
//! PLACEHOLDER (onda 1.5): hábitos fictícios. O orquestrador liga ao caso de uso real.

use slint::{ComponentHandle, Model, ModelRc, VecModel};

use crate::ctx::UiCtx;
use crate::format;
use crate::{Category, DashboardHabit, DashboardState};

pub fn bind(ctx: &UiCtx) {
    let Some(ui) = ctx.ui.upgrade() else {
        return;
    };
    let state = ui.global::<DashboardState>();

    // Valor pedido para a conclusão. Placeholder: só espelha no modelo local.
    // TODO(S1): chamar o caso de uso, recarregar a lista e abrir o "Dia completo" quando
    // concluir o último hábito do dia (`ctx.navigate(|n| n.show_day_complete())`).
    let weak = ctx.ui.clone();
    state.on_toggle_habit(move |id, done| {
        let Some(ui) = weak.upgrade() else {
            return;
        };
        let state = ui.global::<DashboardState>();
        let habits = state.get_habits();
        for index in 0..habits.row_count() {
            if let Some(mut habit) = habits.row_data(index)
                && habit.id == id
            {
                habit.done = done;
                habits.set_row_data(index, habit);
                break;
            }
        }
        update_summary(&state);
    });

    // Debug: mostra o estado vazio (Vazio é a variante do Dashboard sem hábitos).
    let weak = ctx.ui.clone();
    state.on_preview_empty(move || {
        if let Some(ui) = weak.upgrade() {
            ui.global::<DashboardState>().set_empty(true);
        }
    });
}

pub fn refresh(ctx: &UiCtx) {
    let Some(ui) = ctx.ui.upgrade() else {
        return;
    };
    let state = ui.global::<DashboardState>();
    state.set_date_label(format::full_date(ctx.today()).into());
    state.set_greeting(format::greeting(ctx.hour()).into());
    // Placeholder: carrega a lista fictícia uma vez (para o toque no check persistir enquanto
    // o app navega). TODO(S1): trocar pelo caso de uso e recarregar sempre.
    if state.get_habits().row_count() == 0 {
        state.set_habits(ModelRc::new(VecModel::from(sample_habits())));
    }
    update_summary(&state);
}

/// Contagens e percentual do resumo do dia a partir da lista.
fn update_summary(state: &DashboardState<'_>) {
    let habits = state.get_habits();
    let total = habits.row_count();
    let done = habits.iter().filter(|habit| habit.done).count();
    state.set_total_count(i32::try_from(total).unwrap_or(0));
    state.set_done_count(i32::try_from(done).unwrap_or(0));
    let percent = (done * 100).checked_div(total).unwrap_or(0);
    state.set_percent(i32::try_from(percent).unwrap_or(0));
}

fn habit(
    id: i32,
    name: &str,
    subtitle: &str,
    kind: Category,
    progress: f32,
    done: bool,
    locked: bool,
) -> DashboardHabit {
    DashboardHabit {
        id,
        name: name.into(),
        subtitle: subtitle.into(),
        kind,
        category: kind,
        progress,
        done,
        locked,
    }
}

/// PLACEHOLDER: exemplos do design (Main.dc.html).
fn sample_habits() -> Vec<DashboardHabit> {
    vec![
        habit(
            1,
            "Creatina",
            "Após o almoço",
            Category::Generic,
            0.0,
            false,
            false,
        ),
        habit(
            2,
            "Upper Body",
            "3/5 exercícios · 18:30",
            Category::Workout,
            0.6,
            false,
            false,
        ),
        habit(
            3,
            "Hidratação",
            "1.750 / 3.000 ml",
            Category::Water,
            0.58,
            false,
            false,
        ),
        habit(
            4,
            "Alimentação",
            "1.480 / 2.400 kcal · 3 refeições",
            Category::Food,
            0.62,
            false,
            false,
        ),
        habit(
            5,
            "Leitura",
            "20 / 20 páginas",
            Category::Reading,
            1.0,
            true,
            false,
        ),
        habit(
            6,
            "Alongamento",
            "Depois de Upper Body",
            Category::Sleep,
            0.0,
            false,
            true,
        ),
    ]
}
