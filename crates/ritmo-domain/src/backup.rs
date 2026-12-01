//! Backup (docs/dominio/backup.md): as máquinas de confirmação de "Importar" e de "Apagar todos
//! os dados", a regra de quando `backup.last_at` é gravado e a classificação dos problemas de um
//! arquivo importado.
//!
//! Sem SQL, sem arquivo e sem relógio: o estado do banco e a hora entram como parâmetro.

use chrono::NaiveDateTime;
use thiserror::Error;

// ---------------------------------------------------------------- importar

/// Confirmação de "Importar backup" (caso 4 e 5 de backup.md). Importar substitui o banco atual,
/// então nada acontece antes de `Confirmed`.
///
/// `Idle -> AwaitingConfirm -> Confirmed | Cancelled`. Uma transição que não faz sentido no estado
/// atual (confirmar sem ter pedido, cancelar depois de confirmar) não muda nada.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ImportFlow {
    #[default]
    Idle,
    /// O diálogo "Importar backup?" está aberto.
    AwaitingConfirm,
    /// O usuário confirmou: quem executa a importação pode agir.
    Confirmed,
    /// O usuário recusou: o banco atual não foi tocado.
    Cancelled,
}

impl ImportFlow {
    /// O usuário tocou em "Importar backup". Um pedido novo recomeça de qualquer estado.
    pub fn start(self) -> Self {
        ImportFlow::AwaitingConfirm
    }

    /// Confirmou no diálogo. Só vale se o diálogo estava aberto.
    pub fn confirm(self) -> Self {
        match self {
            ImportFlow::AwaitingConfirm => ImportFlow::Confirmed,
            other => other,
        }
    }

    /// Recusou no diálogo. Só vale se o diálogo estava aberto.
    pub fn cancel(self) -> Self {
        match self {
            ImportFlow::AwaitingConfirm => ImportFlow::Cancelled,
            other => other,
        }
    }

    /// Terminou (com efeito ou sem): volta ao começo.
    pub fn reset(self) -> Self {
        ImportFlow::Idle
    }

    pub fn is_confirmed(self) -> bool {
        self == ImportFlow::Confirmed
    }

    /// O diálogo deve aparecer?
    pub fn is_asking(self) -> bool {
        self == ImportFlow::AwaitingConfirm
    }
}

// ---------------------------------------------------------------- apagar tudo

/// Confirmação dupla de "Apagar todos os dados" (casos 6 e 7 de backup.md). PROVISÓRIO: a escolha
/// entre confirmação digitada e dupla está em aberto; vale a dupla.
///
/// `Idle -> FirstConfirm -> SecondConfirm -> Confirmed`. Cancelar em qualquer passo volta a `Idle`
/// sem efeito. Só `Confirmed` autoriza apagar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum WipeFlow {
    #[default]
    Idle,
    /// Primeiro diálogo: "Apagar todos os dados?".
    FirstConfirm,
    /// Segundo diálogo: "Tem certeza? Esta é a última confirmação.".
    SecondConfirm,
    Confirmed,
}

impl WipeFlow {
    /// O usuário tocou em "Apagar todos os dados". Um pedido novo recomeça do primeiro passo.
    pub fn start(self) -> Self {
        WipeFlow::FirstConfirm
    }

    /// Confirmou o passo aberto. Sem passo aberto (`Idle`) ou já confirmado, não muda nada.
    pub fn confirm(self) -> Self {
        match self {
            WipeFlow::FirstConfirm => WipeFlow::SecondConfirm,
            WipeFlow::SecondConfirm => WipeFlow::Confirmed,
            other => other,
        }
    }

    /// Cancelou em qualquer passo aberto: volta ao começo, nada apagado. Depois de `Confirmed`
    /// já é tarde para cancelar.
    pub fn cancel(self) -> Self {
        match self {
            WipeFlow::FirstConfirm | WipeFlow::SecondConfirm => WipeFlow::Idle,
            other => other,
        }
    }

    /// Terminou (apagou ou falhou): volta ao começo.
    pub fn reset(self) -> Self {
        WipeFlow::Idle
    }

    pub fn is_confirmed(self) -> bool {
        self == WipeFlow::Confirmed
    }
}

// ---------------------------------------------------------------- último backup

/// Resultado de uma tentativa de exportar (casos 3, 9 e 10 de backup.md).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExportOutcome {
    /// O arquivo foi gravado no destino escolhido.
    Saved,
    /// O usuário cancelou o seletor de arquivos.
    Cancelled,
    /// A gravação falhou.
    Failed,
}

