package app.ritmo

import android.Manifest
import android.app.NativeActivity
import android.content.pm.PackageManager
import android.os.Build
import android.os.Bundle

/**
 * Activity do app: subclasse de [NativeActivity] (PROVISÓRIO; a decisão D9 aceita a pura ou a
 * subclasse). A biblioteca `libritmo.so` é carregada pelo meta-data `android.app.lib_name` do
 * manifest e a UI é toda do Slint. O botão voltar chega ao Slint como `Key.Back`; quando a
 * pilha de navegação está na raiz o Rust devolve "não tratei" e a Activity encerra.
 */
class MainActivity : NativeActivity() {

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        Notifications.ensureChannel(this)
        // PROVISÓRIO: pede ao abrir o app. A sugestão dos docs é pedir ao ligar o primeiro
        // lembrete (docs/arquitetura/android.md). Quando isso for decidido, tirar esta chamada
        // e deixar o Rust chamar requestNotificationPermission() por JNI.
        requestNotificationPermission()
    }

    /**
     * Pede POST_NOTIFICATIONS no Android 13+ (nas versões anteriores a permissão não existe).
     * Se o usuário negar, o app continua funcionando e as notificações não aparecem;
     * [Notifications.areEnabled] diz isso à tela de Configurações.
     */
    fun requestNotificationPermission() {
        if (Build.VERSION.SDK_INT < Build.VERSION_CODES.TIRAMISU) return
        if (checkSelfPermission(Manifest.permission.POST_NOTIFICATIONS) ==
            PackageManager.PERMISSION_GRANTED
        ) {
            return
        }
        requestPermissions(arrayOf(Manifest.permission.POST_NOTIFICATIONS), REQUEST_POST_NOTIFICATIONS)
    }

    private companion object {
        const val REQUEST_POST_NOTIFICATIONS = 1001
    }
}
