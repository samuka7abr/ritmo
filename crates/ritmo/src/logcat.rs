//! Log do Rust no logcat do Android (tag `ritmo`).
//!
//! No Android o stderr não vai para o logcat: sem isto, erro de inicialização e panic somem e o
//! app só "para". Usa `__android_log_write` da `liblog`, que o sistema já carrega; sem crate novo.

use std::ffi::{CString, c_char, c_int};

const ANDROID_LOG_INFO: c_int = 4;
const ANDROID_LOG_ERROR: c_int = 6;

#[link(name = "log")]
unsafe extern "C" {
    fn __android_log_write(prio: c_int, tag: *const c_char, text: *const c_char) -> c_int;
}

fn write(prio: c_int, message: &str) {
    // `CString` não aceita NUL interno; troca por espaço em vez de perder a mensagem.
    let text = CString::new(message.replace('\0', " ")).unwrap_or_default();
    // SAFETY: tag e texto são strings C válidas e terminadas em NUL durante a chamada.
    unsafe {
        __android_log_write(prio, c"ritmo".as_ptr(), text.as_ptr());
    }
}

/// Mensagem informativa.
pub fn info(message: &str) {
    write(ANDROID_LOG_INFO, message);
}

/// Mensagem de erro.
pub fn error(message: &str) {
    write(ANDROID_LOG_ERROR, message);
}

/// Panic vai para o logcat, com local e backtrace, antes de o processo abortar.
pub fn install_panic_hook() {
    std::panic::set_hook(Box::new(|info| {
        let backtrace = std::backtrace::Backtrace::force_capture();
        error(&format!("panic: {info}\n{backtrace}"));
    }));
}
