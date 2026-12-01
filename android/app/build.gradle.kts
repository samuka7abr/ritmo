plugins {
    id("com.android.application")
    id("org.jetbrains.kotlin.android")
}

android {
    namespace = "xyz.ritmo.app"
    compileSdk = 35

    defaultConfig {
        applicationId = "xyz.ritmo.app"
        minSdk = 26
        targetSdk = 35
        versionCode = 1
        versionName = "0.1.0"
    }

    // As bibliotecas nativas (`libritmo.so`) vêm do cargo-ndk, que escreve em
    // `app/src/main/jniLibs/<abi>/`. Ver ../README.md.
    sourceSets {
        getByName("main") {
            jniLibs.srcDirs("src/main/jniLibs")
        }
    }

    buildTypes {
        release {
            // Sem R8: os métodos `external` de `RitmoNative` e os que o Rust chama em `RitmoBridge`
            // são achados por nome (JNI). Com R8, seria preciso manter essas classes.
            isMinifyEnabled = false
        }
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }

    kotlinOptions {
        jvmTarget = "17"
    }
}

// Sem dependências de biblioteca: só a stdlib do Kotlin (adicionada pelo plugin) e o SDK do Android.
// O app é 100% offline e não puxa nada em tempo de execução.
