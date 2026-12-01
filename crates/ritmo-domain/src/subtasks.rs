//! Subtarefas e dependências (§6.4 e §6.5).
//! Regras em docs/dominio/subtarefas-e-dependencias.md. O estado completo do
//! hábito no dia é de `state.rs`; aqui ficam o progresso "3/5", a conclusão
//! automática e manual, a duração da sessão e o grafo de dependências.

use std::collections::{BTreeMap, BTreeSet, HashSet};

use chrono::{NaiveDate, NaiveDateTime, TimeDelta};
use thiserror::Error;

use crate::habit::Tracking;
use crate::ids::{HabitId, SubtaskId};

/// Uma linha de `subtask_log`: subtarefa marcada num dia. Desmarcar apaga a linha.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SubtaskLog {
    pub subtask_id: SubtaskId,
    pub date: NaiveDate,
    pub done_at: NaiveDateTime,
}

/// Progresso do dia, exibido como "done/total" (ex.: 3/5).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SubtaskProgress {
    pub done: usize,
    pub total: usize,
}

impl SubtaskProgress {
    /// Todas as subtarefas feitas. Sem subtarefas nunca é "todas".
    pub fn all_done(self) -> bool {
        self.total > 0 && self.done >= self.total
    }

    pub fn has_progress(self) -> bool {
        self.done > 0
    }

    /// Fração 0..=1 para barra e anel. `None` sem subtarefas.
    pub fn fraction(self) -> Option<f64> {
        if self.total == 0 {
            None
        } else {
            Some(self.done as f64 / self.total as f64)
        }
    }
}

/// Progresso do dia: linhas de `subtask_log` de `date` sobre as subtarefas atuais
/// do hábito. Linhas de outras subtarefas e de outros dias não contam.
pub fn progress(subtasks: &[SubtaskId], logs: &[SubtaskLog], date: NaiveDate) -> SubtaskProgress {
    let all: HashSet<SubtaskId> = subtasks.iter().copied().collect();
    let done: HashSet<SubtaskId> = logs
        .iter()
        .filter(|l| l.date == date && all.contains(&l.subtask_id))
        .map(|l| l.subtask_id)
        .collect();
    SubtaskProgress {
        done: done.len(),
        total: all.len(),
    }
}

/// Meta mínima em número de subtarefas. `goal_min` nulo vale todas (decisão D3),
/// e uma mínima maior que o total atual é limitada ao total.
pub fn min_goal_count(goal_min: Option<f64>, total: usize) -> usize {
    match goal_min {
        Some(min) if min.is_finite() && min > 0.0 => (min.ceil() as usize).min(total),
        Some(_) | None => total,
    }
}

/// Meta mínima atingida: concluídas `>=` mínima. Não depende de `auto_complete`.
pub fn min_reached(progress: SubtaskProgress, goal_min: Option<f64>) -> bool {
    progress.total > 0 && progress.done >= min_goal_count(goal_min, progress.total)
}

/// Conclusão automática: derivada, nunca grava `manual_done`. Com
/// `auto_complete = 0` só a conclusão manual conclui.
pub fn is_auto_completed(auto_complete: bool, progress: SubtaskProgress) -> bool {
    auto_complete && progress.all_done()
}

/// Concluído pelas regras 1, 2 e 4 do §6.2, para o mecanismo de subtarefas:
/// `manual_done = 1` vence, `manual_done = 0` ignora o automático.
pub fn is_complete(
    auto_complete: bool,
    progress: SubtaskProgress,
    manual_done: Option<bool>,
) -> bool {
    match manual_done {
        Some(true) => true,
        Some(false) => false,
        None => is_auto_completed(auto_complete, progress),
    }
}

/// Ação do botão de conclusão manual da tela de treino (§5.9).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ManualAction {
    /// "Concluir manualmente".
    Complete,
    /// "Desfazer conclusão manual".
    UndoComplete,
}

/// Que ação o botão oferece, dado o `manual_done` atual.
pub fn manual_action(manual_done: Option<bool>) -> ManualAction {
    match manual_done {
        Some(true) => ManualAction::UndoComplete,
        Some(false) | None => ManualAction::Complete,
    }
}

/// `manual_done` depois da ação (decisão D6): concluir grava `1`, desfazer volta
/// a `NULL`. Nenhuma das duas toca em `subtask_log`.
pub fn manual_done_after(action: ManualAction) -> Option<bool> {
    match action {
        ManualAction::Complete => Some(true),
        ManualAction::UndoComplete => None,
    }
}

/// Duração da sessão do dia (decisão D7): maior `done_at` menos menor `done_at`
/// das linhas das subtarefas do hábito em `date`. Uma só linha dá zero; nenhuma
/// linha (inclusive conclusão manual) não tem sessão.
pub fn session_duration(
    subtasks: &[SubtaskId],
    logs: &[SubtaskLog],
    date: NaiveDate,
) -> Option<TimeDelta> {
    let all: HashSet<SubtaskId> = subtasks.iter().copied().collect();
    let mut times = logs
        .iter()
        .filter(|l| l.date == date && all.contains(&l.subtask_id))
        .map(|l| l.done_at);
    let first = times.next()?;
    let (min, max) = times.fold((first, first), |(min, max), t| (min.min(t), max.max(t)));
    Some(max - min)
}

