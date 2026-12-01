//! Regras puras do Dashboard que não existiam no domínio (docs/telas/dashboard.md):
//! saudação por hora, nível do heatmap, média dos últimos 7 dias e variação em p.p.,
//! % de dias com metas cumpridas e a transição do check da linha.
//!
//! PROVISÓRIO (onda 2): todas as escolhas abaixo vêm do plano da sessão A (P-D1, P-D4 a
//! P-D7 e P-D16), porque os pontos estão "Em aberto" na spec. Sem relógio: datas e horas
//! entram como parâmetro.

use std::collections::HashMap;

use chrono::{Datelike, Days, NaiveDate, NaiveTime, Timelike};

use crate::day::DaySummary;
use crate::ids::HabitId;

/// Período do dia da saudação do cabeçalho.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Greeting {
    Morning,
    Afternoon,
    Evening,
}

/// Saudação pela hora local. PROVISÓRIO (P-D1): 05:00 a 11:59 `Bom dia`, 12:00 a 17:59
/// `Boa tarde`, 18:00 a 04:59 `Boa noite`.
pub fn greeting(time: NaiveTime) -> Greeting {
    match time.hour() {
        5..=11 => Greeting::Morning,
        12..=17 => Greeting::Afternoon,
        _ => Greeting::Evening,
    }
}

/// Semanas do heatmap de consistência.
pub const HEATMAP_WEEKS: u32 = 16;
/// Linhas do heatmap: um dia da semana por linha, de domingo a sábado.
pub const HEATMAP_ROWS: u32 = 7;
/// Dias da faixa do topo, do card `Últimos 7 dias` e da Taxa semanal.
pub const WEEK_DAYS: u32 = 7;
/// Quantidades dos botões do card Água (ml).
pub const WATER_CARD_QUICK_ML: [i64; 2] = [250, 500];

/// O que uma célula do heatmap mostra.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HeatmapKind {
    /// Dia com hábitos programados: nível de 0 a 4.
    Level(u8),
    /// Depois de hoje: borda tracejada.
    Future,
    /// Nenhum hábito programado (D8): visual de não programado, fora do percentual.
    Neutral,
}

/// Uma célula do heatmap.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HeatmapCell {
    pub date: NaiveDate,
    pub kind: HeatmapKind,
    pub is_today: bool,
}

/// Nível 0..=4 de um dia pela % de hábitos concluídos. PROVISÓRIO (P-D6): 0% → 0, 1 a 33%
/// → 1, 34 a 66% → 2, 67 a 99% → 3, 100% → 4. Os limites valem para a % arredondada (a
/// mesma que a tela mostra); qualquer progresso positivo nunca fica no nível 0 e só o dia
/// perfeito chega ao 4.
pub fn heatmap_level(percent: f64) -> u8 {
    if !percent.is_finite() || percent <= 0.0 {
        return 0;
    }
    if percent >= 100.0 {
        return 4;
    }
    match percent.round().clamp(1.0, 99.0) as u32 {
        1..=33 => 1,
        34..=66 => 2,
        _ => 3,
    }
}

fn minus_days(date: NaiveDate, days: u64) -> NaiveDate {
    date.checked_sub_days(Days::new(days))
        .unwrap_or(NaiveDate::MIN)
}

fn plus_days(date: NaiveDate, days: u64) -> NaiveDate {
    date.checked_add_days(Days::new(days))
        .unwrap_or(NaiveDate::MAX)
}

/// Primeiro dia (domingo) do heatmap: o domingo da semana de `today` menos 15 semanas. A
/// última coluna é a semana atual, incompleta. PROVISÓRIO: o heatmap segue de domingo a
/// sábado (§5.1) mesmo que a configuração `week.first_day` seja outra.
pub fn heatmap_start(today: NaiveDate) -> NaiveDate {
    let since_sunday = u64::from(today.weekday().num_days_from_sunday());
    let week_start = minus_days(today, since_sunday);
    minus_days(week_start, 7 * u64::from(HEATMAP_WEEKS - 1))
}

