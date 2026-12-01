//! `AndroidPlatform`: implementa a porta `Platform` chamando, por JNI, os métodos estáticos de
//! `app.ritmo.RitmoBridge` (android/app/src/main/kotlin/app/ritmo/RitmoBridge.kt).
//!
//! Compilado só no alvo Android (ou, para checagem de tipos sem NDK, com a feature `host-check`).
//! **Nunca foi executado em aparelho**: ver docs/arquitetura/android.md, "O que não foi verificado".
//!
//! Duas formas de obter a plataforma:
//!
//! - [`AndroidPlatform::from_ndk_context`]: no processo da UI. O `android-activity` guarda a
//!   `JavaVM` e o contexto da aplicação em `ndk_context` antes de chamar `android_main`.
//! - [`AndroidPlatform::from_env`]: nas chamadas JNI dos receptores (alarme, boot, "Concluir"). O
//!   processo pode ter sido criado só para o receptor e não ter `ndk_context`, então a `JavaVM` e o
//!   contexto vêm dos argumentos da chamada.
//!
//! Toda chamada ao Kotlin passa por [`AndroidPlatform::with_bridge`], que prende a thread à JVM, abre
//! um quadro de referências locais (a thread da UI nunca volta ao Java e acumularia referências),
//! acha a classe pelo `ClassLoader` do contexto (o `FindClass` de uma thread nativa só enxerga as
//! classes do sistema) e transforma exceção Java em `AppError::Platform`.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::thread::{self, ThreadId};

use jni::errors::Error as JniError;
use jni::objects::{GlobalRef, JClass, JObject, JString, JValue};
use jni::{JNIEnv, JavaVM};
use ritmo_app::ports::BackupPicker;
use ritmo_app::{AppError, AppResult, Platform};
use ritmo_domain::reminders::ScheduledAlarm;

use crate::wire;

const BRIDGE_CLASS: &str = "app.ritmo.RitmoBridge";

const CONTEXT: &str = "Landroid/content/Context;";
const STRING: &str = "Ljava/lang/String;";

/// O seletor de arquivos do Android bloqueia a thread que o chama até o usuário escolher. Na
/// thread da UI isso trava o app: o `android-activity` faz a thread Java principal esperar a
/// thread do app confirmar `onPause`/`onStop` (`set_activity_state`, em android-activity 0.6.1,
/// `native_activity/glue.rs`), e a thread do app está parada esperando o resultado do seletor,
/// que só chega pela thread Java principal. Impasse. Por isso a UI pede `background_picker` e
/// roda o seletor numa thread própria; se algo ainda chamar o seletor na thread da UI, ele
/// responde com erro em vez de travar. Ver android.md.
const BLOCKING_PICKER_ON_UI_THREAD: bool = false;

/// Erro de uma chamada ao Kotlin, já com o texto da exceção Java quando houve uma.
struct BridgeError(String);

impl From<JniError> for BridgeError {
    fn from(error: JniError) -> Self {
        BridgeError(error.to_string())
    }
}

pub struct AndroidPlatform {
    vm: JavaVM,
    /// Contexto da aplicação (referência global).
    context: GlobalRef,
    /// A thread da UI, quando esta plataforma nasceu nela (ver `BLOCKING_PICKER_ON_UI_THREAD`).
    ui_thread: Option<ThreadId>,
    scratch: OnceLock<PathBuf>,
}

impl AndroidPlatform {
    fn new(vm: JavaVM, context: GlobalRef, ui_thread: Option<ThreadId>) -> Self {
        AndroidPlatform {
            vm,
            context,
            ui_thread,
            scratch: OnceLock::new(),
        }
    }

    /// Para o processo da UI: chame na thread da UI (a que roda `android_main`), depois de o
    /// `android-activity` iniciar. `None` se o `ndk_context` ainda não existe.
    pub fn from_ndk_context() -> Option<Self> {
        // `android_context` entra em pânico se o contexto não foi inicializado.
        let ctx = std::panic::catch_unwind(ndk_context::android_context).ok()?;
        if ctx.vm().is_null() || ctx.context().is_null() {
            return None;
        }
        // SAFETY: `vm` e `context` são os ponteiros que o android-activity guardou: a `JavaVM` do
        // processo e uma referência global à `Application`, ambas válidas enquanto o app vive.
        let vm = unsafe { JavaVM::from_raw(ctx.vm().cast()) }.ok()?;
        let context = {
            let env = vm.attach_current_thread().ok()?;
            // SAFETY: referência global alheia; `JObject` não a apaga ao sair do escopo.
            let application = unsafe { JObject::from_raw(ctx.context().cast()) };
            env.new_global_ref(&application).ok()?
        };
        Some(Self::new(vm, context, Some(thread::current().id())))
    }

