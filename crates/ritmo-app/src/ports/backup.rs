//! Porta `BackupRepo`: exportar, importar, apagar e medir o banco (docs/dominio/backup.md).
//!
//! Quem implementa conhece o arquivo do banco; a aplicação só passa caminhos de arquivos
//! temporários. O seletor de arquivos do Android e a cópia para o destino escolhido ficam na
//! `Platform` (`save_backup_file`, `open_backup_file`).

use std::path::Path;

use crate::error::AppResult;

/// Tamanho e quantidade de registros para "Dados locais" (§5.6).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct BackupStats {
    /// Tamanho do banco em bytes (páginas × tamanho da página).
    pub size_bytes: u64,
    /// PROVISÓRIO: `habit_log` + `subtask_log` + `water_entry` + `meal`. O handoff não define o
    /// que conta (backup.md, "Divergências com o schema").
    pub record_count: u64,
}

pub trait BackupRepo {
    /// Grava em `path` uma cópia consistente do banco, com tudo o que já foi confirmado (inclusive
    /// o que ainda está no WAL), num arquivo que abre sozinho. `path` não deve existir.
    fn export_to(&self, path: &Path) -> AppResult<()>;

    /// Substitui o banco pelo do arquivo `path`. Valida antes de tocar no banco atual (é SQLite
    /// íntegro, do Ritmo, de versão aceita) e migra se o arquivo for mais antigo. Se a validação
    /// ou a cópia falhar, o banco atual fica intacto. Arquivo inválido: `AppError::Validation`
    /// com `BackupFileProblem`.
    fn import_from(&self, path: &Path) -> AppResult<()>;

    /// Apaga os dados do usuário numa transação (hábitos e tudo que depende deles, templates do
    /// usuário, `backup.last_at` e `ui.day_complete_shown_on`). Mantém o esquema, `nutrient_def`,
    /// os templates embutidos e as demais configurações (PROVISÓRIO: backup.md, Em aberto 3).
    fn wipe_user_data(&self) -> AppResult<()>;

    fn stats(&self) -> AppResult<BackupStats>;
}
