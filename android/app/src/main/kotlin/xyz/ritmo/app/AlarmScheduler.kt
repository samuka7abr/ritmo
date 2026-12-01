package xyz.ritmo.app

import android.app.AlarmManager
import android.app.PendingIntent
import android.content.Context
import android.content.Intent
import android.net.Uri

/**
 * Agenda no `AlarmManager` a lista que o Rust entrega (`Platform::schedule_alarms`) e cancela a
 * anterior: a lista é sempre completa, então cada agendamento **substitui** o conjunto.
 *
 * PROVISÓRIO: alarmes **inexatos** (`setAndAllowWhileIdle`). Não pedem permissão extra, mas o
 * sistema pode atrasar o disparo (em Doze, por minutos). Alarme exato exige `SCHEDULE_EXACT_ALARM`
 * ou `USE_EXACT_ALARM` no Android 12+; decidir com o usuário.
 *
 * O domínio agenda só as próximas 24 horas. Dois mecanismos mantêm a janela andando:
 * cada disparo termina chamando o Rust para reagendar (`AlarmReceiver`), e um alarme de rolagem
 * (`Wire.KIND_ROLL`) cobre a janela vazia (hábito semanal, por exemplo, em que nenhum alarme
 * dispararia por dias). A rolagem sai **uma hora antes** de a janela acabar, e não depois do último
 * alarme: assim a próxima janela de 24 horas sempre começa antes de a anterior terminar, sem buraco.
 */
object AlarmScheduler {
    private const val PREFS = "ritmo_alarms"
    private const val KEY_SCHEDULED = "scheduled"
    private const val ROLL_AFTER_MILLIS = 23L * 60 * 60 * 1000

    /** Substitui os alarmes agendados pelos de `payload` (formato de `Wire.parseAlarms`) e agenda a rolagem. */
    @Synchronized
    fun schedule(context: Context, payload: String) {
        cancelAll(context)
        val now = System.currentTimeMillis()
        val manager = context.getSystemService(AlarmManager::class.java)
        val scheduled = mutableSetOf<String>()
        val roll = Wire.Alarm(Wire.KIND_ROLL, Wire.NO_HABIT, now + ROLL_AFTER_MILLIS)
        for (alarm in Wire.parseAlarms(payload) + roll) {
            if (alarm.epochMillis <= now) continue
            manager.setAndAllowWhileIdle(
                AlarmManager.RTC_WAKEUP,
                alarm.epochMillis,
                pendingIntent(context, alarm),
            )
            scheduled += key(alarm)
        }
        prefs(context).edit().putStringSet(KEY_SCHEDULED, scheduled).apply()
    }

    /** Cancela tudo o que este objeto agendou (inclusive a rolagem). */
    @Synchronized
    fun cancelAll(context: Context) {
        val manager = context.getSystemService(AlarmManager::class.java)
        val previous = prefs(context).getStringSet(KEY_SCHEDULED, emptySet()).orEmpty().toSet()
        for (alarm in Wire.parseAlarms(previous.joinToString("\n"))) {
            manager.cancel(pendingIntent(context, alarm))
        }
        prefs(context).edit().remove(KEY_SCHEDULED).apply()
    }

    private fun prefs(context: Context) = context.getSharedPreferences(PREFS, Context.MODE_PRIVATE)

    // Mesmo formato da agenda: serve para guardar o que foi agendado e reconstruir o `PendingIntent`.
    private fun key(alarm: Wire.Alarm) = "${alarm.kind}\t${alarm.habitId}\t${alarm.epochMillis}"

    /**
     * Cada alarme é um `PendingIntent` distinto porque o `Intent` leva uma `data` única; os extras
     * não entram na comparação do sistema, então a `data` é que o identifica (e permite cancelá-lo).
     */
    private fun pendingIntent(context: Context, alarm: Wire.Alarm): PendingIntent {
        val intent = Intent(context, AlarmReceiver::class.java)
            .setData(Uri.parse("ritmo://alarm/${alarm.kind}/${alarm.habitId}/${alarm.epochMillis}"))
            .putExtra(Wire.EXTRA_KIND, alarm.kind)
            .putExtra(Wire.EXTRA_HABIT_ID, alarm.habitId)
        return PendingIntent.getBroadcast(
            context,
            0,
            intent,
            PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT,
        )
    }
}