/// Novo valor de `backup.last_at`: só exportar com sucesso o atualiza para `now`; cancelar ou
/// falhar mantém o valor anterior.
pub fn last_backup_after(
    previous: Option<NaiveDateTime>,
    outcome: ExportOutcome,
    now: NaiveDateTime,
) -> Option<NaiveDateTime> {
    match outcome {
        ExportOutcome::Saved => Some(now),
        ExportOutcome::Cancelled | ExportOutcome::Failed => previous,
    }
}

const LAST_BACKUP_FORMAT: &str = "%Y-%m-%dT%H:%M:%S";

/// Texto de `backup.last_at`: ISO-8601 local sem fuso (`2026-11-30T10:00:00`).
pub fn last_backup_text(at: NaiveDateTime) -> String {
    at.format(LAST_BACKUP_FORMAT).to_string()
}

/// Lê `backup.last_at`. Texto inválido vale "nunca".
pub fn parse_last_backup(text: &str) -> Option<NaiveDateTime> {
    NaiveDateTime::parse_from_str(text, LAST_BACKUP_FORMAT).ok()
}

// ---------------------------------------------------------------- arquivo importado

/// Por que um arquivo não pode ser importado. Em todos os casos o banco atual fica intacto.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum BackupFileProblem {
    /// Não é um arquivo SQLite (cabeçalho errado ou ilegível como banco).
    #[error("o arquivo não é um banco de dados SQLite")]
    NotADatabase,
    /// É SQLite, mas está corrompido (`PRAGMA integrity_check` falhou).
    #[error("o arquivo está corrompido")]
    Corrupt,
    /// É SQLite íntegro, mas não é um banco do Ritmo.
    #[error("o arquivo não é um backup do Ritmo")]
    NotRitmo,
    /// Backup de uma versão mais nova do app: este build não sabe lê-lo.
    #[error("o backup é de uma versão mais nova (v{found}); este app entende até a v{supported}")]
    NewerVersion { found: u32, supported: u32 },
}

