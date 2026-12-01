//! Porta de plataforma: alarmes, tema do sistema, vibração, seletor de arquivos de backup e
//! permissão de notificações. A ponte Android implementa; fora do Android vale a `NullPlatform`.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use ritmo_domain::reminders::ScheduledAlarm;

use crate::error::{AppError, AppResult};
use crate::lock::lock;

pub trait Platform: Send {
    /// Agenda os alarmes dados e **substitui** qualquer conjunto agendado antes
    /// (o domínio entrega sempre a lista completa das próximas 24 horas).
    fn schedule_alarms(&self, alarms: &[ScheduledAlarm]) -> AppResult<()>;

    /// Cancela todos os alarmes agendados pelo app.
    fn cancel_alarms(&self) -> AppResult<()>;

    /// O tema do sistema é escuro? (`theme = system`).
    fn system_theme_is_dark(&self) -> bool;

    /// Vibração curta ("Vibração ao concluir").
    fn vibrate(&self);

    /// Pasta de arquivos temporários do app (cópias de backup a caminho do seletor de arquivos ou
    /// vindas dele). PROVISÓRIO: o Android deve devolver a pasta de cache do app.
    fn scratch_dir(&self) -> PathBuf {
        std::env::temp_dir()
    }

    /// Entrega o arquivo `temp` ao usuário pelo seletor de arquivos ("Exportar backup"), com
    /// `suggested_name` como nome sugerido. `Ok(true)` = salvo; `Ok(false)` = o usuário cancelou o
    /// seletor. O arquivo `temp` continua sendo do app: quem chama o apaga depois.
    ///
    /// Aditivo, com implementação padrão: quem ainda não tem seletor de arquivos "cancela".
    fn save_backup_file(&self, _temp: &Path, _suggested_name: &str) -> AppResult<bool> {
        Ok(false)
    }

    /// Pede ao usuário o arquivo de backup no seletor de arquivos ("Importar backup") e copia o
    /// escolhido para `dest`. `Ok(true)` = copiado; `Ok(false)` = o usuário cancelou.
    fn open_backup_file(&self, _dest: &Path) -> AppResult<bool> {
        Ok(false)
    }

    /// As notificações do app estão permitidas? (`POST_NOTIFICATIONS` no Android 13+.)
    fn notifications_allowed(&self) -> bool {
        true
    }

    /// Pede a permissão de notificações, se ainda não foi dada. Assíncrono no Android: o resultado
    /// aparece em `notifications_allowed`.
    fn request_notification_permission(&self) {}

    /// Seletor de arquivos para rodar **fora da thread da UI**, quando ele bloqueia a thread que o
    /// chama até o usuário escolher (Android). `None` (o padrão) = `save_backup_file` e
    /// `open_backup_file` podem ser chamados na thread da UI (desktop, testes).
    fn background_picker(&self) -> Option<Box<dyn BackupPicker + Send>> {
        None
    }
}

/// O seletor de arquivos de backup, separado da plataforma para viajar até outra thread
/// (`Platform::background_picker`). Mesmo contrato de `Platform::save_backup_file` e
/// `Platform::open_backup_file`.
pub trait BackupPicker {
    fn save_backup_file(&self, temp: &Path, suggested_name: &str) -> AppResult<bool>;
    fn open_backup_file(&self, dest: &Path) -> AppResult<bool>;
}

/// O que o `NullPlatform` responde ao seletor de "Exportar backup".
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum SaveResponse {
    /// O usuário cancela o seletor (o padrão do trait).
    #[default]
    Cancel,
    /// O arquivo é salvo.
    Save,
    /// A gravação falha com esta mensagem.
    Fail(String),
}

/// O que o `NullPlatform` responde ao seletor de "Importar backup".
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum OpenResponse {
    /// O usuário cancela o seletor (o padrão do trait).
    #[default]
    Cancel,
    /// O usuário escolhe este arquivo: o conteúdo é copiado para o destino pedido.
    Pick(PathBuf),
    /// A leitura falha com esta mensagem.
    Fail(String),
}

/// Um arquivo entregue ao seletor de "Exportar backup" (conteúdo copiado na hora, porque o
/// temporário é apagado depois).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SavedBackup {
    pub name: String,
    pub bytes: Vec<u8>,
}

#[derive(Debug, Default)]
struct NullState {
    alarms: Vec<ScheduledAlarm>,
    schedule_calls: usize,
    cancel_calls: usize,
    vibrations: usize,
    dark: bool,
    scratch: Option<PathBuf>,
    save_response: SaveResponse,
    open_response: OpenResponse,
    saved_backups: Vec<SavedBackup>,
    open_calls: usize,
    notifications_blocked: bool,
    permission_requests: usize,
}

