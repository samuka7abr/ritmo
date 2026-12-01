//! Ciclo de vida do hábito (§6.8, decisões D1 e D4): pausar, retomar, arquivar,
//! restaurar, excluir, duplicar e templates. Regras em docs/dominio/ciclo-de-vida.md.
//! Funções puras: recebem os períodos atuais e "hoje" e devolvem o novo estado.

use chrono::{NaiveDate, NaiveTime};
use thiserror::Error;

use crate::habit::{
    Category, Frequency, Habit, HabitKind, HabitStatus, StatusPeriod, Tracking, Weekdays,
};

/// Ação do usuário sobre o status.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LifecycleAction {
    Pause,
    Resume,
    Archive,
    Restore,
}

impl LifecycleAction {
    /// Status de origem principal da ação. Arquivar também vale a partir de
    /// pausado (PROVISÓRIO sessão C, P2): para saber se a ação vale, use
    /// [`LifecycleAction::accepts`].
    pub fn from_status(self) -> HabitStatus {
        match self {
            LifecycleAction::Pause | LifecycleAction::Archive => HabitStatus::Active,
            LifecycleAction::Resume => HabitStatus::Paused,
            LifecycleAction::Restore => HabitStatus::Archived,
        }
    }

    /// A ação vale a partir de `status`? Pausar só de ativo; retomar só de
    /// pausado; restaurar só de arquivado; arquivar de ativo e de pausado
    /// (PROVISÓRIO sessão C, P2: não obriga retomar antes).
    pub fn accepts(self, status: HabitStatus) -> bool {
        match self {
            LifecycleAction::Pause => status == HabitStatus::Active,
            LifecycleAction::Resume => status == HabitStatus::Paused,
            LifecycleAction::Archive => {
                matches!(status, HabitStatus::Active | HabitStatus::Paused)
            }
            LifecycleAction::Restore => status == HabitStatus::Archived,
        }
    }

    pub fn to_status(self) -> HabitStatus {
        match self {
            LifecycleAction::Pause => HabitStatus::Paused,
            LifecycleAction::Resume | LifecycleAction::Restore => HabitStatus::Active,
            LifecycleAction::Archive => HabitStatus::Archived,
        }
    }
}

/// Ações oferecidas a um hábito no status dado. Um pausado pode ser retomado
/// ou arquivado direto (PROVISÓRIO sessão C, P2).
pub fn available_actions(status: HabitStatus) -> &'static [LifecycleAction] {
    match status {
        HabitStatus::Active => &[LifecycleAction::Pause, LifecycleAction::Archive],
        HabitStatus::Paused => &[LifecycleAction::Resume, LifecycleAction::Archive],
        HabitStatus::Archived => &[LifecycleAction::Restore],
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum LifecycleError {
    #[error("a ação {action:?} não vale para hábito {from:?}")]
    InvalidTransition {
        action: LifecycleAction,
        from: HabitStatus,
    },
    #[error("o hábito não tem período de status aberto")]
    NoOpenPeriod,
    #[error("o hábito tem mais de um período de status aberto")]
    MultipleOpenPeriods,
    #[error("data fora do intervalo suportado")]
    DateOutOfRange,
    #[error("já existe um hábito do tipo {0:?}")]
    KindAlreadyExists(HabitKind),
    #[error("versão {0} do formato de template não suportada")]
    UnsupportedTemplateVersion(u32),
}

/// Período aberto, se houver.
pub fn open_period(periods: &[StatusPeriod]) -> Option<&StatusPeriod> {
    periods.iter().find(|p| p.to.is_none())
}

/// Status do período aberto: o valor do cache `habit.status`.
pub fn current_status(periods: &[StatusPeriod]) -> Option<HabitStatus> {
    open_period(periods).map(|p| p.status)
}

/// Primeiro período de um hábito novo: `active` a partir de `start_date`
/// (PROVISÓRIO, sugestão do seed).
pub fn initial_period(start_date: NaiveDate) -> StatusPeriod {
    StatusPeriod {
        status: HabitStatus::Active,
        from: start_date,
        to: None,
    }
}

/// Aplica pausar, retomar, arquivar ou restaurar. Fecha o período aberto em
/// `today - 1` e abre outro com o novo status a partir de `today`. Devolve os
/// períodos ordenados por `from`, com exatamente um aberto.
///
/// Mudança no mesmo dia em que o período abriu (ou antes dele): fechar em
/// `today - 1` deixaria `to < from`. Esse período não cobriu nenhum dia e é
/// descartado. Se o período anterior termina em `today - 1` com o novo status
/// (pausar e retomar no mesmo dia), ele é reaberto, voltando ao estado de antes
/// sem períodos espúrios (PROVISÓRIO).
pub fn apply_action(
    periods: &[StatusPeriod],
    action: LifecycleAction,
    today: NaiveDate,
) -> Result<Vec<StatusPeriod>, LifecycleError> {
    let mut sorted = periods.to_vec();
    sorted.sort_by_key(|p| p.from);

    let open_count = sorted.iter().filter(|p| p.to.is_none()).count();
    if open_count > 1 {
        return Err(LifecycleError::MultipleOpenPeriods);
    }
    let index = sorted
        .iter()
        .position(|p| p.to.is_none())
        .ok_or(LifecycleError::NoOpenPeriod)?;
    let open = sorted.remove(index);

    if !action.accepts(open.status) {
        return Err(LifecycleError::InvalidTransition {
            action,
            from: open.status,
        });
    }
    let yesterday = today.pred_opt().ok_or(LifecycleError::DateOutOfRange)?;
    let new_status = action.to_status();

    if open.from < today {
        sorted.push(StatusPeriod {
            status: open.status,
            from: open.from,
            to: Some(yesterday),
        });
        sorted.push(StatusPeriod {
            status: new_status,
            from: today,
            to: None,
        });
    } else {
        match sorted.last_mut() {
            Some(previous) if previous.status == new_status && previous.to == Some(yesterday) => {
                previous.to = None;
            }
            Some(_) | None => sorted.push(StatusPeriod {
                status: new_status,
                from: today,
                to: None,
            }),
        }
    }
    Ok(sorted)
}

/// Linhas que o `ON DELETE CASCADE` apaga junto com o hábito.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CascadedEntity {
    HabitLog,
    Subtask,
    SubtaskLog,
    HabitDependency,
    HabitStatusPeriod,
    Reminder,
    /// Só no hábito `water` (decisão D4).
    WaterEntry,
    /// Só no hábito `food` (decisão D4).
    Meal,
    MealNutrient,
}

