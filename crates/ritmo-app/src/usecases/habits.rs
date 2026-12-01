//! Hábitos: criar, editar, listar, duplicar, pausar/arquivar/retomar/restaurar,
//! excluir, reordenar e templates.
//!
//! Validações antes de gravar (nada é gravado se uma falhar): nome, subtarefas
//! e metas (§5.8), semanal com ao menos um dia, ciclos de dependência (§6.5) e
//! um hábito por tipo para água e alimentação (D4). Em alimentação as metas do
//! hábito ficam nulas (D5).
//!
//! PROVISÓRIO (onda 1): o tipo de um hábito de água ou alimentação não muda
//! (os registros de água e refeição pertencem a ele), e editar `start_date`
//! não mexe nos períodos de status.

use std::collections::HashMap;

use chrono::{Days, NaiveDate};
use ritmo_domain::habit::{Frequency, Habit, HabitKind, HabitStatus, StatusPeriod};
use ritmo_domain::ids::{HabitId, TemplateId};
use ritmo_domain::lifecycle::{
    HabitSnapshot, LifecycleAction, SubtaskSnapshot, TemplateSnapshot, apply_action,
    can_modify_template, deletion_dialog_count, duplicate, ensure_kind_available, initial_period,
    instantiate_template, is_singleton_kind, quick_log_requires_creation,
};
use ritmo_domain::nutrition::Nutrient;
use ritmo_domain::rate::completion_rate;
use ritmo_domain::reminders::Reminder;
use ritmo_domain::state::{DayTiming, HabitDayState};
use ritmo_domain::subtasks::{DependencyEdge, validate_dependencies, validate_subtask_config};
use ritmo_domain::water::{WaterError, WaterGoals};

use super::engine::{RangeData, require_habit};
use super::reminders;
use crate::app::App;
use crate::error::{AppError, AppResult, Entity, ValidationError};
use crate::ports::habits::{
    HabitConfig, HabitWrite, NewHabitRecord, ReminderDraft, Subtask, SubtaskInput,
};
use crate::ports::templates::{NewTemplate, Template};

/// Tudo de um hábito para a tela de detalhe e o formulário de edição.
#[derive(Debug, Clone, PartialEq)]
pub struct HabitDetail {
    pub habit: Habit,
    pub subtasks: Vec<Subtask>,
    /// Hábitos dos quais este depende.
    pub dependencies: Vec<HabitId>,
    pub reminders: Vec<Reminder>,
    /// Períodos de status; o aberto traz "Pausado desde ..." em `from`.
    pub periods: Vec<StatusPeriod>,
}

impl HabitDetail {
    /// O hábito como formulário, para editar e gravar de volta.
    pub fn to_write(&self) -> HabitWrite {
        HabitWrite {
            config: HabitConfig::from_habit(&self.habit),
            subtasks: self
                .subtasks
                .iter()
                .map(|s| SubtaskInput {
                    id: Some(s.id),
                    name: s.name.clone(),
                    detail: s.detail.clone(),
                })
                .collect(),
            dependencies: self.dependencies.clone(),
            reminders: self.reminders.iter().map(ReminderDraft::from).collect(),
        }
    }
}

/// Valida e normaliza o formulário. `editing` é o hábito sendo editado.
fn prepare(app: &App, mut write: HabitWrite, editing: Option<&Habit>) -> AppResult<HabitWrite> {
    let store = app.store();
    let config = &mut write.config;

    let name = config.name.trim().to_string();
    if name.is_empty() {
        return Err(ValidationError::EmptyName.into());
    }
    config.name = name;

    // Decisão D5: em alimentação as metas ficam no `nutrition_goal`.
    if config.kind == HabitKind::Food {
        config.goal_min = None;
        config.goal_ideal = None;
    }

    if config.frequency == Frequency::Weekly && config.weekdays.0 & 0b0111_1111 == 0 {
        return Err(ValidationError::NoWeekdays.into());
    }
    validate_subtask_config(
        config.tracking,
        write.subtasks.len(),
        config.goal_min,
        config.goal_ideal,
    )?;
    for reminder in &write.reminders {
        reminder.schedule.validate()?;
    }

    if config.kind == HabitKind::Water {
        // Meta de hidratação: ideal obrigatória, mínima até a ideal (D3).
        let ideal = config.goal_ideal.ok_or(WaterError::MissingGoal)?;
        WaterGoals::new(
            ideal.round() as i64,
            config.goal_min.map(|m| m.round() as i64),
        )?;
    }

    let habits = store.habits()?;
    match editing {
        None => {
            let kinds: Vec<HabitKind> = habits.iter().map(|h| h.kind).collect();
            ensure_kind_available(&kinds, config.kind)?;
        }
        Some(current) => {
            let changed = current.kind != config.kind;
            if changed && (is_singleton_kind(current.kind) || is_singleton_kind(config.kind)) {
                return Err(ValidationError::KindChangeNotAllowed.into());
            }
        }
    }

    // Dependências: existem, sem autorreferência nem ciclo. As arestas do
    // próprio hábito, que estão sendo substituídas, ficam de fora.
    for depends_on in &write.dependencies {
        if !habits.iter().any(|h| h.id == *depends_on) {
            return Err(AppError::not_found(Entity::Habit, depends_on.0));
        }
    }
    let own = editing.map(|h| h.id);
    let existing: Vec<DependencyEdge> = store
        .all_dependencies()?
        .into_iter()
        .filter(|edge| Some(edge.habit) != own)
        .collect();
    // Autorreferência só é possível ao editar (o hábito novo ainda não tem id).
    if let Some(id) = own {
        let new_edges: Vec<DependencyEdge> = write
            .dependencies
            .iter()
            .map(|depends_on| DependencyEdge {
                habit: id,
                depends_on: *depends_on,
            })
            .collect();
        validate_dependencies(&existing, &new_edges)?;
    }
    Ok(write)
}

fn next_sort_order(habits: &[Habit]) -> i64 {
    habits
        .iter()
        .map(|h| h.sort_order)
        .max()
        .map_or(0, |max| max + 1)
}

fn subtask_snapshots(subtasks: &[Subtask]) -> Vec<SubtaskSnapshot> {
    subtasks
        .iter()
        .map(|s| SubtaskSnapshot {
            name: s.name.clone(),
            detail: s.detail.clone(),
        })
        .collect()
}