    /// Para as chamadas JNI dos receptores: `env` e `context` são os argumentos da chamada.
    pub fn from_env(env: &JNIEnv, context: &JObject) -> Result<Self, JniError> {
        let vm = env.get_java_vm()?;
        let context = env.new_global_ref(context)?;
        Ok(Self::new(vm, context, None))
    }

    /// Roda `body` com o ambiente JNI, a classe `RitmoBridge` e o contexto. `name` só identifica a
    /// chamada no erro e no log.
    fn with_bridge<T>(
        &self,
        name: &str,
        body: impl FnOnce(&mut JNIEnv, &JClass, &JObject) -> Result<T, JniError>,
    ) -> AppResult<T> {
        let context = self.context.as_obj();
        let outcome = self
            .vm
            .attach_current_thread()
            .map_err(|error| BridgeError(error.to_string()))
            .and_then(|mut env| {
                env.with_local_frame(32, |env| -> Result<T, BridgeError> {
                    let class = load_bridge_class(env, context)
                        .map_err(|error| BridgeError(describe(env, error)))?;
                    body(env, &class, context).map_err(|error| BridgeError(describe(env, error)))
                })
            });
        outcome.map_err(|BridgeError(message)| {
            let message = format!("{name}: {message}");
            log_warning(&message);
            AppError::Platform(message)
        })
    }

    fn call_void(&self, name: &'static str, signature: &str) -> AppResult<()> {
        self.with_bridge(name, |env, class, context| {
            env.call_static_method(class, name, signature, &[JValue::Object(context)])?
                .v()
        })
    }

    fn call_bool(&self, name: &'static str) -> AppResult<bool> {
        let signature = format!("({CONTEXT})Z");
        self.with_bridge(name, |env, class, context| {
            env.call_static_method(class, name, &signature, &[JValue::Object(context)])?
                .z()
        })
    }

    fn refuse_blocking_picker_on_ui_thread(&self) -> AppResult<()> {
        if !BLOCKING_PICKER_ON_UI_THREAD && self.ui_thread == Some(thread::current().id()) {
            let message = "o seletor de arquivos não roda na thread da UI (use background_picker)";
            log_warning(message);
            return Err(AppError::Platform(message.to_string()));
        }
        Ok(())
    }
}

/// A classe `RitmoBridge`, pelo `ClassLoader` do contexto da aplicação.
fn load_bridge_class<'local>(
    env: &mut JNIEnv<'local>,
    context: &JObject,
) -> Result<JClass<'local>, JniError> {
    let loader = env
        .call_method(context, "getClassLoader", "()Ljava/lang/ClassLoader;", &[])?
        .l()?;
    let name = env.new_string(BRIDGE_CLASS)?;
    let class = env
        .call_method(
            &loader,
            "loadClass",
            "(Ljava/lang/String;)Ljava/lang/Class;",
            &[JValue::Object(&name)],
        )?
        .l()?;
    Ok(JClass::from(class))
}

/// Texto do erro. Se há uma exceção Java pendente, devolve `toString()` dela e a limpa: com exceção
/// pendente, qualquer outra chamada JNI é proibida.
fn describe(env: &mut JNIEnv, error: JniError) -> String {
    if !matches!(error, JniError::JavaException) {
        return error.to_string();
    }
    let Ok(throwable) = env.exception_occurred() else {
        return error.to_string();
    };
    // Precisa limpar antes de chamar qualquer método.
    let _ = env.exception_clear();
    let text = env
        .call_method(&throwable, "toString", "()Ljava/lang/String;", &[])
        .and_then(|value| value.l())
        .map(JString::from)
        .and_then(|text| env.get_string(&text).map(String::from));
    text.unwrap_or_else(|_| "exceção Java".to_string())
}

fn string_result(env: &mut JNIEnv, value: JObject) -> Result<String, JniError> {
    let text = JString::from(value);
    Ok(String::from(env.get_string(&text)?))
}

impl Platform for AndroidPlatform {
    fn schedule_alarms(&self, alarms: &[ScheduledAlarm]) -> AppResult<()> {
        let payload = wire::encode_alarms(alarms, wire::local_epoch_millis);
        self.with_bridge("scheduleAlarms", |env, class, context| {
            let payload = env.new_string(&payload)?;
            env.call_static_method(
                class,
                "scheduleAlarms",
                format!("({CONTEXT}{STRING})V"),
                &[JValue::Object(context), JValue::Object(&payload)],
            )?
            .v()
        })
    }

    fn cancel_alarms(&self) -> AppResult<()> {
        self.call_void("cancelAlarms", &format!("({CONTEXT})V"))
    }