/// Células do heatmap, por coluna (semana) e dentro dela por linha (domingo a sábado): o
/// índice `i` é a coluna `i / 7`, linha `i % 7`. `summaries` pode vir em qualquer ordem e
/// não precisa cobrir todos os dias; dia sem resumo conta como neutro.
pub fn heatmap_cells(today: NaiveDate, summaries: &[DaySummary]) -> Vec<HeatmapCell> {
    let by_date: HashMap<NaiveDate, &DaySummary> = summaries.iter().map(|s| (s.date, s)).collect();
    let start = heatmap_start(today);
    (0..HEATMAP_WEEKS * HEATMAP_ROWS)
        .map(|offset| {
            let date = plus_days(start, u64::from(offset));
            let kind = if date > today {
                HeatmapKind::Future
            } else {
                match by_date.get(&date).and_then(|s| s.percent()) {
                    Some(percent) => HeatmapKind::Level(heatmap_level(percent)),
                    None => HeatmapKind::Neutral,
                }
            };
            HeatmapCell {
                date,
                kind,
                is_today: date == today,
            }
        })
        .collect()
}

/// Os 7 dias que terminam em `today`, do mais antigo para hoje.
pub fn last_seven_days(today: NaiveDate) -> [NaiveDate; 7] {
    std::array::from_fn(|index| minus_days(today, 6 - index as u64))
}

/// Média simples da % diária, ignorando dias neutros. `None` sem nenhum dia não neutro.
/// PROVISÓRIO (P-D4).
pub fn average_percent<'a>(days: impl IntoIterator<Item = &'a DaySummary>) -> Option<f64> {
    let (sum, count) = days
        .into_iter()
        .filter_map(DaySummary::percent)
        .fold((0.0, 0_u32), |(sum, count), percent| {
            (sum + percent, count + 1)
        });
    (count > 0).then(|| sum / f64::from(count))
}

/// `% últimos 7 dias` e a variação em pontos percentuais.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WeekRate {
    /// Média dos 7 dias que terminam em hoje (hoje incluso). `None` = a tela mostra `—`.
    pub average: Option<f64>,
    /// Média atual menos a dos 7 dias anteriores (d−13 a d−7), arredondada para inteiro.
    /// `None` sem base de comparação: a linha da variação some.
    pub variation_pp: Option<i32>,
}

/// Média dos últimos 7 dias e variação contra os 7 anteriores. PROVISÓRIO (P-D4).
pub fn week_rate(summaries: &[DaySummary], today: NaiveDate) -> WeekRate {
    let in_window = |from: NaiveDate, to: NaiveDate| {
        average_percent(summaries.iter().filter(|s| s.date >= from && s.date <= to))
    };
    let average = in_window(minus_days(today, 6), today);
    let previous = in_window(minus_days(today, 13), minus_days(today, 7));
    let variation_pp = average
        .zip(previous)
        .map(|(current, before)| (current - before).round() as i32);
    WeekRate {
        average,
        variation_pp,
    }
}

/// `N% dos dias com metas cumpridas`: dias de `from` até ontem (hoje fica fora, está em
/// andamento), sem os neutros. `None` sem dias. PROVISÓRIO (P-D7).
pub fn goals_met_percent(
    summaries: &[DaySummary],
    from: NaiveDate,
    today: NaiveDate,
) -> Option<f64> {
    let (met, total) = summaries
        .iter()
        .filter(|s| s.date >= from && s.date < today && !s.is_neutral())
        .fold((0_u32, 0_u32), |(met, total), summary| {
            (met + u32::from(summary.goals_met()), total + 1)
        });
    (total > 0).then(|| f64::from(met) * 100.0 / f64::from(total))
}

/// Uma dependência pendente, para escolher a que `Depois de <hábito>` cita.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PendingDependency<'a> {
    pub id: HabitId,
    pub time_of_day: Option<NaiveTime>,
    pub name: &'a str,
}

