//! Formulário de hábito (criar e editar): rascunho, carregar, candidatos de
//! dependência, salvar e salvar template. Spec: docs/telas/formulario-de-habito.md.
//!
//! As regras do rascunho (pré-preenchimento por tipo, validação P-F9) são do
//! domínio (`ritmo_domain::habit_form`). Aqui o rascunho vira `HabitWrite` e
//! passa por `habits::create_habit` / `update_habit`, que ainda validam nome,
//! ciclos de dependência (§6.5), um hábito por tipo para água e alimentação (D4)
//! e as metas de hidratação. Nada é gravado se alguma validação falhar.
//!
//! PROVISÓRIO (plano da onda 2): `Salvar` e `Criar hábito` são equivalentes
//! (P-F1); `Salvar template` exige formulário válido, grava só o template (nome =
//! nome do hábito) e não cria hábito (P-F14); dependência escolhe entre hábitos
//! ativos, exceto o próprio (P-F6).

use ritmo_domain::habit::{Habit, HabitKind, HabitStatus};
use ritmo_domain::habit_form::{FormField, FormFields, SubtaskDraft, ValidForm};
use ritmo_domain::ids::{HabitId, TemplateId};
use ritmo_domain::lifecycle::{
    HabitSnapshot, LifecycleError, SubtaskSnapshot, TemplateSnapshot, duplicate_name,
};
use ritmo_domain::nutrition::KcalGoals;
use ritmo_domain::subtasks::DependencyError;

use super::{habits, nutrition};
use crate::app::App;
use crate::error::{AppError, AppResult, Entity, ValidationError};
use crate::ports::habits::{HabitConfig, HabitWrite, ReminderDraft, SubtaskInput};
use crate::ports::templates::NewTemplate;

/// O formulário inteiro: os campos de texto e escolhas (domínio), os lembretes
/// (inclusive os por intervalo, que são só preservados, P-F5) e as dependências.
#[derive(Debug, Clone, PartialEq)]
pub struct FormDraft {
    pub fields: FormFields,
    pub reminders: Vec<ReminderDraft>,
    pub dependencies: Vec<HabitId>,
}

/// Criação pré-preenchida pelo tipo (tabela "Pré-preenchimento por tipo").
pub fn new_draft(app: &App, kind: HabitKind) -> FormDraft {
    FormDraft {
        fields: FormFields::for_kind(kind, app.today()),
        reminders: Vec::new(),
        dependencies: Vec::new(),
    }
}

fn subtask_drafts(detail: &habits::HabitDetail) -> Vec<SubtaskDraft> {
    detail
        .subtasks
        .iter()
        .map(|s| SubtaskDraft {
            id: Some(s.id),
            name: s.name.clone(),
            detail: s.detail.clone().unwrap_or_default(),
        })
        .collect()
}

/// Edição: o hábito como está (subtarefas com id, lembretes, dependências).
pub fn load_draft(app: &App, id: HabitId) -> AppResult<FormDraft> {
    let detail = habits::get_habit(app, id)?;
    Ok(FormDraft {
        fields: FormFields::from_habit(&detail.habit, subtask_drafts(&detail)),
        reminders: detail.reminders.iter().map(ReminderDraft::from).collect(),
        dependencies: detail.dependencies,
    })
}

/// Duplicar abre o formulário (PROVISÓRIO, navegacao.md): criação com a
/// configuração e as subtarefas do original, nome `<nome> (cópia)`, começando
/// hoje, sem lembretes nem dependências (como `habits::duplicate_habit`) e sem
/// término já passado.
pub fn duplicate_draft(app: &App, id: HabitId) -> AppResult<FormDraft> {
    let detail = habits::get_habit(app, id)?;
    let today = app.today();
    let mut fields = FormFields::from_habit(
        &detail.habit,
        subtask_drafts(&detail)
            .into_iter()
            .map(|s| SubtaskDraft { id: None, ..s })
            .collect(),
    );
    fields.name = duplicate_name(&detail.habit.name);
    fields.start_date = ritmo_domain::habit_form::format_date(today);
    if detail.habit.end_date.is_none_or(|end| end < today) {
        fields.end_date = String::new();
    }
    Ok(FormDraft {
        fields,
        reminders: Vec::new(),
        dependencies: Vec::new(),
    })
}

/// Template abre o formulário (PROVISÓRIO, navegacao.md): criação a partir do
/// primeiro hábito do snapshot. Template sem hábito não existe (`NotFound`).
pub fn template_draft(app: &App, id: TemplateId) -> AppResult<FormDraft> {
    let template = app
        .store()
        .template(id)?
        .ok_or_else(|| AppError::not_found(Entity::Template, id.0))?;
    let snapshot = template
        .snapshot
        .habits
        .first()
        .ok_or_else(|| AppError::not_found(Entity::Template, id.0))?;
    Ok(FormDraft {
        fields: FormFields::from_snapshot(snapshot, app.today()),
        reminders: Vec::new(),
        dependencies: Vec::new(),
    })
}

/// Hábitos que `Adicionar dependência` oferece (P-F6): ativos, não excluídos,
/// exceto o próprio (`editing`) e os que já são dependência (`chosen`). Ciclos
/// são recusados ao salvar.
pub fn dependency_candidates(
    app: &App,
    editing: Option<HabitId>,
    chosen: &[HabitId],
) -> AppResult<Vec<Habit>> {
    Ok(app
        .store()
        .habits()?
        .into_iter()
        .filter(|h| {
            h.status == HabitStatus::Active && Some(h.id) != editing && !chosen.contains(&h.id)
        })
        .collect())
}

