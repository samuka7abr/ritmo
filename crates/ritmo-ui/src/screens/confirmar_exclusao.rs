//! Diálogo de exclusão de hábito. Spec: docs/telas/estados-especiais.md. Sessão C.
//!
//! PROVISÓRIO (sessão C): P19 (a contagem é a de `deletion_count`: `habit_log` + `subtask_log`,
//! mais `water_entry` na água e `meal` na alimentação; `1 registro` no singular e texto sem
//! número quando é zero) e P20 (depois de excluir ou arquivar, fecha o diálogo e tira o Detalhe
//! do hábito da pilha: volta a Hábitos se o fluxo começou lá, ou à tela de onde o Detalhe foi
//! aberto).

use ritmo_app::AppError;
use ritmo_app::usecases::habits;
use ritmo_domain::habit::HabitStatus;
use ritmo_domain::ids::HabitId;
use slint::ComponentHandle;

use super::habitos::report;
use crate::ConfirmarExclusaoState;
use crate::ctx::UiCtx;
use crate::format::thousands;
use crate::nav::Navigator;

/// Título: `Excluir “Leitura”?` (aspas curvas).
fn delete_title(name: &str) -> String {
    format!("Excluir “{name}”?")
}

/// Texto do diálogo com a contagem real: `1 registro` no singular, sem número quando é zero.
fn delete_message(records: usize) -> String {
    const TAIL: &str = "serão apagados deste aparelho. Não é possível desfazer.";
    match records {
        0 => "O hábito será apagado deste aparelho. Não é possível desfazer.".to_string(),
        1 => format!("O hábito e 1 registro do histórico {TAIL}"),
        many => format!(
            "O hábito e os {} registros do histórico {TAIL}",
            thousands(i64::try_from(many).unwrap_or(i64::MAX))
        ),
    }
}

/// Fecha o diálogo conforme o resultado: feito (ou o hábito já não existe), sai das telas do
/// hábito; erro de verdade, só fecha o diálogo e fica onde está.
fn finish(ctx: &UiCtx, id: HabitId, context: &str, result: Result<(), AppError>) {
    match result {
        Ok(()) | Err(AppError::NotFound { .. }) => ctx.navigate(|n| n.leave_habit(id)),
        Err(error) => {
            report(context, &error);
            ctx.navigate(Navigator::close_dialog);
        }
    }
}

pub fn bind(ctx: &UiCtx) {
    let Some(ui) = ctx.ui.upgrade() else {
        return;
    };
    let state = ui.global::<ConfirmarExclusaoState>();

    let c = ctx.clone();
    state.on_confirm_delete(move || {
        let Some(id) = c.with_ui(|ui| ui.global::<ConfirmarExclusaoState>().get_habit_id()) else {
            return;
        };
        let id = HabitId(i64::from(id));
        let result = habits::delete_habit(&c.app, id);
        finish(&c, id, "excluir o hábito", result);
    });
    let c = ctx.clone();
    state.on_archive(move || {
        let Some(id) = c.with_ui(|ui| ui.global::<ConfirmarExclusaoState>().get_habit_id()) else {
            return;
        };
        let id = HabitId(i64::from(id));
        let result = habits::archive_habit(&c.app, id);
        finish(&c, id, "arquivar o hábito", result);
    });
}

pub fn refresh(ctx: &UiCtx, id: HabitId) {
    let Some(ui) = ctx.ui.upgrade() else {
        return;
    };
    let state = ui.global::<ConfirmarExclusaoState>();
    state.set_habit_id(i32::try_from(id.0).unwrap_or(0));

    let loaded = habits::get_habit(&ctx.app, id)
        .and_then(|detail| habits::deletion_count(&ctx.app, id).map(|records| (detail, records)));
    match loaded {
        Ok((detail, records)) => {
            state.set_title(delete_title(&detail.habit.name).into());
            state.set_message(delete_message(records).into());
            // Arquivado não se arquiva de novo: some a sugestão e o botão.
            state.set_can_archive(detail.habit.status != HabitStatus::Archived);
        }
        Err(error) => {
            // Hábito que sumiu por baixo do diálogo: texto genérico, só dá para cancelar ou excluir.
            if !matches!(error, AppError::NotFound { .. }) {
                report("carregar o diálogo de exclusão", &error);
            }
            state.set_title("Excluir hábito?".into());
            state.set_message(delete_message(0).into());
            state.set_can_archive(false);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn title_wraps_the_name_in_curly_quotes() {
        assert_eq!(delete_title("Leitura"), "Excluir “Leitura”?");
    }

    #[test]
    fn message_counts_the_records_with_plural_singular_and_zero() {
        assert_eq!(
            delete_message(214),
            "O hábito e os 214 registros do histórico serão apagados deste aparelho. Não é possível desfazer."
        );
        assert_eq!(
            delete_message(1),
            "O hábito e 1 registro do histórico serão apagados deste aparelho. Não é possível desfazer."
        );
        assert_eq!(
            delete_message(0),
            "O hábito será apagado deste aparelho. Não é possível desfazer."
        );
    }

    #[test]
    fn message_groups_thousands() {
        assert!(delete_message(1_234).contains("os 1.234 registros"));
    }
}