/// Dados que sobrevivem à exclusão de um hábito.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PreservedEntity {
    SavedMeal,
    SavedMealNutrient,
    NutritionGoal,
    Template,
}

/// O que a exclusão não apaga: independem de qualquer hábito.
pub const PRESERVED_ON_DELETE: [PreservedEntity; 4] = [
    PreservedEntity::SavedMeal,
    PreservedEntity::SavedMealNutrient,
    PreservedEntity::NutritionGoal,
    PreservedEntity::Template,
];

/// O que o cascade apaga ao excluir um hábito do tipo `kind`. Os alarmes
/// agendados no Android dos lembretes apagados também devem ser cancelados.
pub fn cascaded_entities(kind: HabitKind) -> Vec<CascadedEntity> {
    let mut entities = vec![
        CascadedEntity::HabitLog,
        CascadedEntity::Subtask,
        CascadedEntity::SubtaskLog,
        CascadedEntity::HabitDependency,
        CascadedEntity::HabitStatusPeriod,
        CascadedEntity::Reminder,
    ];
    match kind {
        HabitKind::Water => entities.push(CascadedEntity::WaterEntry),
        HabitKind::Food => {
            entities.push(CascadedEntity::Meal);
            entities.push(CascadedEntity::MealNutrient);
        }
        HabitKind::Generic
        | HabitKind::Workout
        | HabitKind::Reading
        | HabitKind::Study
        | HabitKind::Sleep => {}
    }
    entities
}

/// Quantidade de linhas por tabela, lida pela camada de dados.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct RecordCounts {
    pub habit_logs: usize,
    pub subtask_logs: usize,
    pub water_entries: usize,
    pub meals: usize,
}

/// Número do diálogo de exclusão: só os registros que o cascade realmente
/// apaga. Hábito comum conta `habit_log` e `subtask_log`; água soma
/// `water_entry`; alimentação soma `meal`.
pub fn deletion_dialog_count(kind: HabitKind, counts: RecordCounts) -> usize {
    let base = counts.habit_logs + counts.subtask_logs;
    match kind {
        HabitKind::Water => base + counts.water_entries,
        HabitKind::Food => base + counts.meals,
        HabitKind::Generic
        | HabitKind::Workout
        | HabitKind::Reading
        | HabitKind::Study
        | HabitKind::Sleep => base,
    }
}

/// Tipos com no máximo um hábito (decisão D4).
pub fn is_singleton_kind(kind: HabitKind) -> bool {
    match kind {
        HabitKind::Water | HabitKind::Food => true,
        HabitKind::Generic
        | HabitKind::Workout
        | HabitKind::Reading
        | HabitKind::Study
        | HabitKind::Sleep => false,
    }
}

/// Regra D4 ao criar, duplicar ou usar template. `existing_kinds` traz os tipos
/// de todos os hábitos não excluídos, inclusive pausados e arquivados.
pub fn ensure_kind_available(
    existing_kinds: &[HabitKind],
    kind: HabitKind,
) -> Result<(), LifecycleError> {
    if is_singleton_kind(kind) && existing_kinds.contains(&kind) {
        Err(LifecycleError::KindAlreadyExists(kind))
    } else {
        Ok(())
    }
}

/// "Registro rápido" de água ou refeição sem o hábito cadastrado abre a criação
/// dele, pré-preenchida, em vez de registrar (decisão D4).
pub fn quick_log_requires_creation(kind: HabitKind, existing_kinds: &[HabitKind]) -> bool {
    is_singleton_kind(kind) && !existing_kinds.contains(&kind)
}

/// Nome da cópia: "<nome> (cópia)".
pub fn duplicate_name(name: &str) -> String {
    format!("{name} (cópia)")
}

