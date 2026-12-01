// Módulo do app. Não há código nativo compilado pelo Gradle: o cargo-ndk gera libritmo.so
// em src/main/jniLibs/<abi>/ e o Gradle só empacota (ver build-apk.sh).
// Sem plugin kotlin-android: o AGP 9 compila Kotlin sozinho (ver ../build.gradle.kts).
// Sem dependências: o módulo Kotlin usa só a plataforma Android. Nada de rede ou analytics.
plugins {
    id("com.android.application")
}

android {
    // PROVISÓRIO: o nome do pacote não foi decidido pelo usuário. Mudar depois da primeira
    // instalação real troca a identidade do app (o Android o trata como outro app).
    namespace = "app.ritmo"
    compileSdk = 35

    defaultConfig {
        // PROVISÓRIO: ver namespace.
        applicationId = "app.ritmo"
        // Decisão D9: Android 8. Ícone adaptativo e canais de notificação nativos.
        minSdk = 26
        // PROVISÓRIO: 35 impõe borda a borda no Android 15 (docs/arquitetura/android.md).
        targetSdk = 35
        versionCode = 1
        versionName = "0.1.0"

        ndk {
            // PROVISÓRIO: aparelhos 64 bits (arm64-v8a) e emulador/Chromebook (x86_64).
            // Sem armeabi-v7a (32 bits) nem x86. Manter igual ao -t do build-apk.sh.
            abiFilters += listOf("arm64-v8a", "x86_64")
        }
    }

    buildTypes {
        release {
            // O Rust chama classes Kotlin por nome via JNI. Se ligar o R8, manter
            // proguard-rules.pro (ele protege essas classes de renomeação e remoção).
            isMinifyEnabled = false
            proguardFiles(
                getDefaultProguardFile("proguard-android-optimize.txt"),
                "proguard-rules.pro",
            )
            // Sem signingConfig: a chave de assinatura do APK de distribuição ainda não existe.
            // assembleDebug usa a chave de debug do AGP.
        }
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }

    packaging {
        jniLibs {
            // Com minSdk 26 o padrão já é false: .so sem compressão e alinhadas em página.
            // Explícito porque o alinhamento de 16 KB (Android 15+) depende disso.
            useLegacyPackaging = false
        }
    }
}
