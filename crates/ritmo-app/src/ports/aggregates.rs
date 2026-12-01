//! Porta `AggregateRepo`: agregados diários de Analytics (cache de dias
//! fechados) e totais diários de nutrientes.
//!
//! Os agregados são DERIVADOS (docs/arquitetura/performance.md): quem calcula é
//! o caso de uso `usecases::analytics::ensure_aggregates`, com o domínio; a
//! porta só guarda e devolve linhas. Só dias fechados (antes de hoje) são
//! gravados. A invalidação não é da aplicação: no SQLite, triggers apagam as
//! linhas da data (ou o cache todo) quando um registro ou a configuração muda;
//! o `MemoryStore` simplesmente não guarda cache (lê sempre vazio), o que é
//! correto e só força o recálculo.
//!
//! Intervalos são inclusivos (`date BETWEEN from AND to`).

use chrono::NaiveDate;
use ritmo_domain::analytics::HabitDayFact;
use ritmo_domain::day::DaySummary;
use ritmo_domain::nutrition::Nutrient;

use crate::error::AppResult;

/// Uma linha de `day_aggregate`: o resumo de um dia fechado.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DayAggregate {
    pub date: NaiveDate,
    /// Hábitos programados, sem os pulados.
    pub scheduled: u32,
    pub done: u32,
    /// Com meta mínima atingida, inclusive os concluídos.
    pub min_reached: u32,
    pub perfect: bool,
    pub goals_met: bool,
    pub neutral: bool,
    /// 0 a 100. `None` no dia neutro (nunca 0).
    pub percent: Option<f64>,
}

impl DayAggregate {
    /// A linha de um dia fechado (os campos derivados saem do domínio).
    pub fn from_summary(summary: &DaySummary) -> Self {
        DayAggregate {
            date: summary.date,
            scheduled: summary.scheduled,
            done: summary.done,
            min_reached: summary.min_reached,
            perfect: summary.is_perfect(),
            goals_met: summary.goals_met(),
            neutral: summary.is_neutral(),
            percent: summary.percent(),
        }
    }

    /// De volta ao resumo do domínio. Num dia fechado não há pendente, e o
    /// parcial sempre atingiu a mínima (D2), então o não cumprido é o resto.
    pub fn summary(&self) -> DaySummary {
        DaySummary {
            date: self.date,
            scheduled: self.scheduled,
            done: self.done,
            min_reached: self.min_reached,
            pending: 0,
            missed: self.scheduled.saturating_sub(self.min_reached),
        }
    }
}

pub trait AggregateRepo {
    /// Resumos do cache no intervalo, por data. Só os dias já calculados.
    fn day_aggregates_between(
        &self,
        from: NaiveDate,
        to: NaiveDate,
    ) -> AppResult<Vec<DayAggregate>>;

    /// Resultado de cada hábito programado em cada dia do cache no intervalo,
    /// por data e hábito.
    fn habit_day_aggregates_between(
        &self,
        from: NaiveDate,
        to: NaiveDate,
    ) -> AppResult<Vec<HabitDayFact>>;

    /// Grava (substitui) as linhas, numa transação. Só estados `Done`,
    /// `Partial`, `Missed` e `Skipped` são gravados; outro estado é erro.
    fn save_aggregates(&self, days: &[DayAggregate], habits: &[HabitDayFact]) -> AppResult<()>;

    /// Apaga todo o cache (depois de importar um backup, ou como manutenção).
    fn clear_aggregates(&self) -> AppResult<()>;

    /// Marca de escrita alheia: muda sempre que **outra** conexão confirma uma escrita no
    /// mesmo banco (`PRAGMA data_version` no SQLite); as escritas desta conexão não a mudam.
    /// Quem calcula o cache numa conexão própria compara a marca antes e depois para saber se
    /// gravou por cima de uma invalidação. `None` = não há outras conexões (memória).
    ///
    /// Aditivo, com implementação padrão.
    fn foreign_write_marker(&self) -> AppResult<Option<i64>> {
        Ok(None)
    }

    /// Total de cada nutriente por dia (`v_daily_nutrient`), só dias e
    /// nutrientes informados (ausente nunca vira 0), por data e nutriente.
    fn nutrient_totals_between(
        &self,
        from: NaiveDate,
        to: NaiveDate,
    ) -> AppResult<Vec<(NaiveDate, Nutrient, f64)>>;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn date(day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 11, day).unwrap_or_default()
    }

    #[test]
    fn a_closed_day_round_trips_through_the_aggregate() {
        let summary = DaySummary {
            date: date(20),
            scheduled: 5,
            done: 2,
            min_reached: 4,
            pending: 0,
            missed: 1,
        };
        let row = DayAggregate::from_summary(&summary);
        assert!(!row.perfect && !row.goals_met && !row.neutral);
        assert_eq!(row.percent, Some(40.0));
        assert_eq!(row.summary(), summary);
    }

    #[test]
    fn a_neutral_day_has_no_percent() {
        let summary = DaySummary {
            date: date(21),
            scheduled: 0,
            done: 0,
            min_reached: 0,
            pending: 0,
            missed: 0,
        };
        let row = DayAggregate::from_summary(&summary);
        assert!(row.neutral);
        assert_eq!(row.percent, None);
        assert_eq!(row.summary(), summary);
    }
}
