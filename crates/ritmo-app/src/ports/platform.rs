//! Porta de plataforma: alarmes, tema do sistema e vibração. A ponte Android
//! implementa; fora do Android vale a `NullPlatform`.

use std::sync::{Arc, Mutex};

use ritmo_domain::reminders::ScheduledAlarm;

use crate::error::AppResult;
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
}

#[derive(Debug, Default)]
struct NullState {
    alarms: Vec<ScheduledAlarm>,
    schedule_calls: usize,
    cancel_calls: usize,
    vibrations: usize,
    dark: bool,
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
}
