//! Formulário de hábito (criar e editar). Spec: docs/telas/formulario-de-habito.md.
//!
//! O rascunho vive aqui (`Session`, um por thread de UI) e é a fonte da verdade: cada intenção
//! da tela lê os textos digitados, muda o rascunho e reescreve o `FormularioDeHabitoState`.
//! Validar e gravar são do caso de uso (`ritmo_app::usecases::habit_form`) e do domínio
//! (`ritmo_domain::habit_form`); aqui só se traduz para o que a tela mostra.
//!
//! PROVISÓRIO (plano da onda 2, ver a seção "Divergências / Em aberto" da spec): `Salvar` e
//! `Criar hábito` equivalentes (P-F1); depois de criar vai a Hábitos, depois de editar volta
//! (P-F13: ✕ e voltar saem sem confirmar); lembrete novo é só `HH:MM` + "só se pendente", e os
//! por intervalo são exibidos e preservados (P-F5); `Duplicar` e `Template` abrem o formulário
//! como criação pré-preenchida.

use std::cell::RefCell;

use ritmo_app::ports::habits::ReminderDraft;
use ritmo_app::usecases::habit_form::{
    self, FormDraft, FormIssue, FormTarget, dependency_candidates, dependency_habits,
};
use ritmo_domain::habit::{Frequency, Habit, HabitKind, Tracking};
use ritmo_domain::habit_form::{
    self as rules, COLOR_COUNT, FormError, FormField, FormFields, GoalsMode, ICON_CHOICES,
};
use ritmo_domain::ids::HabitId;
use ritmo_domain::reminders::ReminderSchedule;
use slint::{ComponentHandle, ModelRc, SharedString, VecModel};

use crate::FormularioDeHabitoState;
use crate::ctx::UiCtx;
use crate::format::thousands;
use crate::nav::{FormMode, Tab};

/// Rascunho aberto e o que a tela precisa lembrar entre uma intenção e outra.
struct Session {
    /// `Some` = edita esse hábito; `None` = cria.
    editing: Option<HabitId>,
    draft: FormDraft,
    title: &'static str,
    primary_label: &'static str,
    /// Hábitos que `Adicionar dependência` oferece agora, na ordem da lista da tela.
    options: Vec<HabitId>,
    /// Problemas da última tentativa de salvar (some ao salvar de novo).
    issues: Vec<FormIssue>,
    /// Pedidos de rolagem até o primeiro erro (a tela rola quando o número muda).
    scroll_token: i32,
    scroll_section: i32,
}

thread_local! {
    static SESSION: RefCell<Option<Session>> = const { RefCell::new(None) };
}

/// O que um `Salvar` fez, para navegar fora do empréstimo do rascunho.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Saved {
    Created,
    Edited,
    Template,
    Failed,
}