/// Cria o hábito: `habit`, o período `active` a partir de `start_date`
/// (PROVISÓRIO), subtarefas, dependências e lembretes, numa transação. Vai
/// para o fim da lista.
pub fn create_habit(app: &App, write: HabitWrite) -> AppResult<HabitId> {
    let write = prepare(app, write, None)?;
    let store = app.store();
    let record = NewHabitRecord {
        initial_period: initial_period(write.config.start_date),
        sort_order: next_sort_order(&store.habits()?),
        write,
    };
    let ids = store.create_habits(&[record], app.clock().now())?;
    reminders::refresh(app);
    ids.first()
        .copied()
        .ok_or_else(|| AppError::Storage("create_habits não devolveu id".to_string()))
}

/// Edita o hábito. Subtarefas com id são mantidas (e os registros delas);
/// as que saem apagam os registros. Status, ordem e períodos não mudam.
pub fn update_habit(app: &App, id: HabitId, write: HabitWrite) -> AppResult<()> {
    let current = require_habit(app, id)?;
    let write = prepare(app, write, Some(&current))?;
    app.store().update_habit(id, &write, app.clock().now())?;
    reminders::refresh(app);
    Ok(())
}

/// Hábito com subtarefas, dependências, lembretes e períodos.
pub fn get_habit(app: &App, id: HabitId) -> AppResult<HabitDetail> {
    let habit = require_habit(app, id)?;
    let store = app.store();
    Ok(HabitDetail {
        subtasks: store.subtasks(id)?,
        dependencies: store
            .dependencies(id)?
            .iter()
            .map(|e| e.depends_on)
            .collect(),
        reminders: store.reminders(id)?,
        periods: store.status_periods(id)?,
        habit,
    })
}

/// Hábitos de um status, na ordem manual. `habit.status` é o cache do período
/// aberto (D1).
pub fn list_habits(app: &App, status: HabitStatus) -> AppResult<Vec<Habit>> {
    Ok(app
        .store()
        .habits()?
        .into_iter()
        .filter(|h| h.status == status)
        .collect())
}

/// Dias das mini-barras da lista de Hábitos, de hoje para trás (PROVISÓRIO
/// sessão C, P7).
pub const SPARK_DAYS: usize = 14;

/// Janela da taxa de conclusão da lista de Hábitos, em dias, contando hoje
/// (PROVISÓRIO sessão C, P11).
pub const RATE_DAYS: u64 = 30;

/// Uma linha da lista de Hábitos (gerenciamento): o hábito e o que a lista
/// mostra dele.
#[derive(Debug, Clone, PartialEq)]
pub struct HabitListItem {
    pub habit: Habit,
    pub subtasks_total: u32,
    /// Desde quando vale o status atual (`from` do período aberto): "Pausado
    /// desde 12 nov", "Arquivado em 14 set".
    pub status_since: Option<NaiveDate>,
    /// Estado nos últimos `SPARK_DAYS` dias, do mais antigo ao de hoje. Dia
    /// fora de qualquer período ativo é `Unscheduled`, inclusive em pausados e
    /// arquivados (P7).
    pub last_days: [HabitDayState; SPARK_DAYS],
    /// Taxa de conclusão de `RATE_DAYS` dias, 0..=100 (P11). `None` = sem dia
    /// contável.
    pub rate_30: Option<u8>,
}

/// Quantos hábitos há em cada status.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StatusCounts {
    pub active: usize,
    pub paused: usize,
    pub archived: usize,
}

/// A lista de Hábitos de uma vez: todos os hábitos (ativos, pausados e
/// arquivados), na ordem manual.
#[derive(Debug, Clone, PartialEq)]
pub struct HabitsOverview {
    pub items: Vec<HabitListItem>,
    /// Meta de kcal de `nutrition_goal` (D5), para o selo do hábito de
    /// alimentação.
    pub kcal_goal: Option<f64>,
}

impl HabitsOverview {
    pub fn counts(&self) -> StatusCounts {
        let count = |status| {
            self.items
                .iter()
                .filter(|item| item.habit.status == status)
                .count()
        };
        StatusCounts {
            active: count(HabitStatus::Active),
            paused: count(HabitStatus::Paused),
            archived: count(HabitStatus::Archived),
        }
    }
}

/// Visão da lista de Hábitos: estados dos últimos 14 dias e taxa de 30 dias de
/// cada hábito, calculados com o domínio numa só leitura (PROVISÓRIO sessão C).
/// Filtros (aba, categoria, tipo, busca) são da tela.
pub fn habits_overview(app: &App, today: NaiveDate) -> AppResult<HabitsOverview> {
    let from = today
        .checked_sub_days(Days::new(RATE_DAYS - 1))
        .unwrap_or(today);
    let data = RangeData::load(app, from, today)?;

    let mut since: HashMap<HabitId, NaiveDate> = HashMap::new();
    for (id, period) in app.store().all_status_periods()? {
        if period.to.is_none() {
            since.insert(id, period.from);
        }
    }

    let mut items = Vec::with_capacity(data.habits().len());
    for habit in data.habits() {
        let mut window = Vec::new();
        let mut subtasks_total = 0;
        for date in from.iter_days().take_while(|date| *date <= today) {
            let eval = data.evaluate(habit, date, today);
            subtasks_total = eval.subtasks_total;
            window.push((eval.outcome.state, DayTiming::of(date, today)));
        }
        let mut last_days = [HabitDayState::Unscheduled; SPARK_DAYS];
        for (slot, (state, _)) in last_days.iter_mut().rev().zip(window.iter().rev()) {
            *slot = *state;
        }
        items.push(HabitListItem {
            habit: habit.clone(),
            subtasks_total,
            status_since: since.get(&habit.id).copied(),
            last_days,
            rate_30: completion_rate(window.iter().copied())
                .map(|rate| (rate * 100.0).round().clamp(0.0, 100.0) as u8),
        });
    }
    Ok(HabitsOverview {
        items,
        kcal_goal: app.store().nutrition_goals()?.target(Nutrient::Kcal),
    })
}