/// Como o treino do dia foi concluído, para o banner e o botão de conclusão
/// manual da tela de treino (§5.9).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompletionKind {
    /// Não concluído: o botão oferece "Concluir treino manualmente".
    InProgress,
    /// Concluído pelo progresso (todas as subtarefas, `auto_complete`): sem ação.
    Automatic,
    /// Concluído por `manual_done = 1`: o botão oferece desfazer.
    Manual,
}

/// Classifica a conclusão a partir do estado já calculado (`is_done`) e do
/// `manual_done` do dia. Só `manual_done = 1` é manual; concluído sem ele veio
/// do progresso. Não concluído é sempre `InProgress`, inclusive com o hábito
/// fora do dia programado.
pub fn completion_kind(is_done: bool, manual_done: Option<bool>) -> CompletionKind {
    match (is_done, manual_done) {
        (false, _) => CompletionKind::InProgress,
        (true, Some(true)) => CompletionKind::Manual,
        (true, Some(false) | None) => CompletionKind::Automatic,
    }
}

/// Teto de marcadores de séries por exercício, para a linha não estourar.
/// PROVISÓRIO: o handoff não define limite.
pub const MAX_SERIES_MARKERS: usize = 12;

/// Quantidade de séries de um exercício, lida do início de `subtask.detail` no
/// formato "N séries" (ex.: "4 séries × 10 · 60 kg" vale 4). Sem esse padrão,
/// zero (sem marcadores). Limitada a [`MAX_SERIES_MARKERS`]. PROVISÓRIO: as
/// séries não são marcáveis, só desenhadas.
pub fn series_count(detail: Option<&str>) -> usize {
    let Some(text) = detail else {
        return 0;
    };
    let text = text.trim_start();
    let digits_end = text
        .find(|c: char| !c.is_ascii_digit())
        .unwrap_or(text.len());
    let (digits, rest) = text.split_at(digits_end);
    if digits.is_empty() || !rest.trim_start().to_lowercase().starts_with("série") {
        return 0;
    }
    // Número grande demais para `usize` conta como "muitas" e cai no teto.
    digits
        .parse::<usize>()
        .unwrap_or(usize::MAX)
        .min(MAX_SERIES_MARKERS)
}

/// Uma sessão de dias anteriores, para "Sessões anteriores" (§5.9).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionSummary {
    pub date: NaiveDate,
    /// Duração derivada (D7) em minutos inteiros. `None` quando não há o que
    /// mostrar: uma só subtarefa feita ou menos de um minuto entre a primeira e
    /// a última.
    pub minutes: Option<u32>,
    /// Subtarefas feitas no dia.
    pub done: usize,
    /// Subtarefas atuais do hábito.
    pub total: usize,
    /// Uma entrada por subtarefa, na ordem recebida: feita naquele dia?
    pub marks: Vec<bool>,
}

impl SessionSummary {
    /// Todas as subtarefas feitas ("todas as séries").
    pub fn all_done(&self) -> bool {
        self.total > 0 && self.done >= self.total
    }
}

/// Até `limit` sessões anteriores a `today`: os dias mais recentes com ao menos
/// uma linha de `subtask_log` do hábito, do mais novo para o mais antigo. Dia
/// sem linha (inclusive conclusão manual sem subtarefas) não é sessão.
/// `subtasks` está na ordem de exibição (`position`).
pub fn previous_sessions(
    subtasks: &[SubtaskId],
    logs: &[SubtaskLog],
    today: NaiveDate,
    limit: usize,
) -> Vec<SessionSummary> {
    let all: HashSet<SubtaskId> = subtasks.iter().copied().collect();
    let days: BTreeSet<NaiveDate> = logs
        .iter()
        .filter(|l| l.date < today && all.contains(&l.subtask_id))
        .map(|l| l.date)
        .collect();
    days.into_iter()
        .rev()
        .take(limit)
        .map(|date| {
            let done: HashSet<SubtaskId> = logs
                .iter()
                .filter(|l| l.date == date)
                .map(|l| l.subtask_id)
                .collect();
            let marks: Vec<bool> = subtasks.iter().map(|id| done.contains(id)).collect();
            SessionSummary {
                date,
                minutes: session_duration(subtasks, logs, date).and_then(whole_minutes),
                done: marks.iter().filter(|&&mark| mark).count(),
                total: subtasks.len(),
                marks,
            }
        })
        .collect()
}

