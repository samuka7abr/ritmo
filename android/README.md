# Projeto Android (Gradle)

Empacota o APK do Ritmo: o código Kotlin (Activity, alarmes, notificações, receptores) e a biblioteca Rust (`libritmo.so`) gerada pelo `cargo-ndk`. Regras e decisões em [`docs/arquitetura/android.md`](../docs/arquitetura/android.md).

> **Nunca foi compilado.** Foi escrito numa máquina sem Android SDK/NDK. A primeira compilação e o primeiro teste em aparelho podem revelar erros; a lista do que está sem verificação está em `docs/arquitetura/android.md`.

## Requisitos

- JDK 17 (o `build.rs` do backend Android do Slint avisa que o JDK 21 pode falhar com SDK antigo).
- Android SDK com a plataforma 35 (`compileSdk 35`) e o NDK (qualquer versão recente). Defina `ANDROID_HOME` e `ANDROID_NDK_HOME`: o `build.rs` do Slint compila a parte Java dele com o `android.jar` da plataforma e embute o resultado na biblioteca.
- Gradle 8.9 ou superior (o AGP 8.7 exige). O wrapper não está no repositório: gere-o uma vez com `gradle wrapper --gradle-version 8.9` dentro de `android/`.
- Rust 1.95 ou superior, o alvo `aarch64-linux-android` (`rustup target add aarch64-linux-android`) e o `cargo-ndk` (`cargo install cargo-ndk`).

## Compilar

Da raiz do repositório, gere a biblioteca Rust para dentro do projeto Gradle:

```sh
cargo ndk -t arm64-v8a -o android/app/src/main/jniLibs build -p ritmo --lib --release
```

`--lib` evita compilar o binário de desktop (`src/main.rs`) para o Android, que não serve para nada lá. Isso escreve `android/app/src/main/jniLibs/arm64-v8a/libritmo.so`. O nome vem do crate `ritmo` (`crates/ritmo/Cargo.toml`, `crate-type = ["cdylib", "rlib"]`) e precisa bater com o `android.app.lib_name` do manifest e com o `System.loadLibrary("ritmo")` de `RitmoNative`. Para outros aparelhos, acrescente `-t armeabi-v7a`, `-t x86_64` etc.

Depois, o APK:

```sh
cd android
gradle :app:assembleDebug      # app/build/outputs/apk/debug/app-debug.apk
```

O APK `release` sai sem assinatura (PROVISÓRIO: a chave de assinatura é decisão do usuário).

## O que não entra

Sem `INTERNET`, sem permissão de armazenamento, sem `SCHEDULE_EXACT_ALARM`, sem widgets. Sem dependências de biblioteca no Gradle: só o SDK do Android e a stdlib do Kotlin.

## Estrutura

```
android/
  settings.gradle.kts, build.gradle.kts, gradle.properties
  app/
    build.gradle.kts
    src/main/
      AndroidManifest.xml
      kotlin/xyz/ritmo/app/   MainActivity, RitmoBridge (o que o Rust chama), RitmoNative (o que o Rust
                              exporta), AlarmScheduler, Notifications, Picker, receptores, Wire
      res/                    ícone adaptativo (copiado do handoff) e strings
      jniLibs/                gerado pelo cargo-ndk (fora do git)
```