/// Os hábitos de `ids`, na ordem dada, para a lista de dependências (qualquer
/// status: um hábito pode depender de um pausado). Id que não existe mais sai.
pub fn dependency_habits(app: &App, ids: &[HabitId]) -> AppResult<Vec<Habit>> {
    let all = app.store().habits()?;
    Ok(ids
        .iter()
        .filter_map(|id| all.iter().find(|h| h.id == *id).cloned())
        .collect())
}

/// Meta de kcal e a mínima (80%) de `nutrition_goal`, só leitura no formulário
/// de Alimentação (D5, P-F7). `None` sem meta cadastrada.
pub fn food_goal(app: &App) -> AppResult<Option<KcalGoals>> {
    Ok(nutrition::nutrition_goals(app)?.kcal_goals())
}

/// Onde a UI põe a mensagem de um problema ao salvar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FormTarget {
    Field(FormField),
    Dependencies,
    /// Sem campo próprio: um hábito por tipo, erro de armazenamento.
    General,
}

/// Um problema ao salvar, com o texto pronto para a tela.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FormIssue {
    pub target: FormTarget,
    pub message: String,
}

fn kind_exists_message(kind: HabitKind) -> String {
    match kind {
        HabitKind::Water => "Já existe um hábito de hidratação.".to_string(),
        HabitKind::Food => "Já existe um hábito de alimentação.".to_string(),
        HabitKind::Generic
        | HabitKind::Workout
        | HabitKind::Reading
        | HabitKind::Study
        | HabitKind::Sleep => "Já existe um hábito desse tipo.".to_string(),
    }
}

fn general(message: String) -> FormIssue {
    FormIssue {
        target: FormTarget::General,
        message,
    }
}

fn issue_from_app(error: AppError) -> FormIssue {
    match error {
        AppError::Validation(ValidationError::Dependency(DependencyError::Cycle(_))) => FormIssue {
            target: FormTarget::Dependencies,
            message: "Essa dependência cria um ciclo.".to_string(),
        },
        AppError::Validation(ValidationError::Dependency(DependencyError::SelfReference(_))) => {
            FormIssue {
                target: FormTarget::Dependencies,
                message: "Um hábito não pode depender dele mesmo.".to_string(),
            }
        }
        AppError::Validation(ValidationError::Lifecycle(LifecycleError::KindAlreadyExists(
            kind,
        ))) => general(kind_exists_message(kind)),
        AppError::Validation(ValidationError::EmptyName) => FormIssue {
            target: FormTarget::Field(FormField::Name),
            message: "Dê um nome ao hábito.".to_string(),
        },
        other => general(format!("Não foi possível salvar: {other}.")),
    }
}

/// Valida o rascunho (domínio). Todos os problemas de uma vez, na ordem da tela.
fn validated(draft: &FormDraft) -> Result<ValidForm, Vec<FormIssue>> {
    draft.fields.validate().map_err(|errors| {
        errors
            .into_iter()
            .map(|error| FormIssue {
                target: FormTarget::Field(error.field()),
                message: error.to_string(),
            })
            .collect()
    })
}

fn to_write(valid: ValidForm, draft: &FormDraft) -> HabitWrite {
    HabitWrite {
        config: HabitConfig {
            name: valid.name,
            description: valid.description,
            kind: valid.kind,
            category: valid.category,
            icon: valid.icon,
            color_index: valid.color_index,
            tracking: valid.tracking,
            unit: valid.unit,
            step_value: valid.step_value,
            goal_min: valid.goal_min,
            goal_ideal: valid.goal_ideal,
            frequency: valid.frequency,
            weekdays: valid.weekdays,
            month_days: valid.month_days,
            time_of_day: valid.time_of_day,
            start_date: valid.start_date,
            end_date: valid.end_date,
            auto_complete: valid.auto_complete,
        },
        subtasks: valid
            .subtasks
            .into_iter()
            .map(|s| SubtaskInput {
                id: s.id,
                name: s.name,
                detail: s.detail,
            })
            .collect(),
        dependencies: draft.dependencies.clone(),
        reminders: draft.reminders.clone(),
    }
}

/// `Salvar` / `Criar hábito`: valida e grava. `editing` = `Some` edita o hábito
/// (status, ordem e períodos não mudam); `None` cria no fim da lista. Devolve o
/// id, ou os problemas (e então nada foi gravado).
pub fn save_habit(
    app: &App,
    editing: Option<HabitId>,
    draft: &FormDraft,
) -> Result<HabitId, Vec<FormIssue>> {
    let write = to_write(validated(draft)?, draft);
    let saved = match editing {
        Some(id) => habits::update_habit(app, id, write).map(|()| id),
        None => habits::create_habit(app, write),
    };
    saved.map_err(|error| vec![issue_from_app(error)])
}