/// Subtarefa dentro de um snapshot. A posição é o índice na lista.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SubtaskSnapshot {
    pub name: String,
    pub detail: Option<String>,
}

/// PROVISÓRIO: snapshot mínimo da configuração de um hábito (sem id, datas de
/// vigência, status, ordem, registros, lembretes nem dependências). Formato
/// ainda não definido pelo handoff (docs/dados/banco.md, pendência 8).
#[derive(Debug, Clone, PartialEq)]
pub struct HabitSnapshot {
    pub name: String,
    pub description: Option<String>,
    pub kind: HabitKind,
    pub category: Category,
    pub icon: String,
    pub color_index: u8,
    pub tracking: Tracking,
    pub unit: Option<String>,
    pub step_value: Option<f64>,
    pub goal_min: Option<f64>,
    pub goal_ideal: Option<f64>,
    pub frequency: Frequency,
    pub weekdays: Weekdays,
    pub month_days: Vec<u8>,
    pub time_of_day: Option<NaiveTime>,
    pub auto_complete: bool,
    pub subtasks: Vec<SubtaskSnapshot>,
}

impl HabitSnapshot {
    /// Copia a configuração do hábito e as subtarefas dadas.
    pub fn from_habit(habit: &Habit, subtasks: &[SubtaskSnapshot]) -> Self {
        HabitSnapshot {
            name: habit.name.clone(),
            description: habit.description.clone(),
            kind: habit.kind,
            category: habit.category,
            icon: habit.icon.clone(),
            color_index: habit.color_index,
            tracking: habit.tracking,
            unit: habit.unit.clone(),
            step_value: habit.step_value,
            goal_min: habit.goal_min,
            goal_ideal: habit.goal_ideal,
            frequency: habit.frequency,
            weekdays: habit.weekdays,
            month_days: habit.month_days.clone(),
            time_of_day: habit.time_of_day,
            auto_complete: habit.auto_complete,
            subtasks: subtasks.to_vec(),
        }
    }
}

/// Versão do formato do snapshot de template (PROVISÓRIO).
pub const TEMPLATE_FORMAT_VERSION: u32 = 1;

/// PROVISÓRIO: conteúdo do `template.payload`, sem serde por enquanto.
#[derive(Debug, Clone, PartialEq)]
pub struct TemplateSnapshot {
    pub version: u32,
    pub habits: Vec<HabitSnapshot>,
}

impl TemplateSnapshot {
    pub fn new(habits: Vec<HabitSnapshot>) -> Self {
        TemplateSnapshot {
            version: TEMPLATE_FORMAT_VERSION,
            habits,
        }
    }
}

/// Templates embutidos (`builtin`) não são editados nem excluídos (PROVISÓRIO).
pub fn can_modify_template(builtin: bool) -> bool {
    !builtin
}

/// Hábito a criar, vindo de duplicação ou template. Nasce ativo e sem registros.
#[derive(Debug, Clone, PartialEq)]
pub struct NewHabit {
    pub config: HabitSnapshot,
    pub start_date: NaiveDate,
    pub end_date: Option<NaiveDate>,
    pub sort_order: i64,
    pub initial_period: StatusPeriod,
}

/// Duplica: configuração e subtarefas do original, nome "<nome> (cópia)", sem
/// registros, lembretes nem dependências. A cópia começa hoje (não gera dias
/// passados não cumpridos), fica no fim da lista e só mantém `end_date` se ainda
/// não passou (PROVISÓRIO). Água e alimentação não duplicam (decisão D4).
pub fn duplicate(
    original: &Habit,
    subtasks: &[SubtaskSnapshot],
    existing_kinds: &[HabitKind],
    next_sort_order: i64,
    today: NaiveDate,
) -> Result<NewHabit, LifecycleError> {
    ensure_kind_available(existing_kinds, original.kind)?;
    let mut config = HabitSnapshot::from_habit(original, subtasks);
    config.name = duplicate_name(&original.name);
    Ok(NewHabit {
        config,
        start_date: today,
        end_date: original.end_date.filter(|end| *end >= today),
        sort_order: next_sort_order,
        initial_period: initial_period(today),
    })
}

