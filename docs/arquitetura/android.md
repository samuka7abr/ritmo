# Integração com o Android

Regras para tudo que o Ritmo precisa do sistema Android e que não é Slint nem Rust puro: tema, insets, botão voltar, notificações e alarmes, datas, ícone e arquivos.

Fonte: [DESIGN.md §8](../ritmo-design-handoff/DESIGN.md), com §2.4, §4, §6.9 e §6.10. Ícone em [android/res](../ritmo-design-handoff/android/res/mipmap-anydpi-v26/ic_launcher.xml) no handoff.

O que é "a decidir" aqui depende de escolhas ainda abertas em [stack](stack.md).

## Projeto Android

Decisão D9 (ver [decisoes](../decisoes.md)):

- **`minSdk` 26** (Android 8). Todo aparelho suportado tem ícone adaptativo e canais de notificação.
- **Build.** `cargo-ndk` compila a biblioteca Rust (`cdylib` com `android_main`, Slint com `backend-android-activity-06`). O projeto Gradle em `android/` empacota o APK com as `.so` geradas e o código Kotlin ([estrutura](estrutura-do-projeto.md)).
- **Activity.** PROVISÓRIO: `MainActivity`, subclasse Kotlin de `NativeActivity`. A decisão D9 aceita a pura ou a subclasse; a subclasse permite pedir `POST_NOTIFICATIONS` em Kotlin sem mexer no manifest depois ([stack](stack.md)).
- **Módulo Kotlin.** Dentro do projeto Gradle: alarmes (`AlarmManager`), receptores (`BroadcastReceiver`, `BOOT_COMPLETED`) e notificações. O Rust o chama pelo crate `jni`. Código em `android/app/src/main/kotlin/app/ritmo/`.

### Escolhas do projeto Gradle

Fixadas por D9 (`minSdk`, build com `cargo-ndk` + Gradle, sem PNGs legados) ou pelo [stack](stack.md). As demais estão marcadas PROVISÓRIO: foram tomadas para deixar o projeto estruturado e podem ser trocadas sem decisão de arquitetura.

| Item | Escolha | Estado |
|---|---|---|
| `namespace` e `applicationId` | `app.ritmo` | PROVISÓRIO. Mudar depois de instalar o app em aparelho trata o APK como outro app |
| `minSdk` | 26 | Decisão D9 |
| `compileSdk` e `targetSdk` | 35 e 35 | PROVISÓRIO. Com 35 o Android 15 impõe borda a borda (ver Insets). O AGP 9.5 aceita até a API 37 |
| ABIs | `arm64-v8a` e `x86_64` | PROVISÓRIO. Aparelhos 64 bits e emulador. Sem `armeabi-v7a` (32 bits) nem `x86` |
| Activity | `MainActivity`, subclasse de `NativeActivity`, `android.app.lib_name = ritmo` (o `libritmo.so` do crate `ritmo`) | PROVISÓRIO |
| `launchMode` | `singleTask` | PROVISÓRIO. Tocar na notificação não cria outra Activity (e outra thread `android_main`) |
| `configChanges` | orientação, tamanho de tela, teclado, `uiMode`, densidade, fonte, idioma, direção de layout, cor | PROVISÓRIO. Evita recriar a Activity, o que reiniciaria o Rust. `uiMode` permite reagir ao tema do sistema sem recriar |
| Orientação | Não fixada | Em aberto em [escopo](../produto/escopo.md): o design cobre só retrato |
| `allowBackup` | `false` | PROVISÓRIO. O backup automático do Android envia dados à nuvem do Google, o que contraria "100% offline". O backup do app é exportar e importar arquivo |
| Alarme exato | `SCHEDULE_EXACT_ALARM`, com `canScheduleExactAlarms()` e queda para alarme inexato | PROVISÓRIO. Ver Permissões e componentes |
| Canais de notificação | Um (`reminders`, importância padrão) | PROVISÓRIO. Ver Permissões e componentes |
| Pedido de `POST_NOTIFICATIONS` | Ao abrir o app, em `MainActivity.onCreate` | PROVISÓRIO. A sugestão dos docs é pedir ao ligar o primeiro lembrete |
| Receptor de boot | Também reage a `MY_PACKAGE_REPLACED` e à mudança da permissão de alarme exato | PROVISÓRIO. Atualizar o APK descarta os alarmes |
| AGP, Gradle e Kotlin | AGP 9.5.1, Gradle 9.9.3, JDK 17 ou superior, Kotlin 2.2.10 (embutido no AGP) | PROVISÓRIO. Versões estáveis conferidas em developer.android.com e gradle.org em 2026-11-30; o projeto ainda não foi compilado |
| Dependências do módulo Kotlin | Nenhuma (nem AndroidX) | Só a plataforma Android. Nada de rede ou analytics |
| Assinatura do APK de distribuição | Não configurada | Em aberto. `assembleDebug` usa a chave de debug do AGP |

