//! Pontos de entrada JNI chamados pelos receptores Kotlin (`xyz.ritmo.app.RitmoNative`, em
//! android/app/src/main/kotlin/xyz/ritmo/app/RitmoNative.kt). A biblioteca é a deste crate
//! (`libritmo.so`): o Kotlin a carrega com `System.loadLibrary("ritmo")`.
//!
//! Compilado só no Android, ou no host com a feature `host-check` (checagem de tipos, sem NDK).
//! **Nunca foi executado em aparelho.**
//!
//! Os símbolos ficam neste crate (e não em `ritmo-android`) porque precisam abrir o banco, e a ponte
//! Android não conhece SQLite. A lógica está em [`crate::background`], testada no desktop; aqui só
//! converte argumentos e erros. Nenhum erro nem pânico atravessa a fronteira JNI: o pânico é
//! capturado e a função devolve "falhou" (`false` ou `null`), com o motivo no logcat.
//!
//! Os nomes seguem a regra do JNI, `Java_<pacote>_<classe>_<método>`, e todos os métodos Kotlin são
//! `@JvmStatic external` em `object RitmoNative`. O segundo argumento é a classe (estático) ou o
//! objeto; vale `JObject` nos dois casos, porque ambos são um `jobject`.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::Path;
use std::ptr;

use jni::JNIEnv;
use jni::objects::{JObject, JString};
use jni::sys::{jboolean, jint, jlong, jstring};
use ritmo_android::android::{AndroidPlatform, log_warning};
use ritmo_android::wire;
use ritmo_domain::ids::HabitId;

use crate::background;

fn path_arg(env: &mut JNIEnv, value: &JString) -> Result<String, String> {
    env.get_string(value)
        .map(String::from)
        .map_err(|error| error.to_string())
}

/// Roda `body` sem deixar erro ou pânico atravessar o JNI. Em falha devolve `fallback`.
fn guarded<T>(name: &str, fallback: T, body: impl FnOnce() -> Result<T, String>) -> T {
    match catch_unwind(AssertUnwindSafe(body)) {
        Ok(Ok(value)) => value,
        Ok(Err(message)) => {
            log_warning(&format!("{name}: {message}"));
            fallback
        }
        Err(_) => {
            log_warning(&format!("{name}: pânico no Rust"));
            fallback
        }
    }
}

/// `RitmoNative.reschedule(context, dbPath): Boolean`: reagenda os alarmes a partir do banco.
#[allow(non_snake_case)] // O nome do símbolo JNI é fixo: `Java_<pacote>_<classe>_<método>`.
#[unsafe(no_mangle)]
pub extern "system" fn Java_xyz_ritmo_app_RitmoNative_reschedule(
    mut env: JNIEnv<'_>,
    _class: JObject<'_>,
    context: JObject<'_>,
    db_path: JString<'_>,
) -> jboolean {
    let done = guarded("reschedule", false, || {
        let db = path_arg(&mut env, &db_path)?;
        let platform = AndroidPlatform::from_env(&env, &context).map_err(|e| e.to_string())?;
        background::reschedule(Path::new(&db), Box::new(platform))
            .map(|_| true)
            .map_err(|e| e.to_string())
    });
    jboolean::from(done)
}

/// `RitmoNative.completeHabit(context, dbPath, habitId): Boolean`: a ação "Concluir". `true` se o
/// hábito ficou concluído (marcado agora ou já marcado).
#[allow(non_snake_case)] // O nome do símbolo JNI é fixo: `Java_<pacote>_<classe>_<método>`.
#[unsafe(no_mangle)]
pub extern "system" fn Java_xyz_ritmo_app_RitmoNative_completeHabit(
    mut env: JNIEnv<'_>,
    _class: JObject<'_>,
    context: JObject<'_>,
    db_path: JString<'_>,
    habit_id: jlong,
) -> jboolean {
    let done = guarded("completeHabit", false, || {
        let db = path_arg(&mut env, &db_path)?;
        let platform = AndroidPlatform::from_env(&env, &context).map_err(|e| e.to_string())?;
        background::complete_habit(Path::new(&db), HabitId(habit_id), Box::new(platform))
            .map(|_| true)
            .map_err(|e| e.to_string())
    });
    jboolean::from(done)
}

/// `RitmoNative.describeAlarm(context, dbPath, kind, habitId): String?`: o conteúdo da
/// notificação (`wire::encode_content`), ou `null` se não há o que exibir.
#[allow(non_snake_case)] // O nome do símbolo JNI é fixo: `Java_<pacote>_<classe>_<método>`.
#[unsafe(no_mangle)]
pub extern "system" fn Java_xyz_ritmo_app_RitmoNative_describeAlarm(
    mut env: JNIEnv<'_>,
    _class: JObject<'_>,
    _context: JObject<'_>,
    db_path: JString<'_>,
    kind: jint,
    habit_id: jlong,
) -> jstring {
    let text = guarded("describeAlarm", None, || {
        let db = path_arg(&mut env, &db_path)?;
        let kind = wire::kind_from_code(kind).ok_or("tipo de alarme desconhecido")?;
        let habit = (habit_id != wire::NO_HABIT).then_some(HabitId(habit_id));
        let content =
            background::describe_alarm(Path::new(&db), kind, habit).map_err(|e| e.to_string())?;
        Ok(content.map(|content| wire::encode_content(&content)))
    });
    match text {
        Some(text) => env
            .new_string(text)
            .map(JString::into_raw)
            .unwrap_or(ptr::null_mut()),
        None => ptr::null_mut(),
    }
}
