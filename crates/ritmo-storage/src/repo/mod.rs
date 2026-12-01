//! Portas de dados de `ritmo-app` sobre SQLite: um arquivo por área, cada um com
//! `impl <Trait> for SqliteStore`. O comportamento é o mesmo do `MemoryStore`
//! (a implementação de referência em `ritmo_app::memory`).
//!
//! Regras comuns (docs/dados/banco.md):
//!
//! - Cada método que escreve é UMA transação (`SqliteStore::write`): ou grava
//!   tudo, ou nada.
//! - Datas são `YYYY-MM-DD`, horas `HH:MM` e timestamps `YYYY-MM-DDTHH:MM:SS`
//!   locais, sempre a partir do `now` recebido. O relógio do sistema e os
//!   `DEFAULT` das colunas nunca entram.
//! - Erros do SQLite viram `AppError::Storage`; violação de índice único ou de
//!   chave primária vira `AppError::Conflict`.

mod aggregates;
mod backup;
mod habits;
mod json;
mod logs;
mod nutrition;
mod settings;
mod templates;
mod water;

use chrono::{NaiveDate, NaiveDateTime, NaiveTime};
use ritmo_app::{AppError, Entity};
use rusqlite::types::Type;
use rusqlite::{Connection, ErrorCode, Row, ffi};

/// Falha interna: erro da aplicação (regra violada, não encontrado) ou erro do
/// SQLite. Existe para o `?` funcionar com os dois dentro de uma transação; na
/// borda da porta vira `AppError`.
#[derive(Debug)]
pub(crate) enum Fail {
    App(AppError),
    Sql(rusqlite::Error),
}

pub(crate) type Res<T> = Result<T, Fail>;

impl From<rusqlite::Error> for Fail {
    fn from(error: rusqlite::Error) -> Self {
        Fail::Sql(error)
    }
}

impl From<AppError> for Fail {
    fn from(error: AppError) -> Self {
        Fail::App(error)
    }
}

impl From<Fail> for AppError {
    fn from(fail: Fail) -> Self {
        match fail {
            Fail::App(error) => error,
            Fail::Sql(error) => storage_error(&error),
        }
    }
}

/// Erro do SQLite na linguagem da aplicação. Índice único e chave primária
/// violados são `Conflict` (água e alimentação: no máximo um hábito de cada);
/// qualquer outro (`CHECK`, chave estrangeira, I/O) é `Storage`.
pub(crate) fn storage_error(error: &rusqlite::Error) -> AppError {
    if let rusqlite::Error::SqliteFailure(failure, message) = error
        && failure.code == ErrorCode::ConstraintViolation
    {
        let text = message.clone().unwrap_or_else(|| error.to_string());
        return match failure.extended_code {
            ffi::SQLITE_CONSTRAINT_UNIQUE | ffi::SQLITE_CONSTRAINT_PRIMARYKEY => {
                AppError::Conflict(text)
            }
            _ => AppError::Storage(text),
        };
    }
    AppError::Storage(error.to_string())
}

pub(crate) fn not_found(entity: Entity, id: i64) -> Fail {
    Fail::App(AppError::not_found(entity, id))
}

/// Linha `id` existe em `table` (nome fixo no código, nunca texto do usuário).
pub(crate) fn exists(conn: &Connection, table: &str, id: i64) -> rusqlite::Result<bool> {
    conn.prepare_cached(&format!("SELECT 1 FROM {table} WHERE id = ?1"))?
        .exists([id])
}