O AGP 9 compila Kotlin sozinho (Kotlin embutido): o projeto **não** aplica o plugin `org.jetbrains.kotlin.android`, e aplicá-lo faz o build falhar.

## Como buildar o APK

O script [`android/build-apk.sh`](../../android/build-apk.sh) faz os dois passos. Rode da raiz do repositório ou de qualquer pasta.

1. `cargo-ndk` compila o crate `ritmo` (`cdylib`, `libritmo.so`) para `arm64-v8a` e `x86_64` e copia as bibliotecas para `android/app/src/main/jniLibs/<abi>/` (pasta ignorada pelo git):

   ```bash
   cargo ndk -t arm64-v8a -t x86_64 -o android/app/src/main/jniLibs build -p ritmo --release
   ```

   O script acrescenta `--platform 26`, para alinhar o NDK ao `minSdk`.
2. O Gradle empacota o APK:

   ```bash
   cd android && ./gradlew assembleDebug
   ```

   Saída: `android/app/build/outputs/apk/debug/app-debug.apk`. Sem mudança em Rust, `android/build-apk.sh --skip-rust` pula o passo 1.

### Pré-requisitos

O script confere os itens abaixo e não instala nada.

| Item | Detalhe |
|---|---|
| Android SDK | Plataforma `android-35` e Build Tools 36.0.0 (exigência do AGP 9.5). `ANDROID_HOME` apontando para ele |
| Android NDK | De preferência r28c (`28.2.13676358`, padrão do AGP 9.5; o r28 alinha as `.so` em 16 KB). `ANDROID_NDK_HOME` apontando para ele |
| JDK | 17 ou superior |
| Rust | 1.95 ou superior, com `rustup target add aarch64-linux-android x86_64-linux-android` |
| `cargo-ndk` | `cargo install cargo-ndk --locked` |
| Wrapper do Gradle | O `gradle-wrapper.jar` binário não está no repositório. Gere uma vez, com um Gradle 9.x instalado: `cd android && gradle wrapper --gradle-version 9.9.3 --gradle-distribution-sha256-sum 4f2135b741f272acc88c168a52202a0a63fceee0cd61ee753da79694cd2b1e4b`. Cria `gradlew`, `gradlew.bat` e o jar, e mantém a versão de [`gradle-wrapper.properties`](../../android/gradle/wrapper/gradle-wrapper.properties) |

O crate `ritmo` precisa ser `cdylib` com `android_main` (Slint `backend-android-activity-06`); o nome da biblioteca tem de continuar `ritmo`, o mesmo do `android.app.lib_name` no manifest.

O build do Gradle baixa o AGP e o Kotlin Gradle plugin dos repositórios Maven; o app em si não tem dependências nem rede. Se o R8 for ligado no `release`, manter `android/app/proguard-rules.pro`: o Rust chama classes Kotlin por nome.

## Build no CI

Dois workflows do GitHub Actions em `.github/workflows/`:

- `ci.yml`: `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings` e `cargo test --workspace` no Ubuntu. Instala `libfontconfig-dev` e as libs de janela do Slint, e define `PKG_CONFIG_PATH` com o pkg-config do sistema: o `[env]` de `.cargo/config.toml` aponta para o stub de `tools/pkgconfig`, cujo link simbólico só existe no Fedora, e o cargo não sobrescreve variável já definida.
- `android.yml`: os mesmos passos do `build-apk.sh`. JDK 17, SDK com `platforms;android-35` e `build-tools;36.0.0`, NDK `28.2.13676358`, alvos `aarch64-linux-android` e `x86_64-linux-android`, `cargo-ndk`, depois `assembleDebug` e `assembleRelease` (não assinado). Sem `gradlew` no repositório, o Gradle 9.9.3 vem do `gradle/actions/setup-gradle`. Os APKs saem no artifact `ritmo-apk`.

Correções que o build Android exigiu:

| Problema | Correção |
|---|---|
| O `build.rs` do `i-slint-backend-android-activity` compila Java contra o `android.jar` e falha com "No Android platforms found": sem `ANDROID_JAR`, ele procura a plataforma de `ANDROID_PLATFORM` (26, vinda do `--platform` do `cargo-ndk`), que não está instalada | `ANDROID_JAR` aponta para `platforms/android-35/android.jar` (o `compileSdk`), no workflow e no `build-apk.sh` |

## Contrato JNI do módulo Kotlin

Métodos estáticos (`@JvmStatic` em `object`) chamados do Rust pelo crate `jni`. O primeiro argumento é sempre o `Context`, que o Rust já tem (`ndk_context::android_context().context()`). O mesmo `Context` serve nos receptores, que recebem o seu por parâmetro.

| Classe e método | Assinatura JNI |
|---|---|
| `app/ritmo/AlarmScheduler.schedule(context, id, triggerAtMillis, title, body)` | `(Landroid/content/Context;IJLjava/lang/String;Ljava/lang/String;)V` |
| `app/ritmo/AlarmScheduler.cancel(context, id)` | `(Landroid/content/Context;I)V` |
| `app/ritmo/AlarmScheduler.cancelAll(context)` | `(Landroid/content/Context;)V` |
| `app/ritmo/AlarmScheduler.canScheduleExact(context)` | `(Landroid/content/Context;)Z` |
| `app/ritmo/Notifications.areEnabled(context)` | `(Landroid/content/Context;)Z` |
| `app/ritmo/Notifications.show(context, id, title, body)` | `(Landroid/content/Context;ILjava/lang/String;Ljava/lang/String;)V` |

- `id`: `jint`. Identifica o alarme e a notificação; o Rust dá um id estável e único por disparo, e agendar de novo com o mesmo id substitui o anterior.
- `triggerAtMillis`: `jlong`, instante em milissegundos desde a época Unix. O Rust converte a data e a hora locais (`chrono::Local`).
- `title`, `body`: texto já formatado pelo Rust. O título do lembrete de hábito é o nome do hábito.
- Os alarmes são de um disparo só. Lembretes diários e por intervalo exigem que o Rust agende o próximo depois de cada exibição.
- `cancelAll` cancela os ids que o próprio `AlarmScheduler` guardou em `SharedPreferences` (o `AlarmManager` não cancela tudo de uma vez). Guarda só ids, nunca dados do banco.
- `Notifications.areEnabled` é falso se a permissão `POST_NOTIFICATIONS` foi negada, se as notificações do app foram desligadas ou se o usuário silenciou o canal. Serve à tela de Configurações.
- Armadilha: numa thread nativa (como `android_main`), `FindClass` usa o class loader do sistema e não acha classes do app. Carregue a classe com `context.getClassLoader().loadClass("app.ritmo.AlarmScheduler")` e guarde a referência global.
- Sentido inverso (Kotlin chama o Rust): ainda não existe. Os `TODO(D9)` em `AlarmReceiver` e `BootReceiver` marcam onde entra, depois da decisão pendente abaixo.

## Tema do sistema

- `Theme.dark` é definido pelo Rust a partir de `setting.theme` (`light`, `dark` ou `system`).
- Com `system`, ler o modo do Android e reagir a mudanças enquanto o app estiver aberto. Se o Slint 1.19.1 expuser o esquema de cores do sistema, usar isso; senão, ler `Configuration.uiMode` por JNI.
- O app pode estar em um tema diferente do sistema (usuário escolheu Escuro com o sistema Claro). A cor dos ícones da barra de status e da barra de gestos deve acompanhar o tema do app, não o do sistema, para não ficar ilegível. Aplicar por JNI.
- Light e Dark têm o mesmo layout; só trocam os tokens ([principios](../produto/principios.md)).

