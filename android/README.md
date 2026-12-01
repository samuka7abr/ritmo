# Projeto Android (Gradle)

Empacota o APK do Ritmo: o código Kotlin (Activity, ponte JNI, alarmes, notificações, seletor de arquivos, receptores) e a biblioteca Rust (`libritmo.so`) gerada pelo `cargo-ndk`. Regras, decisões, pré-requisitos e como buildar em [`docs/arquitetura/android.md`](../docs/arquitetura/android.md).

> **Nunca foi compilado.** Foi escrito numa máquina sem Android SDK/NDK. A primeira compilação e o primeiro teste em aparelho podem revelar erros; a lista do que está sem verificação está em `docs/arquitetura/android.md`.

## Compilar

```sh
android/build-apk.sh              # Rust (cargo-ndk, arm64-v8a e x86_64) + APK de debug
android/build-apk.sh --skip-rust  # só o Gradle (mudou só Kotlin, manifest ou res)
```

Saída: `android/app/build/outputs/apk/debug/app-debug.apk`. O script confere os pré-requisitos (Android SDK 35, NDK, JDK 17+, Rust com os alvos do Android, `cargo-ndk`, wrapper do Gradle 9.9.3) e não instala nada.

O nome da biblioteca vem do crate `ritmo` (`crate-type = ["cdylib", "rlib"]`) e precisa bater com o `android.app.lib_name` do manifest e com o `System.loadLibrary("ritmo")` de `RitmoNative`.

## O que não entra

Sem `INTERNET`, sem permissão de armazenamento, sem widgets. Sem dependências de biblioteca no Gradle: só o SDK do Android e a stdlib do Kotlin (embutida no AGP 9).

## Estrutura

```
android/
  settings.gradle.kts, build.gradle.kts, gradle.properties, build-apk.sh
  gradle/wrapper/gradle-wrapper.properties
  app/
    build.gradle.kts, proguard-rules.pro
    src/main/
      AndroidManifest.xml
      kotlin/app/ritmo/   MainActivity, RitmoBridge (o que o Rust chama), RitmoNative (o que o Rust
                          exporta), AlarmScheduler, Notifications, Picker, receptores, Wire
      res/                ícone adaptativo (copiado do handoff), ícone de notificação, tema e strings
      jniLibs/            gerado pelo cargo-ndk (fora do git)
```