/// `Salvar template`: exige formulário válido e grava só o template (snapshot da
/// configuração e das subtarefas; nome = nome do hábito, P-F14). Não cria hábito
/// e não olha D4: o tipo só é checado ao usar o template.
pub fn save_template(app: &App, draft: &FormDraft) -> Result<TemplateId, Vec<FormIssue>> {
    let valid = validated(draft)?;
    let subtasks = match valid.tracking {
        ritmo_domain::habit::Tracking::Subtasks => valid
            .subtasks
            .iter()
            .map(|s| SubtaskSnapshot {
                name: s.name.clone(),
                detail: s.detail.clone(),
            })
            .collect(),
        ritmo_domain::habit::Tracking::Checkbox
        | ritmo_domain::habit::Tracking::Counter
        | ritmo_domain::habit::Tracking::Duration
        | ritmo_domain::habit::Tracking::Quantity => Vec::new(),
    };
    let snapshot = HabitSnapshot {
        name: valid.name.clone(),
        description: valid.description.clone(),
        kind: valid.kind,
        category: valid.category,
        icon: valid.icon.clone(),
        color_index: valid.color_index,
        tracking: valid.tracking,
        unit: valid.unit.clone(),
        step_value: valid.step_value,
        goal_min: valid.goal_min,
        goal_ideal: valid.goal_ideal,
        frequency: valid.frequency,
        weekdays: valid.weekdays,
        month_days: valid.month_days.clone(),
        time_of_day: valid.time_of_day,
        auto_complete: valid.auto_complete,
        subtasks,
    };
    app.store()
        .add_template(
            &NewTemplate {
                name: valid.name,
                description: valid.description,
                snapshot: TemplateSnapshot::new(vec![snapshot]),
            },
            app.clock().now(),
        )
        .map_err(|error| vec![issue_from_app(error)])
}

/// Para onde um cartão de tipo do Sheet Novo hábito, ou `Refeição` e `Água` do
/// Registro rápido, levam.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NewHabitTarget {
    /// Formulário de criação pré-preenchido com o tipo.
    Form(HabitKind),
    /// Sheet Nova refeição (o hábito de Alimentação já existe).
    MealSheet,
    /// Tela Hidratação (o hábito de Hidratação já existe).
    Hydration,
}

/// Decisão D4 e P-S1: alimentação e hidratação com o hábito já existente levam ao
/// registro (Nova refeição / Hidratação); sem ele, ao formulário de criação
/// (água com meta de 3.000 ml). Os outros tipos sempre levam ao formulário.
pub fn new_habit_target(app: &App, kind: HabitKind) -> AppResult<NewHabitTarget> {
    if habits::quick_log_needs_habit(app, kind)? {
        return Ok(NewHabitTarget::Form(kind));
    }
    Ok(match kind {
        HabitKind::Food => NewHabitTarget::MealSheet,
        HabitKind::Water => NewHabitTarget::Hydration,
        HabitKind::Generic
        | HabitKind::Workout
        | HabitKind::Reading
        | HabitKind::Study
        | HabitKind::Sleep => NewHabitTarget::Form(kind),
    })
}

#[cfg(test)]
mod tests {
    use ritmo_domain::habit::{Frequency, Tracking, Weekdays};
    use ritmo_domain::habit_form::FormError;
    use ritmo_domain::nutrition::Nutrient;
    use ritmo_domain::reminders::ReminderSchedule;

    use super::*;
    use crate::testing::{
        TestEnv, checkbox, date, food_habit, test_env, time, water_habit, workout,
    };

    fn named_draft(env: &TestEnv, kind: HabitKind, name: &str) -> FormDraft {
        let mut draft = new_draft(&env.app, kind);
        draft.fields.name = name.to_string();
        draft
    }

    fn save(env: &TestEnv, draft: &FormDraft) -> HabitId {
        save_habit(&env.app, None, draft).expect("salva")
    }

    fn detail(env: &TestEnv, id: HabitId) -> habits::HabitDetail {
        habits::get_habit(&env.app, id).expect("lê")
    }

    fn habit_count(env: &TestEnv) -> usize {
        env.app.store().habits().expect("lê").len()
    }

    fn fields_of(issues: &[FormIssue]) -> Vec<FormTarget> {
        issues.iter().map(|i| i.target).collect()
    }

    // Rascunho por tipo.

    #[test]
    fn a_new_draft_is_prefilled_by_kind_and_starts_today() {
        let env = test_env();
        let draft = new_draft(&env.app, HabitKind::Water);
        assert_eq!(draft.fields.kind, HabitKind::Water);
        assert_eq!(draft.fields.tracking, Tracking::Counter);
        assert_eq!(draft.fields.unit, "ml");
        assert_eq!(draft.fields.step, "250");
        assert_eq!(
            draft.fields.goal_ideal, "3000",
            "D4: água abre com 3.000 ml"
        );
        assert_eq!(draft.fields.start_date, "30/11/2026");
        assert_eq!(draft.fields.name, "");
        assert!(draft.reminders.is_empty() && draft.dependencies.is_empty());

        let workout = new_draft(&env.app, HabitKind::Workout);
        assert_eq!(workout.fields.tracking, Tracking::Subtasks);
        let food = new_draft(&env.app, HabitKind::Food);
        assert_eq!(
            (food.fields.tracking, food.fields.unit.as_str()),
            (Tracking::Quantity, "kcal")
        );
    }

    // Criar cada mecanismo.

    #[test]
    fn creates_a_checkbox_habit() {
        let env = test_env();
        let mut draft = named_draft(&env, HabitKind::Generic, "  Meditação ");
        draft.fields.description = "Dez minutos".to_string();
        draft.fields.time = "07:00".to_string();
        draft.fields.color_index = 5;
        draft.fields.icon = "flame".to_string();
        let id = save(&env, &draft);

        let habit = detail(&env, id).habit;
        assert_eq!(habit.name, "Meditação");
        assert_eq!(habit.description.as_deref(), Some("Dez minutos"));
        assert_eq!(
            (habit.kind, habit.category),
            (HabitKind::Generic, HabitKind::Generic)
        );
        assert_eq!(habit.tracking, Tracking::Checkbox);
        assert_eq!((habit.icon.as_str(), habit.color_index), ("flame", 5));
        assert_eq!(habit.time_of_day, Some(time(7, 0)));
        assert_eq!(habit.start_date, env.app.today());
        assert_eq!(habit.status, HabitStatus::Active);
        assert_eq!(
            (
                habit.unit,
                habit.step_value,
                habit.goal_min,
                habit.goal_ideal
            ),
            (None, None, None, None)
        );
    }