/// Minutos inteiros da duração; `None` abaixo de um minuto (inclui zero).
fn whole_minutes(duration: TimeDelta) -> Option<u32> {
    u32::try_from(duration.num_minutes())
        .ok()
        .filter(|&minutes| minutes > 0)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum SubtaskConfigError {
    #[error("um hábito de subtarefas precisa de ao menos uma subtarefa")]
    NoSubtasks,
    #[error("a meta mínima não pode passar da ideal")]
    MinAboveIdeal,
}

/// Validação ao salvar o formulário (§5.8): subtarefas precisam de ao menos uma
/// subtarefa, e `goal_min <= goal_ideal` quando ambos existem.
pub fn validate_subtask_config(
    tracking: Tracking,
    subtask_count: usize,
    goal_min: Option<f64>,
    goal_ideal: Option<f64>,
) -> Result<(), SubtaskConfigError> {
    match tracking {
        Tracking::Subtasks if subtask_count == 0 => return Err(SubtaskConfigError::NoSubtasks),
        Tracking::Subtasks
        | Tracking::Checkbox
        | Tracking::Counter
        | Tracking::Duration
        | Tracking::Quantity => {}
    }
    if let (Some(min), Some(ideal)) = (goal_min, goal_ideal)
        && min > ideal
    {
        return Err(SubtaskConfigError::MinAboveIdeal);
    }
    Ok(())
}

/// Aresta de `habit_dependency`: `habit` só fica disponível depois que
/// `depends_on` for concluído no dia.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct DependencyEdge {
    pub habit: HabitId,
    pub depends_on: HabitId,
}

/// Dependências de `habit` ainda não concluídas no dia, na ordem de `deps`.
/// `done_today` traz os hábitos concluídos (inclusive por conclusão manual).
/// Dependência pulada, não programada, pausada ou arquivada no dia não está em
/// `done_today` e bloqueia, leitura literal do §6.5 (PROVISÓRIO).
pub fn pending_dependencies(
    habit: HabitId,
    deps: &[DependencyEdge],
    done_today: &HashSet<HabitId>,
) -> Vec<HabitId> {
    let mut pending = Vec::new();
    for edge in deps.iter().filter(|e| e.habit == habit) {
        if !done_today.contains(&edge.depends_on) && !pending.contains(&edge.depends_on) {
            pending.push(edge.depends_on);
        }
    }
    pending
}

/// Bloqueado no dia: existe dependência não concluída. Não é um estado e não
/// muda o cálculo de "não cumprido".
pub fn is_blocked(habit: HabitId, deps: &[DependencyEdge], done_today: &HashSet<HabitId>) -> bool {
    deps.iter()
        .any(|e| e.habit == habit && !done_today.contains(&e.depends_on))
}

/// Dependência que o subtítulo "Depois de <hábito>" deve citar: a primeira
/// pendente na ordem de `deps` (PROVISÓRIO).
pub fn first_blocking(
    habit: HabitId,
    deps: &[DependencyEdge],
    done_today: &HashSet<HabitId>,
) -> Option<HabitId> {
    pending_dependencies(habit, deps, done_today)
        .first()
        .copied()
}

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum DependencyError {
    #[error("o hábito {0:?} não pode depender dele mesmo")]
    SelfReference(HabitId),
    /// Caminho do ciclo: começa e termina no mesmo hábito (A, B, A).
    #[error("a dependência cria um ciclo: {0:?}")]
    Cycle(Vec<HabitId>),
}

/// Valida o grafo antes de salvar: `edges` são as arestas já existentes e
/// `new_edges` as que se está salvando. Ao editar as dependências de um hábito,
/// `edges` não deve incluir as arestas dele que estão sendo substituídas.
/// Rejeita autorreferência e qualquer ciclo; losango (A->B, A->C, B->C) é válido.
pub fn validate_dependencies(
    edges: &[DependencyEdge],
    new_edges: &[DependencyEdge],
) -> Result<(), DependencyError> {
    if let Some(edge) = new_edges
        .iter()
        .chain(edges)
        .find(|e| e.habit == e.depends_on)
    {
        return Err(DependencyError::SelfReference(edge.habit));
    }
    let mut graph: BTreeMap<HabitId, BTreeSet<HabitId>> = BTreeMap::new();
    for edge in edges.iter().chain(new_edges) {
        graph.entry(edge.habit).or_default().insert(edge.depends_on);
    }
    match find_cycle(&graph) {
        Some(path) => Err(DependencyError::Cycle(path)),
        None => Ok(()),
    }
}

