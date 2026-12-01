//! Motor de cálculo do dia, compartilhado pelos casos de uso.
//!
//! Lê os dados de um intervalo UMA vez (`RangeData::load`) e calcula estado,
//! progresso e resumo de cada dia na memória, com o domínio. É o que torna
//! viável varrer um intervalo para a sequência e o recorde sem tabela de
//! agregados (PROVISÓRIO da onda 1, banco.md pendência 2). Nenhuma regra de
//! §6 é reimplementada aqui: tudo vem de `ritmo_domain`.

use std::collections::HashMap;

use chrono::{NaiveDate, NaiveTime, Timelike};
use ritmo_domain::day::DaySummary;
use ritmo_domain::habit::{Habit, HabitKind, HabitLog, StatusPeriod};
use ritmo_domain::ids::{HabitId, SubtaskId};
use ritmo_domain::nutrition::Nutrient;
use ritmo_domain::schedule::is_scheduled;
use ritmo_domain::state::{
    DayInput, DayRecords, DayTiming, EffectiveGoals, HabitDayOutcome, HabitDayState, Progress,
    evaluate_day, progress_of,
};
use ritmo_domain::subtasks::DependencyEdge;

use crate::app::App;
use crate::error::{AppError, AppResult, Entity};

/// Dados lidos do intervalo `[from, to]`, prontos para o domínio.
pub(crate) struct RangeData {
    habits: Vec<Habit>,
    periods: HashMap<HabitId, Vec<StatusPeriod>>,
    subtask_totals: HashMap<HabitId, u32>,
    subtask_done: HashMap<(HabitId, NaiveDate), u32>,
    logs: HashMap<(HabitId, NaiveDate), HabitLog>,
    water: HashMap<NaiveDate, i64>,
    kcal: HashMap<NaiveDate, f64>,
    kcal_goal: Option<f64>,
    dependencies: Vec<DependencyEdge>,
}

/// Resultado de um hábito num dia, com o que a tela precisa para mostrá-lo.
pub(crate) struct HabitEval<'a> {
    pub(crate) habit: &'a Habit,
    pub(crate) outcome: HabitDayOutcome,
    pub(crate) progress: Progress,
    pub(crate) goals: EffectiveGoals,
    pub(crate) log: Option<&'a HabitLog>,
    pub(crate) subtasks_done: u32,
    pub(crate) subtasks_total: u32,
}

impl HabitEval<'_> {
    pub(crate) fn fraction(&self) -> f64 {
        self.progress.fraction(&self.goals)
    }
}

impl RangeData {
    pub(crate) fn load(app: &App, from: NaiveDate, to: NaiveDate) -> AppResult<Self> {
        let store = app.store();
        let habits = store.habits()?;

        let mut periods: HashMap<HabitId, Vec<StatusPeriod>> = HashMap::new();
        for (id, period) in store.all_status_periods()? {
            periods.entry(id).or_default().push(period);
        }

        let subtasks = store.all_subtasks()?;
        let owner: HashMap<SubtaskId, HabitId> =
            subtasks.iter().map(|s| (s.id, s.habit_id)).collect();
        let mut subtask_totals: HashMap<HabitId, u32> = HashMap::new();
        for subtask in &subtasks {
            *subtask_totals.entry(subtask.habit_id).or_insert(0) += 1;
        }
        let mut subtask_done: HashMap<(HabitId, NaiveDate), u32> = HashMap::new();
        for log in store.subtask_logs_between(from, to)? {
            if let Some(habit_id) = owner.get(&log.subtask_id) {
                *subtask_done.entry((*habit_id, log.date)).or_insert(0) += 1;
            }
        }

        let logs = store
            .habit_logs_between(from, to)?
            .into_iter()
            .map(|row| ((row.habit_id, row.date), row.log))
            .collect();
        let water = store.water_totals_between(from, to)?.into_iter().collect();
        let kcal = store.kcal_totals_between(from, to)?.into_iter().collect();
        let kcal_goal = store.nutrition_goals()?.target(Nutrient::Kcal);

        Ok(RangeData {
            habits,
            periods,
            subtask_totals,
            subtask_done,
            logs,
            water,
            kcal,
            kcal_goal,
            dependencies: store.all_dependencies()?,
        })
    }

    pub(crate) fn habits(&self) -> &[Habit] {
        &self.habits
    }

    pub(crate) fn dependencies(&self) -> &[DependencyEdge] {
        &self.dependencies
    }

