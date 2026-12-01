package app.ritmo

import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent

/**
 * Reagenda os alarmes quando o sistema os perde ou o horário local muda: reinício do aparelho
 * (`BOOT_COMPLETED`), ajuste de hora (`TIME_SET`), mudança de fuso (`TIMEZONE_CHANGED`),
 * atualização do app (`MY_PACKAGE_REPLACED`, PROVISÓRIO: o sistema pode descartar os alarmes ao
 * atualizar) e quando o usuário concede ou revoga o alarme exato. Receptor exportado: age só
 * sobre essas ações. O banco só é aberto pelo Rust (`RitmoNative.reschedule`).
 */
class BootReceiver : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        when (intent.action) {
            Intent.ACTION_BOOT_COMPLETED,
            Intent.ACTION_TIME_CHANGED,
            Intent.ACTION_TIMEZONE_CHANGED,
            Intent.ACTION_MY_PACKAGE_REPLACED,
            ACTION_EXACT_ALARM_PERMISSION_CHANGED,
            -> {
                val app = context.applicationContext
                // O canal sobrevive ao reinício, mas é barato garantir que existe.
                Notifications.ensureChannels(app)
                runAsync("boot") { RitmoNative.reschedule(app, databasePath(app)) }
            }
            else -> Unit
        }
    }

    private companion object {
        // Literal para não depender da constante da API 31 num app com minSdk 26.
        const val ACTION_EXACT_ALARM_PERMISSION_CHANGED =
            "android.app.action.SCHEDULE_EXACT_ALARM_PERMISSION_STATE_CHANGED"
    }
}