pub fn bind(ctx: &UiCtx) {
    let Some(ui) = ctx.ui.upgrade() else {
        return;
    };
    let state = ui.global::<FormularioDeHabitoState>();

    let c = ctx.clone();
    state.on_pick_icon(move |index| {
        edit(&c, |s| {
            if let Some(file) = usize::try_from(index)
                .ok()
                .and_then(|i| ICON_CHOICES.get(i))
            {
                s.draft.fields.icon = (*file).to_string();
            }
        });
    });
    let c = ctx.clone();
    state.on_pick_color(move |index| {
        edit(&c, |s| {
            if let Ok(color) = u8::try_from(index)
                && color < COLOR_COUNT
            {
                s.draft.fields.color_index = color;
            }
        });
    });
    // P-F15: o chip muda só a categoria; o `kind` continua o do cartão do sheet.
    let c = ctx.clone();
    state.on_pick_category(move |index| {
        edit(&c, |s| {
            if let Some(kind) = usize::try_from(index)
                .ok()
                .and_then(|i| HabitKind::ALL.get(i))
            {
                s.draft.fields.category = *kind;
            }
        });
    });
    let c = ctx.clone();
    state.on_pick_tracking(move |index| {
        edit(&c, |s| {
            if rules::tracking_locked(s.draft.fields.kind) {
                return;
            }
            if let Some(tracking) = usize::try_from(index)
                .ok()
                .and_then(|i| Tracking::ALL.get(i))
            {
                s.draft.fields.set_tracking(*tracking);
            }
        });
    });
    let c = ctx.clone();
    state.on_subtask_edited(move |index, name, detail| {
        edit_light(&c, |fields| {
            if let Some(row) = usize::try_from(index)
                .ok()
                .and_then(|i| fields.subtasks.get_mut(i))
            {
                row.name = name.to_string();
                row.detail = detail.to_string();
            }
        });
    });
    let c = ctx.clone();
    state.on_add_subtask(move || edit(&c, |s| s.draft.fields.add_subtask()));
    let c = ctx.clone();
    state.on_remove_subtask(move |index| {
        edit(&c, |s| {
            if let Ok(i) = usize::try_from(index) {
                s.draft.fields.remove_subtask(i);
            }
        });
    });
    let c = ctx.clone();
    state.on_set_auto_complete(move |on| edit(&c, |s| s.draft.fields.auto_complete = on));
    let c = ctx.clone();
    state.on_pick_frequency(move |index| {
        edit(&c, |s| {
            let frequency = match index {
                0 => Frequency::Daily,
                1 => Frequency::Weekly,
                _ => Frequency::Monthly,
            };
            s.draft.fields.set_frequency(frequency);
        });
    });
    let c = ctx.clone();
    state.on_toggle_weekday(move |index| {
        edit(&c, |s| {
            if let Ok(i) = usize::try_from(index) {
                s.draft.fields.toggle_weekday(i);
            }
        });
    });
    let c = ctx.clone();
    state.on_add_month_day(move |text| {
        let mut message = String::new();
        edit(&c, |s| {
            if let Err(error) = s.draft.fields.add_month_day(&text) {
                message = error.to_string();
            }
        });
        message.into()
    });
    let c = ctx.clone();
    state.on_remove_month_day(move |index| {
        edit(&c, |s| {
            if let Ok(i) = usize::try_from(index) {
                s.draft.fields.remove_month_day(i);
            }
        });
    });
    // Lembrete novo: `HH:MM` e "só se pendente". O erro volta para o editor embutido.
    let c = ctx.clone();
    state.on_add_reminder(move |text, only_if_pending| {
        let mut message = String::new();
        edit(&c, |s| match rules::parse_time(&text) {
            Some(time) => s.draft.reminders.push(ReminderDraft {
                schedule: ReminderSchedule::At(time),
                only_if_pending,
                enabled: true,
            }),
            None => message = FormError::InvalidTime.to_string(),
        });
        message.into()
    });
    let c = ctx.clone();
    state.on_toggle_reminder(move |index, enabled| {
        edit(&c, |s| {
            if let Some(reminder) = usize::try_from(index)
                .ok()
                .and_then(|i| s.draft.reminders.get_mut(i))
            {
                reminder.enabled = enabled;
            }
        });
    });
    let c = ctx.clone();
    state.on_add_dependency(move |index| {
        edit(&c, |s| {
            if let Some(id) = usize::try_from(index)
                .ok()
                .and_then(|i| s.options.get(i))
                .copied()
                && !s.draft.dependencies.contains(&id)
            {
                s.draft.dependencies.push(id);
            }
        });
    });
    let c = ctx.clone();
    state.on_remove_dependency(move |index| {
        edit(&c, |s| {
            if let Ok(i) = usize::try_from(index)
                && i < s.draft.dependencies.len()
            {
                s.draft.dependencies.remove(i);
            }
        });
    });

    let c = ctx.clone();
    state.on_save(move || save(&c, false));
    let c = ctx.clone();
    state.on_save_template(move || save(&c, true));
}

