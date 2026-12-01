package xyz.ritmo.app

/**
 * Formato de troca com o Rust. Espelha `crates/ritmo-android/src/wire.rs`: mudou lá, mude aqui.
 *
 * - Agenda (`RitmoBridge.scheduleAlarms`): `tipo \t id-do-hábito \t epoch-ms`, uma linha por alarme.
 * - Conteúdo (`RitmoNative.describeAlarm`): `1|0 \t título`; o primeiro campo diz se a notificação
 *   leva a ação "Concluir". O título é tudo depois do primeiro tab.
 */
object Wire {
    const val KIND_HABIT_REMINDER = 0
    const val KIND_DAILY_SUMMARY = 1
    const val KIND_STREAK_RISK = 2

    /** Só existe no Kotlin: o alarme de rolagem, que manda o Rust reagendar (ver `AlarmScheduler`). */
    const val KIND_ROLL = 3

    /** `id-do-hábito` dos alarmes sem hábito. */
    const val NO_HABIT = -1L

    const val EXTRA_KIND = "xyz.ritmo.app.KIND"
    const val EXTRA_HABIT_ID = "xyz.ritmo.app.HABIT_ID"

    data class Alarm(val kind: Int, val habitId: Long, val epochMillis: Long)

    data class Content(val title: String, val completeAction: Boolean)

    /** Lê a agenda. Linha malformada é ignorada. */
    fun parseAlarms(payload: String): List<Alarm> =
        payload.lineSequence().mapNotNull { line ->
            val fields = line.split('\t')
            if (fields.size != 3) return@mapNotNull null
            val kind = fields[0].toIntOrNull() ?: return@mapNotNull null
            val habitId = fields[1].toLongOrNull() ?: return@mapNotNull null
            val epochMillis = fields[2].toLongOrNull() ?: return@mapNotNull null
            Alarm(kind, habitId, epochMillis)
        }.toList()

    /** Lê o conteúdo da notificação. `null` se o texto não tem o separador. */
    fun parseContent(text: String): Content? {
        val separator = text.indexOf('\t')
        if (separator < 0) return null
        return Content(
            title = text.substring(separator + 1),
            completeAction = text.substring(0, separator) == "1",
        )
    }
}
