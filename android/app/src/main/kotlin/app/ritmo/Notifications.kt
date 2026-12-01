package app.ritmo

import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.content.Context
import android.content.Intent

/**
 * Canal e exibição de notificações. Não decide nada: quem decide se uma notificação aparece
 * (habilitado, pendente, não perturbe) é o domínio, em Rust. Aqui só se exibe.
 *
 * Chamado do Rust por JNI (métodos estáticos de `app/ritmo/Notifications`):
 *  - `areEnabled(Landroid/content/Context;)Z`
 *  - `show(Landroid/content/Context;ILjava/lang/String;Ljava/lang/String;)V`
 */
object Notifications {
    /**
     * PROVISÓRIO: um canal só para lembretes, resumo e sequência em risco. Dividir depois é
     * barato (criar canal novo); mudar a importância de um canal já criado não é, porque o
     * usuário passa a controlá-la. Ver docs/arquitetura/android.md.
     */
    const val CHANNEL_REMINDERS = "reminders"

    /** Cria o canal. Idempotente: pode ser chamado a cada abertura do app e a cada disparo. */
    @JvmStatic
    fun ensureChannel(context: Context) {
        val manager = context.getSystemService(NotificationManager::class.java)
        val channel = NotificationChannel(
            CHANNEL_REMINDERS,
            context.getString(R.string.channel_reminders_name),
            NotificationManager.IMPORTANCE_DEFAULT,
        ).apply {
            description = context.getString(R.string.channel_reminders_description)
        }
        manager.createNotificationChannel(channel)
    }

    /**
     * `true` se uma notificação do app aparece de fato: permissão POST_NOTIFICATIONS concedida
     * (Android 13+), notificações do app não desligadas e canal não silenciado pelo usuário.
     * Serve à tela de Configurações, que deve refletir quando os avisos não serão exibidos.
     */
    @JvmStatic
    fun areEnabled(context: Context): Boolean {
        val manager = context.getSystemService(NotificationManager::class.java)
        if (!manager.areNotificationsEnabled()) return false
        val channel = manager.getNotificationChannel(CHANNEL_REMINDERS)
        return channel == null || channel.importance != NotificationManager.IMPORTANCE_NONE
    }

    /**
     * Exibe uma notificação. `id` identifica a notificação: a mesma `id` substitui a anterior.
     * Tocar nela abre o app.
     */
    @JvmStatic
    fun show(context: Context, id: Int, title: String, body: String) {
        if (!areEnabled(context)) return
        ensureChannel(context)

        val open = Intent(context, MainActivity::class.java).apply {
            flags = Intent.FLAG_ACTIVITY_NEW_TASK
        }
        val contentIntent = PendingIntent.getActivity(
            context,
            id,
            open,
            PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE,
        )

        val notification = Notification.Builder(context, CHANNEL_REMINDERS)
            .setSmallIcon(R.drawable.ic_stat_ritmo)
            .setContentTitle(title)
            .setContentText(body)
            .setCategory(Notification.CATEGORY_REMINDER)
            .setContentIntent(contentIntent)
            .setAutoCancel(true)
            .build()

        // TODO(lembretes.md): ação "Concluir" quando o hábito for checkbox. Ela grava
        // habit_log.value = 1 via Rust (JNI); nunca direto no SQLite a partir daqui.
        context.getSystemService(NotificationManager::class.java).notify(id, notification)
    }
}
