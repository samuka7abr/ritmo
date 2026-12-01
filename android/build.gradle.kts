// Versões das ferramentas de build ficam aqui, em um lugar só.
//
// AGP 9.5.1 (estável em 2026-11-30; exige Gradle 9.6+ e JDK 17+, ver gradle-wrapper.properties).
// Kotlin: AGP 9 compila Kotlin sozinho ("built-in Kotlin") e traz o Kotlin Gradle plugin 2.2.10.
// Por isso não há plugin org.jetbrains.kotlin.android: aplicá-lo com AGP 9 falha o build.
// Para trocar a versão do Kotlin, ver developer.android.com/build/migrate-to-built-in-kotlin.
plugins {
    id("com.android.application") version "9.5.1" apply false
}
