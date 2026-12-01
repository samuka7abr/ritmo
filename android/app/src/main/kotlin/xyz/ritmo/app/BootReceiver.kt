package xyz.ritmo.app

import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent

/**
 * Reagenda os alarmes quando o sistema os perde ou o horário local muda: reinício do aparelho
 * (`BOOT_COMPLETED`), ajuste de hora (`TIME_SET`), mudança de fuso (`TIMEZONE_CHANGED`) e
 * atualização do app (`MY_PACKAGE_REPLACED`, PROVISÓRIO: o sistema pode descartar os alarmes ao
 * atualizar). Age só sobre essas ações.
 */
class BootReceiver : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        when (intent.action) {
            Intent.ACTION_BOOT_COMPLETED,
            Intent.ACTION_TIME_CHANGED,
            Intent.ACTION_TIMEZONE_CHANGED,
            Intent.ACTION_MY_PACKAGE_REPLACED,
            -> {
                val app = context.applicationContext
                runAsync("boot") { RitmoNative.reschedule(app, databasePath(app)) }
            }
            else -> Unit
        }
    }
}