/// "Usar" um template: um hábito novo por hábito do snapshot, sem registros, a
/// partir de hoje e em sequência a partir de `first_sort_order`. Tudo ou nada:
/// se algum for água ou alimentação e o tipo já existir, nada é criado.
pub fn instantiate_template(
    template: &TemplateSnapshot,
    existing_kinds: &[HabitKind],
    first_sort_order: i64,
    today: NaiveDate,
) -> Result<Vec<NewHabit>, LifecycleError> {
    if template.version != TEMPLATE_FORMAT_VERSION {
        return Err(LifecycleError::UnsupportedTemplateVersion(template.version));
    }
    let mut kinds = existing_kinds.to_vec();
    let mut created = Vec::with_capacity(template.habits.len());
    for (offset, config) in template.habits.iter().enumerate() {
        ensure_kind_available(&kinds, config.kind)?;
        kinds.push(config.kind);
        created.push(NewHabit {
            config: config.clone(),
            start_date: today,
            end_date: None,
            sort_order: first_sort_order + offset as i64,
            initial_period: initial_period(today),
        });
    }
    Ok(created)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ids::HabitId;

    fn d(y: i32, m: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, day).unwrap()
    }

    fn today() -> NaiveDate {
        d(2026, 11, 30)
    }

    fn period(status: HabitStatus, from: NaiveDate, to: Option<NaiveDate>) -> StatusPeriod {
        StatusPeriod { status, from, to }
    }

    fn open_count(periods: &[StatusPeriod]) -> usize {
        periods.iter().filter(|p| p.to.is_none()).count()
    }

    fn habit(name: &str, kind: HabitKind) -> Habit {
        Habit {
            id: HabitId(5),
            name: name.to_string(),
            description: Some("descrição".to_string()),
            kind,
            category: kind,
            icon: "cat-workout".to_string(),
            color_index: 0,
            tracking: Tracking::Subtasks,
            unit: None,
            step_value: None,
            goal_min: Some(4.0),
            goal_ideal: None,
            frequency: Frequency::Weekly,
            weekdays: Weekdays(2),
            month_days: Vec::new(),
            time_of_day: NaiveTime::from_hms_opt(18, 30, 0),
            start_date: d(2026, 8, 16),
            end_date: None,
            auto_complete: true,
            status: HabitStatus::Active,
            sort_order: 4,
        }
    }

    fn upper_body_subtasks() -> Vec<SubtaskSnapshot> {
        [
            ("Supino reto", "4 séries × 10 · 60 kg"),
            ("Supino inclinado", "3 séries × 12 · 22 kg"),
            ("Remada curvada", "4 séries × 10 · 50 kg"),
            ("Desenvolvimento", "3 séries × 12 · 18 kg"),
            ("Rosca direta", "3 séries × 12 · 14 kg"),
        ]
        .iter()
        .map(|(name, detail)| SubtaskSnapshot {
            name: (*name).to_string(),
            detail: Some((*detail).to_string()),
        })
        .collect()
    }

    // Status.

    #[test]
    fn pausing_today_closes_active_yesterday_and_opens_paused_today() {
        let periods = [period(HabitStatus::Active, d(2026, 11, 1), None)];
        let next = apply_action(&periods, LifecycleAction::Pause, today()).unwrap();
        assert_eq!(
            next,
            vec![
                period(HabitStatus::Active, d(2026, 11, 1), Some(d(2026, 11, 29))),
                period(HabitStatus::Paused, d(2026, 11, 30), None),
            ]
        );
        assert_eq!(current_status(&next), Some(HabitStatus::Paused));
    }

    #[test]
    fn resuming_closes_paused_the_day_before_and_leaves_the_paused_days_uncovered() {
        let periods = [
            period(HabitStatus::Active, d(2026, 8, 16), Some(d(2026, 11, 9))),
            period(HabitStatus::Paused, d(2026, 11, 10), None),
        ];
        let next = apply_action(&periods, LifecycleAction::Resume, d(2026, 11, 20)).unwrap();
        assert_eq!(
            next,
            vec![
                period(HabitStatus::Active, d(2026, 8, 16), Some(d(2026, 11, 9))),
                period(HabitStatus::Paused, d(2026, 11, 10), Some(d(2026, 11, 19))),
                period(HabitStatus::Active, d(2026, 11, 20), None),
            ]
        );
        assert_eq!(current_status(&next), Some(HabitStatus::Active));
    }

    #[test]
    fn resuming_the_seed_paused_habit_today_closes_paused_on_the_29th() {
        let periods = [
            period(HabitStatus::Active, d(2026, 8, 16), Some(d(2026, 11, 11))),
            period(HabitStatus::Paused, d(2026, 11, 12), None),
        ];
        let next = apply_action(&periods, LifecycleAction::Resume, today()).unwrap();
        assert_eq!(
            next[1],
            period(HabitStatus::Paused, d(2026, 11, 12), Some(d(2026, 11, 29)))
        );
        assert_eq!(next[2], period(HabitStatus::Active, d(2026, 11, 30), None));
    }

    #[test]
    fn archive_then_restore_after_ten_days_keeps_the_archived_days_out() {
        let start = [period(HabitStatus::Active, d(2026, 8, 16), None)];
        let archived = apply_action(&start, LifecycleAction::Archive, d(2026, 11, 10)).unwrap();
        let restored = apply_action(&archived, LifecycleAction::Restore, d(2026, 11, 20)).unwrap();
        assert_eq!(
            restored,
            vec![
                period(HabitStatus::Active, d(2026, 8, 16), Some(d(2026, 11, 9))),
                period(
                    HabitStatus::Archived,
                    d(2026, 11, 10),
                    Some(d(2026, 11, 19))
                ),
                period(HabitStatus::Active, d(2026, 11, 20), None),
            ]
        );
        assert_eq!(current_status(&restored), Some(HabitStatus::Active));
    }

    #[test]
    fn there_is_always_exactly_one_open_period_after_any_sequence() {
        let mut periods = vec![period(HabitStatus::Active, d(2026, 8, 16), None)];
        let steps = [
            (LifecycleAction::Pause, d(2026, 9, 1)),
            (LifecycleAction::Resume, d(2026, 9, 10)),
            (LifecycleAction::Archive, d(2026, 10, 1)),
            (LifecycleAction::Restore, d(2026, 10, 15)),
            (LifecycleAction::Pause, d(2026, 11, 30)),
            (LifecycleAction::Resume, d(2026, 11, 30)),
            (LifecycleAction::Archive, d(2026, 11, 30)),
        ];
        for (action, on) in steps {
            periods = apply_action(&periods, action, on).unwrap();
            assert_eq!(open_count(&periods), 1, "depois de {action:?} em {on}");
            assert!(periods.iter().all(|p| p.to.is_none_or(|to| to >= p.from)));
        }
    }

    #[test]
    fn pause_and_resume_on_the_same_day_return_to_the_original_periods() {
        let start = vec![period(HabitStatus::Active, d(2026, 8, 16), None)];
        let paused = apply_action(&start, LifecycleAction::Pause, today()).unwrap();
        let resumed = apply_action(&paused, LifecycleAction::Resume, today()).unwrap();
        assert_eq!(
            resumed,
            vec![period(HabitStatus::Active, d(2026, 8, 16), None)]
        );
    }

    #[test]
    fn archive_and_restore_on_the_same_day_leave_no_empty_period() {
        let start = vec![period(HabitStatus::Active, d(2026, 8, 16), None)];
        let archived = apply_action(&start, LifecycleAction::Archive, today()).unwrap();
        let restored = apply_action(&archived, LifecycleAction::Restore, today()).unwrap();
        assert_eq!(restored, start);
    }

    #[test]
    fn habit_created_today_and_paused_today_never_has_an_empty_active_period() {
        let start = vec![initial_period(today())];
        let paused = apply_action(&start, LifecycleAction::Pause, today()).unwrap();
        assert_eq!(paused, vec![period(HabitStatus::Paused, today(), None)]);
    }

    #[test]
    fn same_day_change_keeps_the_earlier_closed_periods() {
        let periods = vec![
            period(HabitStatus::Active, d(2026, 8, 16), Some(d(2026, 11, 29))),
            period(HabitStatus::Paused, d(2026, 11, 30), None),
        ];
        let resumed = apply_action(&periods, LifecycleAction::Resume, today()).unwrap();
        assert_eq!(
            resumed,
            vec![period(HabitStatus::Active, d(2026, 8, 16), None)]
        );
    }

    #[test]
    fn input_order_does_not_matter_and_output_is_sorted_by_start() {
        let periods = [
            period(HabitStatus::Paused, d(2026, 11, 10), None),
            period(HabitStatus::Active, d(2026, 8, 16), Some(d(2026, 11, 9))),
        ];
        let next = apply_action(&periods, LifecycleAction::Resume, d(2026, 11, 20)).unwrap();
        let starts: Vec<NaiveDate> = next.iter().map(|p| p.from).collect();
        assert_eq!(
            starts,
            vec![d(2026, 8, 16), d(2026, 11, 10), d(2026, 11, 20)]
        );
    }

    #[test]
    fn invalid_transitions_are_typed_errors() {
        let active = [period(HabitStatus::Active, d(2026, 8, 16), None)];
        let paused = [period(HabitStatus::Paused, d(2026, 8, 16), None)];
        let archived = [period(HabitStatus::Archived, d(2026, 8, 16), None)];
        assert_eq!(
            apply_action(&active, LifecycleAction::Resume, today()),
            Err(LifecycleError::InvalidTransition {
                action: LifecycleAction::Resume,
                from: HabitStatus::Active
            })
        );
        assert_eq!(
            apply_action(&active, LifecycleAction::Restore, today()),
            Err(LifecycleError::InvalidTransition {
                action: LifecycleAction::Restore,
                from: HabitStatus::Active
            })
        );
        assert_eq!(
            apply_action(&archived, LifecycleAction::Archive, today()),
            Err(LifecycleError::InvalidTransition {
                action: LifecycleAction::Archive,
                from: HabitStatus::Archived
            })
        );
        assert_eq!(
            apply_action(&paused, LifecycleAction::Restore, today()),
            Err(LifecycleError::InvalidTransition {
                action: LifecycleAction::Restore,
                from: HabitStatus::Paused
            })
        );
        assert_eq!(
            apply_action(&paused, LifecycleAction::Pause, today()),
            Err(LifecycleError::InvalidTransition {
                action: LifecycleAction::Pause,
                from: HabitStatus::Paused
            })
        );
        assert_eq!(
            apply_action(&archived, LifecycleAction::Resume, today()),
            Err(LifecycleError::InvalidTransition {
                action: LifecycleAction::Resume,
                from: HabitStatus::Archived
            })
        );
    }

    #[test]
    fn failed_transition_leaves_the_input_untouched() {
        let periods = vec![period(HabitStatus::Active, d(2026, 8, 16), None)];
        let before = periods.clone();
        assert!(apply_action(&periods, LifecycleAction::Resume, today()).is_err());
        assert_eq!(periods, before);
    }

    #[test]
    fn periods_without_one_open_period_are_rejected() {
        let closed = [period(
            HabitStatus::Active,
            d(2026, 8, 16),
            Some(d(2026, 9, 1)),
        )];
        assert_eq!(
            apply_action(&closed, LifecycleAction::Pause, today()),
            Err(LifecycleError::NoOpenPeriod)
        );
        assert_eq!(
            apply_action(&[], LifecycleAction::Pause, today()),
            Err(LifecycleError::NoOpenPeriod)
        );
        let two_open = [
            period(HabitStatus::Active, d(2026, 8, 16), None),
            period(HabitStatus::Paused, d(2026, 9, 1), None),
        ];
        assert_eq!(
            apply_action(&two_open, LifecycleAction::Pause, today()),
            Err(LifecycleError::MultipleOpenPeriods)
        );
    }

    // P2 (sessão C): arquivar vale a partir de pausado.

    #[test]
    fn archiving_a_paused_habit_closes_paused_yesterday_and_opens_archived_today() {
        let periods = [
            period(HabitStatus::Active, d(2026, 8, 16), Some(d(2026, 11, 9))),
            period(HabitStatus::Paused, d(2026, 11, 10), None),
        ];
        let next = apply_action(&periods, LifecycleAction::Archive, d(2026, 11, 20)).unwrap();
        assert_eq!(
            next,
            vec![
                period(HabitStatus::Active, d(2026, 8, 16), Some(d(2026, 11, 9))),
                period(HabitStatus::Paused, d(2026, 11, 10), Some(d(2026, 11, 19))),
                period(HabitStatus::Archived, d(2026, 11, 20), None),
            ]
        );
        assert_eq!(current_status(&next), Some(HabitStatus::Archived));
    }

    #[test]
    fn pausing_and_archiving_on_the_same_day_leaves_no_empty_paused_period() {
        let start = vec![period(HabitStatus::Active, d(2026, 8, 16), None)];
        let paused = apply_action(&start, LifecycleAction::Pause, today()).unwrap();
        let archived = apply_action(&paused, LifecycleAction::Archive, today()).unwrap();
        assert_eq!(
            archived,
            vec![
                period(HabitStatus::Active, d(2026, 8, 16), Some(d(2026, 11, 29))),
                period(HabitStatus::Archived, today(), None),
            ]
        );
    }

    #[test]
    fn a_paused_habit_archived_then_restored_comes_back_active() {
        let periods = [
            period(HabitStatus::Active, d(2026, 8, 16), Some(d(2026, 11, 9))),
            period(HabitStatus::Paused, d(2026, 11, 10), None),
        ];
        let archived = apply_action(&periods, LifecycleAction::Archive, d(2026, 11, 20)).unwrap();
        let restored = apply_action(&archived, LifecycleAction::Restore, d(2026, 11, 25)).unwrap();
        assert_eq!(current_status(&restored), Some(HabitStatus::Active));
        assert_eq!(restored.iter().filter(|p| p.to.is_none()).count(), 1);
        assert!(restored.iter().all(|p| p.to.is_none_or(|to| to >= p.from)));
    }

    #[test]
    fn every_offered_action_is_accepted_and_the_others_are_not() {
        let statuses = [
            HabitStatus::Active,
            HabitStatus::Paused,
            HabitStatus::Archived,
        ];
        let actions = [
            LifecycleAction::Pause,
            LifecycleAction::Resume,
            LifecycleAction::Archive,
            LifecycleAction::Restore,
        ];
        for status in statuses {
            for action in actions {
                assert_eq!(
                    action.accepts(status),
                    available_actions(status).contains(&action),
                    "{action:?} em {status:?}"
                );
            }
        }
        assert_eq!(
            available_actions(HabitStatus::Active),
            &[LifecycleAction::Pause, LifecycleAction::Archive]
        );
        assert_eq!(
            available_actions(HabitStatus::Paused),
            &[LifecycleAction::Resume, LifecycleAction::Archive]
        );
        assert_eq!(
            available_actions(HabitStatus::Archived),
            &[LifecycleAction::Restore]
        );
    }

    #[test]
    fn actions_map_to_the_target_status() {
        assert_eq!(LifecycleAction::Pause.to_status(), HabitStatus::Paused);
        assert_eq!(LifecycleAction::Resume.to_status(), HabitStatus::Active);
        assert_eq!(LifecycleAction::Archive.to_status(), HabitStatus::Archived);
        assert_eq!(LifecycleAction::Restore.to_status(), HabitStatus::Active);
    }

    #[test]
    fn first_period_of_a_new_habit_is_active_from_its_start_date() {
        assert_eq!(
            initial_period(d(2026, 8, 16)),
            period(HabitStatus::Active, d(2026, 8, 16), None)
        );
    }

    // Exclusão.

    #[test]
    fn deleting_a_common_habit_cascades_to_logs_subtasks_dependencies_periods_and_reminders() {
        let entities = cascaded_entities(HabitKind::Workout);
        for expected in [
            CascadedEntity::HabitLog,
            CascadedEntity::Subtask,
            CascadedEntity::SubtaskLog,
            CascadedEntity::HabitDependency,
            CascadedEntity::HabitStatusPeriod,
            CascadedEntity::Reminder,
        ] {
            assert!(entities.contains(&expected), "faltou {expected:?}");
        }
        assert!(!entities.contains(&CascadedEntity::WaterEntry));
        assert!(!entities.contains(&CascadedEntity::Meal));
    }

    #[test]
    fn deleting_the_water_habit_also_deletes_water_entries() {
        let entities = cascaded_entities(HabitKind::Water);
        assert!(entities.contains(&CascadedEntity::WaterEntry));
        assert!(entities.contains(&CascadedEntity::HabitStatusPeriod));
        assert!(!entities.contains(&CascadedEntity::Meal));
    }

    #[test]
    fn deleting_the_food_habit_also_deletes_meals_and_their_nutrients() {
        let entities = cascaded_entities(HabitKind::Food);
        assert!(entities.contains(&CascadedEntity::Meal));
        assert!(entities.contains(&CascadedEntity::MealNutrient));
        assert!(!entities.contains(&CascadedEntity::WaterEntry));
    }

    #[test]
    fn deletion_keeps_saved_meals_nutrition_goals_and_templates() {
        assert!(PRESERVED_ON_DELETE.contains(&PreservedEntity::SavedMeal));
        assert!(PRESERVED_ON_DELETE.contains(&PreservedEntity::SavedMealNutrient));
        assert!(PRESERVED_ON_DELETE.contains(&PreservedEntity::NutritionGoal));
        assert!(PRESERVED_ON_DELETE.contains(&PreservedEntity::Template));
    }

    #[test]
    fn dialog_counts_habit_log_and_subtask_log_for_a_common_habit() {
        let counts = RecordCounts {
            habit_logs: 12,
            subtask_logs: 52,
            water_entries: 99,
            meals: 99,
        };
        assert_eq!(deletion_dialog_count(HabitKind::Workout, counts), 64);
    }

    #[test]
    fn dialog_counts_the_five_water_entries_of_the_water_habit() {
        let counts = RecordCounts {
            water_entries: 5,
            ..RecordCounts::default()
        };
        assert_eq!(deletion_dialog_count(HabitKind::Water, counts), 5);
    }

    #[test]
    fn dialog_counts_the_meals_of_the_food_habit() {
        let counts = RecordCounts {
            meals: 3,
            ..RecordCounts::default()
        };
        assert_eq!(deletion_dialog_count(HabitKind::Food, counts), 3);
    }

    // D4: um hábito por tipo.

    #[test]
    fn second_water_habit_is_rejected_even_when_the_first_is_paused_or_archived() {
        let existing = [HabitKind::Generic, HabitKind::Water];
        assert_eq!(
            ensure_kind_available(&existing, HabitKind::Water),
            Err(LifecycleError::KindAlreadyExists(HabitKind::Water))
        );
        assert_eq!(ensure_kind_available(&existing, HabitKind::Food), Ok(()));
    }

    #[test]
    fn second_food_habit_is_rejected() {
        assert_eq!(
            ensure_kind_available(&[HabitKind::Food], HabitKind::Food),
            Err(LifecycleError::KindAlreadyExists(HabitKind::Food))
        );
    }

    #[test]
    fn other_kinds_can_repeat() {
        let existing = [HabitKind::Workout, HabitKind::Workout, HabitKind::Generic];
        for kind in [
            HabitKind::Generic,
            HabitKind::Workout,
            HabitKind::Reading,
            HabitKind::Study,
            HabitKind::Sleep,
        ] {
            assert_eq!(ensure_kind_available(&existing, kind), Ok(()));
        }
    }

    #[test]
    fn quick_log_opens_creation_only_when_the_singleton_habit_is_missing() {
        assert!(quick_log_requires_creation(
            HabitKind::Water,
            &[HabitKind::Generic]
        ));
        assert!(!quick_log_requires_creation(
            HabitKind::Water,
            &[HabitKind::Water]
        ));
        assert!(quick_log_requires_creation(HabitKind::Food, &[]));
        assert!(!quick_log_requires_creation(
            HabitKind::Food,
            &[HabitKind::Food]
        ));
        assert!(!quick_log_requires_creation(HabitKind::Generic, &[]));
    }

    // Duplicar.

    #[test]
    fn duplicate_name_appends_copia() {
        assert_eq!(duplicate_name("Leitura"), "Leitura (cópia)");
    }

    #[test]
    fn duplicating_upper_body_keeps_config_and_the_five_subtasks_in_order() {
        let original = habit("Upper Body", HabitKind::Workout);
        let subtasks = upper_body_subtasks();
        let copy = duplicate(&original, &subtasks, &[HabitKind::Workout], 15, today()).unwrap();
        assert_eq!(copy.config.name, "Upper Body (cópia)");
        assert_eq!(copy.config.subtasks, subtasks);
        assert_eq!(copy.config.tracking, original.tracking);
        assert_eq!(copy.config.goal_min, Some(4.0));
        assert_eq!(copy.config.weekdays, original.weekdays);
        assert_eq!(copy.config.time_of_day, original.time_of_day);
        assert_eq!(copy.config.description, original.description);
    }

    #[test]
    fn duplicate_starts_today_active_at_the_end_of_the_list() {
        let original = habit("Leitura", HabitKind::Reading);
        let copy = duplicate(&original, &[], &[HabitKind::Reading], 15, today()).unwrap();
        assert_eq!(copy.start_date, today());
        assert_eq!(copy.sort_order, 15);
        assert_eq!(
            copy.initial_period,
            period(HabitStatus::Active, today(), None)
        );
    }

    #[test]
    fn duplicate_does_not_change_the_original() {
        let original = habit("Leitura", HabitKind::Reading);
        let before = original.clone();
        let _ = duplicate(&original, &[], &[HabitKind::Reading], 15, today()).unwrap();
        assert_eq!(original, before);
    }

    #[test]
    fn duplicate_keeps_a_future_end_date_and_drops_a_past_one() {
        let mut original = habit("Leitura", HabitKind::Reading);
        original.end_date = Some(d(2026, 12, 31));
        let copy = duplicate(&original, &[], &[], 1, today()).unwrap();
        assert_eq!(copy.end_date, Some(d(2026, 12, 31)));
        original.end_date = Some(d(2026, 11, 1));
        let copy = duplicate(&original, &[], &[], 1, today()).unwrap();
        assert_eq!(copy.end_date, None);
    }

    #[test]
    fn duplicating_the_water_or_food_habit_is_rejected() {
        let water = habit("Hidratação", HabitKind::Water);
        assert_eq!(
            duplicate(&water, &[], &[HabitKind::Water], 1, today()),
            Err(LifecycleError::KindAlreadyExists(HabitKind::Water))
        );
        let food = habit("Alimentação", HabitKind::Food);
        assert_eq!(
            duplicate(&food, &[], &[HabitKind::Food], 1, today()),
            Err(LifecycleError::KindAlreadyExists(HabitKind::Food))
        );
    }

    // Templates.

    #[test]
    fn template_is_a_snapshot_independent_of_the_source_habit() {
        let mut source = habit("Upper Body", HabitKind::Workout);
        let snapshot = HabitSnapshot::from_habit(&source, &upper_body_subtasks());
        source.name = "Outro nome".to_string();
        source.goal_min = Some(1.0);
        assert_eq!(snapshot.name, "Upper Body");
        assert_eq!(snapshot.goal_min, Some(4.0));
        assert_eq!(snapshot.subtasks.len(), 5);
    }

    #[test]
    fn using_a_template_of_two_habits_creates_two_new_habits() {
        let a = HabitSnapshot::from_habit(
            &habit("Upper Body", HabitKind::Workout),
            &upper_body_subtasks(),
        );
        let b = HabitSnapshot::from_habit(&habit("Lower Body", HabitKind::Workout), &[]);
        let template = TemplateSnapshot::new(vec![a, b]);
        let created = instantiate_template(&template, &[], 10, today()).unwrap();
        assert_eq!(created.len(), 2);
        assert_eq!(created[0].config.name, "Upper Body");
        assert_eq!(created[1].config.name, "Lower Body");
        assert_eq!(created[0].sort_order, 10);
        assert_eq!(created[1].sort_order, 11);
        assert!(created.iter().all(|h| h.start_date == today()));
        assert!(
            created
                .iter()
                .all(|h| h.initial_period == period(HabitStatus::Active, today(), None))
        );
        assert_eq!(created[0].config.subtasks.len(), 5);
    }

    #[test]
    fn using_the_same_template_twice_gives_independent_habits() {
        let a = HabitSnapshot::from_habit(&habit("Upper Body", HabitKind::Workout), &[]);
        let template = TemplateSnapshot::new(vec![a]);
        let first = instantiate_template(&template, &[], 1, today()).unwrap();
        let second = instantiate_template(&template, &[HabitKind::Workout], 2, today()).unwrap();
        assert_eq!(first[0].config, second[0].config);
        assert_eq!(template.habits.len(), 1);
    }

    #[test]
    fn template_with_water_is_rejected_when_the_water_habit_exists_and_creates_nothing() {
        let gym = HabitSnapshot::from_habit(&habit("Treino", HabitKind::Workout), &[]);
        let water = HabitSnapshot::from_habit(&habit("Beber 3 L", HabitKind::Water), &[]);
        let template = TemplateSnapshot::new(vec![gym, water]);
        assert_eq!(
            instantiate_template(&template, &[HabitKind::Water], 1, today()),
            Err(LifecycleError::KindAlreadyExists(HabitKind::Water))
        );
        assert!(instantiate_template(&template, &[], 1, today()).is_ok());
    }

    #[test]
    fn template_with_two_water_habits_is_rejected() {
        let water = HabitSnapshot::from_habit(&habit("Água", HabitKind::Water), &[]);
        let template = TemplateSnapshot::new(vec![water.clone(), water]);
        assert_eq!(
            instantiate_template(&template, &[], 1, today()),
            Err(LifecycleError::KindAlreadyExists(HabitKind::Water))
        );
    }

    #[test]
    fn template_with_an_unknown_format_version_is_rejected() {
        let template = TemplateSnapshot {
            version: 99,
            habits: Vec::new(),
        };
        assert_eq!(
            instantiate_template(&template, &[], 1, today()),
            Err(LifecycleError::UnsupportedTemplateVersion(99))
        );
    }

    #[test]
    fn builtin_templates_cannot_be_modified() {
        assert!(!can_modify_template(true));
        assert!(can_modify_template(false));
    }
}
