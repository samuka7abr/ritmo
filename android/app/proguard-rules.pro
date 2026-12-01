# O Rust chama estas classes por nome via JNI (crate ritmo-android: RitmoBridge) e exporta os
# métodos nativos de RitmoNative (crate ritmo: Java_app_ritmo_RitmoNative_*), então o R8 não pode
# renomear nem remover nada nelas. Só vale se isMinifyEnabled = true.
-keep class app.ritmo.RitmoBridge { *; }
-keep class app.ritmo.RitmoNative { *; }
-keep class app.ritmo.MainActivity { *; }
-keep class app.ritmo.AlarmScheduler { *; }
-keep class app.ritmo.Notifications { *; }
-keepclasseswithmembernames class * {
    native <methods>;
}