/// Duplica: configuração e subtarefas, nome "<nome> (cópia)", sem registros,
/// lembretes nem dependências (PROVISÓRIO). Água e alimentação não duplicam (D4).
pub fn duplicate_habit(app: &App, id: HabitId) -> AppResult<HabitId> {
    let original = require_habit(app, id)?;
    let store = app.store();
    let subtasks = subtask_snapshots(&store.subtasks(id)?);
    let habits = store.habits()?;
    let kinds: Vec<HabitKind> = habits.iter().map(|h| h.kind).collect();

    let new = duplicate(
        &original,
        &subtasks,
        &kinds,
        next_sort_order(&habits),
        app.today(),
    )?;
    let record = NewHabitRecord {
        write: HabitWrite::from_new_habit(&new),
        sort_order: new.sort_order,
        initial_period: new.initial_period,
    };
    let ids = store.create_habits(&[record], app.clock().now())?;
    reminders::refresh(app);
    ids.first()
        .copied()
        .ok_or_else(|| AppError::Storage("create_habits não devolveu id".to_string()))
}

/// Pausar, retomar, arquivar ou restaurar (domínio `lifecycle`): fecha o
/// período aberto em `hoje − 1` e abre o novo a partir de hoje, e atualiza o
/// cache `habit.status`, numa transação. Transição inválida é erro.
pub fn change_status(app: &App, id: HabitId, action: LifecycleAction) -> AppResult<()> {
    require_habit(app, id)?;
    let store = app.store();
    let periods = apply_action(&store.status_periods(id)?, action, app.today())?;
    store.save_status_periods(id, &periods, app.clock().now())?;
    reminders::refresh(app);
    Ok(())
}

pub fn pause_habit(app: &App, id: HabitId) -> AppResult<()> {
    change_status(app, id, LifecycleAction::Pause)
}

pub fn resume_habit(app: &App, id: HabitId) -> AppResult<()> {
    change_status(app, id, LifecycleAction::Resume)
}

pub fn archive_habit(app: &App, id: HabitId) -> AppResult<()> {
    change_status(app, id, LifecycleAction::Archive)
}

pub fn restore_habit(app: &App, id: HabitId) -> AppResult<()> {
    change_status(app, id, LifecycleAction::Restore)
}

/// Número do diálogo de exclusão: só os registros que o cascade apaga.
pub fn deletion_count(app: &App, id: HabitId) -> AppResult<usize> {
    let habit = require_habit(app, id)?;
    Ok(deletion_dialog_count(
        habit.kind,
        app.store().record_counts(id)?,
    ))
}

/// Exclui o hábito e tudo que depende dele (cascade) e cancela os alarmes
/// dele. A confirmação é da UI.
pub fn delete_habit(app: &App, id: HabitId) -> AppResult<()> {
    if !app.store().delete_habit(id)? {
        return Err(AppError::not_found(Entity::Habit, id.0));
    }
    reminders::refresh(app);
    Ok(())
}

/// Ordem manual da lista de Hábitos: `sort_order = índice`.
pub fn reorder_habits(app: &App, ordered: &[HabitId]) -> AppResult<()> {
    app.store().set_habit_order(ordered)
}

/// "Registro rápido" de água ou refeição: sem o hábito cadastrado, a UI abre
/// a criação dele (D4) em vez de registrar.
pub fn quick_log_needs_habit(app: &App, kind: HabitKind) -> AppResult<bool> {
    let kinds: Vec<HabitKind> = app.store().habits()?.iter().map(|h| h.kind).collect();
    Ok(quick_log_requires_creation(kind, &kinds))
}

/// "Salvar como template": snapshot da configuração e das subtarefas (sem
/// registros, lembretes nem dependências). Independe do hábito depois.
pub fn save_as_template(
    app: &App,
    habit_id: HabitId,
    name: &str,
    description: Option<String>,
) -> AppResult<TemplateId> {
    let name = name.trim();
    if name.is_empty() {
        return Err(ValidationError::EmptyName.into());
    }
    let habit = require_habit(app, habit_id)?;
    let subtasks = subtask_snapshots(&app.store().subtasks(habit_id)?);
    let snapshot = TemplateSnapshot::new(vec![HabitSnapshot::from_habit(&habit, &subtasks)]);
    app.store().add_template(
        &NewTemplate {
            name: name.to_string(),
            description,
            snapshot,
        },
        app.clock().now(),
    )
}

pub fn templates(app: &App) -> AppResult<Vec<Template>> {
    app.store().templates()
}

/// "Usar" um template: um hábito novo por hábito do snapshot, sem registros,
/// a partir de hoje e no fim da lista. Tudo ou nada (D4).
pub fn use_template(app: &App, template_id: TemplateId) -> AppResult<Vec<HabitId>> {
    let template = app
        .store()
        .template(template_id)?
        .ok_or_else(|| AppError::not_found(Entity::Template, template_id.0))?;
    let habits = app.store().habits()?;
    let kinds: Vec<HabitKind> = habits.iter().map(|h| h.kind).collect();

    let created = instantiate_template(
        &template.snapshot,
        &kinds,
        next_sort_order(&habits),
        app.today(),
    )?;
    let records: Vec<NewHabitRecord> = created
        .iter()
        .map(|new| NewHabitRecord {
            write: HabitWrite::from_new_habit(new),
            sort_order: new.sort_order,
            initial_period: new.initial_period,
        })
        .collect();
    let ids = app.store().create_habits(&records, app.clock().now())?;
    reminders::refresh(app);
    Ok(ids)
}

