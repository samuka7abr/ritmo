//! Plataforma de desenvolvimento para fora do Android. PROVISÓRIO: só para iterar telas no desktop,
//! nunca um alvo do produto (docs/arquitetura/stack.md, "Restrições para qualquer escolha").
//!
//! - Alarmes: só ficam registrados em memória (como a `NullPlatform`); nada dispara.
//! - Tema do sistema: claro. Vibração: nada. Notificações: sempre permitidas.
//! - Seletor de arquivos: no lugar do seletor do sistema, "Exportar" copia o backup para
//!   `$RITMO_BACKUP_DIR` (ou, sem a variável, a pasta do usuário, `$HOME`) com o nome sugerido, e
//!   "Importar" copia de lá o `ritmo-backup-*.sqlite` mais recente.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::SystemTime;

use ritmo_app::{AppError, AppResult, Platform};
use ritmo_domain::reminders::ScheduledAlarm;

/// Prefixo e sufixo dos backups que o "Importar" do desktop procura (o nome sugerido pelo caso de
/// uso é `ritmo-backup-AAAA-MM-DD.sqlite`).
const BACKUP_PREFIX: &str = "ritmo-backup-";
const BACKUP_SUFFIX: &str = ".sqlite";

#[derive(Debug, Default)]
pub struct DesktopPlatform {
    backup_dir: Option<PathBuf>,
    alarms: Mutex<Vec<ScheduledAlarm>>,
}

impl DesktopPlatform {
    /// Pasta dos backups: `$RITMO_BACKUP_DIR`, ou a pasta do usuário.
    pub fn new() -> Self {
        Self::with_backup_dir(backup_dir_from_env())
    }

    /// Com a pasta de backups dada (`None` = a pasta do usuário ou, sem ela, a de temporários).
    pub fn with_backup_dir(dir: Option<PathBuf>) -> Self {
        DesktopPlatform {
            backup_dir: dir,
            alarms: Mutex::new(Vec::new()),
        }
    }

    /// Alarmes do último `schedule_alarms` (só registro, nada dispara no desktop).
    pub fn alarms(&self) -> Vec<ScheduledAlarm> {
        lock(&self.alarms).clone()
    }

    fn backup_dir(&self) -> PathBuf {
        self.backup_dir
            .clone()
            .or_else(home_dir)
            .unwrap_or_else(std::env::temp_dir)
    }
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

fn backup_dir_from_env() -> Option<PathBuf> {
    std::env::var_os("RITMO_BACKUP_DIR")
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
}

fn home_dir() -> Option<PathBuf> {
    ["HOME", "USERPROFILE"]
        .iter()
        .find_map(|name| std::env::var_os(name).filter(|value| !value.is_empty()))
        .map(PathBuf::from)
}

fn platform_error(what: &str, error: &std::io::Error) -> AppError {
    AppError::Platform(format!("{what}: {error}"))
}

/// O backup mais recente de `dir`: maior data de modificação e, em empate, maior nome (a data está no
/// nome, então desempata do mais novo para o mais velho).
fn newest_backup(dir: &Path) -> Option<PathBuf> {
    let entries = fs::read_dir(dir).ok()?;
    entries
        .filter_map(Result::ok)
        .filter(|entry| {
            let name = entry.file_name();
            let name = name.to_string_lossy();
            name.starts_with(BACKUP_PREFIX) && name.ends_with(BACKUP_SUFFIX)
        })
        .filter_map(|entry| {
            let metadata = entry.metadata().ok()?;
            if !metadata.is_file() {
                return None;
            }
            let modified = metadata.modified().unwrap_or(SystemTime::UNIX_EPOCH);
            Some((modified, entry.file_name(), entry.path()))
        })
        .max_by(|a, b| (a.0, &a.1).cmp(&(b.0, &b.1)))
        .map(|(_, _, path)| path)
}

impl Platform for DesktopPlatform {
    fn schedule_alarms(&self, alarms: &[ScheduledAlarm]) -> AppResult<()> {
        *lock(&self.alarms) = alarms.to_vec();
        Ok(())
    }

    fn cancel_alarms(&self) -> AppResult<()> {
        lock(&self.alarms).clear();
        Ok(())
    }

    fn system_theme_is_dark(&self) -> bool {
        false
    }

    fn vibrate(&self) {}

    fn save_backup_file(&self, temp: &Path, suggested_name: &str) -> AppResult<bool> {
        // Só o último componente: o nome sugerido não pode escapar da pasta de backups.
        let file_name = Path::new(suggested_name)
            .file_name()
            .ok_or_else(|| AppError::Platform("nome de backup inválido".to_string()))?;
        let dir = self.backup_dir();
        fs::create_dir_all(&dir).map_err(|e| platform_error("não criou a pasta de backups", &e))?;
        fs::copy(temp, dir.join(file_name))
            .map_err(|e| platform_error("não gravou o backup", &e))?;
        Ok(true)
    }