    pub(crate) fn habit(&self, id: HabitId) -> Option<&Habit> {
        self.habits.iter().find(|h| h.id == id)
    }

    /// Estado do hábito em `date`, programado ou não.
    pub(crate) fn evaluate<'a>(
        &'a self,
        habit: &'a Habit,
        date: NaiveDate,
        today: NaiveDate,
    ) -> HabitEval<'a> {
        let periods: &[StatusPeriod] = self
            .periods
            .get(&habit.id)
            .map(Vec::as_slice)
            .unwrap_or_default();
        let scheduled = is_scheduled(habit, periods, date);

        let log = self.logs.get(&(habit.id, date));
        let subtasks_total = self.subtask_totals.get(&habit.id).copied().unwrap_or(0);
        let subtasks_done = self
            .subtask_done
            .get(&(habit.id, date))
            .copied()
            .unwrap_or(0);
        let records = DayRecords {
            log,
            subtasks_done,
            subtasks_total,
            water_ml: self.water.get(&date).copied().unwrap_or(0),
            food_kcal: self.kcal.get(&date).copied(),
        };
        let progress = progress_of(habit, &records);
        let goals = EffectiveGoals::resolve(habit, subtasks_total, self.kcal_goal);
        let outcome = evaluate_day(&DayInput {
            scheduled,
            timing: DayTiming::of(date, today),
            log,
            progress,
            goals,
        });
        HabitEval {
            habit,
            outcome,
            progress,
            goals,
            log,
            subtasks_done,
            subtasks_total,
        }
    }

    /// Hábitos programados em `date` (inclui os pulados), na ordem da lista.
    pub(crate) fn evaluate_day(&self, date: NaiveDate, today: NaiveDate) -> Vec<HabitEval<'_>> {
        self.habits
            .iter()
            .map(|habit| self.evaluate(habit, date, today))
            .filter(|eval| eval.outcome.state != HabitDayState::Unscheduled)
            .collect()
    }

    /// Resumo do dia: pulados e não programados ficam fora (domínio).
    pub(crate) fn summary(&self, date: NaiveDate, today: NaiveDate) -> DaySummary {
        DaySummary::from_outcomes(
            date,
            self.habits
                .iter()
                .map(|habit| self.evaluate(habit, date, today).outcome),
        )
    }

    /// Resumos de cada dia de `from` a `to`, inclusive.
    pub(crate) fn summaries(
        &self,
        from: NaiveDate,
        to: NaiveDate,
        today: NaiveDate,
    ) -> Vec<DaySummary> {
        from.iter_days()
            .take_while(|date| *date <= to)
            .map(|date| self.summary(date, today))
            .collect()
    }
}

/// Estado e progresso de um hábito num dia, para devolver à UI.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct HabitProgress {
    pub(crate) state: HabitDayState,
    pub(crate) min_reached: bool,
    pub(crate) progress_value: f64,
    pub(crate) fraction: f64,
}

pub(crate) fn habit_progress(
    app: &App,
    habit_id: HabitId,
    date: NaiveDate,
) -> AppResult<HabitProgress> {
    let data = RangeData::load(app, date, date)?;
    let habit = data
        .habit(habit_id)
        .ok_or_else(|| AppError::not_found(Entity::Habit, habit_id.0))?;
    let eval = data.evaluate(habit, date, app.today());
    Ok(HabitProgress {
        state: eval.outcome.state,
        min_reached: eval.outcome.min_reached,
        progress_value: eval.progress.value,
        fraction: eval.fraction(),
    })
}

pub(crate) fn require_habit(app: &App, id: HabitId) -> AppResult<Habit> {
    app.store()
        .habit(id)?
        .ok_or_else(|| AppError::not_found(Entity::Habit, id.0))
}

/// O único hábito de um tipo (água ou alimentação, decisão D4).
/// `MissingHabit` quando não existe: a UI abre a criação dele.
pub(crate) fn find_habit_of_kind(app: &App, kind: HabitKind) -> AppResult<Habit> {
    app.store()
        .habits()?
        .into_iter()
        .find(|h| h.kind == kind)
        .ok_or(AppError::MissingHabit(kind))
}

/// Hora com precisão de minuto (`'HH:MM'` no banco).
pub(crate) fn minute_precision(time: NaiveTime) -> NaiveTime {
    time.with_second(0)
        .and_then(|t| t.with_nanosecond(0))
        .unwrap_or(time)
}
