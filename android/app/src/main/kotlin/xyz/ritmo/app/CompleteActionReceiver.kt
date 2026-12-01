package xyz.ritmo.app

import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent

/**
 * Ação "Concluir" da notificação de um hábito checkbox: o Rust grava a conclusão no dia local atual
 * (`RitmoNative.completeHabit`, o mesmo caso de uso do check do app, que já reagenda). Depois a
 * notificação sai.
 */
class CompleteActionReceiver : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        val app = context.applicationContext
        val habitId = intent.getLongExtra(Wire.EXTRA_HABIT_ID, Wire.NO_HABIT)
        if (habitId == Wire.NO_HABIT) return
        runAsync("complete") {
            RitmoNative.completeHabit(app, databasePath(app), habitId)
            Notifications.cancelHabit(app, habitId)
        }
    }
}