pub fn refresh(ctx: &UiCtx, mode: &FormMode) {
    let Some(ui) = ctx.ui.upgrade() else {
        return;
    };
    let app = &ctx.app;
    let (editing, title, primary_label, loaded) = match mode {
        FormMode::Create(kind) => {
            let kind = HabitKind::parse(kind).unwrap_or(HabitKind::Generic);
            (
                None,
                "Novo hábito",
                "Criar hábito",
                Ok(habit_form::new_draft(app, kind)),
            )
        }
        FormMode::Edit(id) => (
            Some(*id),
            "Editar hábito",
            "Salvar",
            habit_form::load_draft(app, *id),
        ),
        FormMode::Duplicate(id) => (
            None,
            "Duplicar hábito",
            "Criar hábito",
            habit_form::duplicate_draft(app, *id),
        ),
        FormMode::Template(Some(id)) => (
            None,
            "Novo hábito",
            "Criar hábito",
            habit_form::template_draft(app, *id),
        ),
        // PROVISÓRIO: "Novo template" abre um formulário em branco; a tela Hábitos decide o resto.
        FormMode::Template(None) => (
            None,
            "Novo template",
            "Criar hábito",
            Ok(habit_form::new_draft(app, HabitKind::Generic)),
        ),
    };
    let (draft, issues) = match loaded {
        Ok(draft) => (draft, Vec::new()),
        Err(error) => (
            habit_form::new_draft(app, HabitKind::Generic),
            vec![FormIssue {
                target: FormTarget::General,
                message: format!("Não foi possível abrir o hábito: {error}."),
            }],
        ),
    };
    let mut session = Session {
        editing,
        draft,
        title,
        primary_label,
        options: Vec::new(),
        issues,
        scroll_token: 0,
        scroll_section: 0,
    };
    let state = ui.global::<FormularioDeHabitoState>();
    push(ctx, &state, &mut session);
    SESSION.with_borrow_mut(|slot| *slot = Some(session));
}

// ---------------------------------------------------------------- intenções

/// Lê os textos digitados para o rascunho, aplica a mudança e reescreve a tela.
fn edit(ctx: &UiCtx, change: impl FnOnce(&mut Session)) {
    let Some(ui) = ctx.ui.upgrade() else {
        return;
    };
    let state = ui.global::<FormularioDeHabitoState>();
    SESSION.with_borrow_mut(|slot| {
        if let Some(session) = slot {
            pull_texts(&state, &mut session.draft.fields);
            change(session);
            push(ctx, &state, session);
        }
    });
}

/// Mudança que só atualiza os rótulos de contagem (nome de subtarefa digitado), sem reescrever
/// os campos de texto: o cursor de quem está digitando não pode pular.
fn edit_light(ctx: &UiCtx, change: impl FnOnce(&mut FormFields)) {
    let Some(ui) = ctx.ui.upgrade() else {
        return;
    };
    let state = ui.global::<FormularioDeHabitoState>();
    SESSION.with_borrow_mut(|slot| {
        if let Some(session) = slot {
            change(&mut session.draft.fields);
            push_counts(&state, &session.draft.fields, ctx);
        }
    });
}

