package app.ritmo

import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent

/**
 * Reagenda os alarmes quando o sistema os descarta: após reiniciar, após atualizar o APK e
 * quando o usuário concede ou revoga o alarme exato.
 */
class BootReceiver : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        // Receptor exportado: só age sobre as ações esperadas.
        when (intent.action) {
            Intent.ACTION_BOOT_COMPLETED,
            Intent.ACTION_MY_PACKAGE_REPLACED,
            ACTION_EXACT_ALARM_PERMISSION_CHANGED -> reschedule(context)
            else -> Unit
        }
    }

    private fun reschedule(context: Context) {
        // O canal sobrevive ao reinício, mas é barato garantir que existe.
        Notifications.ensureChannel(context)

        // TODO(D9): chamar a biblioteca Rust por JNI para recalcular o que deve ficar agendado
        // (lembretes por hábito, resumo do dia, sequência em risco) e, para cada item, chamar
        // AlarmScheduler.schedule(...). Fazer antes AlarmScheduler.cancelAll(context) para
        // não sobrar alarme de hábito que já não existe.
        // Este receptor NUNCA lê o SQLite nem reimplementa a regra do domínio
        // (docs/arquitetura/estrutura-do-projeto.md, regra 5). O banco só é aberto pelo Rust.
        // Usar goAsync() e uma thread, porque abrir o banco pode demorar.
        //
        // Em aberto (docs/arquitetura/android.md, "Datas e virada do dia"): reagendar também
        // quando a hora ou o fuso do aparelho mudar (TIME_SET, TIMEZONE_CHANGED).
    }

    private companion object {
        // Literal para não depender da constante da API 31 num app com minSdk 26.
        const val ACTION_EXACT_ALARM_PERMISSION_CHANGED =
            "android.app.action.SCHEDULE_EXACT_ALARM_PERMISSION_STATE_CHANGED"
    }
}
