//! `BackupRepo` sobre SQLite (docs/dominio/backup.md, docs/dados/banco.md "Backup e WAL").
//!
//! - **Exportar:** `VACUUM INTO`. Lê pela conexão do app, então o que está no WAL entra na cópia,
//!   e o arquivo sai sozinho (sem `-wal`/`-shm`). Escolha registrada aqui, como o banco.md pede.
//! - **Importar:** valida o arquivo antes de tocar no banco atual (cabeçalho SQLite,
//!   `PRAGMA integrity_check`, versão do esquema, tabela `habit`), carrega-o num banco em memória,
//!   migra-o ali (se for mais antigo) e só então o copia para a conexão viva com a API de backup do
//!   SQLite, que é uma transação só: se algo falhar antes ou durante a cópia, o banco atual fica
//!   como estava.
//! - **Apagar:** uma transação que apaga hábitos (e o que depende deles pelo cascade) e o resto
//!   dos dados do usuário.

use std::fs::File;
use std::io::{ErrorKind, Read};
use std::path::Path;
use std::thread::sleep;
use std::time::Duration;

use ritmo_app::ports::backup::{BackupRepo, BackupStats};
use ritmo_app::{AppError, AppResult};
use ritmo_domain::backup::{BackupFileProblem, check_schema_version};
use rusqlite::backup::{Backup, StepResult};
use rusqlite::{Connection, ErrorCode, OpenFlags, ffi};

use super::storage_error;
use crate::store::SqliteStore;
use crate::{SCHEMA_VERSION, StorageError, db};

/// Os 16 primeiros bytes de todo arquivo SQLite 3.
const SQLITE_HEADER: &[u8; 16] = b"SQLite format 3\0";

/// Tentativas (de 50 ms) quando a cópia encontra o banco ocupado.
const BUSY_RETRIES: u32 = 100;

/// Apagar todos os dados (PROVISÓRIO, backup.md Em aberto 3): hábitos (cascade: subtarefas,
/// períodos, dependências, lembretes, registros, água e refeições com seus nutrientes), refeições
/// salvas e metas de nutrição, templates do usuário, `backup.last_at` e `ui.day_complete_shown_on`.
/// Ficam o esquema, `nutrient_def`, os templates embutidos e as demais configurações.
const WIPE_SQL: &str = "\
DELETE FROM habit;
DELETE FROM water_entry;
DELETE FROM meal;
DELETE FROM habit_log;
DELETE FROM subtask_log;
DELETE FROM saved_meal;
DELETE FROM nutrition_goal;
DELETE FROM template WHERE builtin = 0;
DELETE FROM setting WHERE key IN ('backup.last_at', 'ui.day_complete_shown_on');
";

/// Erro do SQLite ao ler o arquivo escolhido: arquivo que não é banco ou corrompido vira problema
/// do arquivo; o resto é erro de armazenamento.
fn read_problem(error: rusqlite::Error) -> AppError {
    if let rusqlite::Error::SqliteFailure(failure, _) = &error {
        match failure.code {
            ErrorCode::NotADatabase => return BackupFileProblem::NotADatabase.into(),
            ErrorCode::DatabaseCorrupt => return BackupFileProblem::Corrupt.into(),
            _ => {}
        }
    }
    storage_error(&error)
}

fn from_storage(error: StorageError) -> AppError {
    match error {
        StorageError::SchemaTooNew { found, supported } => {
            BackupFileProblem::NewerVersion { found, supported }.into()
        }
        StorageError::Sqlite(error) => storage_error(&error),
        other => AppError::Storage(other.to_string()),
    }
}

/// O arquivo começa com o cabeçalho do SQLite? Arquivo curto demais ou de outro formato, não.
fn check_header(path: &Path) -> AppResult<()> {
    let mut file = File::open(path)
        .map_err(|error| AppError::Storage(format!("não abriu o arquivo de backup: {error}")))?;
    let mut header = [0_u8; 16];
    match file.read_exact(&mut header) {
        Ok(()) if &header == SQLITE_HEADER => Ok(()),
        Ok(()) => Err(BackupFileProblem::NotADatabase.into()),
        Err(error) if error.kind() == ErrorKind::UnexpectedEof => {
            Err(BackupFileProblem::NotADatabase.into())
        }
        Err(error) => Err(AppError::Storage(format!(
            "não leu o arquivo de backup: {error}"
        ))),
    }
}