/// Exclui um template do usuário. Os embutidos não se excluem.
pub fn delete_template(app: &App, template_id: TemplateId) -> AppResult<()> {
    let template = app
        .store()
        .template(template_id)?
        .ok_or_else(|| AppError::not_found(Entity::Template, template_id.0))?;
    if !can_modify_template(template.builtin) {
        return Err(ValidationError::BuiltinTemplate.into());
    }
    app.store().delete_template(template_id)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use ritmo_domain::habit::Weekdays;
    use ritmo_domain::lifecycle::LifecycleError;
    use ritmo_domain::state::HabitDayState;
    use ritmo_domain::subtasks::{DependencyError, SubtaskConfigError};

    use super::*;
    use crate::testing::{
        TestEnv, checkbox, counter, date, food_habit, test_env, time, water_habit, workout,
    };
    use crate::usecases::checkin::{add_value, toggle_checkbox, toggle_subtask};
    use crate::usecases::today::today_habits;
    use crate::usecases::water::add_water;

    fn create(env: &TestEnv, write: HabitWrite) -> HabitId {
        create_habit(&env.app, write).expect("cria o hábito")
    }

    fn validation(error: AppError) -> ValidationError {
        match error {
            AppError::Validation(v) => v,
            other => panic!("esperava validação, veio {other:?}"),
        }
    }

    fn detail(env: &TestEnv, id: HabitId) -> HabitDetail {
        get_habit(&env.app, id).expect("lê o detalhe")
    }

    // Criar e validar.

    #[test]
    fn creating_a_habit_opens_an_active_period_at_start_date() {
        let env = test_env();
        let mut write = checkbox("Meditar");
        write.config.start_date = date(2026, 11, 10);
        let id = create(&env, write);
        let d = detail(&env, id);
        assert_eq!(d.habit.status, HabitStatus::Active);
        assert_eq!(
            d.periods,
            vec![StatusPeriod {
                status: HabitStatus::Active,
                from: date(2026, 11, 10),
                to: None
            }]
        );
    }

    #[test]
    fn creating_puts_the_habit_at_the_end_of_the_list() {
        let env = test_env();
        let a = create(&env, checkbox("A"));
        let b = create(&env, checkbox("B"));
        let list = list_habits(&env.app, HabitStatus::Active).expect("lê");
        assert_eq!(list.iter().map(|h| h.id).collect::<Vec<_>>(), vec![a, b]);
        assert!(list[0].sort_order < list[1].sort_order);
    }

    #[test]
    fn empty_name_is_rejected_and_nothing_is_written() {
        let env = test_env();
        let error = create_habit(&env.app, checkbox("   ")).expect_err("rejeita");
        assert_eq!(validation(error), ValidationError::EmptyName);
        assert!(env.app.store().habits().expect("lê").is_empty());
    }

    #[test]
    fn name_is_trimmed() {
        let env = test_env();
        let id = create(&env, checkbox("  Meditar  "));
        assert_eq!(detail(&env, id).habit.name, "Meditar");
    }

    #[test]
    fn subtasks_habit_without_subtasks_is_rejected() {
        let env = test_env();
        let error = create_habit(&env.app, workout("Treino", &[])).expect_err("rejeita");
        assert_eq!(
            validation(error),
            ValidationError::SubtaskConfig(SubtaskConfigError::NoSubtasks)
        );
    }

    #[test]
    fn minimum_goal_above_the_ideal_is_rejected() {
        let env = test_env();
        let error =
            create_habit(&env.app, counter("Leitura", Some(30.0), 20.0)).expect_err("rejeita");
        assert_eq!(
            validation(error),
            ValidationError::SubtaskConfig(SubtaskConfigError::MinAboveIdeal)
        );
    }

    #[test]
    fn weekly_habit_needs_at_least_one_weekday() {
        let env = test_env();
        let mut write = checkbox("Terça");
        write.config.frequency = Frequency::Weekly;
        write.config.weekdays = Weekdays(0);
        let error = create_habit(&env.app, write).expect_err("rejeita");
        assert_eq!(validation(error), ValidationError::NoWeekdays);
    }

    #[test]
    fn invalid_reminder_interval_is_rejected() {
        let env = test_env();
        let mut write = checkbox("Ler");
        write.reminders.push(ReminderDraft {
            schedule: ritmo_domain::reminders::ReminderSchedule::Interval {
                minutes: 0,
                window_start: time(9, 0),
                window_end: time(21, 0),
            },
            only_if_pending: false,
            enabled: true,
        });
        assert!(create_habit(&env.app, write).is_err());
    }

    #[test]
    fn food_habit_goals_are_forced_to_null() {
        let env = test_env();
        let mut write = food_habit();
        write.config.goal_ideal = Some(2400.0);
        write.config.goal_min = Some(1920.0);
        let id = create(&env, write);
        let habit = detail(&env, id).habit;
        assert_eq!(
            (habit.goal_min, habit.goal_ideal),
            (None, None),
            "decisão D5"
        );
    }

    #[test]
    fn water_habit_requires_a_goal() {
        let env = test_env();
        let mut write = water_habit();
        write.config.goal_ideal = None;
        write.config.goal_min = None;
        let error = create_habit(&env.app, write).expect_err("rejeita");
        assert_eq!(
            validation(error),
            ValidationError::Water(WaterError::MissingGoal)
        );
    }

    #[test]
    fn a_second_water_or_food_habit_is_rejected() {
        let env = test_env();
        create(&env, water_habit());
        create(&env, food_habit());
        let water = create_habit(&env.app, water_habit()).expect_err("rejeita");
        assert_eq!(
            validation(water),
            ValidationError::Lifecycle(LifecycleError::KindAlreadyExists(HabitKind::Water))
        );
        let food = create_habit(&env.app, food_habit()).expect_err("rejeita");
        assert_eq!(
            validation(food),
            ValidationError::Lifecycle(LifecycleError::KindAlreadyExists(HabitKind::Food))
        );
        assert_eq!(env.app.store().habits().expect("lê").len(), 2);
    }

    #[test]
    fn a_paused_water_habit_still_blocks_a_second_one() {
        let env = test_env();
        let water = create(&env, water_habit());
        pause_habit(&env.app, water).expect("pausa");
        assert!(create_habit(&env.app, water_habit()).is_err());
    }

    #[test]
    fn deleting_the_water_habit_frees_the_kind() {
        let env = test_env();
        let water = create(&env, water_habit());
        delete_habit(&env.app, water).expect("exclui");
        create(&env, water_habit());
    }

    #[test]
    fn quick_log_needs_a_habit_only_for_missing_singleton_kinds() {
        let env = test_env();
        assert!(quick_log_needs_habit(&env.app, HabitKind::Water).expect("lê"));
        assert!(quick_log_needs_habit(&env.app, HabitKind::Food).expect("lê"));
        create(&env, water_habit());
        assert!(!quick_log_needs_habit(&env.app, HabitKind::Water).expect("lê"));
        assert!(!quick_log_needs_habit(&env.app, HabitKind::Generic).expect("lê"));
    }

    // Dependências.

    #[test]
    fn dependency_on_an_unknown_habit_is_not_found() {
        let env = test_env();
        let mut write = checkbox("Depois");
        write.dependencies.push(HabitId(99));
        let error = create_habit(&env.app, write).expect_err("rejeita");
        assert_eq!(error, AppError::not_found(Entity::Habit, 99));
    }

    #[test]
    fn self_dependency_is_rejected_on_edit() {
        let env = test_env();
        let a = create(&env, checkbox("A"));
        let mut write = detail(&env, a).to_write();
        write.dependencies.push(a);
        let error = update_habit(&env.app, a, write).expect_err("rejeita");
        assert_eq!(
            validation(error),
            ValidationError::Dependency(DependencyError::SelfReference(a))
        );
    }

    #[test]
    fn dependency_cycles_are_rejected_before_saving() {
        let env = test_env();
        let a = create(&env, checkbox("A"));
        let mut b_write = checkbox("B");
        b_write.dependencies.push(a);
        let b = create(&env, b_write);
        let mut c_write = checkbox("C");
        c_write.dependencies.push(b);
        let c = create(&env, c_write);

        // A depende de C fecharia A -> C -> B -> A.
        let mut a_write = detail(&env, a).to_write();
        a_write.dependencies.push(c);
        let error = update_habit(&env.app, a, a_write).expect_err("rejeita");
        assert!(matches!(
            validation(error),
            ValidationError::Dependency(DependencyError::Cycle(_))
        ));
        assert!(detail(&env, a).dependencies.is_empty(), "nada foi gravado");
    }

    #[test]
    fn a_diamond_of_dependencies_is_valid() {
        let env = test_env();
        let c = create(&env, checkbox("C"));
        let mut b_write = checkbox("B");
        b_write.dependencies.push(c);
        let b = create(&env, b_write);
        let mut a_write = checkbox("A");
        a_write.dependencies = vec![b, c];
        let a = create(&env, a_write);
        assert_eq!(detail(&env, a).dependencies, vec![b, c]);
    }

    #[test]
    fn replacing_dependencies_ignores_the_edges_being_replaced() {
        let env = test_env();
        let a = create(&env, checkbox("A"));
        let mut b_write = checkbox("B");
        b_write.dependencies.push(a);
        let b = create(&env, b_write);
        // Remover "B depende de A" e criar "A depende de B" não é ciclo.
        let mut b_edit = detail(&env, b).to_write();
        b_edit.dependencies.clear();
        update_habit(&env.app, b, b_edit).expect("remove");
        let mut a_edit = detail(&env, a).to_write();
        a_edit.dependencies.push(b);
        update_habit(&env.app, a, a_edit).expect("aceita");
        assert_eq!(detail(&env, a).dependencies, vec![b]);
    }

    // Editar.

    #[test]
    fn update_keeps_the_subtasks_that_have_an_id_and_drops_the_logs_of_removed_ones() {
        let env = test_env();
        let today = env.app.today();
        let habit = create(&env, workout("Upper", &["Supino", "Remada", "Rosca"]));
        let subtasks = detail(&env, habit).subtasks;
        toggle_subtask(&env.app, subtasks[0].id, today).expect("marca");
        toggle_subtask(&env.app, subtasks[1].id, today).expect("marca");

        // Mantém Supino (renomeado) e remove Remada e Rosca; acrescenta Barra.
        let mut write = detail(&env, habit).to_write();
        write.subtasks = vec![
            SubtaskInput {
                id: Some(subtasks[0].id),
                name: "Supino reto".to_string(),
                detail: Some("4 × 10".to_string()),
            },
            SubtaskInput::new("Barra"),
        ];
        update_habit(&env.app, habit, write).expect("edita");

        let now = detail(&env, habit).subtasks;
        assert_eq!(now.len(), 2);
        assert_eq!(now[0].id, subtasks[0].id, "id mantido");
        assert_eq!(now[0].name, "Supino reto");
        assert_eq!(now[0].detail.as_deref(), Some("4 × 10"));
        assert_eq!(now[1].name, "Barra");
        let logs = env
            .app
            .store()
            .subtask_logs_between(today, today)
            .expect("lê");
        assert_eq!(
            logs.len(),
            1,
            "o registro da subtarefa removida foi apagado"
        );
        assert_eq!(logs[0].subtask_id, subtasks[0].id);
    }

    #[test]
    fn update_replaces_reminders_and_keeps_status_and_order() {
        let env = test_env();
        let a = create(&env, checkbox("A"));
        let b = create(&env, checkbox("B"));
        pause_habit(&env.app, a).expect("pausa");
        let mut write = detail(&env, a).to_write();
        write.config.name = "A2".to_string();
        write.reminders = vec![
            ReminderDraft::at(time(8, 0)),
            ReminderDraft::at(time(20, 0)),
        ];
        update_habit(&env.app, a, write).expect("edita");
        let d = detail(&env, a);
        assert_eq!(d.habit.name, "A2");
        assert_eq!(d.habit.status, HabitStatus::Paused);
        assert_eq!(d.reminders.len(), 2);
        let order: Vec<HabitId> = env
            .app
            .store()
            .habits()
            .expect("lê")
            .iter()
            .map(|h| h.id)
            .collect();
        assert_eq!(order, vec![a, b]);
    }

    #[test]
    fn the_kind_of_a_water_or_food_habit_cannot_change() {
        let env = test_env();
        let water = create(&env, water_habit());
        let mut write = detail(&env, water).to_write();
        write.config.kind = HabitKind::Generic;
        let error = update_habit(&env.app, water, write).expect_err("rejeita");
        assert_eq!(validation(error), ValidationError::KindChangeNotAllowed);

        let generic = create(&env, checkbox("A"));
        let mut write = detail(&env, generic).to_write();
        write.config.kind = HabitKind::Water;
        write.config.goal_ideal = Some(3000.0);
        let error = update_habit(&env.app, generic, write).expect_err("rejeita");
        assert_eq!(validation(error), ValidationError::KindChangeNotAllowed);
    }

    #[test]
    fn updating_an_unknown_habit_is_not_found() {
        let env = test_env();
        let error = update_habit(&env.app, HabitId(5), checkbox("X")).expect_err("rejeita");
        assert_eq!(error, AppError::not_found(Entity::Habit, 5));
    }

    // Ciclo de vida.

    #[test]
    fn pausing_closes_the_open_period_yesterday_and_opens_a_paused_one_today() {
        let env = test_env();
        let id = create(&env, checkbox("Meditar"));
        pause_habit(&env.app, id).expect("pausa");
        let d = detail(&env, id);
        assert_eq!(
            d.habit.status,
            HabitStatus::Paused,
            "cache do período aberto"
        );
        assert_eq!(
            d.periods,
            vec![
                StatusPeriod {
                    status: HabitStatus::Active,
                    from: date(2026, 11, 1),
                    to: Some(date(2026, 11, 29))
                },
                StatusPeriod {
                    status: HabitStatus::Paused,
                    from: date(2026, 11, 30),
                    to: None
                },
            ]
        );
    }

    #[test]
    fn resuming_reopens_an_active_period_and_the_paused_days_stay_unscheduled() {
        let env = test_env();
        let id = create(&env, checkbox("Meditar"));
        env.clock.set(crate::testing::at(date(2026, 11, 10), 9, 0));
        pause_habit(&env.app, id).expect("pausa");
        env.clock.set(crate::testing::at(date(2026, 11, 20), 9, 0));
        resume_habit(&env.app, id).expect("retoma");
        env.clock.set(crate::testing::at(date(2026, 11, 30), 10, 0));

        let d = detail(&env, id);
        assert_eq!(d.habit.status, HabitStatus::Active);
        assert_eq!(d.periods.len(), 3);
        assert_eq!(d.periods.iter().filter(|p| p.to.is_none()).count(), 1);
        // Dias 10 a 19 não são programados: não viram "não cumprido".
        assert!(
            today_habits(&env.app, date(2026, 11, 15))
                .expect("lê")
                .is_empty()
        );
        let rows = today_habits(&env.app, date(2026, 11, 9)).expect("lê");
        assert_eq!(rows[0].state, HabitDayState::Missed);
    }

    #[test]
    fn archive_and_restore_follow_the_lifecycle() {
        let env = test_env();
        let id = create(&env, checkbox("Meditar"));
        archive_habit(&env.app, id).expect("arquiva");
        assert_eq!(detail(&env, id).habit.status, HabitStatus::Archived);
        assert!(
            list_habits(&env.app, HabitStatus::Active)
                .expect("lê")
                .is_empty()
        );
        assert_eq!(
            list_habits(&env.app, HabitStatus::Archived)
                .expect("lê")
                .len(),
            1
        );
        restore_habit(&env.app, id).expect("restaura");
        assert_eq!(detail(&env, id).habit.status, HabitStatus::Active);
    }

    #[test]
    fn invalid_transitions_are_rejected_without_writing() {
        let env = test_env();
        let id = create(&env, checkbox("Meditar"));
        let error = resume_habit(&env.app, id).expect_err("ativo não retoma");
        assert!(matches!(
            validation(error),
            ValidationError::Lifecycle(LifecycleError::InvalidTransition { .. })
        ));
        assert!(
            restore_habit(&env.app, id).is_err(),
            "ativo não se restaura"
        );
        pause_habit(&env.app, id).expect("pausa");
        assert!(pause_habit(&env.app, id).is_err(), "pausado não pausa");
        assert!(
            restore_habit(&env.app, id).is_err(),
            "pausado não se restaura"
        );
        assert_eq!(
            detail(&env, id)
                .periods
                .iter()
                .filter(|p| p.to.is_none())
                .count(),
            1
        );
    }

    #[test]
    fn a_paused_habit_can_be_archived_directly() {
        // P2 (sessão C): arquivar vale a partir de pausado.
        let env = test_env();
        let id = create(&env, checkbox("Meditar"));
        env.clock.set(crate::testing::at(date(2026, 11, 10), 9, 0));
        pause_habit(&env.app, id).expect("pausa");
        env.clock.set(crate::testing::at(date(2026, 11, 20), 9, 0));
        archive_habit(&env.app, id).expect("arquiva direto");
        let d = detail(&env, id);
        assert_eq!(d.habit.status, HabitStatus::Archived);
        assert_eq!(d.periods.iter().filter(|p| p.to.is_none()).count(), 1);
        assert_eq!(
            list_habits(&env.app, HabitStatus::Archived)
                .expect("lê")
                .len(),
            1
        );
    }

    #[test]
    fn pause_and_resume_on_the_same_day_restore_the_previous_periods() {
        let env = test_env();
        let id = create(&env, checkbox("Meditar"));
        let before = detail(&env, id).periods;
        pause_habit(&env.app, id).expect("pausa");
        // Pausa criada hoje fechou o ativo em ontem; retomar hoje o reabre.
        resume_habit(&env.app, id).expect("retoma");
        assert_eq!(detail(&env, id).periods, before);
    }

    #[test]
    fn changing_status_of_an_unknown_habit_is_not_found() {
        let env = test_env();
        assert_eq!(
            pause_habit(&env.app, HabitId(8)).expect_err("rejeita"),
            AppError::not_found(Entity::Habit, 8)
        );
    }

    // Duplicar.

    #[test]
    fn duplicate_copies_configuration_and_subtasks_but_not_the_records() {
        let env = test_env();
        let today = env.app.today();
        let original = create(&env, workout("Upper Body", &["Supino", "Remada"]));
        let subtasks = detail(&env, original).subtasks;
        toggle_subtask(&env.app, subtasks[0].id, today).expect("marca");

        let copy = duplicate_habit(&env.app, original).expect("duplica");
        let d = detail(&env, copy);
        assert_eq!(d.habit.name, "Upper Body (cópia)");
        assert_eq!(d.habit.tracking, detail(&env, original).habit.tracking);
        assert_eq!(
            d.subtasks
                .iter()
                .map(|s| (s.name.as_str(), s.position))
                .collect::<Vec<_>>(),
            vec![("Supino", 0), ("Remada", 1)]
        );
        assert_ne!(d.subtasks[0].id, subtasks[0].id, "subtarefas novas");
        assert_eq!(d.habit.start_date, today, "a cópia começa hoje");
        assert_eq!(d.habit.status, HabitStatus::Active);
        assert!(d.dependencies.is_empty() && d.reminders.is_empty());
        assert_eq!(
            deletion_count(&env.app, copy).expect("lê"),
            0,
            "zero registros"
        );
        assert_eq!(
            deletion_count(&env.app, original).expect("lê"),
            1,
            "o original intacto"
        );
    }

    #[test]
    fn duplicate_goes_to_the_end_of_the_list() {
        let env = test_env();
        let a = create(&env, checkbox("A"));
        let b = create(&env, checkbox("B"));
        let copy = duplicate_habit(&env.app, a).expect("duplica");
        let order: Vec<HabitId> = list_habits(&env.app, HabitStatus::Active)
            .expect("lê")
            .iter()
            .map(|h| h.id)
            .collect();
        assert_eq!(order, vec![a, b, copy]);
    }

    #[test]
    fn water_and_food_habits_cannot_be_duplicated() {
        let env = test_env();
        let water = create(&env, water_habit());
        let error = duplicate_habit(&env.app, water).expect_err("rejeita");
        assert_eq!(
            validation(error),
            ValidationError::Lifecycle(LifecycleError::KindAlreadyExists(HabitKind::Water))
        );
        assert_eq!(env.app.store().habits().expect("lê").len(), 1);
    }

    // Excluir.

    #[test]
    fn deleting_a_habit_cascades_and_the_dialog_counts_only_what_is_deleted() {
        let env = test_env();
        let today = env.app.today();
        let a = create(&env, counter("Leitura", None, 20.0));
        let mut b_write = checkbox("Depois");
        b_write.dependencies.push(a);
        let b = create(&env, b_write);
        add_value(&env.app, a, today, 5.0).expect("soma");
        add_value(&env.app, a, date(2026, 11, 29), 5.0).expect("soma");
        toggle_checkbox(&env.app, b, today).expect("marca");
        assert_eq!(deletion_count(&env.app, a).expect("lê"), 2);

        delete_habit(&env.app, a).expect("exclui");
        let store = env.app.store();
        assert!(store.habit(a).expect("lê").is_none());
        assert_eq!(store.habit_log(a, today).expect("lê"), None);
        assert!(store.status_periods(a).expect("lê").is_empty());
        assert!(
            detail(&env, b).dependencies.is_empty(),
            "quem dependia deixa de ser bloqueado"
        );
        assert!(
            store.habit_log(b, today).expect("lê").is_some(),
            "outros hábitos intactos"
        );
    }

    #[test]
    fn deletion_count_of_the_water_habit_includes_the_entries() {
        let env = test_env();
        let water = create(&env, water_habit());
        for _ in 0..5 {
            add_water(&env.app, 250).expect("toque");
        }
        assert_eq!(deletion_count(&env.app, water).expect("lê"), 5);
        delete_habit(&env.app, water).expect("exclui");
        assert!(
            env.app
                .store()
                .water_entries(env.app.today())
                .expect("lê")
                .is_empty()
        );
    }

    #[test]
    fn deleting_an_unknown_habit_is_not_found() {
        let env = test_env();
        assert_eq!(
            delete_habit(&env.app, HabitId(3)).expect_err("rejeita"),
            AppError::not_found(Entity::Habit, 3)
        );
    }

    // Visão da lista de Hábitos (sessão C).

    fn overview(env: &TestEnv) -> HabitsOverview {
        habits_overview(&env.app, env.app.today()).expect("lê a visão")
    }

    fn item(overview: &HabitsOverview, id: HabitId) -> &HabitListItem {
        overview
            .items
            .iter()
            .find(|item| item.habit.id == id)
            .expect("hábito na visão")
    }

    #[test]
    fn overview_counts_every_status_and_keeps_the_manual_order() {
        let env = test_env();
        let a = create(&env, checkbox("A"));
        let b = create(&env, checkbox("B"));
        let c = create(&env, checkbox("C"));
        let d = create(&env, checkbox("D"));
        pause_habit(&env.app, b).expect("pausa");
        archive_habit(&env.app, c).expect("arquiva");

        let view = overview(&env);
        assert_eq!(
            view.counts(),
            StatusCounts {
                active: 2,
                paused: 1,
                archived: 1
            }
        );
        let order: Vec<HabitId> = view.items.iter().map(|i| i.habit.id).collect();
        assert_eq!(order, vec![a, b, c, d]);
    }

    #[test]
    fn overview_status_since_is_the_start_of_the_open_period() {
        let env = test_env();
        let id = create(&env, checkbox("Corrida"));
        env.clock.set(crate::testing::at(date(2026, 11, 12), 8, 0));
        pause_habit(&env.app, id).expect("pausa");
        env.clock.set(crate::testing::at(date(2026, 11, 30), 10, 0));
        let view = overview(&env);
        assert_eq!(item(&view, id).status_since, Some(date(2026, 11, 12)));
    }

    #[test]
    fn overview_last_days_end_today_and_follow_the_day_state() {
        let env = test_env();
        let today = env.app.today();
        let id = create(&env, checkbox("Meditar"));
        for day in [27, 29, 30] {
            toggle_checkbox(&env.app, id, date(2026, 11, day)).expect("marca");
        }
        let days = item(&overview(&env), id).last_days;
        // 17..=30: feito em 27, 29 e hoje; o resto passou sem registro.
        assert_eq!(days[13], HabitDayState::Done, "hoje");
        assert_eq!(days[12], HabitDayState::Done, "29");
        assert_eq!(days[11], HabitDayState::Missed, "28");
        assert_eq!(days[10], HabitDayState::Done, "27");
        assert_eq!(days[0], HabitDayState::Missed, "17");
        assert_eq!(today, date(2026, 11, 30));
    }

    #[test]
    fn overview_rate_is_done_over_scheduled_days_with_today_only_when_done() {
        let env = test_env();
        let id = create(&env, checkbox("Meditar"));
        // Janela 01/11..=30/11; hoje pendente não entra: 0 de 29 dias.
        assert_eq!(item(&overview(&env), id).rate_30, Some(0));

        for day in 1..=29 {
            if day % 2 == 1 {
                toggle_checkbox(&env.app, id, date(2026, 11, day)).expect("marca");
            }
        }
        // 15 dias ímpares feitos de 29.
        assert_eq!(item(&overview(&env), id).rate_30, Some(52));

        toggle_checkbox(&env.app, id, date(2026, 11, 30)).expect("marca hoje");
        // Hoje concluído entra nos dois lados: 16 de 30.
        assert_eq!(item(&overview(&env), id).rate_30, Some(53));
    }

    #[test]
    fn overview_pause_turns_the_following_days_into_unscheduled_and_the_rate_ignores_them() {
        let env = test_env();
        let id = create(&env, checkbox("Meditar"));
        env.clock.set(crate::testing::at(date(2026, 11, 20), 9, 0));
        pause_habit(&env.app, id).expect("pausa");
        env.clock.set(crate::testing::at(date(2026, 11, 30), 10, 0));

        let view = overview(&env);
        let days = item(&view, id).last_days;
        // Janela de 14 dias: 17, 18 e 19 ainda ativos (não cumpridos); 20 a 30 pausados.
        assert!(days[..3].iter().all(|s| *s == HabitDayState::Missed));
        assert!(days[3..].iter().all(|s| *s == HabitDayState::Unscheduled));
        assert_eq!(item(&view, id).rate_30, Some(0), "01 a 19 sem registro");
    }

    #[test]
    fn overview_habit_that_starts_in_the_future_has_no_rate() {
        let env = test_env();
        let mut write = checkbox("Futuro");
        write.config.start_date = date(2026, 12, 15);
        let id = create(&env, write);
        let view = overview(&env);
        assert_eq!(item(&view, id).rate_30, None);
        assert!(
            item(&view, id)
                .last_days
                .iter()
                .all(|s| *s == HabitDayState::Unscheduled)
        );
    }

    #[test]
    fn overview_has_the_subtask_total_and_the_kcal_goal() {
        let env = test_env();
        let train = create(&env, workout("Upper", &["A", "B", "C"]));
        assert_eq!(overview(&env).kcal_goal, None);
        assert_eq!(item(&overview(&env), train).subtasks_total, 3);

        crate::usecases::nutrition::set_nutrition_goal(&env.app, Nutrient::Kcal, Some(2400.0))
            .expect("meta");
        assert_eq!(overview(&env).kcal_goal, Some(2400.0));
    }

    // Ordem e listas.

    #[test]
    fn reorder_sets_the_manual_order() {
        let env = test_env();
        let a = create(&env, checkbox("A"));
        let b = create(&env, checkbox("B"));
        let c = create(&env, checkbox("C"));
        reorder_habits(&env.app, &[c, a, b]).expect("reordena");
        let order: Vec<HabitId> = list_habits(&env.app, HabitStatus::Active)
            .expect("lê")
            .iter()
            .map(|h| h.id)
            .collect();
        assert_eq!(order, vec![c, a, b]);
        assert!(reorder_habits(&env.app, &[a, HabitId(50)]).is_err());
    }

    #[test]
    fn list_habits_filters_by_status() {
        let env = test_env();
        let a = create(&env, checkbox("A"));
        let b = create(&env, checkbox("B"));
        let c = create(&env, checkbox("C"));
        pause_habit(&env.app, b).expect("pausa");
        archive_habit(&env.app, c).expect("arquiva");
        let ids = |status| -> Vec<HabitId> {
            list_habits(&env.app, status)
                .expect("lê")
                .iter()
                .map(|h| h.id)
                .collect()
        };
        assert_eq!(ids(HabitStatus::Active), vec![a]);
        assert_eq!(ids(HabitStatus::Paused), vec![b]);
        assert_eq!(ids(HabitStatus::Archived), vec![c]);
    }

    // Templates.

    #[test]
    fn a_template_survives_deleting_its_source_habit_and_can_be_used() {
        let env = test_env();
        let habit = create(&env, workout("Upper Body", &["Supino", "Remada"]));
        let template = save_as_template(&env.app, habit, "Treino A", None).expect("salva");
        delete_habit(&env.app, habit).expect("exclui");
        assert_eq!(templates(&env.app).expect("lê").len(), 1);

        let created = use_template(&env.app, template).expect("usa");
        assert_eq!(created.len(), 1);
        let d = detail(&env, created[0]);
        assert_eq!(d.habit.name, "Upper Body");
        assert_eq!(d.subtasks.len(), 2);
        assert_eq!(d.habit.start_date, env.app.today());
    }

    #[test]
    fn using_a_template_with_an_existing_water_habit_creates_nothing() {
        let env = test_env();
        let water = create(&env, water_habit());
        let template = save_as_template(&env.app, water, "Água", None).expect("salva");
        create(&env, checkbox("Meditar"));
        let before = env.app.store().habits().expect("lê").len();
        let error = use_template(&env.app, template).expect_err("rejeita");
        assert_eq!(
            validation(error),
            ValidationError::Lifecycle(LifecycleError::KindAlreadyExists(HabitKind::Water))
        );
        assert_eq!(
            env.app.store().habits().expect("lê").len(),
            before,
            "tudo ou nada"
        );
    }

    #[test]
    fn template_needs_a_name_and_an_existing_habit() {
        let env = test_env();
        let habit = create(&env, checkbox("A"));
        assert_eq!(
            validation(save_as_template(&env.app, habit, "  ", None).expect_err("rejeita")),
            ValidationError::EmptyName
        );
        assert_eq!(
            save_as_template(&env.app, HabitId(9), "X", None).expect_err("rejeita"),
            AppError::not_found(Entity::Habit, 9)
        );
        assert_eq!(
            use_template(&env.app, TemplateId(4)).expect_err("rejeita"),
            AppError::not_found(Entity::Template, 4)
        );
    }

    #[test]
    fn user_templates_can_be_deleted() {
        let env = test_env();
        let habit = create(&env, checkbox("A"));
        let template = save_as_template(&env.app, habit, "A", None).expect("salva");
        delete_template(&env.app, template).expect("exclui");
        assert!(templates(&env.app).expect("lê").is_empty());
        assert!(delete_template(&env.app, template).is_err());
    }
}
