# O Rust (crate ritmo-android) chama estas classes por nome via JNI, então o R8
# não pode renomear nem remover nada nelas. Só vale se isMinifyEnabled = true.
-keep class app.ritmo.AlarmScheduler { *; }
-keep class app.ritmo.Notifications { *; }
-keep class app.ritmo.MainActivity { *; }