/// `PRAGMA integrity_check` devolve uma linha `ok` quando o banco está íntegro.
fn check_integrity(source: &Connection) -> AppResult<()> {
    let mut stmt = source
        .prepare("PRAGMA integrity_check")
        .map_err(read_problem)?;
    let rows = stmt
        .query_map([], |row| row.get::<_, String>(0))
        .map_err(read_problem)?;
    let mut lines = Vec::new();
    for row in rows {
        lines.push(row.map_err(read_problem)?);
    }
    if lines.len() == 1 && lines[0] == "ok" {
        Ok(())
    } else {
        Err(BackupFileProblem::Corrupt.into())
    }
}

/// Copia o banco `from` para `to` numa chamada só (`step(-1)`: uma transação no destino, que
/// desfaz tudo se falhar).
fn copy_database(from: &Connection, to: &mut Connection) -> rusqlite::Result<()> {
    let backup = Backup::new(from, to)?;
    let mut retries = 0;
    loop {
        match backup.step(-1)? {
            StepResult::Done => return Ok(()),
            StepResult::Busy | StepResult::Locked => {
                retries += 1;
                if retries > BUSY_RETRIES {
                    return Err(rusqlite::Error::SqliteFailure(
                        ffi::Error::new(ffi::SQLITE_BUSY),
                        Some("o banco está ocupado".to_string()),
                    ));
                }
                sleep(Duration::from_millis(50));
            }
            _ => {}
        }
    }
}

/// Valida o arquivo e o devolve como um banco em memória, já migrado para a versão deste app.
/// Não toca em nenhum outro banco.
fn stage(path: &Path) -> AppResult<Connection> {
    check_header(path)?;
    // Só leitura: o arquivo escolhido nunca é alterado.
    let source = Connection::open_with_flags(
        path,
        OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )
    .map_err(read_problem)?;
    check_integrity(&source)?;

    let version = db::schema_version(&source).map_err(from_storage)?;
    check_schema_version(version, SCHEMA_VERSION)?;
    let has_habit: bool = source
        .query_row(
            "SELECT EXISTS (SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = 'habit')",
            [],
            |row| row.get(0),
        )
        .map_err(read_problem)?;
    if !has_habit {
        return Err(BackupFileProblem::NotRitmo.into());
    }

    let mut staged = Connection::open_in_memory().map_err(|error| storage_error(&error))?;
    copy_database(&source, &mut staged).map_err(read_problem)?;
    drop(source);

    db::enable_foreign_keys(&staged).map_err(from_storage)?;
    db::migrate(&mut staged).map_err(from_storage)?;
    let broken_references = staged
        .prepare("PRAGMA foreign_key_check")
        .and_then(|mut stmt| stmt.exists([]))
        .map_err(read_problem)?;
    if broken_references {
        return Err(BackupFileProblem::Corrupt.into());
    }
    // O cache de agregados do arquivo não é confiável (a cópia não passa pelos triggers):
    // sai antes de trocar o banco, para nenhum passo depois da troca precisar dar certo.
    staged
        .execute_batch("DELETE FROM day_aggregate; DELETE FROM habit_day_aggregate;")
        .map_err(|error| storage_error(&error))?;
    Ok(staged)
}

fn to_u64(value: i64) -> u64 {
    u64::try_from(value).unwrap_or(0)
}

impl BackupRepo for SqliteStore {
    fn export_to(&self, path: &Path) -> AppResult<()> {
        let target = path
            .to_str()
            .ok_or_else(|| AppError::Storage("caminho do backup inválido".to_string()))?;
        self.read(|conn| {
            conn.execute("VACUUM INTO ?1", [target])?;
            Ok(())
        })
    }

    fn import_from(&self, path: &Path) -> AppResult<()> {
        let staged = stage(path)?;
        self.with_conn(|live| copy_database(&staged, live))
            .map_err(|error| storage_error(&error))
    }

    fn wipe_user_data(&self) -> AppResult<()> {
        self.write(|conn| {
            conn.execute_batch(WIPE_SQL)?;
            Ok(())
        })
    }

    fn stats(&self) -> AppResult<BackupStats> {
        self.read(|conn| {
            let pages: i64 = conn.pragma_query_value(None, "page_count", |row| row.get(0))?;
            let page_size: i64 = conn.pragma_query_value(None, "page_size", |row| row.get(0))?;
            let records: i64 = conn.query_row(
                "SELECT (SELECT COUNT(*) FROM habit_log) + (SELECT COUNT(*) FROM subtask_log) \
                 + (SELECT COUNT(*) FROM water_entry) + (SELECT COUNT(*) FROM meal)",
                [],
                |row| row.get(0),
            )?;
            Ok(BackupStats {
                size_bytes: to_u64(pages).saturating_mul(to_u64(page_size)),
                record_count: to_u64(records),
            })
        })
    }
}