    #[test]
    fn creates_a_counter_habit() {
        let env = test_env();
        let mut draft = named_draft(&env, HabitKind::Generic, "Copos");
        draft.fields.set_tracking(Tracking::Counter);
        draft.fields.unit = "copos".to_string();
        draft.fields.goal_min = "6".to_string();
        draft.fields.goal_ideal = "8".to_string();
        let habit = detail(&env, save(&env, &draft)).habit;
        assert_eq!(habit.tracking, Tracking::Counter);
        assert_eq!(habit.unit.as_deref(), Some("copos"));
        assert_eq!(habit.step_value, Some(1.0));
        assert_eq!((habit.goal_min, habit.goal_ideal), (Some(6.0), Some(8.0)));
    }

    #[test]
    fn creates_a_quantity_habit() {
        let env = test_env();
        let mut draft = named_draft(&env, HabitKind::Reading, "Leitura");
        draft.fields.goal_min = "10".to_string();
        draft.fields.goal_ideal = "20".to_string();
        let habit = detail(&env, save(&env, &draft)).habit;
        assert_eq!(habit.tracking, Tracking::Quantity);
        assert_eq!(habit.unit.as_deref(), Some("páginas"));
        assert_eq!((habit.goal_min, habit.goal_ideal), (Some(10.0), Some(20.0)));
        assert_eq!(habit.category, HabitKind::Reading);
    }

    #[test]
    fn creates_a_duration_habit() {
        let env = test_env();
        let mut draft = named_draft(&env, HabitKind::Sleep, "Sono");
        draft.fields.goal_min = "7".to_string();
        draft.fields.goal_ideal = "8".to_string();
        let habit = detail(&env, save(&env, &draft)).habit;
        assert_eq!(habit.tracking, Tracking::Duration);
        assert_eq!(habit.unit.as_deref(), Some("h"));
        assert_eq!((habit.goal_min, habit.goal_ideal), (Some(7.0), Some(8.0)));
    }

    #[test]
    fn creates_a_subtasks_habit_with_ordered_subtasks_and_a_minimum() {
        let env = test_env();
        let mut draft = named_draft(&env, HabitKind::Workout, "Upper Body");
        draft.fields.subtasks = vec![
            SubtaskDraft {
                id: None,
                name: "Supino".to_string(),
                detail: "4 × 10 · 60 kg".to_string(),
            },
            SubtaskDraft::blank(),
            SubtaskDraft {
                id: None,
                name: "Remada".to_string(),
                detail: String::new(),
            },
            SubtaskDraft {
                id: None,
                name: "Rosca".to_string(),
                detail: String::new(),
            },
        ];
        draft.fields.goal_min = "2".to_string();
        draft.fields.auto_complete = false;
        draft.fields.set_frequency(Frequency::Weekly);
        draft.fields.weekdays = Weekdays(2);
        let d = detail(&env, save(&env, &draft));
        assert_eq!(d.habit.tracking, Tracking::Subtasks);
        assert_eq!(d.habit.goal_min, Some(2.0));
        assert_eq!(d.habit.goal_ideal, None);
        assert!(!d.habit.auto_complete);
        assert_eq!(
            (d.habit.frequency, d.habit.weekdays),
            (Frequency::Weekly, Weekdays(2))
        );
        let names: Vec<(&str, Option<&str>)> = d
            .subtasks
            .iter()
            .map(|s| (s.name.as_str(), s.detail.as_deref()))
            .collect();
        assert_eq!(
            names,
            vec![
                ("Supino", Some("4 × 10 · 60 kg")),
                ("Remada", None),
                ("Rosca", None)
            ],
            "ordem de inclusão, linha em branco fora"
        );
    }

    #[test]
    fn creates_a_monthly_habit_with_month_days() {
        let env = test_env();
        let mut draft = named_draft(&env, HabitKind::Generic, "Pagar contas");
        draft.fields.set_frequency(Frequency::Monthly);
        draft.fields.add_month_day("15").expect("dia");
        draft.fields.add_month_day("1").expect("dia");
        let habit = detail(&env, save(&env, &draft)).habit;
        assert_eq!(habit.frequency, Frequency::Monthly);
        assert_eq!(habit.month_days, vec![1, 15]);
    }

    #[test]
    fn creates_the_water_habit_with_the_prefilled_goal() {
        let env = test_env();
        let habit = detail(
            &env,
            save(&env, &named_draft(&env, HabitKind::Water, "Hidratação")),
        )
        .habit;
        assert_eq!(habit.kind, HabitKind::Water);
        assert_eq!(habit.unit.as_deref(), Some("ml"));
        assert_eq!(habit.step_value, Some(250.0));
        assert_eq!((habit.goal_min, habit.goal_ideal), (None, Some(3000.0)));
    }

    #[test]
    fn creates_the_food_habit_with_null_goals() {
        let env = test_env();
        let habit = detail(
            &env,
            save(&env, &named_draft(&env, HabitKind::Food, "Alimentação")),
        )
        .habit;
        assert_eq!(habit.kind, HabitKind::Food);
        assert_eq!(habit.unit.as_deref(), Some("kcal"));
        assert_eq!(
            (habit.goal_min, habit.goal_ideal, habit.step_value),
            (None, None, None)
        );
    }

