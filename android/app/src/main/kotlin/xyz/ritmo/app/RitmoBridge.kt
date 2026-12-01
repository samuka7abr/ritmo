package xyz.ritmo.app

import android.Manifest
import android.content.Context
import android.content.pm.PackageManager
import android.content.res.Configuration
import android.os.Build
import android.os.VibrationEffect
import android.os.Vibrator
import android.os.VibratorManager
import java.io.File

/**
 * Métodos estáticos que o Rust chama por JNI (`crates/ritmo-android/src/android.rs`, classe
 * `xyz.ritmo.app.RitmoBridge`). Implementam a porta `Platform` do Rust. Não renomeie nem mude as
 * assinaturas sem mudar o Rust: o JNI acha os métodos pelo nome e pela assinatura.
 *
 * Todo método recebe o `Context` da aplicação como primeiro argumento (o Rust o guarda). Nenhuma
 * regra de negócio mora aqui.
 */
object RitmoBridge {
    /** Duração da vibração ao concluir. PROVISÓRIO: o handoff só diz "vibração curta". */
    private const val VIBRATION_MILLIS = 30L

    private const val REQUEST_NOTIFICATIONS = 0x5203

    /** `Platform::schedule_alarms`: substitui os alarmes agendados (formato de `Wire.parseAlarms`). */
    @JvmStatic
    fun scheduleAlarms(context: Context, payload: String) {
        Notifications.ensureChannels(context)
        AlarmScheduler.schedule(context, payload)
    }

    /** `Platform::cancel_alarms`. */
    @JvmStatic
    fun cancelAlarms(context: Context) {
        AlarmScheduler.cancelAll(context)
    }

    /** `Platform::system_theme_is_dark`: o modo escuro do sistema está ligado? */
    @JvmStatic
    fun isSystemDark(context: Context): Boolean {
        val night = context.resources.configuration.uiMode and Configuration.UI_MODE_NIGHT_MASK
        return night == Configuration.UI_MODE_NIGHT_YES
    }

    /** `Platform::vibrate`: vibração curta. */
    @JvmStatic
    fun vibrate(context: Context) {
        val vibrator: Vibrator? = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) {
            context.getSystemService(VibratorManager::class.java)?.defaultVibrator
        } else {
            @Suppress("DEPRECATION")
            context.getSystemService(Context.VIBRATOR_SERVICE) as? Vibrator
        }
        vibrator?.vibrate(
            VibrationEffect.createOneShot(VIBRATION_MILLIS, VibrationEffect.DEFAULT_AMPLITUDE),
        )
    }

    /** `Platform::scratch_dir`: a pasta de cache do app (temporários de backup). */
    @JvmStatic
    fun cacheDir(context: Context): String = context.cacheDir.absolutePath

    /** `Platform::save_backup_file`: ver `Picker` (bloqueia até o usuário escolher). */
    @JvmStatic
    fun saveBackupFile(context: Context, path: String, suggestedName: String): Boolean =
        Picker.save(context, File(path), suggestedName)

    /** `Platform::open_backup_file`: ver `Picker` (bloqueia até o usuário escolher). */
    @JvmStatic
    fun openBackupFile(context: Context, destPath: String): Boolean =
        Picker.open(context, File(destPath))

    /** `Platform::notifications_allowed`. */
    @JvmStatic
    fun notificationsAllowed(context: Context): Boolean = Notifications.allowed(context)

    /**
     * `Platform::request_notification_permission`: pede `POST_NOTIFICATIONS` (só existe como
     * permissão de tempo de execução no Android 13+). Assíncrono: não espera a resposta; o resultado
     * aparece em `notificationsAllowed`.
     */
    @JvmStatic
    fun requestNotificationPermission(context: Context) {
        Notifications.ensureChannels(context)
        if (Build.VERSION.SDK_INT < Build.VERSION_CODES.TIRAMISU) return
        if (context.checkSelfPermission(Manifest.permission.POST_NOTIFICATIONS) ==
            PackageManager.PERMISSION_GRANTED
        ) {
            return
        }
        val activity = MainActivity.current() ?: return
        activity.runOnUiThread {
            activity.requestPermissions(
                arrayOf(Manifest.permission.POST_NOTIFICATIONS),
                REQUEST_NOTIFICATIONS,
            )
        }
    }
}