/// `Salvar`, `Criar hábito` e `Salvar template`. Com erro, nada grava: mostra os problemas e
/// rola até o primeiro. Sem erro, navega fora do empréstimo do rascunho.
fn save(ctx: &UiCtx, template_only: bool) {
    let Some(ui) = ctx.ui.upgrade() else {
        return;
    };
    let state = ui.global::<FormularioDeHabitoState>();
    let outcome = SESSION.with_borrow_mut(|slot| {
        let session = slot.as_mut()?;
        pull_texts(&state, &mut session.draft.fields);
        let result = if template_only {
            habit_form::save_template(&ctx.app, &session.draft).map(|_| Saved::Template)
        } else {
            habit_form::save_habit(&ctx.app, session.editing, &session.draft).map(|_| {
                if session.editing.is_some() {
                    Saved::Edited
                } else {
                    Saved::Created
                }
            })
        };
        Some(match result {
            Ok(saved) => saved,
            Err(issues) => {
                session.scroll_section = issues.first().map_or(0, |i| section_of(i.target));
                session.scroll_token += 1;
                session.issues = issues;
                push(ctx, &state, session);
                Saved::Failed
            }
        })
    });
    match outcome {
        // Criar e salvar template levam a Hábitos (PROVISÓRIO, P-F14); editar volta.
        Some(Saved::Created | Saved::Template) => ctx.navigate(|n| n.select_tab(Tab::Habits)),
        Some(Saved::Edited) => {
            ctx.back();
        }
        Some(Saved::Failed) | None => {}
    }
}

// ---------------------------------------------------------------- rascunho -> tela

fn pull_texts(state: &FormularioDeHabitoState<'_>, fields: &mut FormFields) {
    fields.name = state.get_name().to_string();
    fields.description = state.get_description().to_string();
    fields.step = state.get_step().to_string();
    fields.unit = state.get_unit().to_string();
    fields.goal_min = state.get_goal_min().to_string();
    fields.goal_ideal = state.get_goal_ideal().to_string();
    fields.time = state.get_time().to_string();
    fields.start_date = state.get_start_date().to_string();
    fields.end_date = state.get_end_date().to_string();
}

fn strings<I>(items: I) -> ModelRc<SharedString>
where
    I: IntoIterator<Item = String>,
{
    let rows: Vec<SharedString> = items.into_iter().map(SharedString::from).collect();
    ModelRc::new(VecModel::from(rows))
}

fn position<T: PartialEq>(all: &[T], item: &T) -> i32 {
    all.iter()
        .position(|candidate| candidate == item)
        .and_then(|index| i32::try_from(index).ok())
        .unwrap_or(0)
}

fn push(ctx: &UiCtx, state: &FormularioDeHabitoState<'_>, session: &mut Session) {
    let fields = &session.draft.fields;

    state.set_title(session.title.into());
    state.set_subtitle(format!("Tipo: {}", category_label(fields.category)).into());
    state.set_primary_label(session.primary_label.into());

    state.set_name(fields.name.clone().into());
    state.set_description(fields.description.clone().into());
    state.set_icon_name(fields.icon.clone().into());
    state.set_icon_index(
        rules::icon_choice_index(&fields.icon)
            .and_then(|i| i32::try_from(i).ok())
            .unwrap_or(-1),
    );
    state.set_color_index(i32::from(fields.color_index));
    state.set_category_index(position(&HabitKind::ALL, &fields.category));

    state.set_tracking_index(position(&Tracking::ALL, &fields.tracking));
    state.set_tracking_locked(rules::tracking_locked(fields.kind));
    state.set_subtask_names(strings(fields.subtasks.iter().map(|s| s.name.clone())));
    state.set_subtask_details(strings(fields.subtasks.iter().map(|s| s.detail.clone())));
    state.set_auto_complete(fields.auto_complete);
    state.set_show_value_fields(rules::has_value_fields(fields.kind, fields.tracking));
    state.set_step(fields.step.clone().into());
    state.set_unit(fields.unit.clone().into());
    state.set_unit_locked(rules::tracking_locked(fields.kind));
    state.set_goal_min(fields.goal_min.clone().into());
    state.set_goal_ideal(fields.goal_ideal.clone().into());
    push_counts(state, fields, ctx);

    state.set_frequency_index(match fields.frequency {
        Frequency::Daily => 0,
        Frequency::Weekly => 1,
        Frequency::Monthly => 2,
    });
    state.set_weekdays(ModelRc::new(VecModel::from(
        fields.weekday_flags().to_vec(),
    )));
    state.set_month_days(ModelRc::new(VecModel::from(
        fields
            .month_days
            .iter()
            .map(|day| i32::from(*day))
            .collect::<Vec<i32>>(),
    )));
    state.set_time(fields.time.clone().into());
    state.set_start_date(fields.start_date.clone().into());
    state.set_end_date(fields.end_date.clone().into());

    let reminders = &session.draft.reminders;
    state.set_reminder_titles(strings(reminders.iter().map(reminder_title)));
    state.set_reminder_details(strings(reminders.iter().map(reminder_detail)));
    state.set_reminder_enabled(ModelRc::new(VecModel::from(
        reminders.iter().map(|r| r.enabled).collect::<Vec<bool>>(),
    )));

    let app = &ctx.app;
    let chosen = dependency_habits(app, &session.draft.dependencies).unwrap_or_default();
    state.set_dependency_names(strings(chosen.iter().map(|h| h.name.clone())));
    state.set_dependency_details(strings(chosen.iter().map(habit_line)));
    let options = dependency_candidates(app, session.editing, &session.draft.dependencies)
        .unwrap_or_default();
    state.set_dependency_option_names(strings(options.iter().map(|h| h.name.clone())));
    state.set_dependency_option_details(strings(options.iter().map(habit_line)));
    session.options = options.iter().map(|h| h.id).collect();

    push_errors(state, session);
}