    #[test]
    fn creating_goes_to_the_end_of_the_list_and_keeps_reminders_and_dependencies() {
        let env = test_env();
        let first = save(&env, &named_draft(&env, HabitKind::Generic, "A"));
        let mut draft = named_draft(&env, HabitKind::Generic, "B");
        draft.dependencies.push(first);
        draft.reminders.push(ReminderDraft {
            schedule: ReminderSchedule::At(time(18, 0)),
            only_if_pending: true,
            enabled: true,
        });
        let second = save(&env, &draft);
        let d = detail(&env, second);
        assert_eq!(d.dependencies, vec![first]);
        assert_eq!(d.reminders.len(), 1);
        assert!(d.reminders[0].only_if_pending);
        assert!(d.habit.sort_order > detail(&env, first).habit.sort_order);
    }

    #[test]
    fn switching_a_new_habit_away_from_subtasks_drops_the_typed_rows() {
        let env = test_env();
        let mut draft = named_draft(&env, HabitKind::Workout, "Treino");
        draft.fields.subtasks = vec![SubtaskDraft {
            id: None,
            name: "Supino".to_string(),
            detail: String::new(),
        }];
        draft.fields.set_tracking(Tracking::Checkbox);
        let id = save(&env, &draft);
        assert!(detail(&env, id).subtasks.is_empty());
    }

    // Validações: nada grava.

    #[test]
    fn invalid_forms_write_nothing_and_point_to_the_field() {
        let env = test_env();
        let mut draft = named_draft(&env, HabitKind::Reading, "");
        draft.fields.goal_ideal = String::new();
        draft.fields.set_frequency(Frequency::Monthly);
        draft.fields.end_date = "01/01/2020".to_string();
        let issues = save_habit(&env.app, None, &draft).expect_err("rejeita");
        assert_eq!(
            fields_of(&issues),
            vec![
                FormTarget::Field(FormField::Name),
                FormTarget::Field(FormField::GoalIdeal),
                FormTarget::Field(FormField::MonthDays),
                FormTarget::Field(FormField::EndDate),
            ]
        );
        assert_eq!(issues[0].message, FormError::EmptyName.to_string());
        assert_eq!(habit_count(&env), 0, "nada foi gravado");
    }

    #[test]
    fn each_extra_validation_blocks_saving() {
        let env = test_env();
        let cases: Vec<(FormDraft, FormField)> = {
            let mut cases = Vec::new();

            let mut d = named_draft(&env, HabitKind::Workout, "Treino");
            d.fields.subtasks.clear();
            cases.push((d, FormField::Subtasks));

            let mut d = named_draft(&env, HabitKind::Reading, "Ler");
            d.fields.goal_min = "30".to_string();
            d.fields.goal_ideal = "20".to_string();
            cases.push((d, FormField::GoalMin));

            let mut d = named_draft(&env, HabitKind::Generic, "Ler");
            d.fields.set_frequency(Frequency::Weekly);
            d.fields.weekdays = Weekdays(0);
            cases.push((d, FormField::Weekdays));

            let mut d = named_draft(&env, HabitKind::Reading, "Ler");
            d.fields.goal_ideal = "20".to_string();
            d.fields.step = "0".to_string();
            cases.push((d, FormField::Step));

            let mut d = named_draft(&env, HabitKind::Reading, "Ler");
            d.fields.goal_ideal = "20".to_string();
            d.fields.unit = "  ".to_string();
            cases.push((d, FormField::Unit));

            let mut d = named_draft(&env, HabitKind::Generic, "Ler");
            d.fields.time = "9h".to_string();
            cases.push((d, FormField::Time));

            let mut d = named_draft(&env, HabitKind::Generic, "Ler");
            d.fields.start_date = String::new();
            cases.push((d, FormField::StartDate));

            let mut d = named_draft(&env, HabitKind::Generic, "Ler");
            d.fields.end_date = "29/11/2026".to_string();
            cases.push((d, FormField::EndDate));
            cases
        };
        for (draft, field) in cases {
            let issues = save_habit(&env.app, None, &draft).expect_err("rejeita");
            assert_eq!(fields_of(&issues), vec![FormTarget::Field(field)]);
        }
        assert_eq!(habit_count(&env), 0);
    }

    #[test]
    fn a_second_water_or_food_habit_is_refused_with_a_general_message() {
        let env = test_env();
        save(&env, &named_draft(&env, HabitKind::Water, "Hidratação"));
        save(&env, &named_draft(&env, HabitKind::Food, "Alimentação"));

        let issues = save_habit(
            &env.app,
            None,
            &named_draft(&env, HabitKind::Water, "Água 2"),
        )
        .expect_err("rejeita");
        assert_eq!(
            issues,
            vec![FormIssue {
                target: FormTarget::General,
                message: "Já existe um hábito de hidratação.".to_string()
            }]
        );
        let issues = save_habit(
            &env.app,
            None,
            &named_draft(&env, HabitKind::Food, "Comida"),
        )
        .expect_err("rejeita");
        assert_eq!(issues[0].message, "Já existe um hábito de alimentação.");
        assert_eq!(habit_count(&env), 2);
    }

    #[test]
    fn a_paused_water_habit_still_blocks_a_new_one() {
        let env = test_env();
        let water = save(&env, &named_draft(&env, HabitKind::Water, "Hidratação"));
        habits::pause_habit(&env.app, water).expect("pausa");
        assert!(
            save_habit(
                &env.app,
                None,
                &named_draft(&env, HabitKind::Water, "Água 2")
            )
            .is_err()
        );
    }

    // Editar.