/// Todas as linhas de uma consulta, mapeadas.
pub(crate) fn query_all<T>(
    conn: &Connection,
    sql: &str,
    params: impl rusqlite::Params,
    map: impl FnMut(&Row<'_>) -> rusqlite::Result<T>,
) -> rusqlite::Result<Vec<T>> {
    let mut stmt = conn.prepare_cached(sql)?;
    let rows = stmt.query_map(params, map)?;
    rows.collect()
}

// ------------------------------------------------------------------ texto <-> chrono

const DATE_FORMAT: &str = "%Y-%m-%d";
const TIME_FORMAT: &str = "%H:%M";
const STAMP_FORMAT: &str = "%Y-%m-%dT%H:%M:%S";

pub(crate) fn date_text(date: NaiveDate) -> String {
    date.format(DATE_FORMAT).to_string()
}

pub(crate) fn time_text(time: NaiveTime) -> String {
    time.format(TIME_FORMAT).to_string()
}

pub(crate) fn stamp_text(stamp: NaiveDateTime) -> String {
    stamp.format(STAMP_FORMAT).to_string()
}

pub(crate) fn parse_date(text: &str) -> Option<NaiveDate> {
    NaiveDate::parse_from_str(text, DATE_FORMAT).ok()
}

pub(crate) fn parse_time(text: &str) -> Option<NaiveTime> {
    NaiveTime::parse_from_str(text, TIME_FORMAT).ok()
}

/// Aceita segundos fracionários (`%.f` é opcional) para ler bancos escritos por
/// outras ferramentas; a escrita nunca os grava.
pub(crate) fn parse_stamp(text: &str) -> Option<NaiveDateTime> {
    NaiveDateTime::parse_from_str(text, "%Y-%m-%dT%H:%M:%S%.f").ok()
}

/// Erro de leitura: a coluna `index` tem um texto que o tipo não aceita.
pub(crate) fn invalid(index: usize, what: &str, text: &str) -> rusqlite::Error {
    rusqlite::Error::FromSqlConversionFailure(
        index,
        Type::Text,
        format!("{what} inválido no banco: {text:?}").into(),
    )
}

/// Lê a coluna de texto e interpreta com `parse`.
pub(crate) fn get_parsed<T>(
    row: &Row<'_>,
    index: usize,
    what: &str,
    parse: fn(&str) -> Option<T>,
) -> rusqlite::Result<T> {
    let text: String = row.get(index)?;
    parse(&text).ok_or_else(|| invalid(index, what, &text))
}

pub(crate) fn get_date(row: &Row<'_>, index: usize) -> rusqlite::Result<NaiveDate> {
    get_parsed(row, index, "data", parse_date)
}

pub(crate) fn get_time(row: &Row<'_>, index: usize) -> rusqlite::Result<NaiveTime> {
    get_parsed(row, index, "hora", parse_time)
}

pub(crate) fn get_stamp(row: &Row<'_>, index: usize) -> rusqlite::Result<NaiveDateTime> {
    get_parsed(row, index, "data e hora", parse_stamp)
}

pub(crate) fn get_opt_date(row: &Row<'_>, index: usize) -> rusqlite::Result<Option<NaiveDate>> {
    let text: Option<String> = row.get(index)?;
    text.map(|text| parse_date(&text).ok_or_else(|| invalid(index, "data", &text)))
        .transpose()
}

pub(crate) fn get_opt_time(row: &Row<'_>, index: usize) -> rusqlite::Result<Option<NaiveTime>> {
    let text: Option<String> = row.get(index)?;
    text.map(|text| parse_time(&text).ok_or_else(|| invalid(index, "hora", &text)))
        .transpose()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn memory() -> Connection {
        crate::open_in_memory().expect("banco em memória deve migrar")
    }

    fn insert_habit(conn: &Connection, kind: &str) -> rusqlite::Result<usize> {
        conn.execute(
            "INSERT INTO habit (name, kind, category, icon, tracking, start_date) \
             VALUES ('x', ?1, ?1, 'i', 'checkbox', '2026-11-30')",
            [kind],
        )
    }

    #[test]
    fn unique_index_violation_is_a_conflict() {
        let conn = memory();
        insert_habit(&conn, "water").expect("primeiro hábito de água");
        let error = insert_habit(&conn, "water").expect_err("segundo viola habit_one_water");
        assert!(matches!(storage_error(&error), AppError::Conflict(_)));
    }

    #[test]
    fn check_and_foreign_key_violations_are_storage_errors() {
        let conn = memory();
        let check = conn
            .execute(
                "INSERT INTO habit (name, kind, category, icon, tracking, start_date, goal_min, goal_ideal) \
                 VALUES ('x', 'generic', 'generic', 'i', 'checkbox', '2026-11-30', 5, 1)",
                [],
            )
            .expect_err("goal_min > goal_ideal viola o CHECK");
        assert!(matches!(storage_error(&check), AppError::Storage(_)));

        let foreign_key = conn
            .execute(
                "INSERT INTO water_entry (habit_id, date, time, ml) VALUES (99, '2026-11-30', '07:00', 250)",
                [],
            )
            .expect_err("hábito inexistente viola a chave estrangeira");
        assert!(matches!(storage_error(&foreign_key), AppError::Storage(_)));
    }

    #[test]
    fn text_formats_round_trip() {
        let date = NaiveDate::from_ymd_opt(2026, 11, 30).expect("data válida");
        let time = NaiveTime::from_hms_opt(7, 5, 0).expect("hora válida");
        assert_eq!(date_text(date), "2026-11-30");
        assert_eq!(time_text(time), "07:05");
        assert_eq!(stamp_text(date.and_time(time)), "2026-11-30T07:05:00");
        assert_eq!(parse_date("2026-11-30"), Some(date));
        assert_eq!(parse_time("07:05"), Some(time));
        assert_eq!(
            parse_stamp("2026-11-30T07:05:00"),
            Some(date.and_time(time))
        );
        assert_eq!(parse_date("30/11/2026"), None);
        assert_eq!(parse_time("7h05"), None);
    }
}