/// A versão do esquema (`PRAGMA user_version`) do arquivo serve? Zero significa que nenhuma
/// migration do Ritmo foi aplicada (PROVISÓRIO: não é um banco do Ritmo). Mais nova que a do app é
/// recusada; mais antiga é migrada depois de importada (banco.md, "Migrations", regra 8).
pub fn check_schema_version(found: u32, supported: u32) -> Result<(), BackupFileProblem> {
    if found == 0 {
        Err(BackupFileProblem::NotRitmo)
    } else if found > supported {
        Err(BackupFileProblem::NewerVersion { found, supported })
    } else {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use chrono::NaiveDate;

    use super::*;

    fn at(day: u32, hour: u32) -> NaiveDateTime {
        NaiveDate::from_ymd_opt(2026, 11, day)
            .and_then(|date| date.and_hms_opt(hour, 0, 0))
            .expect("data válida nos testes")
    }

    // Importar (casos 4 e 5).

    #[test]
    fn import_needs_the_dialog_before_it_can_be_confirmed() {
        assert_eq!(ImportFlow::Idle.confirm(), ImportFlow::Idle);
        assert!(!ImportFlow::Idle.confirm().is_confirmed());
    }

    #[test]
    fn import_asks_then_confirms() {
        let asking = ImportFlow::Idle.start();
        assert!(asking.is_asking());
        assert!(!asking.is_confirmed(), "só perguntar não importa");
        assert!(asking.confirm().is_confirmed());
    }

    #[test]
    fn import_refused_in_the_dialog_is_cancelled_and_stays_unconfirmed() {
        let cancelled = ImportFlow::Idle.start().cancel();
        assert_eq!(cancelled, ImportFlow::Cancelled);
        assert!(!cancelled.is_confirmed());
        assert_eq!(
            cancelled.confirm(),
            ImportFlow::Cancelled,
            "sem novo pedido"
        );
        assert!(!cancelled.is_asking());
    }

    #[test]
    fn import_cannot_be_cancelled_after_it_was_confirmed() {
        assert!(ImportFlow::Idle.start().confirm().cancel().is_confirmed());
    }

    #[test]
    fn import_can_be_asked_again_after_cancel_or_reset() {
        assert!(ImportFlow::Cancelled.start().is_asking());
        assert_eq!(ImportFlow::Confirmed.reset(), ImportFlow::Idle);
        assert!(ImportFlow::Confirmed.reset().start().is_asking());
    }

    // Apagar tudo (casos 6 e 7).

    #[test]
    fn wipe_is_not_confirmed_after_a_single_confirmation() {
        let first = WipeFlow::Idle.start();
        assert_eq!(first, WipeFlow::FirstConfirm);
        let second = first.confirm();
        assert_eq!(second, WipeFlow::SecondConfirm);
        assert!(!first.is_confirmed());
        assert!(!second.is_confirmed(), "falta a segunda confirmação");
    }

    #[test]
    fn wipe_is_confirmed_only_after_the_two_steps() {
        let confirmed = WipeFlow::Idle.start().confirm().confirm();
        assert!(confirmed.is_confirmed());
    }

    #[test]
    fn wipe_cancelled_at_any_step_goes_back_to_idle() {
        assert_eq!(WipeFlow::Idle.start().cancel(), WipeFlow::Idle);
        assert_eq!(WipeFlow::Idle.start().confirm().cancel(), WipeFlow::Idle);
        assert!(!WipeFlow::Idle.start().confirm().cancel().is_confirmed());
    }

    #[test]
    fn wipe_cannot_be_confirmed_without_being_asked() {
        assert_eq!(WipeFlow::Idle.confirm(), WipeFlow::Idle);
        assert_eq!(WipeFlow::Idle.confirm().confirm(), WipeFlow::Idle);
    }

    #[test]
    fn wipe_confirmed_is_final_until_reset() {
        let confirmed = WipeFlow::Idle.start().confirm().confirm();
        assert_eq!(confirmed.confirm(), WipeFlow::Confirmed);
        assert_eq!(confirmed.cancel(), WipeFlow::Confirmed);
        assert_eq!(confirmed.reset(), WipeFlow::Idle);
    }

    #[test]
    fn wipe_restarts_from_the_first_step_when_asked_again() {
        assert_eq!(
            WipeFlow::Idle.start().confirm().start(),
            WipeFlow::FirstConfirm
        );
    }

    // Quando `backup.last_at` muda (casos 3, 9 e 10).

    #[test]
    fn last_backup_is_recorded_only_after_a_successful_export() {
        let previous = Some(at(21, 9));
        let now = at(30, 10);
        assert_eq!(
            last_backup_after(previous, ExportOutcome::Saved, now),
            Some(now)
        );
        assert_eq!(
            last_backup_after(None, ExportOutcome::Saved, now),
            Some(now)
        );
    }

    #[test]
    fn last_backup_keeps_the_previous_value_when_the_picker_is_cancelled() {
        let previous = Some(at(21, 9));
        assert_eq!(
            last_backup_after(previous, ExportOutcome::Cancelled, at(30, 10)),
            previous
        );
        assert_eq!(
            last_backup_after(None, ExportOutcome::Cancelled, at(30, 10)),
            None
        );
    }

    #[test]
    fn last_backup_keeps_the_previous_value_when_writing_the_file_fails() {
        let previous = Some(at(21, 9));
        assert_eq!(
            last_backup_after(previous, ExportOutcome::Failed, at(30, 10)),
            previous
        );
    }

    #[test]
    fn last_backup_text_is_iso_8601_local_and_round_trips() {
        let moment = at(30, 10);
        assert_eq!(last_backup_text(moment), "2026-11-30T10:00:00");
        assert_eq!(parse_last_backup("2026-11-30T10:00:00"), Some(moment));
        assert_eq!(parse_last_backup("ontem"), None);
        assert_eq!(parse_last_backup(""), None);
    }

    // Arquivo importado.

    #[test]
    fn schema_version_up_to_the_apps_is_accepted() {
        assert_eq!(check_schema_version(1, 1), Ok(()));
        assert_eq!(
            check_schema_version(1, 3),
            Ok(()),
            "mais antigo: migra depois"
        );
    }

    #[test]
    fn schema_version_newer_than_the_apps_is_refused() {
        assert_eq!(
            check_schema_version(4, 3),
            Err(BackupFileProblem::NewerVersion {
                found: 4,
                supported: 3
            })
        );
    }

    #[test]
    fn schema_version_zero_is_not_a_ritmo_database() {
        assert_eq!(check_schema_version(0, 3), Err(BackupFileProblem::NotRitmo));
    }
}