    #[test]
    fn editing_loads_the_habit_and_persists_the_change() {
        let env = test_env();
        let id = habits::create_habit(
            &env.app,
            workout("Upper Body", &["Supino", "Remada", "Rosca"]),
        )
        .expect("cria");
        let mut draft = load_draft(&env.app, id).expect("carrega");
        assert_eq!(draft.fields.name, "Upper Body");
        assert_eq!(draft.fields.subtasks.len(), 3);
        assert!(draft.fields.subtasks.iter().all(|s| s.id.is_some()));

        draft.fields.name = "Upper Body A".to_string();
        draft.fields.goal_min = "2".to_string();
        draft.fields.subtasks[1].name = "Remada curvada".to_string();
        draft.fields.subtasks[1].detail = "4 × 10".to_string();
        draft.fields.subtasks.remove(2);
        draft.fields.color_index = 4;
        draft.fields.time = "18:30".to_string();
        assert_eq!(save_habit(&env.app, Some(id), &draft), Ok(id));

        let d = detail(&env, id);
        assert_eq!(d.habit.name, "Upper Body A");
        assert_eq!(d.habit.goal_min, Some(2.0));
        assert_eq!(d.habit.color_index, 4);
        assert_eq!(d.habit.time_of_day, Some(time(18, 30)));
        assert_eq!(d.subtasks.len(), 2);
        assert_eq!(d.subtasks[1].name, "Remada curvada");
        assert_eq!(d.subtasks[1].detail.as_deref(), Some("4 × 10"));
        assert_eq!(habit_count(&env), 1, "editar não cria");
    }

    #[test]
    fn editing_keeps_subtask_ids_status_and_interval_reminders() {
        let env = test_env();
        let mut write = workout("Upper", &["Supino", "Remada"]);
        write.reminders = vec![ReminderDraft {
            schedule: ReminderSchedule::Interval {
                minutes: 120,
                window_start: time(9, 0),
                window_end: time(21, 0),
            },
            only_if_pending: true,
            enabled: true,
        }];
        let id = habits::create_habit(&env.app, write).expect("cria");
        habits::pause_habit(&env.app, id).expect("pausa");
        let before = detail(&env, id);

        let mut draft = load_draft(&env.app, id).expect("carrega");
        draft.fields.name = "Upper 2".to_string();
        save_habit(&env.app, Some(id), &draft).expect("salva");

        let after = detail(&env, id);
        assert_eq!(
            after.subtasks.iter().map(|s| s.id).collect::<Vec<_>>(),
            before.subtasks.iter().map(|s| s.id).collect::<Vec<_>>(),
            "ids mantidos: os registros das subtarefas ficam"
        );
        assert_eq!(after.habit.status, HabitStatus::Paused);
        assert_eq!(after.reminders.len(), 1);
        assert_eq!(after.reminders[0].schedule, before.reminders[0].schedule);
        assert!(after.reminders[0].only_if_pending);
    }

    #[test]
    fn editing_can_toggle_reminders_and_add_one_at_a_time() {
        let env = test_env();
        let id = habits::create_habit(&env.app, checkbox("Ler")).expect("cria");
        let mut draft = load_draft(&env.app, id).expect("carrega");
        draft.reminders.push(ReminderDraft::at(time(8, 0)));
        draft.reminders.push(ReminderDraft {
            schedule: ReminderSchedule::At(time(21, 0)),
            only_if_pending: true,
            enabled: false,
        });
        save_habit(&env.app, Some(id), &draft).expect("salva");
        let reminders = detail(&env, id).reminders;
        assert_eq!(reminders.len(), 2);
        assert!(reminders[0].enabled && !reminders[0].only_if_pending);
        assert!(!reminders[1].enabled && reminders[1].only_if_pending);
    }

    #[test]
    fn editing_an_unknown_habit_fails_to_load_and_to_save() {
        let env = test_env();
        assert_eq!(
            load_draft(&env.app, HabitId(9)),
            Err(AppError::not_found(Entity::Habit, 9))
        );
        let issues = save_habit(
            &env.app,
            Some(HabitId(9)),
            &named_draft(&env, HabitKind::Generic, "X"),
        )
        .expect_err("rejeita");
        assert_eq!(fields_of(&issues), vec![FormTarget::General]);
        assert_eq!(habit_count(&env), 0);
    }

    #[test]
    fn editing_the_water_habit_keeps_it_valid_and_the_food_habit_goals_null() {
        let env = test_env();
        let water = habits::create_habit(&env.app, water_habit()).expect("cria");
        let food = habits::create_habit(&env.app, food_habit()).expect("cria");

        let mut draft = load_draft(&env.app, water).expect("carrega");
        assert_eq!(
            (
                draft.fields.goal_min.as_str(),
                draft.fields.goal_ideal.as_str()
            ),
            ("2400", "3000")
        );
        draft.fields.goal_ideal = "3.500".to_string();
        save_habit(&env.app, Some(water), &draft).expect("salva");
        assert_eq!(detail(&env, water).habit.goal_ideal, Some(3500.0));

        draft.fields.goal_min = "4000".to_string();
        assert!(
            save_habit(&env.app, Some(water), &draft).is_err(),
            "mínima acima da ideal"
        );
        assert_eq!(detail(&env, water).habit.goal_min, Some(2400.0));

        let mut draft = load_draft(&env.app, food).expect("carrega");
        draft.fields.name = "Comida".to_string();
        save_habit(&env.app, Some(food), &draft).expect("salva");
        let habit = detail(&env, food).habit;
        assert_eq!(habit.name, "Comida");
        assert_eq!((habit.goal_min, habit.goal_ideal), (None, None));
    }