/// Rótulos que dependem do número de subtarefas com nome e da meta de kcal.
fn push_counts(state: &FormularioDeHabitoState<'_>, fields: &FormFields, ctx: &UiCtx) {
    let named = fields.named_subtasks().len();
    state.set_subtasks_title(subtasks_title(named).into());
    let mode = rules::goals_mode(fields.kind, fields.tracking);
    state.set_goals_mode(match mode {
        GoalsMode::Done => 0,
        GoalsMode::SubtaskCount => 1,
        GoalsMode::Numeric => 2,
        GoalsMode::Nutrition => 3,
    });
    state.set_goal_total(if named == 0 {
        String::new().into()
    } else {
        format!("de {named}").into()
    });
    let (min_label, ideal_label) = match mode {
        GoalsMode::SubtaskCount => (
            if named == 0 {
                String::new()
            } else {
                named.to_string()
            },
            if named == 0 {
                "—".to_owned()
            } else {
                format!("{named} de {named}")
            },
        ),
        GoalsMode::Nutrition => nutrition_labels(ctx),
        GoalsMode::Done | GoalsMode::Numeric => (String::new(), String::new()),
    };
    state.set_goal_min_label(min_label.into());
    state.set_goal_ideal_label(ideal_label.into());
}

/// Alimentação: metas só de leitura, de `nutrition_goal` (D5, P-F7). Sem meta, `—`.
fn nutrition_labels(ctx: &UiCtx) -> (String, String) {
    match habit_form::food_goal(&ctx.app) {
        Ok(Some(goal)) => (
            format!("{} kcal", thousands(goal.min().round() as i64)),
            format!("{} kcal", thousands(goal.ideal().round() as i64)),
        ),
        Ok(None) | Err(_) => ("—".to_owned(), "—".to_owned()),
    }
}

