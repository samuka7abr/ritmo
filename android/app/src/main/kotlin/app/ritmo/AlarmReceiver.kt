package app.ritmo

import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent

/** Recebe o disparo de um alarme agendado pelo [AlarmScheduler] e exibe a notificação. */
class AlarmReceiver : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        if (intent.action != AlarmScheduler.ACTION_ALARM) return
        if (!intent.hasExtra(AlarmScheduler.EXTRA_ID)) return

        val id = intent.getIntExtra(AlarmScheduler.EXTRA_ID, 0)
        val title = intent.getStringExtra(AlarmScheduler.EXTRA_TITLE) ?: return
        val body = intent.getStringExtra(AlarmScheduler.EXTRA_BODY) ?: ""

        // TODO(D9, decisão pendente em docs/arquitetura/android.md): antes de exibir, perguntar
        // à biblioteca Rust por JNI se a notificação deve aparecer agora. A regra é do domínio
        // (docs/dominio/lembretes.md): lembrete habilitado, `only_if_pending`, hábito ainda
        // pendente, resumo e sequência em risco ligados, janela do não perturbe. O receptor
        // nunca consulta o SQLite nem reimplementa essa regra.
        //
        // TODO(D9): como o alarme é de um disparo só, pedir ao Rust o próximo disparo
        // (lembrete diário ou por intervalo) e chamar AlarmScheduler.schedule de novo.
        //
        // TODO(D9): a chamada ao Rust abre o banco e pode demorar; usar goAsync() e uma thread
        // para não estourar o tempo do receptor na thread principal.
        //
        // Enquanto isso não existe, o esqueleto exibe sempre.
        Notifications.show(context, id, title, body)
    }
}
