//! Exportar backup com o seletor de arquivos fora da thread da UI (o caminho do Android): o
//! seletor roda numa thread própria, a resposta volta por `slint::invoke_from_event_loop` e a tela
//! mostra o resultado. Também: um segundo toque com o seletor aberto não deixa temporário órfão, e
//! um pânico no seletor vira erro e libera o próximo toque.
//!
//! Um único `#[test]`: o backend de teste do Slint (com fila de eventos) só inicializa uma vez
//! por processo.

use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};

use ritmo_app::ports::{BackupPicker, Platform};
use ritmo_app::{App, AppResult, FixedClock, MemoryStore};
use ritmo_domain::reminders::ScheduledAlarm;
use ritmo_ui::{ConfiguracoesNoticeKind, ConfiguracoesState, Ui};
use slint::ComponentHandle;

/// O que o seletor de teste faz quando o teste manda.
enum Answer {
    Saved,
    Panic,
}

/// Seletor que espera o teste responder, como o do Android espera o usuário.
struct WaitingPicker(Arc<Mutex<Receiver<Answer>>>);

impl BackupPicker for WaitingPicker {
    fn save_backup_file(&self, temp: &Path, _suggested_name: &str) -> AppResult<bool> {
        assert!(
            temp.exists(),
            "o temporário existe enquanto o seletor está aberto"
        );
        let answer = self
            .0
            .lock()
            .expect("trava")
            .recv()
            .expect("o teste responde");
        match answer {
            Answer::Saved => Ok(true),
            Answer::Panic => panic!("seletor de teste quebrou"),
        }
    }

    fn open_backup_file(&self, _dest: &Path) -> AppResult<bool> {
        Ok(false)
    }
}

/// Plataforma cujo seletor bloqueia e por isso roda fora da thread da UI.
struct ThreadedPlatform {
    scratch: PathBuf,
    answers: Arc<Mutex<Receiver<Answer>>>,
}

impl Platform for ThreadedPlatform {
    fn schedule_alarms(&self, _alarms: &[ScheduledAlarm]) -> AppResult<()> {
        Ok(())
    }

    fn cancel_alarms(&self) -> AppResult<()> {
        Ok(())
    }

    fn system_theme_is_dark(&self) -> bool {
        false
    }

    fn vibrate(&self) {}

    fn scratch_dir(&self) -> PathBuf {
        self.scratch.clone()
    }

    fn background_picker(&self) -> Option<Box<dyn BackupPicker + Send>> {
        Some(Box::new(WaitingPicker(Arc::clone(&self.answers))))
    }
}

struct Scratch(PathBuf);

impl Scratch {
    fn new() -> Self {
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        let dir = std::env::temp_dir().join(format!(
            "ritmo-test-picker-{}-{}",
            std::process::id(),
            COUNTER.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir_all(&dir).expect("cria a pasta");
        Scratch(dir)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn files(dir: &Path) -> usize {
    std::fs::read_dir(dir).map_or(0, Iterator::count)
}

/// Roda a fila de eventos até a pasta de temporários esvaziar (o `finish_export` da volta do
/// seletor apaga o temporário) ou desistir.
fn pump_until_empty(dir: PathBuf) {
    fn poll(dir: PathBuf, tries: u32) {
        let posted = slint::invoke_from_event_loop(move || {
            if files(&dir) == 0 || tries == 0 {
                let _ = slint::quit_event_loop();
            } else {
                std::thread::sleep(std::time::Duration::from_millis(5));
                poll(dir, tries - 1);
            }
        });
        posted.expect("a fila de eventos aceita");
    }
    poll(dir, 2_000);
    slint::run_event_loop().expect("roda a fila");
}

#[test]
fn export_runs_the_picker_off_the_ui_thread_and_comes_back() {
    i_slint_backend_testing::init_integration_test_with_mock_time();

    let scratch = Scratch::new();
    let (answer, answers): (Sender<Answer>, Receiver<Answer>) = channel();
    let platform = ThreadedPlatform {
        scratch: scratch.0.clone(),
        answers: Arc::new(Mutex::new(answers)),
    };
    let now = chrono::NaiveDate::from_ymd_opt(2026, 11, 30)
        .and_then(|d| d.and_hms_opt(10, 0, 0))
        .expect("data válida");
    let app = App::new(
        Box::new(MemoryStore::new()),
        Box::new(FixedClock::new(now)),
        Box::new(platform),
    );
    let ui = Ui::new(Rc::new(app)).expect("janela");
    let state = ui.window().global::<ConfiguracoesState>();

    // Exportar: a cópia vai para o temporário e o seletor abre em outra thread.
    state.invoke_export_backup();
    assert_eq!(files(&scratch.0), 1, "a cópia espera o seletor");
    assert_eq!(state.get_result_text(), "", "nada a mostrar ainda");

    // Segundo toque com o seletor aberto: ignorado, sem outra cópia órfã.
    state.invoke_export_backup();
    assert_eq!(files(&scratch.0), 1);

    // O usuário salva: a resposta volta à thread da UI e a tela mostra o resultado.
    answer.send(Answer::Saved).expect("responde");
    pump_until_empty(scratch.0.clone());
    assert_eq!(files(&scratch.0), 0, "o temporário foi apagado");
    assert_eq!(state.get_result_text(), "Backup exportado.");
    assert_eq!(state.get_result_kind(), ConfiguracoesNoticeKind::Success);

    // Pânico no seletor: vira erro, a tela avisa e o próximo toque funciona.
    state.invoke_export_backup();
    assert_eq!(files(&scratch.0), 1);
    answer.send(Answer::Panic).expect("responde");
    pump_until_empty(scratch.0.clone());
    assert_eq!(
        state.get_result_text(),
        "Não foi possível exportar o backup."
    );
    assert_eq!(state.get_result_kind(), ConfiguracoesNoticeKind::Error);

    state.invoke_export_backup();
    assert_eq!(files(&scratch.0), 1, "o seletor anterior foi liberado");
    answer.send(Answer::Saved).expect("responde");
    pump_until_empty(scratch.0.clone());
    assert_eq!(state.get_result_text(), "Backup exportado.");
}