/// Dependência citada em `Depois de <hábito>`: a primeira pendente na ordem da lista do dia
/// (horário, sem horário no fim, depois o nome). `None` sem pendências. PROVISÓRIO (P-D15).
pub fn first_in_list_order(pending: &[PendingDependency<'_>]) -> Option<HabitId> {
    pending
        .iter()
        .min_by_key(|dependency| {
            (
                dependency.time_of_day.is_none(),
                dependency.time_of_day,
                dependency.name,
            )
        })
        .map(|dependency| dependency.id)
}

/// `manual_done` depois do toque no check de um hábito que não é checkbox. PROVISÓRIO (P-D16).
///
/// - Não concluído (inclui `manual_done = 0`): vira concluído manualmente, `Some(true)`.
/// - Concluído por `manual_done = 1` e o automático NÃO concluiria: volta a `None`, para o
///   estado seguir o progresso (e a conclusão automática voltar a valer se a meta chegar).
/// - Concluído e o automático concluiria (com `manual_done` nulo ou `1`): `Some(false)`, o
///   usuário desmarcou e o automático é ignorado.
///
/// `auto_completes`: o progresso do dia atinge a meta ideal, ignorando `manual_done`.
pub fn check_toggle_transition(manual_done: Option<bool>, auto_completes: bool) -> Option<bool> {
    let done = manual_done.unwrap_or(auto_completes);
    match (done, manual_done) {
        (false, _) => Some(true),
        (true, Some(true)) if !auto_completes => None,
        (true, _) => Some(false),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn date(y: i32, m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, d).expect("data válida nos testes")
    }

    fn at(h: u32, m: u32, s: u32) -> NaiveTime {
        NaiveTime::from_hms_opt(h, m, s).expect("hora válida nos testes")
    }

    /// Segunda-feira, a data do seed.
    const TODAY: NaiveDate = match NaiveDate::from_ymd_opt(2026, 11, 30) {
        Some(d) => d,
        None => panic!("data válida nos testes"),
    };

    /// Resumo com `done` de `scheduled` concluídos.
    fn day(date: NaiveDate, done: u32, scheduled: u32) -> DaySummary {
        DaySummary {
            date,
            scheduled,
            done,
            min_reached: done,
            pending: scheduled - done,
            missed: 0,
        }
    }

    /// Dia com metas cumpridas sem ser perfeito: um hábito na mínima.
    fn goals_met_day(date: NaiveDate) -> DaySummary {
        DaySummary {
            date,
            scheduled: 2,
            done: 1,
            min_reached: 2,
            pending: 0,
            missed: 0,
        }
    }

    fn neutral(date: NaiveDate) -> DaySummary {
        day(date, 0, 0)
    }

    /// Resumos de `count` dias que terminam em `last`, com os `done` de cada um (de 4
    /// hábitos), do mais antigo para o mais recente.
    fn series(last: NaiveDate, done: &[u32]) -> Vec<DaySummary> {
        let count = done.len() as u64;
        done.iter()
            .enumerate()
            .map(|(index, done)| day(minus_days(last, count - 1 - index as u64), *done, 4))
            .collect()
    }

    // ---------- Saudação (P-D1) ----------

    #[test]
    fn greeting_changes_at_five_noon_and_six_pm() {
        assert_eq!(greeting(at(4, 59, 59)), Greeting::Evening);
        assert_eq!(greeting(at(5, 0, 0)), Greeting::Morning);
        assert_eq!(greeting(at(11, 59, 59)), Greeting::Morning);
        assert_eq!(greeting(at(12, 0, 0)), Greeting::Afternoon);
        assert_eq!(greeting(at(17, 59, 59)), Greeting::Afternoon);
        assert_eq!(greeting(at(18, 0, 0)), Greeting::Evening);
    }

    #[test]
    fn greeting_covers_midnight_and_the_end_of_the_day() {
        assert_eq!(greeting(at(0, 0, 0)), Greeting::Evening);
        assert_eq!(greeting(at(23, 59, 59)), Greeting::Evening);
        assert_eq!(greeting(at(10, 0, 0)), Greeting::Morning);
    }

    // ---------- Nível do heatmap (P-D6) ----------

    #[test]
    fn heatmap_level_follows_the_five_bands() {
        assert_eq!(heatmap_level(0.0), 0);
        assert_eq!(heatmap_level(1.0), 1);
        assert_eq!(heatmap_level(33.0), 1);
        assert_eq!(heatmap_level(34.0), 2);
        assert_eq!(heatmap_level(66.0), 2);
        assert_eq!(heatmap_level(67.0), 3);
        assert_eq!(heatmap_level(99.0), 3);
        assert_eq!(heatmap_level(100.0), 4);
    }

    #[test]
    fn heatmap_level_uses_the_rounded_percent_shown_on_screen() {
        // 1 de 3 = 33,33% (mostra 33%) e 2 de 3 = 66,67% (mostra 67%).
        assert_eq!(heatmap_level(100.0 / 3.0), 1);
        assert_eq!(heatmap_level(200.0 / 3.0), 3);
        assert_eq!(heatmap_level(50.0), 2);
    }

    #[test]
    fn any_progress_is_at_least_level_one_and_only_a_perfect_day_is_level_four() {
        assert_eq!(heatmap_level(0.2), 1);
        assert_eq!(heatmap_level(99.6), 3);
        assert_eq!(heatmap_level(100.0), 4);
        assert_eq!(heatmap_level(250.0), 4);
    }

    #[test]
    fn heatmap_level_of_invalid_input_is_zero() {
        assert_eq!(heatmap_level(f64::NAN), 0);
        assert_eq!(heatmap_level(-5.0), 0);
        assert_eq!(heatmap_level(f64::NEG_INFINITY), 0);
    }

    // ---------- Janela do heatmap ----------

    #[test]
    fn heatmap_starts_on_the_sunday_fifteen_weeks_before_the_current_week() {
        // O seed começa em 2026-08-16 (domingo), 106 dias antes de segunda 2026-11-30.
        assert_eq!(heatmap_start(TODAY), date(2026, 8, 16));
        assert_eq!(
            heatmap_start(date(2026, 11, 29)),
            date(2026, 8, 16),
            "domingo"
        );
        assert_eq!(
            heatmap_start(date(2026, 12, 5)),
            date(2026, 8, 16),
            "sábado"
        );
        assert_eq!(
            heatmap_start(date(2026, 12, 6)),
            date(2026, 8, 23),
            "próximo domingo"
        );
        assert_eq!(heatmap_start(TODAY).weekday(), chrono::Weekday::Sun);
    }

    #[test]
    fn heatmap_has_sixteen_columns_of_seven_days_ending_in_the_current_week() {
        let cells = heatmap_cells(TODAY, &[]);
        assert_eq!(cells.len(), 112);
        assert_eq!(cells[0].date, date(2026, 8, 16));
        assert_eq!(cells[111].date, date(2026, 12, 5), "sábado da semana atual");
        // Cada coluna é uma semana, de domingo a sábado.
        for (index, cell) in cells.iter().enumerate() {
            assert_eq!(
                cell.date.weekday().num_days_from_sunday() as usize,
                index % 7,
                "linha da célula {index}"
            );
        }
    }

    #[test]
    fn heatmap_marks_today_and_the_rest_of_the_week_as_future() {
        let cells = heatmap_cells(TODAY, &[]);
        let today: Vec<&HeatmapCell> = cells.iter().filter(|c| c.is_today).collect();
        assert_eq!(today.len(), 1);
        assert_eq!(today[0].date, TODAY);
        let future: Vec<NaiveDate> = cells
            .iter()
            .filter(|c| c.kind == HeatmapKind::Future)
            .map(|c| c.date)
            .collect();
        assert_eq!(
            future,
            vec![
                date(2026, 12, 1),
                date(2026, 12, 2),
                date(2026, 12, 3),
                date(2026, 12, 4),
                date(2026, 12, 5),
            ]
        );
    }

    #[test]
    fn heatmap_cells_take_their_level_from_the_day_percent() {
        let summaries = [
            day(date(2026, 11, 27), 4, 4),
            day(date(2026, 11, 28), 0, 4),
            day(date(2026, 11, 29), 2, 4),
            day(TODAY, 3, 4),
        ];
        let cells = heatmap_cells(TODAY, &summaries);
        let kind = |d: NaiveDate| {
            cells
                .iter()
                .find(|c| c.date == d)
                .map(|c| c.kind)
                .expect("dia na janela")
        };
        assert_eq!(kind(date(2026, 11, 27)), HeatmapKind::Level(4));
        assert_eq!(kind(date(2026, 11, 28)), HeatmapKind::Level(0));
        assert_eq!(kind(date(2026, 11, 29)), HeatmapKind::Level(2));
        assert_eq!(kind(TODAY), HeatmapKind::Level(3), "hoje usa a % de agora");
    }

    #[test]
    fn heatmap_days_without_scheduled_habits_or_summary_are_neutral() {
        let summaries = [neutral(date(2026, 11, 28))];
        let cells = heatmap_cells(TODAY, &summaries);
        let find = |d: NaiveDate| cells.iter().find(|c| c.date == d).expect("dia na janela");
        assert_eq!(find(date(2026, 11, 28)).kind, HeatmapKind::Neutral);
        assert_eq!(
            find(date(2026, 9, 1)).kind,
            HeatmapKind::Neutral,
            "sem resumo"
        );
        // Hoje neutro continua marcado como hoje.
        assert!(find(TODAY).is_today);
        assert_eq!(find(TODAY).kind, HeatmapKind::Neutral);
    }

    #[test]
    fn heatmap_ignores_summary_order_and_summaries_of_future_days() {
        let summaries = [
            day(date(2026, 12, 2), 4, 4),
            day(date(2026, 11, 27), 4, 4),
            day(TODAY, 0, 4),
        ];
        let cells = heatmap_cells(TODAY, &summaries);
        let find = |d: NaiveDate| cells.iter().find(|c| c.date == d).expect("dia na janela");
        assert_eq!(find(date(2026, 12, 2)).kind, HeatmapKind::Future);
        assert_eq!(find(date(2026, 11, 27)).kind, HeatmapKind::Level(4));
        assert_eq!(find(TODAY).kind, HeatmapKind::Level(0));
    }

    // ---------- Últimos 7 dias (P-D4) ----------

    #[test]
    fn last_seven_days_end_today_oldest_first() {
        let days = last_seven_days(TODAY);
        assert_eq!(days[0], date(2026, 11, 24));
        assert_eq!(days[6], TODAY);
        assert!(days.windows(2).all(|pair| pair[1] == plus_days(pair[0], 1)));
    }

    #[test]
    fn average_percent_is_the_simple_mean_of_the_daily_percents() {
        // 100%, 50% e 0%: média 50, e não "concluídos sobre programados somados" (5 de 12).
        let days = [day(TODAY, 4, 4), day(TODAY, 1, 2), day(TODAY, 0, 6)];
        assert_eq!(average_percent(&days), Some(50.0));
    }

    #[test]
    fn average_percent_skips_neutral_days_and_is_none_without_any_other() {
        let days = [day(TODAY, 4, 4), neutral(TODAY), day(TODAY, 2, 4)];
        assert_eq!(average_percent(&days), Some(75.0));
        assert_eq!(average_percent(&[neutral(TODAY), neutral(TODAY)]), None);
        assert_eq!(average_percent(&[]), None);
    }

    #[test]
    fn week_rate_averages_the_last_seven_days_including_today() {
        // 7 dias a partir de 2026-11-24: 4/4, 4/4, 2/4, 4/4, 4/4, 2/4 e hoje 0/4.
        let summaries = series(TODAY, &[4, 4, 2, 4, 4, 2, 0]);
        let rate = week_rate(&summaries, TODAY);
        let expected = (100.0 + 100.0 + 50.0 + 100.0 + 100.0 + 50.0 + 0.0) / 7.0;
        assert_eq!(rate.average, Some(expected));
        assert_eq!(rate.variation_pp, None, "sem os 7 dias anteriores");
    }

    #[test]
    fn week_rate_compares_with_the_seven_days_before() {
        // 14 dias: os 7 anteriores a 50% e os últimos 7 a 75%.
        let mut done = vec![2; 7];
        done.extend([3; 7]);
        let rate = week_rate(&series(TODAY, &done), TODAY);
        assert_eq!(rate.average, Some(75.0));
        assert_eq!(rate.variation_pp, Some(25));
    }

    #[test]
    fn week_rate_variation_can_be_negative_or_zero() {
        let mut done = vec![4; 7];
        done.extend([3; 7]);
        let fall = week_rate(&series(TODAY, &done), TODAY);
        assert_eq!(fall.variation_pp, Some(-25));

        let steady = week_rate(&series(TODAY, &[3; 14]), TODAY);
        assert_eq!(steady.variation_pp, Some(0));
    }

    #[test]
    fn week_rate_variation_rounds_to_an_integer() {
        // Anterior: 1 de 3 (33,33%) em todos os dias; atual: 2 de 3 (66,67%): +33,33 → 33.
        let previous: Vec<DaySummary> = (7..14).map(|n| day(minus_days(TODAY, n), 1, 3)).collect();
        let current: Vec<DaySummary> = (0..7).map(|n| day(minus_days(TODAY, n), 2, 3)).collect();
        let summaries: Vec<DaySummary> = previous.into_iter().chain(current).collect();
        assert_eq!(week_rate(&summaries, TODAY).variation_pp, Some(33));
    }

    #[test]
    fn week_rate_ignores_neutral_days_and_days_outside_the_two_windows() {
        let mut summaries = series(TODAY, &[3; 14]);
        // Dia neutro dentro da janela atual e um dia antigo fora das duas janelas.
        summaries[10] = neutral(summaries[10].date);
        summaries.push(day(minus_days(TODAY, 30), 0, 4));
        let rate = week_rate(&summaries, TODAY);
        assert_eq!(rate.average, Some(75.0));
        assert_eq!(rate.variation_pp, Some(0));
    }

    #[test]
    fn week_rate_is_empty_when_every_day_is_neutral() {
        let summaries: Vec<DaySummary> = (0..14).map(|n| neutral(minus_days(TODAY, n))).collect();
        let rate = week_rate(&summaries, TODAY);
        assert_eq!(rate.average, None);
        assert_eq!(rate.variation_pp, None);
        assert_eq!(week_rate(&[], TODAY).average, None);
    }

    #[test]
    fn week_rate_has_no_variation_when_only_the_current_window_has_data() {
        let current: Vec<DaySummary> = (0..7).map(|n| day(minus_days(TODAY, n), 2, 4)).collect();
        let previous: Vec<DaySummary> = (7..14).map(|n| neutral(minus_days(TODAY, n))).collect();
        let summaries: Vec<DaySummary> = previous.into_iter().chain(current).collect();
        let rate = week_rate(&summaries, TODAY);
        assert_eq!(rate.average, Some(50.0));
        assert_eq!(rate.variation_pp, None);
    }

    // ---------- Dias com metas cumpridas (P-D7) ----------

    #[test]
    fn goals_met_percent_counts_met_days_over_non_neutral_past_days() {
        let from = date(2026, 11, 24);
        let summaries = [
            day(date(2026, 11, 24), 4, 4),
            goals_met_day(date(2026, 11, 25)),
            day(date(2026, 11, 26), 1, 4),
            day(date(2026, 11, 27), 0, 4),
        ];
        // 2 de 4 dias.
        assert_eq!(goals_met_percent(&summaries, from, TODAY), Some(50.0));
    }

    #[test]
    fn goals_met_percent_leaves_out_today_neutral_days_and_days_before_the_window() {
        let from = date(2026, 11, 24);
        let summaries = [
            day(date(2026, 11, 20), 0, 4),
            day(date(2026, 11, 24), 4, 4),
            neutral(date(2026, 11, 25)),
            day(date(2026, 11, 26), 0, 4),
            day(date(2026, 11, 29), 4, 4),
            day(TODAY, 0, 4),
        ];
        // Contam 24, 26 e 29: 2 de 3.
        let percent = goals_met_percent(&summaries, from, TODAY).expect("há dias");
        assert!((percent - 200.0 / 3.0).abs() < 1e-9);
    }

    #[test]
    fn goals_met_percent_is_none_without_past_non_neutral_days() {
        let from = date(2026, 11, 24);
        assert_eq!(goals_met_percent(&[], from, TODAY), None);
        let only_today_and_neutral = [day(TODAY, 4, 4), neutral(date(2026, 11, 28))];
        assert_eq!(
            goals_met_percent(&only_today_and_neutral, from, TODAY),
            None
        );
    }

    // ---------- Dependência citada em "Depois de X" (P-D15) ----------

    fn pending(id: i64, hour: Option<u32>, name: &str) -> PendingDependency<'_> {
        PendingDependency {
            id: HabitId(id),
            time_of_day: hour.map(|h| at(h, 0, 0)),
            name,
        }
    }

    #[test]
    fn blocking_dependency_is_the_first_in_time_order() {
        let list = [
            pending(1, Some(18), "Treino"),
            pending(2, Some(7), "Meditar"),
            pending(3, Some(12), "Almoço"),
        ];
        assert_eq!(first_in_list_order(&list), Some(HabitId(2)));
    }

    #[test]
    fn blocking_dependency_without_a_time_comes_last_then_by_name() {
        let list = [
            pending(1, None, "Alongar"),
            pending(2, Some(21), "Ler"),
            pending(3, None, "Creatina"),
        ];
        assert_eq!(
            first_in_list_order(&list),
            Some(HabitId(2)),
            "horário vem antes"
        );
        let no_time = [pending(1, None, "Zebra"), pending(2, None, "Abacate")];
        assert_eq!(first_in_list_order(&no_time), Some(HabitId(2)), "pelo nome");
    }

    #[test]
    fn blocking_dependency_ignores_the_order_the_edges_arrived_in() {
        let forward = [pending(1, Some(7), "A"), pending(2, Some(8), "B")];
        let backward = [pending(2, Some(8), "B"), pending(1, Some(7), "A")];
        assert_eq!(
            first_in_list_order(&forward),
            first_in_list_order(&backward)
        );
        assert_eq!(first_in_list_order(&[]), None);
    }

    // ---------- Transição do check (P-D16) ----------

    #[test]
    fn tapping_a_not_done_habit_completes_it_manually() {
        assert_eq!(check_toggle_transition(None, false), Some(true));
        assert_eq!(check_toggle_transition(Some(false), false), Some(true));
        assert_eq!(check_toggle_transition(Some(false), true), Some(true));
    }

    #[test]
    fn tapping_a_manual_completion_the_automatic_would_not_give_goes_back_to_null() {
        assert_eq!(check_toggle_transition(Some(true), false), None);
    }

    #[test]
    fn tapping_a_done_habit_the_automatic_would_complete_unchecks_it() {
        assert_eq!(check_toggle_transition(Some(true), true), Some(false));
        assert_eq!(check_toggle_transition(None, true), Some(false));
    }

    #[test]
    fn two_taps_return_to_the_starting_state_of_a_habit_without_progress() {
        let first = check_toggle_transition(None, false);
        assert_eq!(first, Some(true));
        let second = check_toggle_transition(first, false);
        assert_eq!(
            second, None,
            "sem override: o estado volta a seguir o progresso"
        );
    }

    #[test]
    fn two_taps_on_an_automatically_done_habit_end_in_manual_completion() {
        let first = check_toggle_transition(None, true);
        assert_eq!(first, Some(false));
        assert_eq!(check_toggle_transition(first, true), Some(true));
    }
}