/// Busca em profundidade iterativa. Ordem determinística (grafo ordenado).
fn find_cycle(graph: &BTreeMap<HabitId, BTreeSet<HabitId>>) -> Option<Vec<HabitId>> {
    static NO_NEIGHBORS: BTreeSet<HabitId> = BTreeSet::new();
    let neighbors = |node: HabitId| graph.get(&node).unwrap_or(&NO_NEIGHBORS).iter();

    let mut finished: HashSet<HabitId> = HashSet::new();
    for &start in graph.keys() {
        if finished.contains(&start) {
            continue;
        }
        let mut path = vec![start];
        let mut on_path: HashSet<HabitId> = HashSet::from([start]);
        let mut cursors = vec![neighbors(start)];
        while let Some(cursor) = cursors.last_mut() {
            match cursor.next() {
                Some(&next) => {
                    if on_path.contains(&next) {
                        if let Some(pos) = path.iter().position(|&n| n == next) {
                            let mut cycle = path[pos..].to_vec();
                            cycle.push(next);
                            return Some(cycle);
                        }
                    } else if !finished.contains(&next) {
                        path.push(next);
                        on_path.insert(next);
                        cursors.push(neighbors(next));
                    }
                }
                None => {
                    cursors.pop();
                    if let Some(node) = path.pop() {
                        on_path.remove(&node);
                        finished.insert(node);
                    }
                }
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(y: i32, m: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, day).unwrap()
    }

    fn at(date: NaiveDate, h: u32, m: u32) -> NaiveDateTime {
        date.and_hms_opt(h, m, 0).unwrap()
    }

    fn today() -> NaiveDate {
        d(2026, 11, 30)
    }

    fn subtasks() -> Vec<SubtaskId> {
        (1..=5).map(SubtaskId).collect()
    }

    /// Marca as `n` primeiras subtarefas hoje, a partir das 18:00.
    fn logs_done(n: i64) -> Vec<SubtaskLog> {
        (1..=n)
            .map(|i| SubtaskLog {
                subtask_id: SubtaskId(i),
                date: today(),
                done_at: at(today(), 18, i as u32),
            })
            .collect()
    }

    fn progress_of(n: i64) -> SubtaskProgress {
        progress(&subtasks(), &logs_done(n), today())
    }

    // Casos 1 a 11: hoje, 5 subtarefas, goal_min 4.

    #[test]
    fn pending_when_no_subtask_is_done_and_minimum_not_reached() {
        let p = progress_of(0);
        assert_eq!(p, SubtaskProgress { done: 0, total: 5 });
        assert!(!p.has_progress());
        assert!(!is_complete(true, p, None));
        assert!(!min_reached(p, Some(4.0)));
    }

    #[test]
    fn partial_with_three_of_five_and_minimum_not_reached() {
        let p = progress_of(3);
        assert_eq!(p, SubtaskProgress { done: 3, total: 5 });
        assert!(p.has_progress());
        assert!(!is_complete(true, p, None));
        assert!(!min_reached(p, Some(4.0)));
    }

    #[test]
    fn partial_with_four_of_five_and_minimum_reached() {
        let p = progress_of(4);
        assert!(!is_complete(true, p, None));
        assert!(min_reached(p, Some(4.0)));
    }

    #[test]
    fn complete_when_all_five_are_done_with_auto_complete() {
        let p = progress_of(5);
        assert!(is_auto_completed(true, p));
        assert!(is_complete(true, p, None));
        assert!(min_reached(p, Some(4.0)));
    }

    #[test]
    fn back_to_partial_when_one_is_unchecked_after_completing() {
        let mut logs = logs_done(5);
        logs.pop();
        let p = progress(&subtasks(), &logs, today());
        assert_eq!(p.done, 4);
        assert!(!is_complete(true, p, None));
        assert!(min_reached(p, Some(4.0)));
    }

    #[test]
    fn manual_done_keeps_complete_after_unchecking_a_subtask() {
        let mut logs = logs_done(5);
        logs.pop();
        let p = progress(&subtasks(), &logs, today());
        assert!(is_complete(true, p, Some(true)));
        assert!(min_reached(p, Some(4.0)));
    }

    #[test]
    fn manual_complete_does_not_touch_subtask_logs_and_keeps_progress_3_of_5() {
        let logs = logs_done(3);
        let p = progress(&subtasks(), &logs, today());
        assert!(is_complete(true, p, Some(true)));
        assert_eq!(p, SubtaskProgress { done: 3, total: 5 });
        assert_eq!(logs.len(), 3);
    }

    #[test]
    fn all_done_with_manual_done_zero_is_not_complete_literal_reading() {
        let p = progress_of(5);
        assert!(!is_complete(true, p, Some(false)));
        assert!(min_reached(p, Some(4.0)));
    }

    #[test]
    fn pending_again_when_all_subtasks_are_unchecked() {
        let p = progress(&subtasks(), &[], today());
        assert_eq!(p.done, 0);
        assert!(!is_complete(true, p, None));
        assert!(!min_reached(p, Some(4.0)));
    }

    #[test]
    fn without_auto_complete_all_done_is_not_complete_but_counts_toward_minimum() {
        let p = progress_of(5);
        assert!(!is_auto_completed(false, p));
        assert!(!is_complete(false, p, None));
        assert!(is_complete(false, p, Some(true)));
        assert!(min_reached(p, Some(4.0)));
    }

    #[test]
    fn manual_complete_then_undo_returns_to_partial_with_progress_intact() {
        let p = progress_of(3);
        let after_complete = manual_done_after(ManualAction::Complete);
        assert_eq!(after_complete, Some(true));
        assert!(is_complete(true, p, after_complete));

        let after_undo = manual_done_after(manual_action(after_complete));
        assert_eq!(after_undo, None);
        assert!(!is_complete(true, p, after_undo));
        assert!(p.has_progress());
        assert!(!min_reached(p, Some(4.0)));
    }

    #[test]
    fn manual_button_offers_undo_only_while_manually_done() {
        assert_eq!(manual_action(None), ManualAction::Complete);
        assert_eq!(manual_action(Some(true)), ManualAction::UndoComplete);
        assert_eq!(manual_action(Some(false)), ManualAction::Complete);
        assert_eq!(manual_done_after(ManualAction::UndoComplete), None);
    }

    // Casos 12 a 15: dia passado. O estado vem de `state.rs`; aqui os insumos.

    #[test]
    fn past_day_three_of_five_misses_the_minimum_and_four_reaches_it() {
        let past = d(2026, 11, 27);
        let logs_for = |n: i64| -> Vec<SubtaskLog> {
            (1..=n)
                .map(|i| SubtaskLog {
                    subtask_id: SubtaskId(i),
                    date: past,
                    done_at: at(past, 18, i as u32),
                })
                .collect()
        };
        let none = progress(&subtasks(), &[], past);
        let three = progress(&subtasks(), &logs_for(3), past);
        let four = progress(&subtasks(), &logs_for(4), past);
        let five = progress(&subtasks(), &logs_for(5), past);
        assert!(!min_reached(none, Some(4.0)));
        assert!(!min_reached(three, Some(4.0)));
        assert!(min_reached(four, Some(4.0)));
        assert!(!is_complete(true, four, None));
        assert!(is_complete(true, five, None));
    }

    // Progresso: o que conta.

    #[test]
    fn progress_ignores_other_days_and_other_habits_subtasks() {
        let mut logs = logs_done(2);
        logs.push(SubtaskLog {
            subtask_id: SubtaskId(3),
            date: d(2026, 11, 29),
            done_at: at(d(2026, 11, 29), 18, 0),
        });
        logs.push(SubtaskLog {
            subtask_id: SubtaskId(99),
            date: today(),
            done_at: at(today(), 18, 30),
        });
        assert_eq!(progress(&subtasks(), &logs, today()).done, 2);
    }

    #[test]
    fn progress_counts_a_subtask_once_even_with_duplicate_rows() {
        let mut logs = logs_done(2);
        logs.push(logs[0]);
        assert_eq!(progress(&subtasks(), &logs, today()).done, 2);
    }

    #[test]
    fn progress_without_subtasks_is_zero_of_zero_and_never_all_done() {
        let p = progress(&[], &[], today());
        assert_eq!(p, SubtaskProgress { done: 0, total: 0 });
        assert!(!p.all_done());
        assert_eq!(p.fraction(), None);
        assert!(!min_reached(p, None));
    }

    #[test]
    fn fraction_is_done_over_total() {
        assert_eq!(progress_of(3).fraction(), Some(0.6));
    }

    #[test]
    fn missing_minimum_needs_every_subtask() {
        assert!(!min_reached(progress_of(4), None));
        assert!(min_reached(progress_of(5), None));
    }

    #[test]
    fn minimum_above_current_total_is_capped_at_the_total() {
        let three = vec![SubtaskId(1), SubtaskId(2), SubtaskId(3)];
        let logs = logs_done(3);
        let p = progress(&three, &logs, today());
        assert_eq!(min_goal_count(Some(4.0), p.total), 3);
        assert!(min_reached(p, Some(4.0)));
    }

    // Duração da sessão (decisão D7), casos 16 a 19.

    fn logs_at(times: &[(i64, u32, u32)]) -> Vec<SubtaskLog> {
        times
            .iter()
            .map(|&(id, h, m)| SubtaskLog {
                subtask_id: SubtaskId(id),
                date: today(),
                done_at: at(today(), h, m),
            })
            .collect()
    }

    #[test]
    fn session_lasts_last_minus_first_done_at() {
        let logs = logs_at(&[(1, 18, 2), (2, 18, 20), (3, 18, 47)]);
        let duration = session_duration(&subtasks(), &logs, today());
        assert_eq!(duration, Some(TimeDelta::minutes(45)));
    }

    #[test]
    fn session_with_a_single_subtask_lasts_zero() {
        let logs = logs_at(&[(1, 18, 2)]);
        assert_eq!(
            session_duration(&subtasks(), &logs, today()),
            Some(TimeDelta::zero())
        );
    }

    #[test]
    fn manually_completed_day_without_rows_has_no_session() {
        assert_eq!(session_duration(&subtasks(), &[], today()), None);
    }

    #[test]
    fn unchecking_the_last_subtask_recomputes_the_session_without_it() {
        let mut logs = logs_at(&[(1, 18, 2), (2, 18, 20), (3, 18, 47)]);
        logs.pop();
        let duration = session_duration(&subtasks(), &logs, today());
        assert_eq!(duration, Some(TimeDelta::minutes(18)));
    }

    #[test]
    fn session_ignores_rows_from_other_days() {
        let mut logs = logs_at(&[(1, 18, 2), (2, 18, 20)]);
        logs.push(SubtaskLog {
            subtask_id: SubtaskId(3),
            date: d(2026, 11, 23),
            done_at: at(d(2026, 11, 23), 18, 59),
        });
        let duration = session_duration(&subtasks(), &logs, today());
        assert_eq!(duration, Some(TimeDelta::minutes(18)));
    }

    #[test]
    fn session_does_not_depend_on_row_order() {
        let logs = logs_at(&[(3, 18, 47), (1, 18, 2), (2, 18, 20)]);
        let duration = session_duration(&subtasks(), &logs, today());
        assert_eq!(duration, Some(TimeDelta::minutes(45)));
    }

    // Como o treino foi concluído (banner e botão manual da tela de treino).

    #[test]
    fn open_workout_stays_in_progress_whatever_the_manual_flag() {
        assert_eq!(completion_kind(false, None), CompletionKind::InProgress);
        assert_eq!(
            completion_kind(false, Some(false)),
            CompletionKind::InProgress
        );
        // Fora do dia programado o estado não é concluído nem com `manual_done = 1`.
        assert_eq!(
            completion_kind(false, Some(true)),
            CompletionKind::InProgress
        );
    }

    #[test]
    fn done_without_manual_flag_is_automatic() {
        assert_eq!(completion_kind(true, None), CompletionKind::Automatic);
    }

    #[test]
    fn done_with_manual_flag_is_manual() {
        assert_eq!(completion_kind(true, Some(true)), CompletionKind::Manual);
    }

    // Séries: o inteiro inicial de "N séries" no detalhe do exercício.

    #[test]
    fn series_count_reads_the_leading_number_of_n_series() {
        assert_eq!(series_count(Some("4 séries × 10 · 60 kg")), 4);
        assert_eq!(series_count(Some("3 séries × 12 · 22 kg")), 3);
        assert_eq!(series_count(Some("10 séries")), 10);
    }

    #[test]
    fn series_count_is_zero_without_the_n_series_pattern() {
        assert_eq!(series_count(None), 0);
        assert_eq!(series_count(Some("")), 0);
        assert_eq!(series_count(Some("3 × 45 s")), 0);
        assert_eq!(series_count(Some("séries 4")), 0);
        assert_eq!(series_count(Some("60 kg")), 0);
        assert_eq!(series_count(Some("4 repetições")), 0);
    }

    #[test]
    fn series_count_of_zero_series_is_zero() {
        assert_eq!(series_count(Some("0 séries × 10")), 0);
    }

    #[test]
    fn series_count_tolerates_spacing_case_and_singular() {
        assert_eq!(series_count(Some("  5   séries × 8")), 5);
        assert_eq!(series_count(Some("4 Séries")), 4);
        assert_eq!(series_count(Some("4séries")), 4);
        assert_eq!(series_count(Some("1 série × 20")), 1);
    }

    #[test]
    fn series_count_is_capped_and_survives_overflow() {
        assert_eq!(series_count(Some("50 séries")), MAX_SERIES_MARKERS);
        assert_eq!(
            series_count(Some("99999999999999999999999999 séries")),
            MAX_SERIES_MARKERS
        );
    }

    // Sessões anteriores: os dias mais recentes antes de hoje com linhas do hábito.

    fn log_on(subtask: i64, date: NaiveDate, h: u32, m: u32) -> SubtaskLog {
        SubtaskLog {
            subtask_id: SubtaskId(subtask),
            date,
            done_at: at(date, h, m),
        }
    }

    /// Cinco subtarefas, ids 1 a 5, feitas nos horários dados (`ids` e minuto).
    fn session_logs(date: NaiveDate, done: &[(i64, u32)]) -> Vec<SubtaskLog> {
        done.iter()
            .map(|&(id, minute)| log_on(id, date, 18, minute))
            .collect()
    }

    #[test]
    fn previous_sessions_are_the_latest_days_with_rows_newest_first() {
        let mondays = [
            d(2026, 11, 2),
            d(2026, 11, 9),
            d(2026, 11, 16),
            d(2026, 11, 23),
        ];
        let logs: Vec<SubtaskLog> = mondays
            .iter()
            .flat_map(|&day| session_logs(day, &[(1, 0), (2, 10)]))
            .collect();
        let sessions = previous_sessions(&subtasks(), &logs, today(), 4);
        let dates: Vec<NaiveDate> = sessions.iter().map(|s| s.date).collect();
        assert_eq!(
            dates,
            vec![
                d(2026, 11, 23),
                d(2026, 11, 16),
                d(2026, 11, 9),
                d(2026, 11, 2)
            ]
        );
    }

    #[test]
    fn previous_sessions_stop_at_the_limit_keeping_the_most_recent() {
        let days = [
            d(2026, 11, 2),
            d(2026, 11, 9),
            d(2026, 11, 16),
            d(2026, 11, 23),
        ];
        let logs: Vec<SubtaskLog> = days
            .iter()
            .flat_map(|&day| session_logs(day, &[(1, 0)]))
            .collect();
        let sessions = previous_sessions(&subtasks(), &logs, today(), 2);
        let dates: Vec<NaiveDate> = sessions.iter().map(|s| s.date).collect();
        assert_eq!(dates, vec![d(2026, 11, 23), d(2026, 11, 16)]);
        assert!(previous_sessions(&subtasks(), &logs, today(), 0).is_empty());
    }

    #[test]
    fn previous_sessions_exclude_today_and_the_future() {
        let mut logs = logs_done(3);
        logs.extend(session_logs(d(2026, 12, 7), &[(1, 0)]));
        logs.extend(session_logs(d(2026, 11, 23), &[(1, 0)]));
        let sessions = previous_sessions(&subtasks(), &logs, today(), 4);
        let dates: Vec<NaiveDate> = sessions.iter().map(|s| s.date).collect();
        assert_eq!(dates, vec![d(2026, 11, 23)]);
    }

    #[test]
    fn previous_sessions_ignore_other_habits_subtasks() {
        let logs = vec![log_on(99, d(2026, 11, 23), 18, 0)];
        assert!(previous_sessions(&subtasks(), &logs, today(), 4).is_empty());
    }

    #[test]
    fn previous_sessions_are_empty_without_rows() {
        assert!(previous_sessions(&subtasks(), &[], today(), 4).is_empty());
    }

    #[test]
    fn full_session_counts_every_subtask_and_lasts_last_minus_first() {
        let day = d(2026, 11, 23);
        let logs = session_logs(day, &[(1, 0), (2, 12), (3, 25), (4, 40), (5, 52)]);
        let sessions = previous_sessions(&subtasks(), &logs, today(), 4);
        assert_eq!(
            sessions,
            vec![SessionSummary {
                date: day,
                minutes: Some(52),
                done: 5,
                total: 5,
                marks: vec![true; 5],
            }]
        );
        assert!(sessions[0].all_done());
    }

    #[test]
    fn partial_session_marks_only_the_exercises_done_that_day() {
        let day = d(2026, 11, 16);
        // A quarta subtarefa (Desenvolvimento) não foi feita; a quinta sim.
        let logs = session_logs(day, &[(1, 0), (2, 10), (3, 20), (5, 47)]);
        let sessions = previous_sessions(&subtasks(), &logs, today(), 4);
        assert_eq!(sessions[0].done, 4);
        assert_eq!(sessions[0].total, 5);
        assert_eq!(sessions[0].marks, vec![true, true, true, false, true]);
        assert!(!sessions[0].all_done());
    }

    #[test]
    fn marks_follow_the_display_order_of_the_subtasks_not_the_ids() {
        let day = d(2026, 11, 16);
        let order = vec![SubtaskId(3), SubtaskId(1), SubtaskId(2)];
        let logs = session_logs(day, &[(1, 0), (2, 10)]);
        let sessions = previous_sessions(&order, &logs, today(), 4);
        assert_eq!(sessions[0].marks, vec![false, true, true]);
    }

    #[test]
    fn session_with_a_single_subtask_has_no_duration_to_show() {
        let day = d(2026, 11, 9);
        let logs = session_logs(day, &[(2, 30)]);
        let sessions = previous_sessions(&subtasks(), &logs, today(), 4);
        assert_eq!(sessions[0].minutes, None);
        assert_eq!(sessions[0].done, 1);
    }

    #[test]
    fn session_under_one_minute_has_no_duration_to_show() {
        let day = d(2026, 11, 9);
        let logs = vec![
            SubtaskLog {
                subtask_id: SubtaskId(1),
                date: day,
                done_at: day.and_hms_opt(18, 0, 0).unwrap(),
            },
            SubtaskLog {
                subtask_id: SubtaskId(2),
                date: day,
                done_at: day.and_hms_opt(18, 0, 40).unwrap(),
            },
        ];
        let sessions = previous_sessions(&subtasks(), &logs, today(), 4);
        assert_eq!(sessions[0].minutes, None);
    }

    #[test]
    fn session_duration_is_whole_minutes_between_first_and_last_row() {
        let day = d(2026, 11, 9);
        let logs = vec![
            SubtaskLog {
                subtask_id: SubtaskId(1),
                date: day,
                done_at: day.and_hms_opt(18, 2, 50).unwrap(),
            },
            SubtaskLog {
                subtask_id: SubtaskId(2),
                date: day,
                done_at: day.and_hms_opt(18, 47, 20).unwrap(),
            },
        ];
        let sessions = previous_sessions(&subtasks(), &logs, today(), 4);
        assert_eq!(sessions[0].minutes, Some(44));
    }

    #[test]
    fn session_count_does_not_double_count_duplicate_rows() {
        let day = d(2026, 11, 9);
        let mut logs = session_logs(day, &[(1, 0), (2, 10)]);
        logs.push(logs[0]);
        let sessions = previous_sessions(&subtasks(), &logs, today(), 4);
        assert_eq!(sessions[0].done, 2);
    }

    // Validação do formulário (§5.8).

    #[test]
    fn subtasks_habit_without_subtasks_is_rejected() {
        assert_eq!(
            validate_subtask_config(Tracking::Subtasks, 0, None, None),
            Err(SubtaskConfigError::NoSubtasks)
        );
        assert_eq!(
            validate_subtask_config(Tracking::Subtasks, 5, Some(4.0), None),
            Ok(())
        );
    }

    #[test]
    fn other_trackings_do_not_need_subtasks() {
        assert_eq!(
            validate_subtask_config(Tracking::Checkbox, 0, None, None),
            Ok(())
        );
    }

    #[test]
    fn minimum_above_ideal_is_rejected_and_equal_is_accepted() {
        assert_eq!(
            validate_subtask_config(Tracking::Counter, 0, Some(5.0), Some(4.0)),
            Err(SubtaskConfigError::MinAboveIdeal)
        );
        assert_eq!(
            validate_subtask_config(Tracking::Counter, 0, Some(4.0), Some(4.0)),
            Ok(())
        );
    }

    // Dependências: bloqueio. H = 1, B = 2, C = 3.

    const H: HabitId = HabitId(1);
    const B: HabitId = HabitId(2);
    const C: HabitId = HabitId(3);

    fn edge(habit: HabitId, depends_on: HabitId) -> DependencyEdge {
        DependencyEdge { habit, depends_on }
    }

    fn done(ids: &[HabitId]) -> HashSet<HabitId> {
        ids.iter().copied().collect()
    }

    #[test]
    fn not_blocked_when_dependency_is_complete_by_goal() {
        assert!(!is_blocked(H, &[edge(H, B)], &done(&[B])));
    }

    #[test]
    fn not_blocked_when_dependency_is_complete_by_manual_done() {
        // `done_today` já inclui a conclusão manual: quem calcula é o estado do dia.
        assert!(!is_blocked(H, &[edge(H, B)], &done(&[B])));
    }

    #[test]
    fn blocked_when_dependency_is_partial() {
        assert!(is_blocked(H, &[edge(H, B)], &done(&[])));
    }

    #[test]
    fn blocked_when_dependency_is_pending() {
        assert!(is_blocked(H, &[edge(H, B)], &done(&[])));
    }

    #[test]
    fn blocked_when_dependency_was_missed_in_a_past_day() {
        let pending = pending_dependencies(H, &[edge(H, B)], &done(&[]));
        assert_eq!(pending, vec![B]);
    }

    #[test]
    fn blocked_until_every_dependency_is_complete() {
        let deps = [edge(H, B), edge(H, C)];
        assert!(is_blocked(H, &deps, &done(&[B])));
        assert_eq!(pending_dependencies(H, &deps, &done(&[B])), vec![C]);
    }

    #[test]
    fn not_blocked_when_all_dependencies_are_complete() {
        let deps = [edge(H, B), edge(H, C)];
        assert!(!is_blocked(H, &deps, &done(&[B, C])));
        assert!(pending_dependencies(H, &deps, &done(&[B, C])).is_empty());
    }

    #[test]
    fn blocked_again_when_a_completed_dependency_is_unchecked() {
        let deps = [edge(H, B)];
        assert!(!is_blocked(H, &deps, &done(&[B])));
        assert!(is_blocked(H, &deps, &done(&[])));
    }

    #[test]
    fn habit_without_dependencies_is_never_blocked() {
        assert!(!is_blocked(H, &[], &done(&[])));
        assert!(!is_blocked(H, &[edge(B, C)], &done(&[])));
    }

    #[test]
    fn blocking_does_not_change_missed_state_inputs() {
        // O bloqueio é só um atributo: o progresso de H segue o próprio registro.
        let blocked = is_blocked(H, &[edge(H, B)], &done(&[]));
        let p = progress(&subtasks(), &[], d(2026, 11, 27));
        assert!(blocked);
        assert!(!p.has_progress());
        assert!(!min_reached(p, Some(4.0)));
    }

    #[test]
    fn subtitle_names_the_first_pending_dependency_in_edge_order() {
        let deps = [edge(H, C), edge(H, B)];
        assert_eq!(first_blocking(H, &deps, &done(&[])), Some(C));
        assert_eq!(first_blocking(H, &deps, &done(&[C])), Some(B));
        assert_eq!(first_blocking(H, &deps, &done(&[B, C])), None);
    }

    // Ciclos, casos 10 a 14. A = 1, B = 2, C = 3.

    const A: HabitId = HabitId(1);

    #[test]
    fn rejects_habit_that_depends_on_itself() {
        assert_eq!(
            validate_dependencies(&[], &[edge(A, A)]),
            Err(DependencyError::SelfReference(A))
        );
    }

    #[test]
    fn rejects_two_habit_cycle() {
        let result = validate_dependencies(&[edge(A, B)], &[edge(B, A)]);
        assert_eq!(result, Err(DependencyError::Cycle(vec![A, B, A])));
    }

    #[test]
    fn rejects_three_habit_cycle() {
        let result = validate_dependencies(&[edge(A, B), edge(B, C)], &[edge(C, A)]);
        match result {
            Err(DependencyError::Cycle(path)) => {
                assert_eq!(path.len(), 4);
                assert_eq!(path.first(), path.last());
                for habit in [A, B, C] {
                    assert!(path.contains(&habit));
                }
            }
            other => panic!("esperava ciclo, veio {other:?}"),
        }
    }

    #[test]
    fn accepts_diamond_dependencies() {
        let result = validate_dependencies(&[edge(A, B), edge(A, C)], &[edge(B, C)]);
        assert_eq!(result, Ok(()));
    }

    #[test]
    fn accepts_two_habits_depending_on_the_same_one() {
        let result = validate_dependencies(&[edge(A, B)], &[edge(C, B)]);
        assert_eq!(result, Ok(()));
    }

    #[test]
    fn rejects_a_longer_chain_that_returns_to_the_start() {
        let d4 = HabitId(4);
        let existing = [edge(A, B), edge(B, C), edge(C, d4)];
        let result = validate_dependencies(&existing, &[edge(d4, A)]);
        assert!(matches!(result, Err(DependencyError::Cycle(p)) if p.len() == 5));
    }

    #[test]
    fn rejects_a_cycle_made_only_of_new_edges() {
        let result = validate_dependencies(&[], &[edge(A, B), edge(B, A)]);
        assert!(matches!(result, Err(DependencyError::Cycle(_))));
    }

    #[test]
    fn accepts_a_repeated_existing_edge_and_an_empty_graph() {
        assert_eq!(validate_dependencies(&[], &[]), Ok(()));
        assert_eq!(validate_dependencies(&[edge(A, B)], &[edge(A, B)]), Ok(()));
    }
}
