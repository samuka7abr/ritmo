package xyz.ritmo.app

import android.content.BroadcastReceiver
import android.content.Context
import android.util.Log
import java.io.File

internal const val TAG = "ritmo"

/** Caminho do banco: o mesmo que o Rust abre em `android_main` (`internal_data_path/ritmo.sqlite`). */
internal fun databasePath(context: Context): String =
    File(context.filesDir, "ritmo.sqlite").absolutePath

/**
 * Roda `work` numa thread própria, sem segurar a thread principal: o trabalho abre o banco por JNI.
 * `goAsync` mantém o processo vivo até `finish`, que vem no `finally` para o receptor nunca ficar
 * pendurado (o sistema o encerra depois de cerca de 10 segundos).
 */
internal fun BroadcastReceiver.runAsync(name: String, work: () -> Unit) {
    val pending = goAsync()
    Thread({
        try {
            work()
        } catch (error: Throwable) {
            Log.e(TAG, "$name falhou", error)
        } finally {
            pending.finish()
        }
    }, "ritmo-$name").start()
}