## Insets e bordas seguras

- Respeitar a barra de status no topo e a barra de gestos embaixo.
- A barra de navegação inferior (88 px) fica acima da área de gestos. O FAB sobe 30 px acima da barra.
- Telas empilhadas (sem barra inferior), sheets e diálogos também respeitam o inset inferior: botões fixos no rodapé (formulário, sheet de refeição) nunca ficam sob a barra de gestos.
- A partir do Android 15 o sistema impõe desenho de borda a borda para apps com `targetSdk` 35 ou superior. Tratar insets não é opcional.
- Se o Slint 1.19.1 não expuser os insets, obtê-los por JNI (`WindowInsets`) e entregá-los ao `.slint` por propriedades.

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

### Permissões e componentes no manifest

| Item | Regra |
|---|---|
| `POST_NOTIFICATIONS` | Android 13+. Permissão de tempo de execução pedida pela Activity. PROVISÓRIO: a `MainActivity` pede ao abrir o app; a sugestão é pedir ao ligar o primeiro lembrete, e `requestNotificationPermission()` já é um método público para o Rust chamar por JNI quando isso for decidido. Se negada, o app continua funcionando e a tela de Configurações deve refletir que as notificações não serão exibidas (`Notifications.areEnabled`) |
| `RECEIVE_BOOT_COMPLETED` | Receptor de broadcast reagenda todos os alarmes após o reinício. Alarmes do sistema se perdem ao reiniciar. O `BootReceiver` é exportado, com filtro só para `BOOT_COMPLETED`, `MY_PACKAGE_REPLACED` (atualizar o APK também descarta alarmes) e a mudança da permissão de alarme exato, e confere a ação antes de agir. O `AlarmReceiver` não é exportado |
| Canais de notificação | Obrigatórios a partir do Android 8. PROVISÓRIO: um canal só (`reminders`, importância padrão) para lembretes, resumo e sequência em risco. Dividir depois, por exemplo um canal para lembretes e outro para resumo e sequência, é barato (criar canal novo). Mudar a importância de um canal já criado não é, porque o usuário passa a controlá-la |
| Alarme exato ou inexato | PROVISÓRIO: `SCHEDULE_EXACT_ALARM`, a opção conservadora. `USE_EXACT_ALARM` é pré-concedida e o usuário não pode revogá-la, mas a política do Google Play a limita a apps de alarme e agenda, e um app de hábitos não se encaixa com clareza. `SCHEDULE_EXACT_ALARM` o usuário revoga, e no Android 14+ ela vem negada em instalação nova. O `AlarmScheduler` checa `canScheduleExactAlarms()`: com permissão, `setExactAndAllowWhileIdle`; sem, `setAndAllowWhileIdle` (inexato, pode atrasar minutos em modo Doze). Consequência: a pontualidade depende de o usuário ligar "Alarmes e lembretes" nas configurações do sistema. Em aberto: oferecer esse atalho na tela de Configurações (`ACTION_REQUEST_SCHEDULE_EXACT_ALARM`) |
| `VIBRATE` | Para "Vibração ao concluir" |
| `INTERNET` | Nunca declarar |
| Permissões de armazenamento | Não declarar. Arquivos de backup passam pelo seletor de arquivos do sistema |

O receptor de boot e o receptor de alarme são classes Kotlin do módulo Android, declaradas no `AndroidManifest.xml` do projeto Gradle. É essa exigência que levou ao `cargo-ndk` com Gradle, em vez de uma ferramenta de build só de Rust (decisão D9, [stack](stack.md)).

### Decisão pendente: como o receptor decide com o app fechado

"Só se ainda estiver pendente", "sequência em risco só se houver pendentes", a janela de não perturbar e a ação "Concluir" da notificação dependem do estado do banco quando o alarme dispara, com o app fechado.

