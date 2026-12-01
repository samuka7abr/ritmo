# Integração com o Android

Regras para tudo que o Ritmo precisa do sistema Android e que não é Slint nem Rust puro: tema, insets, botão voltar, notificações e alarmes, datas, ícone e arquivos.

Fonte: [DESIGN.md §8](../ritmo-design-handoff/DESIGN.md), com §2.4, §4, §6.9 e §6.10. Ícone em [android/res](../ritmo-design-handoff/android/res/mipmap-anydpi-v26/ic_launcher.xml) no handoff.

> **Estado da ponte (onda 2).** O código da ponte existe e o lado Rust passa em teste no desktop, mas **nada do que é específico do Android foi compilado nem executado**: faltavam o SDK e o NDK. Veja [O que não foi verificado](#o-que-não-foi-verificado) antes de confiar em qualquer item marcado como pronto. O que foi escolhido sem decisão do usuário está marcado com [PROVISÓRIO](../pendencias.md#area-android).

## Projeto Android

Decisão D9 (ver [decisoes](../decisoes.md)):

- **`minSdk` 26** (Android 8). Todo aparelho suportado tem ícone adaptativo e canais de notificação.
- **Build.** `cargo-ndk` compila a biblioteca Rust (`cdylib` `libritmo.so`, com `android_main`, Slint com `backend-android-activity-06`). O projeto Gradle em [`android/`](../../android/README.md) empacota o APK com as `.so` geradas e o código Kotlin ([estrutura](estrutura-do-projeto.md)). Ver [Como buildar o APK](#como-buildar-o-apk).
- **Activity.** `app.ritmo.MainActivity`, subclasse de `NativeActivity` ([PROVISÓRIO](../pendencias.md#android-activity-subclasse), resolve a pendência de [stack](stack.md)). A subclasse existe só para guardar a instância atual, receber `onActivityResult` (seletor de arquivos) e servir de base ao pedido de `POST_NOTIFICATIONS`. Nenhuma regra mora nela.
- **Módulo Kotlin.** Pacote `app.ritmo`, dentro do projeto Gradle, sem dependências de biblioteca: ponte JNI, alarmes (`AlarmManager`), receptores (`BroadcastReceiver`), notificações e seletor de arquivos. O Rust o chama pelo crate `jni`. Código em `android/app/src/main/kotlin/app/ritmo/`.

### Escolhas do projeto Gradle

Fixadas por D9 (`minSdk`, build com `cargo-ndk` + Gradle, sem PNGs legados) ou pelo [stack](stack.md). As demais estão marcadas [PROVISÓRIO](../pendencias.md#area-android): foram tomadas para deixar o projeto estruturado e podem ser trocadas sem decisão de arquitetura.

| Item | Escolha | Estado |
|---|---|---|
| `namespace` e `applicationId` | `app.ritmo` | [PROVISÓRIO](../pendencias.md#android-pacote). Mudar depois de instalar o app em aparelho trata o APK como outro app. Mudar também exige renomear os símbolos JNI `Java_app_ritmo_RitmoNative_*` (`crates/ritmo/src/native.rs`) e a classe `app.ritmo.RitmoBridge` (`crates/ritmo-android/src/android.rs`) |
| `minSdk` | 26 | Decisão D9 |
| `compileSdk` e `targetSdk` | 35 e 35 | [PROVISÓRIO](../pendencias.md#android-sdk-abis). Com 35 o Android 15 impõe borda a borda (ver Insets). O AGP 9.5 aceita até a API 37 |
| ABIs | `arm64-v8a` e `x86_64` | [PROVISÓRIO](../pendencias.md#android-sdk-abis). Aparelhos 64 bits e emulador. Sem `armeabi-v7a` (32 bits) nem `x86` |
| Activity | `MainActivity`, subclasse de `NativeActivity`, `android.app.lib_name = ritmo` (o `libritmo.so` do crate `ritmo`) | [PROVISÓRIO](../pendencias.md#android-activity-subclasse) |
| `launchMode` | `singleTask` | [PROVISÓRIO](../pendencias.md#android-manifest-outros). Tocar na notificação não cria outra Activity (e outra thread `android_main`) |
| `configChanges` | orientação, tamanho de tela, teclado, `uiMode`, densidade, fonte, idioma, direção de layout, cor | [PROVISÓRIO](../pendencias.md#android-manifest-outros). Evita recriar a Activity, o que reiniciaria o Rust. `uiMode` permite reagir ao tema do sistema sem recriar |
| Orientação | Não fixada | Em aberto em [escopo](../produto/escopo.md): o design cobre só retrato |
| `allowBackup` | `false` | [PROVISÓRIO](../pendencias.md#android-allowbackup). O backup automático do Android envia dados à nuvem do Google, o que contraria "100% offline". O backup do app é exportar e importar arquivo |
| Alarme exato | `SCHEDULE_EXACT_ALARM`, com `canScheduleExactAlarms()` e queda para alarme inexato | [PROVISÓRIO](../pendencias.md#android-alarme-exato). Ver Permissões e componentes |
| Canais de notificação | Dois: `reminders` (hábitos) e `alerts` (resumo do dia e sequência em risco), importância padrão | [PROVISÓRIO](../pendencias.md#android-canais). Ver Permissões e componentes |
| Pedido de `POST_NOTIFICATIONS` | Pelo Rust, ao ligar um aviso em Configurações (`Platform::request_notification_permission`) | [PROVISÓRIO](../pendencias.md#android-post-notifications). Segue a sugestão dos docs de pedir ao ligar o primeiro lembrete |
| Receptor de boot | `BOOT_COMPLETED`, `TIME_SET`, `TIMEZONE_CHANGED`, `MY_PACKAGE_REPLACED` e a mudança da permissão de alarme exato | [PROVISÓRIO](../pendencias.md#android-manifest-outros). Atualizar o APK descarta os alarmes |
| AGP, Gradle e Kotlin | AGP 9.5.1, Gradle 9.9.3, JDK 17 ou superior, Kotlin 2.2.10 (embutido no AGP) | [PROVISÓRIO](../pendencias.md#android-ferramentas-versoes). Versões estáveis conferidas em developer.android.com e gradle.org em 2026-11-30; o projeto ainda não foi compilado |
| Dependências do módulo Kotlin | Nenhuma (nem AndroidX) | Só a plataforma Android. Nada de rede ou analytics |
| Assinatura do APK de distribuição | Não configurada | Em aberto. `assembleDebug` usa a chave de debug do AGP |

O AGP 9 compila Kotlin sozinho (Kotlin embutido): o projeto **não** aplica o plugin `org.jetbrains.kotlin.android`, e aplicá-lo faz o build falhar.

## Como buildar o APK

O script [`android/build-apk.sh`](../../android/build-apk.sh) faz os dois passos. Rode da raiz do repositório ou de qualquer pasta.

1. `cargo-ndk` compila o crate `ritmo` (`cdylib`, `libritmo.so`) para `arm64-v8a` e `x86_64` e copia as bibliotecas para `android/app/src/main/jniLibs/<abi>/` (pasta ignorada pelo git):

   ```bash
   cargo ndk -t arm64-v8a -t x86_64 -o android/app/src/main/jniLibs build -p ritmo --lib --release
   ```

   O script acrescenta `--platform 26`, para alinhar o NDK ao `minSdk`. `--lib` evita compilar o binário de desktop (`src/main.rs`) para o Android.
2. O Gradle empacota o APK:

   ```bash
   cd android && ./gradlew assembleDebug
   ```

   Saída: `android/app/build/outputs/apk/debug/app-debug.apk`. Sem mudança em Rust, `android/build-apk.sh --skip-rust` pula o passo 1.

### Pré-requisitos

O script confere os itens abaixo e não instala nada.

| Item | Detalhe |
|---|---|
| Android SDK | Plataforma `android-35` e Build Tools 36.0.0 (exigência do AGP 9.5). `ANDROID_HOME` apontando para ele. O `build.rs` do backend Android do Slint compila a parte Java dele com o `android.jar` da plataforma |
| Android NDK | r30 (`30.0.16248370`) ou mais novo; o r28 e o r29 geram um APK que fecha ao abrir (ver [Correções](#build-no-ci)). Alinha as `.so` em 16 KB. `ANDROID_NDK_HOME` apontando para ele |
| JDK | 17 ou superior |
| Rust | 1.95 ou superior, com `rustup target add aarch64-linux-android x86_64-linux-android` |
| `cargo-ndk` | `cargo install cargo-ndk --locked` |
| Wrapper do Gradle | O `gradle-wrapper.jar` binário não está no repositório. Gere uma vez, com um Gradle 9.x instalado: `cd android && gradle wrapper --gradle-version 9.9.3 --gradle-distribution-sha256-sum 4f2135b741f272acc88c168a52202a0a63fceee0cd61ee753da79694cd2b1e4b`. Cria `gradlew`, `gradlew.bat` e o jar, e mantém a versão de [`gradle-wrapper.properties`](../../android/gradle/wrapper/gradle-wrapper.properties) |

O crate `ritmo` precisa ser `cdylib` com `android_main` (Slint `backend-android-activity-06`); o nome da biblioteca tem de continuar `ritmo`, o mesmo do `android.app.lib_name` no manifest e do `System.loadLibrary("ritmo")` de `RitmoNative`.

O build do Gradle baixa o AGP e o Kotlin Gradle plugin dos repositórios Maven; o app em si não tem dependências nem rede. Se o R8 for ligado no `release`, manter `android/app/proguard-rules.pro`: o Rust chama classes Kotlin por nome e exporta os métodos nativos de `RitmoNative`.

## Build no CI

Dois workflows do GitHub Actions em `.github/workflows/`:

- `ci.yml`: `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo clippy -p ritmo --features host-check` (tipos do código JNI no host) e `cargo test --workspace` no Ubuntu. Instala `libfontconfig-dev` e as libs de janela do Slint, e define `PKG_CONFIG_PATH` com o pkg-config do sistema: o `[env]` de `.cargo/config.toml` aponta para o stub de `tools/pkgconfig`, cujo link simbólico só existe no Fedora, e o cargo não sobrescreve variável já definida. Compila sem debuginfo (`CARGO_PROFILE_DEV_DEBUG=0`, `CARGO_PROFILE_TEST_DEBUG=0`) e apaga toolchains do runner que o build não usa: cada binário de teste linka o Slint inteiro e, com debuginfo, o disco enchia e o linker morria com SIGBUS.
- `android.yml`: os mesmos passos do `build-apk.sh`. JDK 17, SDK com `platforms;android-35` e `build-tools;36.0.0`, NDK `30.0.16248370`, alvos `aarch64-linux-android` e `x86_64-linux-android`, `cargo-ndk`, depois `assembleDebug` e `assembleRelease` (não assinado). Sem `gradlew` no repositório, o Gradle 9.9.3 vem do `gradle/actions/setup-gradle`. Os APKs saem no artifact `ritmo-apk`.
  - Job `emulator` (APIs 30 e 34, x86_64, `reactivecircus/android-emulator-runner` com KVM): roda [`android/smoke-test.sh`](../../android/smoke-test.sh) com o APK debug. Instala, abre a `MainActivity`, espera 20 s e falha se o processo `app.ritmo` não estiver vivo. Logcat inteiro e screenshot saem no artifact `emulador-api-<api>`. Antes do emulador o job apaga toolchains do runner que não usa: a imagem da API 34 pede ~7,4 GB para a partição userdata, o runner tinha ~7 GB livres e o boot morria por timeout (`Not enough space to create userdata partition`).

### Log do Rust no Android

O stderr não chega ao logcat, e panic aborta o processo sem rastro. `android_main` instala um panic hook e escreve início, erros e panic no logcat com a tag `ritmo` (`crates/ritmo/src/logcat.rs`, `__android_log_write` da `liblog`, sem crate novo). Para ver: `adb logcat -s ritmo AndroidRuntime DEBUG`.

Correções que o build Android exigiu:

| Problema | Correção |
|---|---|
| O `build.rs` do `i-slint-backend-android-activity` compila Java contra o `android.jar` e falha com "No Android platforms found": sem `ANDROID_JAR`, ele procura a plataforma de `ANDROID_PLATFORM` (26, vinda do `--platform` do `cargo-ndk`), que não está instalada | `ANDROID_JAR` aponta para `platforms/android-35/android.jar` (o `compileSdk`), no workflow e no `build-apk.sh` |
| APK do NDK r28c fechava ao abrir ("Ritmo parou"): `NativeActivity LoadNativeLibrary(... libritmo.so) failed: dlopen failed: cannot locate symbol "_ZNSt6__ndk113__hash_memoryEPKvm"`, seguido de `UnsatisfiedLinkError` em `MainActivity.onCreate`. O renderer do Slint no Android é o Skia, e o `skia-bindings` 0.157 baixa binários pré-compilados com uma libc++ mais nova, que chama `std::__ndk1::__hash_memory`. O `libc++_static` do r28c e do r29 não tem esse símbolo (conferido nos zips do NDK; o r29 foi tentado no CI e fechou igual); a `.so` linka mesmo assim (biblioteca compartilhada aceita símbolo indefinido) e o erro só aparece no `dlopen` | NDK r30 (`30.0.16248370`), cujo `libc++_static` tem o símbolo. Ao trocar a versão do Slint ou do NDK, confira o job `emulator` |

## Ponte JNI

### Quem fala com quem

```
Rust (thread da UI) --JNI--> RitmoBridge (Kotlin, métodos estáticos)   porta `Platform`
Receptores Kotlin  --JNI--> RitmoNative (Rust, crates/ritmo/src/native.rs)   reagendar, "Concluir", texto
```

| Peça | Onde | Papel |
|---|---|---|
| `AndroidPlatform` | `crates/ritmo-android/src/android.rs` | Implementa `Platform` chamando `RitmoBridge` |
| `DesktopPlatform` | `crates/ritmo-android/src/desktop.rs` | Implementação de desenvolvimento fora do Android ([PROVISÓRIO](../pendencias.md#desktop-platform)) |
| `wire` | `crates/ritmo-android/src/wire.rs` e `Wire.kt` | Formato texto de troca (agenda e conteúdo). Espelhado nos dois lados |
| `background` | `crates/ritmo/src/background.rs` | Abre o banco e usa os casos de uso, sem UI. Testado no desktop |
| `native` | `crates/ritmo/src/native.rs` | Símbolos JNI `Java_app_ritmo_RitmoNative_*` (só adaptam argumentos) |
| `RitmoBridge`, `AlarmScheduler`, `Notifications`, `Picker` | `android/app/src/main/kotlin/app/ritmo/` | Lado Kotlin da ponte |
| `AlarmReceiver`, `BootReceiver`, `CompleteActionReceiver` | idem | Receptores de broadcast |

Os símbolos JNI ficam em `crates/ritmo` (e não em `ritmo-android`) por dois motivos: precisam abrir o banco, e a ponte Android não conhece SQLite ([regras 5 e 6](estrutura-do-projeto.md)); e o símbolo `#[no_mangle]` vive no próprio `cdylib`, sem depender de o linker exportar símbolos de uma biblioteca estática.

Detalhes da chamada JNI (`android.rs`): a `JavaVM` e o contexto vêm de `ndk_context` na UI e dos argumentos da chamada nos receptores (o processo pode ter nascido só para o receptor); a classe `RitmoBridge` é achada pelo `ClassLoader` do contexto (o `FindClass` de uma thread nativa só vê classes do sistema); cada chamada abre um quadro de referências locais (a thread da UI nunca volta ao Java); exceção Java vira `AppError::Platform` com o texto da exceção.

### Contrato JNI

Métodos estáticos (`@JvmStatic` em `object`) de `app.ritmo.RitmoBridge`, chamados por `AndroidPlatform`. O primeiro argumento é sempre o `Context` da aplicação. `Ctx` abrevia `Landroid/content/Context;` e `Str`, `Ljava/lang/String;`. Não renomeie nem mude assinatura de um lado sem mudar o outro: erro só aparece em tempo de execução (`NoSuchMethodError`).

| Método | Assinatura | Porta `Platform` |
|---|---|---|
| `scheduleAlarms(context, payload)` | `(CtxStr)V` | `schedule_alarms` (payload no formato de `wire`) |
| `cancelAlarms(context)` | `(Ctx)V` | `cancel_alarms` |
| `isSystemDark(context)` | `(Ctx)Z` | `system_theme_is_dark` |
| `vibrate(context)` | `(Ctx)V` | `vibrate` |
| `cacheDir(context)` | `(Ctx)Str` | `scratch_dir` |
| `saveBackupFile(context, path, suggestedName)` | `(CtxStrStr)Z` | `save_backup_file` |
| `openBackupFile(context, destPath)` | `(CtxStr)Z` | `open_backup_file` |
| `notificationsAllowed(context)` | `(Ctx)Z` | `notifications_allowed` |
| `requestNotificationPermission(context)` | `(Ctx)V` | `request_notification_permission` |

No sentido inverso, `app.ritmo.RitmoNative` declara `reschedule`, `completeHabit` e `describeAlarm` como `@JvmStatic external`; os símbolos são `Java_app_ritmo_RitmoNative_<método>`.

## Tema do sistema

- `Theme.dark` é definido pelo Rust a partir de `setting.theme` (`light`, `dark` ou `system`).
- Com `system`, `Platform::system_theme_is_dark` lê `Configuration.uiMode` do contexto da aplicação por JNI (`RitmoBridge.isSystemDark`). **Pendente:** reagir à mudança do tema do sistema com o app aberto. O Slint 1.19.1 (`backend-android-activity-06`) lê o modo noturno do sistema por conta própria e a `MainActivity` trata `uiMode` em `configChanges` (a Activity não é recriada); ligar uma coisa à outra ainda não foi feito nem verificado.
- O app pode estar em um tema diferente do sistema (usuário escolheu Escuro com o sistema Claro). A cor dos ícones da barra de status e da barra de gestos deve acompanhar o tema do app, não o do sistema, para não ficar ilegível. Aplicar por JNI. **Pendente.**
- Light e Dark têm o mesmo layout; só trocam os tokens ([principios](../produto/principios.md)).

## Insets e bordas seguras

- Respeitar a barra de status no topo e a barra de gestos embaixo.
- A barra de navegação inferior (88 px) fica acima da área de gestos. O FAB sobe 30 px acima da barra.
- Telas empilhadas (sem barra inferior), sheets e diálogos também respeitam o inset inferior: botões fixos no rodapé (formulário, sheet de refeição) nunca ficam sob a barra de gestos.
- A partir do Android 15 o sistema impõe desenho de borda a borda para apps com `targetSdk` 35 ou superior (é o `targetSdk` do projeto). Tratar insets não é opcional.
- Se o Slint 1.19.1 não expuser os insets, obtê-los por JNI (`WindowInsets`) e entregá-los ao `.slint` por propriedades. **Pendente**: a ponte atual não trata insets.

## Botão voltar

O botão e o gesto de voltar fecham, nesta ordem: sheet, diálogo, tela empilhada (DESIGN.md §4, §8).

- O Rust mantém a pilha de navegação (abas, telas empilhadas, sheet e diálogo abertos) como única fonte da verdade. O evento de voltar remove o topo da pilha.
- Se a pilha tiver algo a fechar, o app consome o evento. Se estiver em uma aba principal sem nada aberto, o comportamento não está definido no handoff. A decidir; o padrão do Android é entregar o evento ao sistema.
- Resolvido: o Slint 1.19.1 (`backend-android-activity-06`) entrega o voltar ao `.slint` como `Key.Back`, então a `MainActivity` não precisa tratá-lo nem repassá-lo por JNI. `Nav.back()` devolve `false` na raiz do Dashboard e, nesse caso, a Activity encerra (comportamento padrão do Android).

## Notificações e alarmes

Não são do Slint. Ficam no módulo Kotlin do projeto Gradle (`AlarmManager`, `NotificationManager`, `BroadcastReceiver`), chamado do Rust pelo crate `jni` (decisão D9, ver [decisoes](../decisoes.md)).

### O que o app deve agendar (DESIGN.md §6.9)

| Origem | Comportamento |
|---|---|
| Lembrete por hábito (`reminder`) | Horário fixo e, se `only_if_pending`, só dispara com o hábito ainda pendente no dia. Título = nome do hábito. Ação "Concluir" quando o hábito for checkbox |
| Resumo do dia (`notify.daily_summary`) | Horário global |
| Sequência em risco (`notify.streak_risk`) | Só se houver hábito pendente |
| Não perturbe (`notify.dnd`) | Suprime todas as notificações dentro da janela |

Todos precisam funcionar com o app fechado. O Rust decide o que agendar a partir do domínio ([lembretes](../dominio/lembretes.md)); a ponte só agenda e exibe.

### Como funciona ([PROVISÓRIO](../pendencias.md#android-receptor-so-exibe))

1. **Agendar.** Toda mudança que altera os lembretes ou o estado do dia chama `usecases::reminders::refresh`, que reconstrói a lista das próximas 24 horas (`schedule_alarms` do domínio já aplica ativo, `only_if_pending`, dia programado e não perturbe) e a entrega a `Platform::schedule_alarms`. A lista é sempre completa: `AndroidPlatform` a serializa (`wire`, com o horário local convertido em milissegundos por `chrono::Local`) para `RitmoBridge.scheduleAlarms`, e `AlarmScheduler` **substitui** o conjunto anterior no `AlarmManager`. O app também reagenda uma vez ao abrir (`run`, em `crates/ritmo/src/lib.rs`).
2. **Disparar.** `AlarmReceiver` pede o conteúdo ao Rust (`RitmoNative.describeAlarm`: título e se leva "Concluir"; `null` se o hábito já não existe), exibe a notificação (`Notifications`) e **reagenda por JNI** (`RitmoNative.reschedule(dbPath)`). O Rust abre o banco, monta um `App` com `SystemClock` e `AndroidPlatform` e chama `usecases::reminders::reschedule`. O receptor só exibe: a decisão de exibir é do domínio, tomada ao agendar.
3. **"Concluir".** `CompleteActionReceiver` chama `RitmoNative.completeHabit(dbPath, habitId)`: `usecases::reminders::complete_from_notification` grava `habit_log.value = 1` no dia local atual (o mesmo caso de uso do check, que já reagenda e vibra) e não desfaz se já estava marcado. Depois a notificação sai.
4. **Rolagem.** O domínio agenda só 24 horas; sem rolagem, um hábito semanal nunca entraria na janela. Cada disparo reagenda (passo 2) e, além disso, `AlarmScheduler` agenda um alarme de **rolagem** (`Wire.KIND_ROLL`) 23 horas à frente, que só reagenda. Ele sai uma hora antes de a janela acabar, e não depois do último alarme dela: assim a janela seguinte sempre começa antes de a anterior terminar, sem buraco.
5. **Boot e relógio.** `BootReceiver` reagenda em `BOOT_COMPLETED`, `TIME_SET`, `TIMEZONE_CHANGED`, `MY_PACKAGE_REPLACED` (o sistema pode descartar os alarmes ao atualizar o app) e na mudança da permissão de alarme exato.

Dois processos podem abrir o banco ao mesmo tempo (a UI e o receptor): o SQLite está em WAL, e cada lado usa a própria conexão (`rusqlite` espera até 5 segundos por bloqueio). Se o app estiver aberto quando alguém toca em "Concluir", a tela só vê a mudança na próxima leitura do banco.

Textos ([PROVISÓRIO](../pendencias.md#lembretes-titulos), lembretes.md, Em aberto 8): título do lembrete = nome do hábito, sem corpo; resumo do dia = `Resumo do dia`; sequência em risco = `Sequência em risco`. Canais ([PROVISÓRIO](../pendencias.md#android-canais)): `reminders` (hábitos) e `alerts` (resumo do dia e sequência em risco), ambos com importância padrão. Alarmes exatos quando o usuário permite, senão inexatos ([PROVISÓRIO](../pendencias.md#android-alarme-exato), ver Permissões e componentes).

### Decisão resolvida: como o receptor decide com o app fechado

"Só se ainda estiver pendente", "sequência em risco só se houver pendentes", a janela de não perturbe e a ação "Concluir" dependem do estado do banco. Escolha ([PROVISÓRIO](../pendencias.md#android-receptor-so-exibe)): **o Rust reagenda a cada mudança de estado e o receptor só exibe; para reagendar e para "Concluir", o receptor chama a biblioteca Rust por JNI.** Nenhuma regra é duplicada no Kotlin, e o Kotlin nunca abre o SQLite ([regra 5](estrutura-do-projeto.md)). A alternativa de o receptor consultar o SQLite direto foi descartada por duplicar a regra do domínio.

### Permissões e componentes no manifest

| Item | Regra |
|---|---|
| `POST_NOTIFICATIONS` | Android 13+. Permissão de tempo de execução pedida pela Activity (`RitmoBridge.requestNotificationPermission`, chamado por `Platform::request_notification_permission` ao ligar um aviso em Configurações; não espera a resposta, que aparece em `notifications_allowed`). A `MainActivity` não pede ao abrir o app. Se negada, o app continua funcionando e a tela de Configurações reflete que as notificações não serão exibidas (`Notifications.allowed`: falso se a permissão foi negada, se as notificações do app foram desligadas ou se o usuário silenciou os dois canais) |
| `RECEIVE_BOOT_COMPLETED` | Receptor de broadcast reagenda todos os alarmes após o reinício. Alarmes do sistema se perdem ao reiniciar. O `BootReceiver` é exportado, com filtro só para `BOOT_COMPLETED`, `TIME_SET`, `TIMEZONE_CHANGED`, `MY_PACKAGE_REPLACED` (atualizar o APK também descarta alarmes) e a mudança da permissão de alarme exato, e confere a ação antes de agir. `AlarmReceiver` e `CompleteActionReceiver` não são exportados |
| Canais de notificação | Obrigatórios a partir do Android 8. [PROVISÓRIO](../pendencias.md#android-canais): dois canais com importância padrão, `reminders` (lembretes de hábito) e `alerts` (resumo do dia e sequência em risco). Mudar a importância de um canal já criado não funciona, porque o usuário passa a controlá-la |
| Alarme exato ou inexato | [PROVISÓRIO](../pendencias.md#android-alarme-exato): `SCHEDULE_EXACT_ALARM`, a opção conservadora. `USE_EXACT_ALARM` é pré-concedida e o usuário não pode revogá-la, mas a política do Google Play a limita a apps de alarme e agenda, e um app de hábitos não se encaixa com clareza. `SCHEDULE_EXACT_ALARM` o usuário revoga, e no Android 14+ ela vem negada em instalação nova. O `AlarmScheduler` checa `canScheduleExactAlarms()`: com permissão, `setExactAndAllowWhileIdle`; sem, `setAndAllowWhileIdle` (inexato, pode atrasar minutos em modo Doze). Consequência: a pontualidade depende de o usuário ligar "Alarmes e lembretes" nas configurações do sistema. Em aberto: oferecer esse atalho na tela de Configurações (`ACTION_REQUEST_SCHEDULE_EXACT_ALARM`) |
| `VIBRATE` | Para "Vibração ao concluir" (`RitmoBridge.vibrate`, 30 ms, [PROVISÓRIO](../pendencias.md#android-manifest-outros)) |
| `INTERNET` | Nunca declarar |
| Permissões de armazenamento | Não declarar. Arquivos de backup passam pelo seletor de arquivos do sistema |
| `allowBackup` | `false`: o app é sem nuvem, e o backup automático do Android enviaria o banco ao Google |

O receptor de boot e o receptor de alarme são classes Kotlin do módulo Android, declaradas no `AndroidManifest.xml` do projeto Gradle. É essa exigência que levou ao `cargo-ndk` com Gradle, em vez de uma ferramenta de build só de Rust (decisão D9, [stack](stack.md)).

## Datas e virada do dia

- Trabalhar com a data local do aparelho (`chrono::Local`). Datas gravadas são o dia local em texto (`YYYY-MM-DD`) e nunca são convertidas por fuso ([banco](../dados/banco.md)).
- Os alarmes viram instantes por `chrono::Local` (`wire::local_epoch_millis`): horário que o fuso repete vale o primeiro; horário que não existe (início do horário de verão) vale uma hora depois.
- Virada do dia: recalcular o Dashboard quando o app volta ao primeiro plano.
- A decidir: se o app permanecer em primeiro plano durante a meia-noite, o handoff não define o que acontece. Opção a avaliar: agendar um recálculo para a meia-noite local.
- Mudança de fuso ou de hora do aparelho com o app fechado: `BootReceiver` reagenda os alarmes em `TIME_SET` e `TIMEZONE_CHANGED`.
- A confirmar em aparelho: que `chrono::Local` reflete o fuso configurado no Android. A conversão dos alarmes e a data de "hoje" dependem disso.
- O domínio não lê o relógio; recebe a data por parâmetro ([estrutura](estrutura-do-projeto.md)).

## Ícone adaptativo

1. Os arquivos de `android/res/drawable/*.xml` e `android/res/mipmap-anydpi-v26/*.xml` do handoff foram **copiados** para `android/app/src/main/res/`. O `ic_stat_ritmo.xml` (ícone pequeno das notificações, só alfa) é o mesmo desenho sem o recuo do ícone adaptativo; o Android rejeita notificação sem ícone pequeno.
2. No manifest: `android:icon="@mipmap/ic_launcher"` e `android:roundIcon="@mipmap/ic_launcher_round"`.
3. Sem PNGs legados: o `minSdk` 26 tem ícone adaptativo nativo (decisão D9, ver [decisoes](../decisoes.md)). O [assets/logo/playstore-512.svg](../ritmo-design-handoff/assets/logo/playstore-512.svg) não gera ícone de launcher.
4. Versão monocromática (`ic_launcher_monochrome.xml`) já vem no pacote para ícone temático. As notificações usam `ic_stat_ritmo` como ícone pequeno e na ação "Concluir" ([PROVISÓRIO](../pendencias.md#android-manifest-outros): um ícone próprio de notificação ainda não existe no handoff).
5. Não editar os arquivos dentro de `docs/ritmo-design-handoff/`. A cópia vive no `res/` do módulo Android em `android/`.

## Seletor de arquivos

Exportar e importar backup usam o seletor de arquivos do Android (DESIGN.md §6.10), pelo Storage Access Framework (`ACTION_CREATE_DOCUMENT` e `ACTION_OPEN_DOCUMENT`), no módulo Kotlin (`Picker`). O app não pede permissão de armazenamento. O banco vive no armazenamento interno do app. Regras do conteúdo em [backup](../dominio/backup.md) e [banco](../dados/banco.md).

O Rust entrega um arquivo temporário em `Platform::scratch_dir` (a pasta de cache do app) e o Kotlin o copia para o `content://` escolhido; na importação, copia o escolhido para o temporário. O MIME da exportação é `application/octet-stream` para o sistema não acrescentar extensão ao nome sugerido.

### O seletor roda fora da thread da UI

A implementação do Kotlin **espera o resultado com um trinco** (`CountDownLatch`), que `MainActivity.onActivityResult` libera: o seletor bloqueia a thread que o chama. **Na thread da UI isso travaria o app**, porque o `android-activity` (0.6.1, `native_activity/glue.rs`, `set_activity_state`) faz a thread Java principal esperar, em `onPause` e `onStop`, que a thread do app (a de `android_main`, onde roda o loop do Slint) confirme o novo estado. Ao abrir o seletor o sistema pausa a Activity; a thread do app estaria parada esperando o resultado, que só chega pela thread principal, que por sua vez espera a do app. Impasse até o sistema matar o app por ANR.

Por isso exportar e importar rodam em três etapas, e só a do meio sai da thread da UI:

1. Na thread da UI: `backup::start_export` copia o banco para o temporário (ou `backup::start_import` reserva o temporário).
2. Numa thread própria (`ritmo-seletor`): o seletor, por `Platform::background_picker`, um `BackupPicker` (`Send`) que o `AndroidPlatform` cria com a mesma `JavaVM` e o mesmo contexto. O `App` (não é `Sync`) e o banco ficam na thread da UI.
3. De volta à thread da UI, por `slint::invoke_from_event_loop`: `backup::finish_export` (apaga o temporário e grava `backup.last_at` se salvou) ou `backup::finish_import` (valida, troca o banco, reconstrói os alarmes). A tela mostra o resultado.

Quem faz isso é `with_picker` em `crates/ritmo-ui/src/screens/configuracoes.rs`. Enquanto um seletor está aberto, outro toque em Exportar ou Importar é ignorado. Sem `background_picker` (desktop, testes), as três etapas rodam seguidas na thread da UI (`backup::export_backup` e `backup::import_backup` fazem o mesmo de uma vez). Como proteção, o `AndroidPlatform` da UI ainda recusa o seletor se alguém o chamar na thread da UI (`BLOCKING_PICKER_ON_UI_THREAD = false`).

Testado no desktop: as duas etapas com o seletor em outra thread (`usecases::backup`, testes `*_in_two_steps_*`). O impasse foi deduzido da leitura do código do `android-activity` e do backend Android do Slint 1.19.1; a solução **não foi testada em aparelho** ([PROVISÓRIO](../pendencias.md#backup-android-picker)).

## O que não foi verificado

Esta máquina não tem Android SDK, NDK nem o alvo `aarch64-linux-android` do Rust ([pendência](../pendencias.md#android-nao-compilado)). O que isso significa:

| Item | Estado |
|---|---|
| Lado Rust no desktop: `DesktopPlatform` (cópia e escolha do backup mais recente), `wire`, `background`, casos de uso novos de `reminders.rs` | Testado (`cargo test`) |
| Código JNI do Rust (`android.rs`, `native.rs`) | **Compilado no host** com a feature `host-check` (`cargo check -p ritmo --features host-check`), que liga o crate `jni` fora do Android só para o compilador checar tipos e assinaturas. **Nunca compilado para o alvo Android nem executado** (`cfg(target_os = "android")`: `log_warning`, `ndk_context`, o ponto de entrada `platform()`) |
| Kotlin (todas as classes) e `AndroidManifest.xml`, Gradle | **Não compilados.** Escritos sem compilador; podem ter erros de sintaxe, de API ou de versão de plugin |
| Assinaturas JNI (`RitmoBridge`) e nomes dos símbolos (`RitmoNative`) | Conferidos à mão contra o Kotlin. Um erro de assinatura só aparece em tempo de execução, como `NoSuchMethodError` ou `UnsatisfiedLinkError` |
| `@JvmStatic external` em `object` gera método nativo estático | Suposição. O Rust declara o segundo argumento como `jobject`, que serve para método estático ou de instância |
| `ndk_context` guarda a `Application` (não a Activity) | Visto no código do `android-activity` 0.6.1. Por isso a ponte não depende da Activity para nada além do seletor e do pedido de permissão |
| `FindClass` de thread nativa não acha `RitmoBridge` | Contornado com o `ClassLoader` do contexto; não verificado em aparelho |
| Alarmes, notificações, canais, ação "Concluir", boot | Não testados em aparelho |
| Seletor de arquivos | Roda numa thread própria para evitar o impasse (ver acima); não testado em aparelho |
| Receptor em processo criado só para ele: carregar `libritmo.so` (Slint inclusive) e abrir o banco | Não testado. Não se sabe o custo de carregar a biblioteca inteira só para reagendar |
| `chrono::Local` no Android | A confirmar em aparelho |
| Reagir à troca de tema do sistema, ícones das barras do sistema, insets, botão voltar | Não implementados |

Para checar de novo o que o host consegue: `cargo check -p ritmo -p ritmo-android --features ritmo/host-check,ritmo-android/host-check --all-targets` e o mesmo com `clippy -- -D warnings`.

## Checklist do manifest

- [x] Sem `INTERNET`.
- [x] `minSdk` 26.
- [x] Activity é `NativeActivity` ou subclasse (`MainActivity`, com `android.app.lib_name` = `ritmo`).
- [x] `POST_NOTIFICATIONS`, `RECEIVE_BOOT_COMPLETED`, `VIBRATE` declaradas, mais `SCHEDULE_EXACT_ALARM` ([PROVISÓRIO](../pendencias.md#android-alarme-exato)).
- [x] `android:allowBackup="false"`.
- [x] Receptores de boot e de alarme declarados (e o da ação "Concluir").
- [x] Ícone e ícone redondo apontando para `@mipmap/ic_launcher` e `@mipmap/ic_launcher_round`, sem PNGs legados.
- [x] Nenhum `AppWidgetProvider`.
- [x] Sem permissões de armazenamento.

Os itens acima descrevem o arquivo; o manifest **não foi validado por uma compilação do Gradle**.
