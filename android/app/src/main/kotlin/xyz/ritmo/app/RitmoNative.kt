package xyz.ritmo.app

import android.content.Context

/**
 * Funções exportadas pela biblioteca Rust (`crates/ritmo/src/native.rs`, símbolos
 * `Java_xyz_ritmo_app_RitmoNative_*`). Os receptores as chamam para falar com o banco com o app
 * fechado, sem reimplementar regra no Kotlin.
 *
 * Todas devolvem "falhou" (`false` ou `null`) em vez de lançar; o motivo vai para o logcat (tag
 * `ritmo`). Chame fora da thread principal: abrem o banco.
 *
 * `@JvmStatic external` em `object` gera um método Java estático nativo. Não renomeie nem mude as
 * assinaturas sem mudar o Rust: o JNI acha as funções pelo nome.
 */
object RitmoNative {
    init {
        // Num processo criado só para um receptor, o app não carregou a biblioteca ainda.
        System.loadLibrary("ritmo")
    }

    /** Reconstrói os alarmes das próximas 24 horas a partir do banco. */
    @JvmStatic
    external fun reschedule(context: Context, dbPath: String): Boolean

    /** Ação "Concluir": marca o hábito checkbox hoje (e reagenda). `true` se ficou concluído. */
    @JvmStatic
    external fun completeHabit(context: Context, dbPath: String, habitId: Long): Boolean

    /** Conteúdo da notificação (`Wire.parseContent`), ou `null` se não há o que exibir. */
    @JvmStatic
    external fun describeAlarm(context: Context, dbPath: String, kind: Int, habitId: Long): String?
}
