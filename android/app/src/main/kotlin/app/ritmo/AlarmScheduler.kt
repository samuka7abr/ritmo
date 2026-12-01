package app.ritmo

import android.app.AlarmManager
import android.app.PendingIntent
import android.content.Context
import android.content.Intent
import android.os.Build

/**
 * Agenda e cancela alarmes no `AlarmManager`. O Rust decide O QUE agendar a partir do domínio
 * (docs/dominio/lembretes.md); esta classe só agenda.
 *
 * Contrato JNI (chamado do Rust, crate `ritmo-android`, métodos estáticos de `app/ritmo/AlarmScheduler`):
 *
 * | Método                                         | Assinatura JNI                                                |
 * |------------------------------------------------|---------------------------------------------------------------|
 * | `schedule(context, id, triggerAtMillis, title, body)` | `(Landroid/content/Context;IJLjava/lang/String;Ljava/lang/String;)V` |
 * | `cancel(context, id)`                          | `(Landroid/content/Context;I)V`                               |
 * | `cancelAll(context)`                           | `(Landroid/content/Context;)V`                                |
 * | `canScheduleExact(context)`                    | `(Landroid/content/Context;)Z`                                |
 *
 * - `context`: o `Context` que o Rust já tem (`ndk_context::android_context().context()`).
 * - `id`: `jint`. Identifica o alarme e a notificação. O Rust deve dar um id estável e único
 *   por disparo; agendar de novo com o mesmo id substitui o alarme anterior.
 * - `triggerAtMillis`: `jlong`, instante em milissegundos desde a época Unix (UTC). O Rust converte
 *   a data e a hora locais do aparelho (`chrono::Local`) para esse instante.
 * - `title`, `body`: texto já formatado pelo Rust. O título do lembrete de hábito é o nome do hábito.
 *
 * Atenção ao chamar do Rust: numa thread nativa (como `android_main`) o `FindClass` usa o class
 * loader do sistema e não acha classes do app. Carregue a classe pelo `ClassLoader` da Activity
 * (`context.getClassLoader().loadClass("app.ritmo.AlarmScheduler")`) e guarde a referência global.
 *
 * Os alarmes são de um disparo só. Lembrete por intervalo e lembretes diários precisam que o
 * próximo disparo seja agendado de novo (pelo Rust) depois de cada exibição.
 */
object AlarmScheduler {
    internal const val ACTION_ALARM = "app.ritmo.action.ALARM"
    internal const val EXTRA_ID = "app.ritmo.extra.ID"
    internal const val EXTRA_TITLE = "app.ritmo.extra.TITLE"
    internal const val EXTRA_BODY = "app.ritmo.extra.BODY"

    // O AlarmManager não tem "cancelar todos do app". Guardamos só os ids agendados (nada de
    // regra de negócio nem de dados do banco) para o cancelAll() poder cancelá-los.
    private const val PREFS = "ritmo_alarms"
    private const val KEY_IDS = "ids"
    private val lock = Any()

    @JvmStatic
    fun schedule(context: Context, id: Int, triggerAtMillis: Long, title: String, body: String) {
        val alarmManager = context.getSystemService(AlarmManager::class.java)
        val pending = pendingIntent(context, id, title, body, PendingIntent.FLAG_UPDATE_CURRENT)
            ?: return

        // PROVISÓRIO: exato quando o usuário permite; senão inexato (pode atrasar minutos em
        // Doze). Ver docs/arquitetura/android.md.
        var scheduled = false
        if (canScheduleExact(context)) {
            try {
                alarmManager.setExactAndAllowWhileIdle(AlarmManager.RTC_WAKEUP, triggerAtMillis, pending)
                scheduled = true
            } catch (e: SecurityException) {
                // Permissão revogada entre a checagem e a chamada. Cai para o inexato.
            }
        }
        if (!scheduled) {
            alarmManager.setAndAllowWhileIdle(AlarmManager.RTC_WAKEUP, triggerAtMillis, pending)
        }
        track(context, id)
    }

    @JvmStatic
    fun cancel(context: Context, id: Int) {
        val alarmManager = context.getSystemService(AlarmManager::class.java)
        // FLAG_NO_CREATE: só devolve algo se o alarme existe.
        pendingIntent(context, id, null, null, PendingIntent.FLAG_NO_CREATE)?.let {
            alarmManager.cancel(it)
            it.cancel()
        }
        untrack(context, id)
    }

    @JvmStatic
    fun cancelAll(context: Context) {
        val ids = synchronized(lock) { trackedIds(context).toList() }
        for (id in ids) {
            cancel(context, id.toInt())
        }
    }

    /**
     * `true` se o app pode agendar alarme exato. Antes do Android 12 não exige permissão.
     * No Android 12+ depende de SCHEDULE_EXACT_ALARM, que o usuário concede em
     * Configurações do sistema > Alarmes e lembretes.
     */
    @JvmStatic
    fun canScheduleExact(context: Context): Boolean {
        if (Build.VERSION.SDK_INT < Build.VERSION_CODES.S) return true
        return context.getSystemService(AlarmManager::class.java).canScheduleExactAlarms()
    }

    /**
     * O `PendingIntent` é identificado pelo `id` (código de requisição) e pelo componente e ação
     * da `Intent`; os extras não entram na comparação. Por isso `cancel` acha o alarme sem
     * precisar de título nem texto.
     */
    private fun pendingIntent(
        context: Context,
        id: Int,
        title: String?,
        body: String?,
        flag: Int,
    ): PendingIntent? {
        val intent = Intent(context, AlarmReceiver::class.java).apply {
            action = ACTION_ALARM
            if (title != null) {
                putExtra(EXTRA_ID, id)
                putExtra(EXTRA_TITLE, title)
                putExtra(EXTRA_BODY, body ?: "")
            }
        }
        return PendingIntent.getBroadcast(context, id, intent, flag or PendingIntent.FLAG_IMMUTABLE)
    }

    private fun prefs(context: Context) =
        context.applicationContext.getSharedPreferences(PREFS, Context.MODE_PRIVATE)

    private fun trackedIds(context: Context): Set<String> =
        prefs(context).getStringSet(KEY_IDS, emptySet()) ?: emptySet()

    private fun track(context: Context, id: Int) = synchronized(lock) {
        // O conjunto devolvido pelo SharedPreferences não pode ser alterado: copiar antes.
        val ids = HashSet(trackedIds(context))
        ids.add(id.toString())
        prefs(context).edit().putStringSet(KEY_IDS, ids).commit()
    }

    private fun untrack(context: Context, id: Int) = synchronized(lock) {
        val ids = HashSet(trackedIds(context))
        ids.remove(id.toString())
        prefs(context).edit().putStringSet(KEY_IDS, ids).commit()
    }
}
