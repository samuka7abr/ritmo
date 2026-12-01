// Projeto Gradle do Ritmo (decisão D9). Empacota o APK com as bibliotecas Rust geradas
// pelo cargo-ndk (app/src/main/jniLibs) e com o módulo Kotlin (alarmes, notificações).
// Como buildar: docs/arquitetura/android.md, seção "Como buildar o APK".

pluginManagement {
    repositories {
        google {
            content {
                includeGroupByRegex("com\\.android.*")
                includeGroupByRegex("com\\.google.*")
                includeGroupByRegex("androidx.*")
            }
        }
        mavenCentral()
        gradlePluginPortal()
    }
}

dependencyResolutionManagement {
    repositoriesMode.set(RepositoriesMode.FAIL_ON_PROJECT_REPOS)
    repositories {
        google()
        mavenCentral()
    }
}

rootProject.name = "ritmo"

include(":app")
