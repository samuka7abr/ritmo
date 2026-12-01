package app.ritmo

import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.content.Context
import android.content.Intent
import android.graphics.drawable.Icon
import android.net.Uri

/**
 * Canais e exibição das notificações. Só exibe: a decisão de **exibir** já foi tomada pelo domínio ao
 * agendar (o Rust só agenda o que passa por `schedule_alarms`: lembrete ativo, `only_if_pending`, dia
 * programado e não perturbe). O texto e a ação "Concluir" vêm do Rust (`RitmoNative.describeAlarm`).
 *
 * PROVISÓRIO: dois canais, `reminders` (hábitos) e `alerts` (resumo do dia e sequência em risco),
 * ambos com importância padrão. Mudar a importância de um canal já criado não funciona, porque o
 * usuário passa a controlá-la. Ver docs/arquitetura/android.md.
 */
object Notifications {
    const val CHANNEL_REMINDERS = "reminders"
    const val CHANNEL_ALERTS = "alerts"

    private const val TAG_HABIT = "habit"
    private const val TAG_SUMMARY = "summary"
    private const val TAG_STREAK = "streak"

    /** Cria os canais (idempotente). Obrigatório a partir do Android 8; o `minSdk` é 26. */
    fun ensureChannels(context: Context) {
        val manager = context.getSystemService(NotificationManager::class.java)
        manager.createNotificationChannel(
            NotificationChannel(
                CHANNEL_REMINDERS,
                context.getString(R.string.channel_reminders_name),
                NotificationManager.IMPORTANCE_DEFAULT,
            ).apply { description = context.getString(R.string.channel_reminders_description) },
        )
        manager.createNotificationChannel(
            NotificationChannel(
                CHANNEL_ALERTS,
                context.getString(R.string.channel_alerts_name),
                NotificationManager.IMPORTANCE_DEFAULT,
            ).apply { description = context.getString(R.string.channel_alerts_description) },
        )
    }

    /**
     * As notificações do app aparecem? Falso se a permissão `POST_NOTIFICATIONS` foi negada
     * (Android 13+), se as notificações do app foram desligadas ou se o usuário silenciou os dois
     * canais. Serve à tela de Configurações.
     */
    fun allowed(context: Context): Boolean {
        val manager = context.getSystemService(NotificationManager::class.java)
        if (!manager.areNotificationsEnabled()) return false
        val channels = listOf(CHANNEL_REMINDERS, CHANNEL_ALERTS).mapNotNull {
            manager.getNotificationChannel(it)
        }
        return channels.isEmpty() || channels.any { it.importance != NotificationManager.IMPORTANCE_NONE }
    }

    /** Exibe a notificação do alarme `kind`. Lembrete de hábito substitui o anterior do mesmo hábito. */
    fun show(context: Context, kind: Int, habitId: Long, content: Wire.Content) {
        ensureChannels(context)
        val habitReminder = kind == Wire.KIND_HABIT_REMINDER
        val channel = if (habitReminder) CHANNEL_REMINDERS else CHANNEL_ALERTS

        val builder = Notification.Builder(context, channel)
            // Ícone pequeno próprio (só alfa), sem o recuo do ícone adaptativo.
            .setSmallIcon(R.drawable.ic_stat_ritmo)
            .setContentTitle(content.title)
            .setCategory(Notification.CATEGORY_REMINDER)
            .setAutoCancel(true)
            .setContentIntent(openAppIntent(context))

        if (habitReminder && content.completeAction && habitId != Wire.NO_HABIT) {
            builder.addAction(
                Notification.Action.Builder(
                    Icon.createWithResource(context, R.drawable.ic_stat_ritmo),
                    context.getString(R.string.action_complete),
                    completeIntent(context, habitId),
                ).build(),
            )
        }

        val manager = context.getSystemService(NotificationManager::class.java)
        manager.notify(tagOf(kind), idOf(kind, habitId), builder.build())
    }

    /** Tira a notificação de um hábito (depois de "Concluir"). */
    fun cancelHabit(context: Context, habitId: Long) {
        val manager = context.getSystemService(NotificationManager::class.java)
        manager.cancel(TAG_HABIT, idOf(Wire.KIND_HABIT_REMINDER, habitId))
    }

    private fun tagOf(kind: Int) = when (kind) {
        Wire.KIND_DAILY_SUMMARY -> TAG_SUMMARY
        Wire.KIND_STREAK_RISK -> TAG_STREAK
        else -> TAG_HABIT
    }

    private fun idOf(kind: Int, habitId: Long) =
        if (kind == Wire.KIND_HABIT_REMINDER) habitId.toInt() else 0

    private fun openAppIntent(context: Context): PendingIntent =
        PendingIntent.getActivity(
            context,
            0,
            Intent(context, MainActivity::class.java).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK),
            PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT,
        )

    // A `data` única por hábito separa o `PendingIntent` de cada notificação (os extras não contam).
    private fun completeIntent(context: Context, habitId: Long): PendingIntent =
        PendingIntent.getBroadcast(
            context,
            0,
            Intent(context, CompleteActionReceiver::class.java)
                .setData(Uri.parse("ritmo://complete/$habitId"))
                .putExtra(Wire.EXTRA_HABIT_ID, habitId),
            PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT,
        )
}
