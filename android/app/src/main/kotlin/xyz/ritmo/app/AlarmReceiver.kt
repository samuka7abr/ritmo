package xyz.ritmo.app

import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent

/**
 * Disparo de um alarme do `AlarmManager`: exibe a notificação e reagenda.
 *
 * Decisão pendente "como o receptor decide", resolvida (PROVISÓRIO): o Rust só agenda o que deve
 * aparecer, então o receptor só exibe. O texto e a ação "Concluir" vêm do Rust por JNI
 * (`RitmoNative.describeAlarm`) e, ao fim de cada disparo, o Rust reagenda (`RitmoNative.reschedule`):
 * a janela é de 24 horas e anda a cada disparo. O alarme de rolagem (`Wire.KIND_ROLL`) não exibe
 * nada, só reagenda.
 */
class AlarmReceiver : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        val app = context.applicationContext
        val kind = intent.getIntExtra(Wire.EXTRA_KIND, -1)
        val habitId = intent.getLongExtra(Wire.EXTRA_HABIT_ID, Wire.NO_HABIT)
        runAsync("alarm") {
            val db = databasePath(app)
            if (kind != Wire.KIND_ROLL) {
                display(app, db, kind, habitId)
            }
            // Também quando a exibição falha: o próximo alarme precisa continuar na agenda.
            RitmoNative.reschedule(app, db)
        }
    }

    private fun display(context: Context, db: String, kind: Int, habitId: Long) {
        val text = RitmoNative.describeAlarm(context, db, kind, habitId) ?: return
        val content = Wire.parseContent(text) ?: return
        Notifications.show(context, kind, habitId, content)
    }
}
