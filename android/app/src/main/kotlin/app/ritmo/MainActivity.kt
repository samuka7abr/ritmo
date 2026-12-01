package app.ritmo

import android.app.NativeActivity
import android.content.Intent
import android.os.Bundle
import java.lang.ref.WeakReference

/**
 * A Activity do app: `NativeActivity` (carrega `libritmo.so` e chama `android_main`, do Rust) com o
 * mínimo de Kotlin que o Rust precisa:
 *
 * - guarda a instância atual para a ponte (`RitmoBridge`) abrir o seletor de arquivos e pedir a
 *   permissão de notificações;
 * - recebe o resultado do seletor de arquivos (`onActivityResult`) e o entrega a `Picker`.
 *
 * Nenhuma regra mora aqui.
 */
class MainActivity : NativeActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        // Antes do `super`: é ele que inicia a thread do Rust, que já pode chamar a ponte.
        instance = WeakReference(this)
        super.onCreate(savedInstanceState)
        Notifications.ensureChannels(this)
        // A permissão POST_NOTIFICATIONS não é pedida aqui: o Rust a pede pela ponte
        // (`RitmoBridge.requestNotificationPermission`) quando o usuário liga um aviso.
    }

    override fun onDestroy() {
        if (instance?.get() === this) instance = null
        // Solta quem espera o seletor (o resultado nunca chegaria).
        Picker.cancelPending()
        super.onDestroy()
    }

    @Deprecated("A API de resultado do framework; NativeActivity não oferece a moderna.")
    override fun onActivityResult(requestCode: Int, resultCode: Int, data: Intent?) {
        @Suppress("DEPRECATION")
        super.onActivityResult(requestCode, resultCode, data)
        Picker.onResult(requestCode, resultCode, data)
    }

    companion object {
        @Volatile
        private var instance: WeakReference<MainActivity>? = null

        /** A Activity viva, ou `null` se o app não está aberto. */
        fun current(): MainActivity? = instance?.get()
    }
}