/// Plataforma neutra: não faz nada e só registra o que recebeu. As cópias
/// compartilham o registro, para o teste inspecionar depois de entregar uma
/// cópia ao `App`.
#[derive(Debug, Clone, Default)]
pub struct NullPlatform {
    state: Arc<Mutex<NullState>>,
}

impl NullPlatform {
    pub fn new() -> Self {
        Self::default()
    }

    /// Alarmes do último `schedule_alarms`.
    pub fn alarms(&self) -> Vec<ScheduledAlarm> {
        lock(&self.state).alarms.clone()
    }

    pub fn schedule_calls(&self) -> usize {
        lock(&self.state).schedule_calls
    }

    pub fn cancel_calls(&self) -> usize {
        lock(&self.state).cancel_calls
    }

    pub fn vibrations(&self) -> usize {
        lock(&self.state).vibrations
    }

    pub fn set_system_dark(&self, dark: bool) {
        lock(&self.state).dark = dark;
    }

    /// Pasta de temporários dos testes (o padrão é a do sistema).
    pub fn set_scratch_dir(&self, dir: PathBuf) {
        lock(&self.state).scratch = Some(dir);
    }

    /// Programa a resposta do seletor de "Exportar backup" (o padrão é cancelar).
    pub fn set_save_response(&self, response: SaveResponse) {
        lock(&self.state).save_response = response;
    }

    /// Programa a resposta do seletor de "Importar backup" (o padrão é cancelar).
    pub fn set_open_response(&self, response: OpenResponse) {
        lock(&self.state).open_response = response;
    }

    /// Arquivos entregues a `save_backup_file`, do mais antigo ao mais novo.
    pub fn saved_backups(&self) -> Vec<SavedBackup> {
        lock(&self.state).saved_backups.clone()
    }

    /// Quantas vezes `open_backup_file` foi chamado.
    pub fn open_calls(&self) -> usize {
        lock(&self.state).open_calls
    }

    /// As notificações estão bloqueadas? (o padrão é permitidas).
    pub fn set_notifications_blocked(&self, blocked: bool) {
        lock(&self.state).notifications_blocked = blocked;
    }

    /// Quantas vezes `request_notification_permission` foi chamado.
    pub fn permission_requests(&self) -> usize {
        lock(&self.state).permission_requests
    }
}

impl Platform for NullPlatform {
    fn schedule_alarms(&self, alarms: &[ScheduledAlarm]) -> AppResult<()> {
        let mut state = lock(&self.state);
        state.alarms = alarms.to_vec();
        state.schedule_calls += 1;
        Ok(())
    }

    fn cancel_alarms(&self) -> AppResult<()> {
        let mut state = lock(&self.state);
        state.alarms.clear();
        state.cancel_calls += 1;
        Ok(())
    }

    fn system_theme_is_dark(&self) -> bool {
        lock(&self.state).dark
    }

    fn vibrate(&self) {
        lock(&self.state).vibrations += 1;
    }

    fn scratch_dir(&self) -> PathBuf {
        lock(&self.state)
            .scratch
            .clone()
            .unwrap_or_else(std::env::temp_dir)
    }

    fn save_backup_file(&self, temp: &Path, suggested_name: &str) -> AppResult<bool> {
        let response = lock(&self.state).save_response.clone();
        match response {
            SaveResponse::Cancel => Ok(false),
            SaveResponse::Fail(reason) => Err(AppError::Platform(reason)),
            SaveResponse::Save => {
                let bytes = std::fs::read(temp).map_err(|error| {
                    AppError::Platform(format!("não leu o temporário: {error}"))
                })?;
                lock(&self.state).saved_backups.push(SavedBackup {
                    name: suggested_name.to_string(),
                    bytes,
                });
                Ok(true)
            }
        }
    }

    fn open_backup_file(&self, dest: &Path) -> AppResult<bool> {
        let response = {
            let mut state = lock(&self.state);
            state.open_calls += 1;
            state.open_response.clone()
        };
        match response {
            OpenResponse::Cancel => Ok(false),
            OpenResponse::Fail(reason) => Err(AppError::Platform(reason)),
            OpenResponse::Pick(source) => {
                std::fs::copy(&source, dest).map_err(|error| {
                    AppError::Platform(format!("não copiou o arquivo: {error}"))
                })?;
                Ok(true)
            }
        }
    }

    fn notifications_allowed(&self) -> bool {
        !lock(&self.state).notifications_blocked
    }

    fn request_notification_permission(&self) {
        lock(&self.state).permission_requests += 1;
    }
}