    fn system_theme_is_dark(&self) -> bool {
        // Sem resposta do Kotlin, o tema claro (o mesmo do desktop).
        self.call_bool("isSystemDark").unwrap_or(false)
    }

    fn vibrate(&self) {
        // Erro já foi para o log; vibrar é só um detalhe e nunca falha o caso de uso.
        let _ = self.call_void("vibrate", &format!("({CONTEXT})V"));
    }

    fn scratch_dir(&self) -> PathBuf {
        if let Some(dir) = self.scratch.get() {
            return dir.clone();
        }
        let asked = self.with_bridge("cacheDir", |env, class, context| {
            let value = env
                .call_static_method(
                    class,
                    "cacheDir",
                    format!("({CONTEXT}){STRING}"),
                    &[JValue::Object(context)],
                )?
                .l()?;
            string_result(env, value)
        });
        match asked {
            Ok(path) => self.scratch.get_or_init(|| PathBuf::from(path)).clone(),
            Err(_) => std::env::temp_dir(),
        }
    }

    fn save_backup_file(&self, temp: &Path, suggested_name: &str) -> AppResult<bool> {
        self.refuse_blocking_picker_on_ui_thread()?;
        let temp = temp.to_string_lossy().into_owned();
        self.with_bridge("saveBackupFile", |env, class, context| {
            let temp = env.new_string(&temp)?;
            let name = env.new_string(suggested_name)?;
            env.call_static_method(
                class,
                "saveBackupFile",
                format!("({CONTEXT}{STRING}{STRING})Z"),
                &[
                    JValue::Object(context),
                    JValue::Object(&temp),
                    JValue::Object(&name),
                ],
            )?
            .z()
        })
    }

    fn open_backup_file(&self, dest: &Path) -> AppResult<bool> {
        self.refuse_blocking_picker_on_ui_thread()?;
        let dest = dest.to_string_lossy().into_owned();
        self.with_bridge("openBackupFile", |env, class, context| {
            let dest = env.new_string(&dest)?;
            env.call_static_method(
                class,
                "openBackupFile",
                format!("({CONTEXT}{STRING})Z"),
                &[JValue::Object(context), JValue::Object(&dest)],
            )?
            .z()
        })
    }

    fn notifications_allowed(&self) -> bool {
        // Sem resposta do Kotlin, não avisa de bloqueio que talvez não exista.
        self.call_bool("notificationsAllowed").unwrap_or(true)
    }

    fn request_notification_permission(&self) {
        let _ = self.call_void("requestNotificationPermission", &format!("({CONTEXT})V"));
    }

    /// O seletor bloqueia quem o chama: a UI o roda numa thread própria e volta à thread da UI
    /// com `slint::invoke_from_event_loop` (ver `BLOCKING_PICKER_ON_UI_THREAD` e android.md).
    fn background_picker(&self) -> Option<Box<dyn BackupPicker + Send>> {
        // SAFETY: o mesmo ponteiro da `JavaVM` do processo, válido enquanto o app vive.
        let vm = unsafe { JavaVM::from_raw(self.vm.get_java_vm_pointer()) }.ok()?;
        // Sem `ui_thread`: esta cópia só existe para rodar fora da thread da UI.
        Some(Box::new(AndroidPlatform::new(
            vm,
            self.context.clone(),
            None,
        )))
    }
}

impl BackupPicker for AndroidPlatform {
    fn save_backup_file(&self, temp: &Path, suggested_name: &str) -> AppResult<bool> {
        Platform::save_backup_file(self, temp, suggested_name)
    }

    fn open_backup_file(&self, dest: &Path) -> AppResult<bool> {
        Platform::open_backup_file(self, dest)
    }
}

/// Escreve um aviso no logcat (tag `ritmo`). Fora do Android (checagem no host) vai para o stderr.
#[cfg(target_os = "android")]
pub fn log_warning(message: &str) {
    use std::ffi::{CString, c_char, c_int};

    #[link(name = "log")]
    unsafe extern "C" {
        fn __android_log_write(priority: c_int, tag: *const c_char, text: *const c_char) -> c_int;
    }
    const ANDROID_LOG_WARN: c_int = 5;
    if let (Ok(tag), Ok(text)) = (
        CString::new("ritmo"),
        CString::new(message.replace('\0', " ")),
    ) {
        // SAFETY: `tag` e `text` são strings C terminadas em NUL e vivem até o fim da chamada.
        unsafe {
            __android_log_write(ANDROID_LOG_WARN, tag.as_ptr(), text.as_ptr());
        }
    }
}

#[cfg(not(target_os = "android"))]
pub fn log_warning(message: &str) {
    eprintln!("ritmo: {message}");
}