| Opção | Efeito |
|---|---|
| Receptor chama a biblioteca Rust por JNI | Regra única no domínio. O receptor carrega a biblioteca nativa e consulta o banco |
| Receptor Kotlin consulta o SQLite direto | Duplica regra do domínio. Contraria a [regra 5 de dependência](estrutura-do-projeto.md) |
| App reagenda e cancela alarmes a cada mudança de estado, e o receptor só exibe | Receptor simples, mas o agendamento do dia seguinte e a ação "Concluir" ainda precisam alcançar o banco |

Escolher antes de implementar o item 10 de §9. A ação "Concluir" da notificação grava no banco, então qualquer opção precisa de acesso à persistência fora da UI.

Estado do esqueleto Kotlin: não assume nenhuma opção. O `AlarmReceiver` hoje exibe sempre a notificação que recebeu, e o `BootReceiver` só garante o canal. Os `TODO(D9)` nos dois marcam o ponto onde entra a chamada ao Rust por JNI, que é o caminho que a [regra 5](estrutura-do-projeto.md) permite. Nenhum receptor lê o SQLite.

## Datas e virada do dia

- Trabalhar com a data local do aparelho (`chrono::Local`). Datas gravadas são o dia local em texto (`YYYY-MM-DD`) e nunca são convertidas por fuso ([banco](../dados/banco.md)).
- Virada do dia: recalcular o Dashboard quando o app volta ao primeiro plano.
- A decidir: se o app permanecer em primeiro plano durante a meia-noite, o handoff não define o que acontece. Opção a avaliar: agendar um recálculo para a meia-noite local.
- A decidir: mudança de fuso ou de hora do aparelho com o app fechado muda a data local e o horário dos lembretes. Avaliar reagendar alarmes quando o sistema avisar (broadcasts de mudança de data, hora e fuso).
- A confirmar em aparelho: que `chrono::Local` reflete o fuso configurado no Android.
- O domínio não lê o relógio; recebe a data por parâmetro ([estrutura](estrutura-do-projeto.md)).

## Ícone adaptativo

1. Copiar `android/res/drawable/*.xml` e `android/res/mipmap-anydpi-v26/*.xml` do handoff para o `res/` do módulo Android em `android/`. Feito: cópia fiel em `android/app/src/main/res/`. O `ic_stat_ritmo.xml` (ícone pequeno das notificações, só alfa) é o mesmo desenho sem o recuo do ícone adaptativo; o Android rejeita notificação sem ícone pequeno.
2. No manifest: `android:icon="@mipmap/ic_launcher"` e `android:roundIcon="@mipmap/ic_launcher_round"`. Feito.
3. Sem PNGs legados: o `minSdk` 26 tem ícone adaptativo nativo (decisão D9, ver [decisoes](../decisoes.md)). O [assets/logo/playstore-512.svg](../ritmo-design-handoff/assets/logo/playstore-512.svg) não gera ícone de launcher.
4. Versão monocromática (`ic_launcher_monochrome.xml`) já vem no pacote para ícone temático.
5. Não editar os arquivos dentro de `docs/ritmo-design-handoff/`. A cópia vive no `res/` do módulo Android em `android/`.

## Seletor de arquivos

Exportar e importar backup usam o seletor de arquivos do Android (DESIGN.md §6.10), por JNI ou módulo Kotlin. O app não pede permissão de armazenamento. O banco vive no armazenamento interno do app. Regras do conteúdo em [backup](../dominio/backup.md) e [banco](../dados/banco.md).

## Checklist do manifest

- [ ] Sem `INTERNET`.
- [ ] `minSdk` 26.
- [ ] Activity é `NativeActivity` ou subclasse (hoje `MainActivity`).
- [ ] `POST_NOTIFICATIONS`, `RECEIVE_BOOT_COMPLETED`, `VIBRATE` declaradas, mais `SCHEDULE_EXACT_ALARM` (PROVISÓRIO).
- [ ] `android:allowBackup="false"`.
- [ ] Receptores de boot e de alarme declarados.
- [ ] Ícone e ícone redondo apontando para `@mipmap/ic_launcher` e `@mipmap/ic_launcher_round`, sem PNGs legados.
- [ ] Nenhum `AppWidgetProvider`.