    #[test]
    fn changing_the_mechanism_of_a_habit_with_records_is_allowed() {
        let env = test_env();
        let id = habits::create_habit(&env.app, checkbox("Ler")).expect("cria");
        crate::usecases::checkin::toggle_checkbox(&env.app, id, env.app.today()).expect("marca");
        let mut draft = load_draft(&env.app, id).expect("carrega");
        draft.fields.set_tracking(Tracking::Quantity);
        draft.fields.unit = "páginas".to_string();
        draft.fields.goal_ideal = "20".to_string();
        save_habit(&env.app, Some(id), &draft).expect("salva");
        assert_eq!(detail(&env, id).habit.tracking, Tracking::Quantity);
        assert!(
            env.app
                .store()
                .habit_log(id, env.app.today())
                .expect("lê")
                .is_some(),
            "o registro fica como está (P-F12)"
        );
    }

    // Dependências.

    #[test]
    fn dependency_candidates_are_active_habits_but_not_itself_or_the_chosen() {
        let env = test_env();
        let a = habits::create_habit(&env.app, checkbox("A")).expect("cria");
        let b = habits::create_habit(&env.app, checkbox("B")).expect("cria");
        let c = habits::create_habit(&env.app, checkbox("C")).expect("cria");
        let paused = habits::create_habit(&env.app, checkbox("Pausado")).expect("cria");
        habits::pause_habit(&env.app, paused).expect("pausa");
        let archived = habits::create_habit(&env.app, checkbox("Arquivado")).expect("cria");
        habits::archive_habit(&env.app, archived).expect("arquiva");
        let deleted = habits::create_habit(&env.app, checkbox("Excluído")).expect("cria");
        habits::delete_habit(&env.app, deleted).expect("exclui");

        let ids = |list: Vec<Habit>| -> Vec<HabitId> { list.iter().map(|h| h.id).collect() };
        assert_eq!(
            ids(dependency_candidates(&env.app, None, &[]).expect("lê")),
            vec![a, b, c]
        );
        assert_eq!(
            ids(dependency_candidates(&env.app, Some(a), &[]).expect("lê")),
            vec![b, c]
        );
        assert_eq!(
            ids(dependency_candidates(&env.app, Some(a), &[b]).expect("lê")),
            vec![c]
        );
    }

    #[test]
    fn chosen_dependencies_keep_their_order_and_survive_a_paused_habit() {
        let env = test_env();
        let a = habits::create_habit(&env.app, checkbox("A")).expect("cria");
        let b = habits::create_habit(&env.app, checkbox("B")).expect("cria");
        habits::pause_habit(&env.app, b).expect("pausa");
        let names: Vec<String> = dependency_habits(&env.app, &[b, a, HabitId(99)])
            .expect("lê")
            .into_iter()
            .map(|h| h.name)
            .collect();
        assert_eq!(names, vec!["B", "A"], "ordem dada, id inexistente sai");
    }

    #[test]
    fn a_dependency_cycle_is_refused_on_the_dependencies_field() {
        let env = test_env();
        let a = habits::create_habit(&env.app, checkbox("A")).expect("cria");
        let mut b_draft = named_draft(&env, HabitKind::Generic, "B");
        b_draft.dependencies.push(a);
        let b = save(&env, &b_draft);

        let mut a_draft = load_draft(&env.app, a).expect("carrega");
        a_draft.dependencies.push(b);
        let issues = save_habit(&env.app, Some(a), &a_draft).expect_err("rejeita");
        assert_eq!(
            issues,
            vec![FormIssue {
                target: FormTarget::Dependencies,
                message: "Essa dependência cria um ciclo.".to_string()
            }]
        );
        assert!(detail(&env, a).dependencies.is_empty(), "nada foi gravado");
    }

    #[test]
    fn dependencies_can_be_removed_on_edit() {
        let env = test_env();
        let a = habits::create_habit(&env.app, checkbox("A")).expect("cria");
        let mut b_draft = named_draft(&env, HabitKind::Generic, "B");
        b_draft.dependencies.push(a);
        let b = save(&env, &b_draft);
        let mut draft = load_draft(&env.app, b).expect("carrega");
        assert_eq!(draft.dependencies, vec![a]);
        draft.dependencies.clear();
        save_habit(&env.app, Some(b), &draft).expect("salva");
        assert!(detail(&env, b).dependencies.is_empty());
    }

    // Template.

    #[test]
    fn save_template_stores_only_the_template_named_after_the_habit() {
        let env = test_env();
        let mut draft = named_draft(&env, HabitKind::Workout, "Upper Body");
        draft.fields.description = "Peito e costas".to_string();
        draft.fields.subtasks = vec![
            SubtaskDraft {
                id: None,
                name: "Supino".to_string(),
                detail: "4 × 10".to_string(),
            },
            SubtaskDraft {
                id: None,
                name: "Remada".to_string(),
                detail: String::new(),
            },
        ];
        draft.fields.goal_min = "1".to_string();
        let id = save_template(&env.app, &draft).expect("salva");

        assert_eq!(habit_count(&env), 0, "não cria o hábito");
        let template = env.app.store().template(id).expect("lê").expect("existe");
        assert_eq!(template.name, "Upper Body");
        assert_eq!(template.description.as_deref(), Some("Peito e costas"));
        assert!(!template.builtin);
        let snapshot = &template.snapshot.habits[0];
        assert_eq!(
            (snapshot.kind, snapshot.tracking),
            (HabitKind::Workout, Tracking::Subtasks)
        );
        assert_eq!(snapshot.goal_min, Some(1.0));
        assert_eq!(snapshot.subtasks.len(), 2);
        assert_eq!(snapshot.subtasks[0].detail.as_deref(), Some("4 × 10"));
    }

