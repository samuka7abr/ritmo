# Integração com o Android

Regras para tudo que o Ritmo precisa do sistema Android e que não é Slint nem Rust puro: tema, insets, botão voltar, notificações e alarmes, datas, ícone e arquivos.

Fonte: [DESIGN.md §8](../ritmo-design-handoff/DESIGN.md), com §2.4, §4, §6.9 e §6.10. Ícone em [android/res](../ritmo-design-handoff/android/res/mipmap-anydpi-v26/ic_launcher.xml) no handoff.

> **Estado da ponte (onda 2).** O código da ponte existe e o lado Rust passa em teste no desktop, mas **nada do que é específico do Android foi compilado nem executado**: faltavam o SDK e o NDK. Veja [O que não foi verificado](#o-que-não-foi-verificado) antes de confiar em qualquer item marcado como pronto. O que foi escolhido sem decisão do usuário está marcado com PROVISÓRIO.

## Projeto Android

Decisão D9 (ver [decisoes](../decisoes.md)):

- **`minSdk` 26** (Android 8). Todo aparelho suportado tem ícone adaptativo e canais de notificação. `targetSdk` e `compileSdk` 35.
- **Build.** `cargo-ndk` compila a biblioteca Rust (`cdylib` `libritmo.so`, com `android_main`, Slint com `backend-android-activity-06`). O projeto Gradle em [`android/`](../../android/README.md) empacota o APK com as `.so` geradas e o código Kotlin ([estrutura](estrutura-do-projeto.md)). Comandos em `android/README.md`.
- **Activity.** `xyz.ritmo.app.MainActivity`, subclasse de `NativeActivity` (PROVISÓRIO, resolve a pendência de [stack](stack.md)). A subclasse existe só para guardar a instância atual e receber `onActivityResult` (seletor de arquivos). Nenhuma regra mora nela.
- **Módulo Kotlin.** Pacote `xyz.ritmo.app`, dentro do projeto Gradle, sem dependências de biblioteca. O Rust o chama pelo crate `jni`.

### Quem fala com quem

```
Rust (thread da UI) --JNI--> RitmoBridge (Kotlin, métodos estáticos)   porta `Platform`
Receptores Kotlin  --JNI--> RitmoNative (Rust, crates/ritmo/src/native.rs)   reagendar, "Concluir", texto
```

| Peça | Onde | Papel |
|---|---|---|
| `AndroidPlatform` | `crates/ritmo-android/src/android.rs` | Implementa `Platform` chamando `RitmoBridge` |
| `DesktopPlatform` | `crates/ritmo-android/src/desktop.rs` | Implementação de desenvolvimento fora do Android (PROVISÓRIO) |
| `wire` | `crates/ritmo-android/src/wire.rs` e `Wire.kt` | Formato texto de troca (agenda e conteúdo). Espelhado nos dois lados |
| `background` | `crates/ritmo/src/background.rs` | Abre o banco e usa os casos de uso, sem UI. Testado no desktop |
| `native` | `crates/ritmo/src/native.rs` | Símbolos JNI `Java_xyz_ritmo_app_RitmoNative_*` (só adaptam argumentos) |
| `RitmoBridge`, `AlarmScheduler`, `Notifications`, `Picker` | `android/app/src/main/kotlin/xyz/ritmo/app/` | Lado Kotlin da ponte |
| `AlarmReceiver`, `BootReceiver`, `CompleteActionReceiver` | idem | Receptores de broadcast |

Os símbolos JNI ficam em `crates/ritmo` (e não em `ritmo-android`) por dois motivos: precisam abrir o banco, e a ponte Android não conhece SQLite ([regras 5 e 6](estrutura-do-projeto.md)); e o símbolo `#[no_mangle]` vive no próprio `cdylib`, sem depender de o linker exportar símbolos de uma biblioteca estática.

Detalhes da chamada JNI (`android.rs`): a `JavaVM` e o contexto vêm de `ndk_context` na UI e dos argumentos da chamada nos receptores (o processo pode ter nascido só para o receptor); a classe `RitmoBridge` é achada pelo `ClassLoader` do contexto (o `FindClass` de uma thread nativa só vê classes do sistema); cada chamada abre um quadro de referências locais (a thread da UI nunca volta ao Java); exceção Java vira `AppError::Platform` com o texto da exceção.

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
- A decidir: como o Slint 1.19.1 (`backend-android-activity-06`) entrega o evento de voltar. Verificar se chega ao Rust; se não, tratar na Activity (Kotlin) e repassar ao Rust por JNI.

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

### Como funciona (PROVISÓRIO)

1. **Agendar.** Toda mudança que altera os lembretes ou o estado do dia chama `usecases::reminders::refresh`, que reconstrói a lista das próximas 24 horas (`schedule_alarms` do domínio já aplica ativo, `only_if_pending`, dia programado e não perturbe) e a entrega a `Platform::schedule_alarms`. A lista é sempre completa: `AndroidPlatform` a serializa (`wire`, com o horário local convertido em milissegundos por `chrono::Local`) para `RitmoBridge.scheduleAlarms`, e `AlarmScheduler` **substitui** o conjunto anterior no `AlarmManager`. O app também reagenda uma vez ao abrir (`run`, em `crates/ritmo/src/lib.rs`).
2. **Disparar.** `AlarmReceiver` pede o conteúdo ao Rust (`RitmoNative.describeAlarm`: título e se leva "Concluir"; `null` se o hábito já não existe), exibe a notificação (`Notifications`) e **reagenda por JNI** (`RitmoNative.reschedule(dbPath)`). O Rust abre o banco, monta um `App` com `SystemClock` e `AndroidPlatform` e chama `usecases::reminders::reschedule`. O receptor só exibe: a decisão de exibir é do domínio, tomada ao agendar.
3. **"Concluir".** `CompleteActionReceiver` chama `RitmoNative.completeHabit(dbPath, habitId)`: `usecases::reminders::complete_from_notification` grava `habit_log.value = 1` no dia local atual (o mesmo caso de uso do check, que já reagenda e vibra) e não desfaz se já estava marcado. Depois a notificação sai.
4. **Rolagem.** O domínio agenda só 24 horas; sem rolagem, um hábito semanal nunca entraria na janela. Cada disparo reagenda (passo 2) e, além disso, `AlarmScheduler` agenda um alarme de **rolagem** (`Wire.KIND_ROLL`) 23 horas à frente, que só reagenda. Ele sai uma hora antes de a janela acabar, e não depois do último alarme dela: assim a janela seguinte sempre começa antes de a anterior terminar, sem buraco.
5. **Boot e relógio.** `BootReceiver` reagenda em `BOOT_COMPLETED`, `TIME_SET`, `TIMEZONE_CHANGED` e `MY_PACKAGE_REPLACED` (esta última acrescentada: o sistema pode descartar os alarmes ao atualizar o app).

Dois processos podem abrir o banco ao mesmo tempo (a UI e o receptor): o SQLite está em WAL, e cada lado usa a própria conexão (`rusqlite` espera até 5 segundos por bloqueio). Se o app estiver aberto quando alguém toca em "Concluir", a tela só vê a mudança na próxima leitura do banco.

Textos (PROVISÓRIO, lembretes.md, Em aberto 8): título do lembrete = nome do hábito, sem corpo; resumo do dia = `Resumo do dia`; sequência em risco = `Sequência em risco`. Canais (PROVISÓRIO): `lembretes` (hábitos) e `avisos` (resumo do dia e sequência em risco), ambos com importância padrão. Alarmes **inexatos** (PROVISÓRIO): `setAndAllowWhileIdle`, sem permissão extra; o sistema pode atrasar o disparo. Alarme exato exigiria `SCHEDULE_EXACT_ALARM` ou `USE_EXACT_ALARM` no Android 12+, e não foi pedido.

### Decisão resolvida: como o receptor decide com o app fechado

"Só se ainda estiver pendente", "sequência em risco só se houver pendentes", a janela de não perturbe e a ação "Concluir" dependem do estado do banco. Escolha (PROVISÓRIO): **o Rust reagenda a cada mudança de estado e o receptor só exibe; para reagendar e para "Concluir", o receptor chama a biblioteca Rust por JNI.** Nenhuma regra é duplicada no Kotlin, e o Kotlin nunca abre o SQLite ([regra 5](estrutura-do-projeto.md)). A alternativa de o receptor consultar o SQLite direto foi descartada por duplicar a regra do domínio.

### Permissões e componentes no manifest

| Item | Regra |
|---|---|
| `POST_NOTIFICATIONS` | Android 13+. Permissão de tempo de execução pedida pela Activity (`RitmoBridge.requestNotificationPermission`, chamado por `Platform::request_notification_permission` ao ligar um aviso em Configurações; não espera a resposta, que aparece em `notifications_allowed` = `NotificationManager.areNotificationsEnabled`). Se negada, o app continua funcionando e a tela de Configurações reflete que as notificações não serão exibidas |
| `RECEIVE_BOOT_COMPLETED` | Receptor de broadcast reagenda todos os alarmes após o reinício. Alarmes do sistema se perdem ao reiniciar |
| Canais de notificação | Obrigatórios a partir do Android 8. Dois (PROVISÓRIO): `lembretes` e `avisos` |
| Alarme exato ou inexato | Inexato, `setAndAllowWhileIdle` (PROVISÓRIO). Sem `SCHEDULE_EXACT_ALARM` |
| `VIBRATE` | Para "Vibração ao concluir" (`RitmoBridge.vibrate`, 30 ms, PROVISÓRIO) |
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

1. Os arquivos de `android/res/drawable/*.xml` e `android/res/mipmap-anydpi-v26/*.xml` do handoff foram **copiados** para `android/app/src/main/res/`.
2. No manifest: `android:icon="@mipmap/ic_launcher"` e `android:roundIcon="@mipmap/ic_launcher_round"`.
3. Sem PNGs legados: o `minSdk` 26 tem ícone adaptativo nativo (decisão D9, ver [decisoes](../decisoes.md)). O [assets/logo/playstore-512.svg](../ritmo-design-handoff/assets/logo/playstore-512.svg) não gera ícone de launcher.
4. Versão monocromática (`ic_launcher_monochrome.xml`) já vem no pacote para ícone temático. As notificações a usam como ícone pequeno (PROVISÓRIO: o glifo ocupa a área segura do ícone adaptativo e sai pequeno; um ícone próprio de notificação ainda não existe no handoff).
5. Não editar os arquivos dentro de `docs/ritmo-design-handoff/`. A cópia vive no `res/` do módulo Android em `android/`.

## Seletor de arquivos

Exportar e importar backup usam o seletor de arquivos do Android (DESIGN.md §6.10), pelo Storage Access Framework (`ACTION_CREATE_DOCUMENT` e `ACTION_OPEN_DOCUMENT`), no módulo Kotlin (`Picker`). O app não pede permissão de armazenamento. O banco vive no armazenamento interno do app. Regras do conteúdo em [backup](../dominio/backup.md) e [banco](../dados/banco.md).

O Rust entrega um arquivo temporário em `Platform::scratch_dir` (a pasta de cache do app) e o Kotlin o copia para o `content://` escolhido; na importação, copia o escolhido para o temporário. O MIME da exportação é `application/octet-stream` para o sistema não acrescentar extensão ao nome sugerido.

### Pendente: o seletor bloqueia a thread que o chama, e a UI não pode ser essa thread

A porta é síncrona (`save_backup_file` e `open_backup_file` devolvem o resultado) e a implementação do Kotlin **espera o resultado com um trinco** (`CountDownLatch`), que `MainActivity.onActivityResult` libera. Isso funciona para quem não é a thread da UI do Rust. **Na thread da UI trava o app**, porque o `android-activity` (0.6.1, `native_activity/glue.rs`, `set_activity_state`) faz a thread Java principal esperar, em `onPause` e `onStop`, que a thread do app (a de `android_main`, onde roda o loop do Slint e onde Configurações chama `export_backup`) confirme o novo estado. Ao abrir o seletor o sistema pausa a Activity; a thread do app está parada esperando o resultado, que só chega pela thread principal, que por sua vez espera a do app. Impasse até o sistema matar o app por ANR.

Por isso `AndroidPlatform` hoje **recusa** o seletor na thread da UI (`AppError::Platform`, constante `BLOCKING_PICKER_ON_UI_THREAD = false`): exportar e importar backup **não funcionam no Android** até que uma destas mudanças seja feita (ambas fora dos arquivos da ponte, então dependem do orquestrador):

1. Rodar `export_backup` e `import_backup` fora da thread da UI (uma thread de trabalho com o próprio `App`, e devolver o resultado à UI com `slint::invoke_from_event_loop`). A importação troca o banco da conexão aberta, então a conexão da UI precisa participar; é o caminho mais invasivo.
2. Tornar a porta assíncrona: `save_backup_file` e `open_backup_file` devolvem "pendente" e um evento de conclusão chega depois, pela thread da UI, para os casos de uso gravarem `backup.last_at` ou importarem o arquivo. A Configurações teria de tratar o estado "aguardando o seletor".

Com uma delas feita, mudar a constante para `true` ativa o comportamento já implementado no Kotlin. Isto foi deduzido da leitura do código do `android-activity` e do backend Android do Slint 1.19.1, e **não foi testado em aparelho**.

## O que não foi verificado

Esta máquina não tem Android SDK, NDK nem o alvo `aarch64-linux-android` do Rust. O que isso significa:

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
| Seletor de arquivos | Impasse previsto, ver acima |
| Receptor em processo criado só para ele: carregar `libritmo.so` (Slint inclusive) e abrir o banco | Não testado. Não se sabe o custo de carregar a biblioteca inteira só para reagendar |
| `chrono::Local` no Android | A confirmar em aparelho |
| Reagir à troca de tema do sistema, ícones das barras do sistema, insets, botão voltar | Não implementados |

Para checar de novo o que o host consegue: `cargo check -p ritmo -p ritmo-android --features ritmo/host-check,ritmo-android/host-check --all-targets` e o mesmo com `clippy -- -D warnings`.

## Checklist do manifest

- [x] Sem `INTERNET`.
- [x] `minSdk` 26.
- [x] Activity é `NativeActivity` ou subclasse (`MainActivity`, com `android.app.lib_name` = `ritmo`).
- [x] `POST_NOTIFICATIONS`, `RECEIVE_BOOT_COMPLETED`, `VIBRATE` declaradas.
- [x] Receptores de boot e de alarme declarados (e o da ação "Concluir").
- [x] Ícone e ícone redondo apontando para `@mipmap/ic_launcher` e `@mipmap/ic_launcher_round`, sem PNGs legados.
- [x] Nenhum `AppWidgetProvider`.
- [x] Sem permissões de armazenamento e sem `SCHEDULE_EXACT_ALARM`.

Os itens acima descrevem o arquivo; o manifest **não foi validado por uma compilação do Gradle**.