fn push_errors(state: &FormularioDeHabitoState<'_>, session: &Session) {
    let message = |matches: &dyn Fn(FormTarget) -> bool| -> SharedString {
        session
            .issues
            .iter()
            .find(|issue| matches(issue.target))
            .map(|issue| issue.message.clone())
            .unwrap_or_default()
            .into()
    };
    let field = |wanted: FormField| message(&|target| target == FormTarget::Field(wanted));

    state.set_error_name(field(FormField::Name));
    state.set_error_subtasks(field(FormField::Subtasks));
    state.set_error_step(field(FormField::Step));
    state.set_error_unit(field(FormField::Unit));
    state.set_error_goal_min(field(FormField::GoalMin));
    state.set_error_goal_ideal(field(FormField::GoalIdeal));
    state.set_error_weekdays(field(FormField::Weekdays));
    state.set_error_month_days(field(FormField::MonthDays));
    state.set_error_time(field(FormField::Time));
    state.set_error_start(field(FormField::StartDate));
    state.set_error_end(field(FormField::EndDate));
    state.set_error_dependencies(message(&|target| target == FormTarget::Dependencies));

    // Mensagem sem campo (um hábito por tipo, armazenamento) ou, se só há erros de campo, o
    // resumo, que fica sempre à vista no rodapé (PROVISÓRIO).
    let general = message(&|target| target == FormTarget::General);
    state.set_error_general(if !general.is_empty() {
        general
    } else if session.issues.is_empty() {
        SharedString::new()
    } else {
        "Corrija os campos destacados.".into()
    });
    state.set_scroll_section(session.scroll_section);
    state.set_scroll_token(session.scroll_token);
}

// ---------------------------------------------------------------- textos

/// Seção da tela do campo com erro, para rolar até ela: 0 identidade, 1 acompanhamento,
/// 2 metas, 3 recorrência, 4 período, 5 dependências. Sem campo (rodapé): 0.
fn section_of(target: FormTarget) -> i32 {
    match target {
        FormTarget::Field(FormField::Name) | FormTarget::General => 0,
        FormTarget::Field(FormField::Subtasks | FormField::Step | FormField::Unit) => 1,
        FormTarget::Field(FormField::GoalMin | FormField::GoalIdeal) => 2,
        FormTarget::Field(FormField::Weekdays | FormField::MonthDays | FormField::Time) => 3,
        FormTarget::Field(FormField::StartDate | FormField::EndDate) => 4,
        FormTarget::Dependencies => 5,
    }
}

fn category_label(kind: HabitKind) -> &'static str {
    match kind {
        HabitKind::Generic => "Genérico",
        HabitKind::Workout => "Treino",
        HabitKind::Food => "Alimentação",
        HabitKind::Water => "Hidratação",
        HabitKind::Reading => "Leitura",
        HabitKind::Study => "Estudos",
        HabitKind::Sleep => "Sono",
    }
}

fn frequency_label(frequency: Frequency) -> &'static str {
    match frequency {
        Frequency::Daily => "diário",
        Frequency::Weekly => "semanal",
        Frequency::Monthly => "mensal",
    }
}

/// `Subtarefas · 5 exercícios` (singular com um).
fn subtasks_title(count: usize) -> String {
    let noun = if count == 1 {
        "exercício"
    } else {
        "exercícios"
    };
    format!("Subtarefas · {count} {noun}")
}

/// Linha de um hábito nas dependências: `Genérico · diário · 13:00`.
fn habit_line(habit: &Habit) -> String {
    let mut line = format!(
        "{} · {}",
        category_label(habit.category),
        frequency_label(habit.frequency)
    );
    if let Some(time) = habit.time_of_day {
        line.push_str(" · ");
        line.push_str(&rules::format_time(time));
    }
    line
}

/// Horário do lembrete, ou `A cada 120 min · 09:00–21:00` nos por intervalo.
fn reminder_title(reminder: &ReminderDraft) -> String {
    match reminder.schedule {
        ReminderSchedule::At(time) => rules::format_time(time),
        ReminderSchedule::Interval {
            minutes,
            window_start,
            window_end,
        } => format!(
            "A cada {minutes} min · {}–{}",
            rules::format_time(window_start),
            rules::format_time(window_end)
        ),
    }
}

fn reminder_detail(reminder: &ReminderDraft) -> String {
    if reminder.only_if_pending {
        "Se ainda estiver pendente".to_owned()
    } else {
        String::new()
    }
}

#[cfg(test)]
mod tests {
    use chrono::{NaiveDate, NaiveTime};
    use ritmo_domain::habit::{HabitStatus, Weekdays};