    #[test]
    fn save_template_needs_a_valid_form() {
        let env = test_env();
        let issues = save_template(&env.app, &named_draft(&env, HabitKind::Generic, " "))
            .expect_err("rejeita");
        assert_eq!(fields_of(&issues), vec![FormTarget::Field(FormField::Name)]);
        assert!(env.app.store().templates().expect("lê").is_empty());
    }

    #[test]
    fn a_saved_template_can_be_used_and_then_opens_as_a_creation_draft() {
        let env = test_env();
        let mut draft = named_draft(&env, HabitKind::Reading, "Leitura");
        draft.fields.goal_ideal = "20".to_string();
        let id = save_template(&env.app, &draft).expect("salva");

        let from_template = template_draft(&env.app, id).expect("carrega");
        assert_eq!(from_template.fields.name, "Leitura");
        assert_eq!(from_template.fields.goal_ideal, "20");
        assert_eq!(from_template.fields.start_date, "30/11/2026");
        assert!(save_habit(&env.app, None, &from_template).is_ok());
        assert_eq!(
            template_draft(&env.app, TemplateId(77)),
            Err(AppError::not_found(Entity::Template, 77))
        );
        let created = habits::use_template(&env.app, id).expect("usa");
        assert_eq!(created.len(), 1);
    }

    #[test]
    fn saving_a_template_of_a_kind_that_already_exists_is_allowed() {
        let env = test_env();
        save(&env, &named_draft(&env, HabitKind::Water, "Hidratação"));
        assert!(save_template(&env.app, &named_draft(&env, HabitKind::Water, "Água")).is_ok());
    }

    // Duplicar.

    #[test]
    fn duplicate_draft_copies_the_habit_without_ids_reminders_or_dependencies() {
        let env = test_env();
        let a = habits::create_habit(&env.app, checkbox("A")).expect("cria");
        let mut write = workout("Upper", &["Supino", "Remada"]);
        write.config.start_date = date(2026, 8, 16);
        write.config.end_date = Some(date(2026, 9, 1));
        write.reminders = vec![ReminderDraft::at(time(8, 0))];
        write.dependencies = vec![a];
        let id = habits::create_habit(&env.app, write).expect("cria");

        let draft = duplicate_draft(&env.app, id).expect("carrega");
        assert_eq!(draft.fields.name, "Upper (cópia)");
        assert_eq!(draft.fields.start_date, "30/11/2026");
        assert_eq!(draft.fields.end_date, "", "término passado não vai");
        assert!(draft.fields.subtasks.iter().all(|s| s.id.is_none()));
        assert_eq!(draft.fields.subtasks.len(), 2);
        assert!(draft.reminders.is_empty() && draft.dependencies.is_empty());

        let copy = save(&env, &draft);
        assert_ne!(copy, id);
        assert_eq!(detail(&env, copy).subtasks.len(), 2);
    }

    #[test]
    fn duplicate_draft_keeps_a_future_end_date() {
        let env = test_env();
        let mut write = checkbox("A");
        write.config.end_date = Some(date(2027, 1, 31));
        let id = habits::create_habit(&env.app, write).expect("cria");
        assert_eq!(
            duplicate_draft(&env.app, id)
                .expect("carrega")
                .fields
                .end_date,
            "31/01/2027"
        );
    }

    // Registro rápido e cartões do sheet (D4, P-S1).

    #[test]
    fn quick_targets_follow_whether_the_habit_exists() {
        let env = test_env();
        let target = |kind| new_habit_target(&env.app, kind).expect("lê");
        assert_eq!(
            target(HabitKind::Food),
            NewHabitTarget::Form(HabitKind::Food)
        );
        assert_eq!(
            target(HabitKind::Water),
            NewHabitTarget::Form(HabitKind::Water)
        );
        assert_eq!(
            target(HabitKind::Workout),
            NewHabitTarget::Form(HabitKind::Workout)
        );

        habits::create_habit(&env.app, food_habit()).expect("cria");
        assert_eq!(target(HabitKind::Food), NewHabitTarget::MealSheet);
        assert_eq!(
            target(HabitKind::Water),
            NewHabitTarget::Form(HabitKind::Water)
        );

        habits::create_habit(&env.app, water_habit()).expect("cria");
        assert_eq!(target(HabitKind::Water), NewHabitTarget::Hydration);
        for kind in [
            HabitKind::Generic,
            HabitKind::Workout,
            HabitKind::Reading,
            HabitKind::Study,
            HabitKind::Sleep,
        ] {
            assert_eq!(target(kind), NewHabitTarget::Form(kind), "{kind:?}");
        }
    }

    #[test]
    fn a_paused_or_archived_water_habit_still_counts_as_existing() {
        let env = test_env();
        let water = habits::create_habit(&env.app, water_habit()).expect("cria");
        habits::archive_habit(&env.app, water).expect("arquiva");
        assert_eq!(
            new_habit_target(&env.app, HabitKind::Water).expect("lê"),
            NewHabitTarget::Hydration
        );
    }

    // Alimentação: meta só leitura.

    #[test]
    fn the_food_goal_comes_from_nutrition_goal_with_the_eighty_percent_minimum() {
        let env = test_env();
        assert_eq!(
            food_goal(&env.app).expect("lê"),
            None,
            "sem meta cadastrada"
        );
        nutrition::set_nutrition_goal(&env.app, Nutrient::Kcal, Some(2400.0)).expect("meta");
        let goal = food_goal(&env.app).expect("lê").expect("tem meta");
        assert_eq!((goal.ideal(), goal.min()), (2400.0, 1920.0));
    }
}
