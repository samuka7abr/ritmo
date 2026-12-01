package app.ritmo

import android.app.Activity
import android.content.Context
import android.content.Intent
import android.net.Uri
import java.io.File
import java.io.IOException
import java.util.concurrent.CountDownLatch

/**
 * Seletor de arquivos do sistema (Storage Access Framework) para "Exportar backup" e "Importar
 * backup". O app não pede permissão de armazenamento: o usuário escolhe o arquivo e o sistema entrega
 * um `content://` com acesso só àquele arquivo.
 *
 * PROVISÓRIO: a chamada **bloqueia** a thread que a fez até o usuário escolher ou cancelar. O Rust
 * chama `RitmoBridge.saveBackupFile`/`openBackupFile` de forma síncrona (`Platform::save_backup_file`,
 * `open_backup_file`) e o resultado volta pela `MainActivity.onActivityResult`, na thread principal.
 *
 * **Não chame da thread da UI do Rust** (a do `android_main`): o `android-activity` faz a thread Java
 * principal esperar, em `onPause`/`onStop`, a thread do app confirmar o novo estado; se essa thread
 * estiver parada aqui, a principal nunca entrega o resultado. Impasse. Por isso o Rust chama o seletor
 * numa thread própria (`Platform::background_picker`, `ritmo-seletor`) e devolve a resposta à UI por
 * `slint::invoke_from_event_loop`; se algo ainda o chamar na thread da UI, `AndroidPlatform` recusa
 * (`BLOCKING_PICKER_ON_UI_THREAD`). Ver android.md, "O seletor roda fora da thread da UI".
 */
object Picker {
    private const val REQUEST_SAVE = 0x5201
    private const val REQUEST_OPEN = 0x5202
    private const val MIME_ANY = "*/*"

    // O nome sugerido vira o nome do arquivo como está; um tipo MIME de banco faria o sistema
    // acrescentar uma extensão (`.sqlite3`).
    private const val MIME_BINARY = "application/octet-stream"

    private class Pending(val request: Int) {
        val latch = CountDownLatch(1)

        @Volatile
        var uri: Uri? = null

        @Volatile
        var failure: Throwable? = null
    }

    private val lock = Any()
    private var pending: Pending? = null

    /**
     * Grava `source` no destino que o usuário escolher, com `suggestedName` como nome sugerido.
     * `true` = salvo; `false` = o usuário cancelou. Falha de gravação lança `IOException`.
     */
    fun save(context: Context, source: File, suggestedName: String): Boolean {
        val intent = Intent(Intent.ACTION_CREATE_DOCUMENT)
            .addCategory(Intent.CATEGORY_OPENABLE)
            .setType(MIME_BINARY)
            .putExtra(Intent.EXTRA_TITLE, suggestedName)
        val uri = pick(intent, REQUEST_SAVE) ?: return false
        // "wt": abre para escrita e trunca (só "w" não garante o truncamento em todos os provedores).
        val output = context.contentResolver.openOutputStream(uri, "wt")
            ?: throw IOException("o seletor não abriu o destino para escrita")
        output.use { out -> source.inputStream().use { it.copyTo(out) } }
        return true
    }

    /**
     * Copia o arquivo que o usuário escolher para `dest`. `true` = copiado; `false` = o usuário
     * cancelou. Falha de leitura lança `IOException`.
     */
    fun open(context: Context, dest: File): Boolean {
        val intent = Intent(Intent.ACTION_OPEN_DOCUMENT)
            .addCategory(Intent.CATEGORY_OPENABLE)
            .setType(MIME_ANY)
        val uri = pick(intent, REQUEST_OPEN) ?: return false
        val input = context.contentResolver.openInputStream(uri)
            ?: throw IOException("o seletor não abriu o arquivo para leitura")
        input.use { source -> dest.outputStream().use { source.copyTo(it) } }
        return true
    }

    /** Abre o seletor na Activity e espera a resposta. `null` = o usuário cancelou. */
    private fun pick(intent: Intent, request: Int): Uri? {
        val activity = MainActivity.current()
            ?: throw IllegalStateException("o app não está aberto para mostrar o seletor")
        val wait = Pending(request)
        synchronized(lock) {
            check(pending == null) { "já há um seletor de arquivos aberto" }
            pending = wait
        }
        try {
            activity.runOnUiThread {
                try {
                    @Suppress("DEPRECATION") // NativeActivity não tem a API de resultado moderna.
                    activity.startActivityForResult(intent, request)
                } catch (error: Throwable) {
                    wait.failure = error
                    wait.latch.countDown()
                }
            }
            wait.latch.await()
        } finally {
            synchronized(lock) { if (pending === wait) pending = null }
        }
        wait.failure?.let { throw it }
        return wait.uri
    }

    /** Chamado pela `MainActivity.onActivityResult`. */
    fun onResult(requestCode: Int, resultCode: Int, data: Intent?) {
        val wait = synchronized(lock) { pending?.takeIf { it.request == requestCode } } ?: return
        wait.uri = if (resultCode == Activity.RESULT_OK) data?.data else null
        wait.latch.countDown()
    }

    /** A Activity vai embora: solta quem espera, como se o usuário tivesse cancelado. */
    fun cancelPending() {
        synchronized(lock) { pending }?.latch?.countDown()
    }
}