    fn open_backup_file(&self, dest: &Path) -> AppResult<bool> {
        let Some(source) = newest_backup(&self.backup_dir()) else {
            return Ok(false);
        };
        fs::copy(source, dest).map_err(|e| platform_error("não leu o backup", &e))?;
        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::time::Duration;

    use chrono::NaiveDate;
    use ritmo_domain::reminders::AlarmKind;

    use super::*;

    /// Pasta temporária própria do teste, apagada no fim.
    struct TempDir(PathBuf);

    impl TempDir {
        fn new() -> Self {
            static COUNTER: AtomicU64 = AtomicU64::new(0);
            let dir = std::env::temp_dir().join(format!(
                "ritmo-test-desktop-platform-{}-{}",
                std::process::id(),
                COUNTER.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir_all(&dir).expect("cria a pasta de teste");
            TempDir(dir)
        }

        fn path(&self, name: &str) -> PathBuf {
            self.0.join(name)
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn platform_in(dir: &TempDir) -> DesktopPlatform {
        DesktopPlatform::with_backup_dir(Some(dir.path("backups")))
    }

    /// Dá ao arquivo uma data de modificação conhecida.
    fn touch(path: &Path, seconds_after_epoch: u64) {
        let file = fs::File::options()
            .write(true)
            .open(path)
            .expect("abre para ajustar a data");
        file.set_modified(SystemTime::UNIX_EPOCH + Duration::from_secs(seconds_after_epoch))
            .expect("ajusta a data");
    }

    #[test]
    fn save_copies_the_temporary_into_the_backup_folder_with_the_suggested_name() {
        let dir = TempDir::new();
        let temp = dir.path("temp.sqlite");
        fs::write(&temp, b"conteudo").expect("grava");
        let platform = platform_in(&dir);

        let saved = platform
            .save_backup_file(&temp, "ritmo-backup-2026-11-30.sqlite")
            .expect("salva");

        assert!(saved);
        assert_eq!(
            fs::read(dir.path("backups/ritmo-backup-2026-11-30.sqlite")).expect("lê"),
            b"conteudo"
        );
        assert!(temp.exists(), "o temporário continua do chamador");
    }

    #[test]
    fn save_keeps_a_suggested_name_inside_the_backup_folder() {
        let dir = TempDir::new();
        let temp = dir.path("temp.sqlite");
        fs::write(&temp, b"x").expect("grava");
        let platform = platform_in(&dir);

        platform
            .save_backup_file(&temp, "../fora.sqlite")
            .expect("salva");

        assert!(dir.path("backups/fora.sqlite").exists());
        assert!(!dir.path("fora.sqlite").exists());
        assert!(matches!(
            platform.save_backup_file(&temp, ""),
            Err(AppError::Platform(_))
        ));
    }

    #[test]
    fn save_reports_a_missing_temporary_as_a_platform_error() {
        let dir = TempDir::new();
        let platform = platform_in(&dir);
        let result =
            platform.save_backup_file(&dir.path("nao-existe.sqlite"), "ritmo-backup-x.sqlite");
        assert!(matches!(result, Err(AppError::Platform(_))));
    }

    #[test]
    fn open_copies_the_newest_backup_to_the_destination() {
        let dir = TempDir::new();
        let backups = dir.path("backups");
        fs::create_dir_all(&backups).expect("cria");
        let old = backups.join("ritmo-backup-2026-11-01.sqlite");
        let new = backups.join("ritmo-backup-2026-11-20.sqlite");
        let other = backups.join("anotacoes.txt");
        fs::write(&old, b"velho").expect("grava");
        fs::write(&new, b"novo").expect("grava");
        fs::write(&other, b"nao e backup").expect("grava");
        touch(&old, 1_000);
        touch(&new, 2_000);
        touch(&other, 3_000);
        let dest = dir.path("importado.sqlite");

        let opened = platform_in(&dir).open_backup_file(&dest).expect("abre");

        assert!(opened);
        assert_eq!(fs::read(&dest).expect("lê"), b"novo");
    }

    #[test]
    fn open_breaks_a_modification_time_tie_by_the_later_name() {
        let dir = TempDir::new();
        let backups = dir.path("backups");
        fs::create_dir_all(&backups).expect("cria");
        let first = backups.join("ritmo-backup-2026-11-01.sqlite");
        let second = backups.join("ritmo-backup-2026-11-02.sqlite");
        fs::write(&first, b"um").expect("grava");
        fs::write(&second, b"dois").expect("grava");
        touch(&first, 5_000);
        touch(&second, 5_000);
        let dest = dir.path("importado.sqlite");

        platform_in(&dir).open_backup_file(&dest).expect("abre");

        assert_eq!(fs::read(&dest).expect("lê"), b"dois");
    }

    #[test]
    fn open_answers_false_when_there_is_no_backup() {
        let dir = TempDir::new();
        let platform = platform_in(&dir);
        let dest = dir.path("importado.sqlite");

        // A pasta de backups nem existe.
        assert!(!platform.open_backup_file(&dest).expect("abre"));

        // Existe, mas só com arquivo que não é backup.
        fs::create_dir_all(dir.path("backups")).expect("cria");
        fs::write(dir.path("backups/qualquer.sqlite"), b"x").expect("grava");
        assert!(!platform.open_backup_file(&dest).expect("abre"));
        assert!(!dest.exists());
    }

    #[test]
    fn alarms_are_only_recorded_in_memory() {
        let platform = DesktopPlatform::with_backup_dir(None);
        let alarm = ScheduledAlarm {
            at: NaiveDate::from_ymd_opt(2026, 11, 30)
                .and_then(|date| date.and_hms_opt(18, 0, 0))
                .expect("data válida"),
            kind: AlarmKind::DailySummary,
            habit_id: None,
        };
        platform.schedule_alarms(&[alarm]).expect("agenda");
        assert_eq!(platform.alarms(), vec![alarm]);
        platform.cancel_alarms().expect("cancela");
        assert!(platform.alarms().is_empty());
    }

    #[test]
    fn theme_vibration_and_notifications_have_neutral_answers() {
        let platform = DesktopPlatform::with_backup_dir(None);
        assert!(!platform.system_theme_is_dark());
        platform.vibrate();
        assert!(platform.notifications_allowed());
        platform.request_notification_permission();
        assert_eq!(platform.scratch_dir(), std::env::temp_dir());
    }
}