    use super::*;

    fn t(h: u32, m: u32) -> NaiveTime {
        NaiveTime::from_hms_opt(h, m, 0).unwrap()
    }

    #[test]
    fn subtasks_title_uses_the_singular_only_for_one() {
        assert_eq!(subtasks_title(0), "Subtarefas · 0 exercícios");
        assert_eq!(subtasks_title(1), "Subtarefas · 1 exercício");
        assert_eq!(subtasks_title(5), "Subtarefas · 5 exercícios");
    }

    #[test]
    fn reminders_read_as_time_or_interval_and_the_pending_note() {
        let at = ReminderDraft {
            schedule: ReminderSchedule::At(t(18, 5)),
            only_if_pending: true,
            enabled: true,
        };
        assert_eq!(reminder_title(&at), "18:05");
        assert_eq!(reminder_detail(&at), "Se ainda estiver pendente");
        let interval = ReminderDraft {
            schedule: ReminderSchedule::Interval {
                minutes: 120,
                window_start: t(9, 0),
                window_end: t(21, 0),
            },
            only_if_pending: false,
            enabled: false,
        };
        assert_eq!(reminder_title(&interval), "A cada 120 min · 09:00–21:00");
        assert_eq!(reminder_detail(&interval), "");
    }

    #[test]
    fn a_habit_line_names_category_frequency_and_time() {
        let mut habit = Habit {
            id: HabitId(4),
            name: "Creatina".to_owned(),
            description: None,
            kind: HabitKind::Generic,
            category: HabitKind::Generic,
            icon: "cat-generic".to_owned(),
            color_index: 2,
            tracking: Tracking::Checkbox,
            unit: None,
            step_value: None,
            goal_min: None,
            goal_ideal: None,
            frequency: Frequency::Daily,
            weekdays: Weekdays::ALL,
            month_days: Vec::new(),
            time_of_day: Some(t(13, 0)),
            start_date: NaiveDate::from_ymd_opt(2026, 8, 16).unwrap(),
            end_date: None,
            auto_complete: true,
            status: HabitStatus::Active,
            sort_order: 3,
        };
        assert_eq!(habit_line(&habit), "Genérico · diário · 13:00");
        habit.time_of_day = None;
        habit.frequency = Frequency::Weekly;
        habit.category = HabitKind::Workout;
        assert_eq!(habit_line(&habit), "Treino · semanal");
    }

    #[test]
    fn errors_scroll_to_the_section_of_their_field() {
        let field = FormTarget::Field;
        assert_eq!(section_of(field(FormField::Name)), 0);
        assert_eq!(section_of(field(FormField::Subtasks)), 1);
        assert_eq!(section_of(field(FormField::Unit)), 1);
        assert_eq!(section_of(field(FormField::GoalIdeal)), 2);
        assert_eq!(section_of(field(FormField::MonthDays)), 3);
        assert_eq!(section_of(field(FormField::Time)), 3);
        assert_eq!(section_of(field(FormField::EndDate)), 4);
        assert_eq!(section_of(FormTarget::Dependencies), 5);
        assert_eq!(section_of(FormTarget::General), 0);
    }

    #[test]
    fn category_and_tracking_chips_follow_the_domain_order() {
        // A tela mostra os chips e os cartões na ordem de `HabitKind::ALL` e `Tracking::ALL`.
        let labels: Vec<&str> = HabitKind::ALL.iter().map(|k| category_label(*k)).collect();
        assert_eq!(
            labels,
            [
                "Genérico",
                "Treino",
                "Alimentação",
                "Hidratação",
                "Leitura",
                "Estudos",
                "Sono"
            ]
        );
        assert_eq!(position(&Tracking::ALL, &Tracking::Quantity), 4);
        assert_eq!(position(&HabitKind::ALL, &HabitKind::Water), 3);
    }
}
