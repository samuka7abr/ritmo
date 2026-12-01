# Stack

Fixa as tecnologias, ferramentas e versões do Ritmo, a divisão de responsabilidades entre Rust, Slint e Android nativo, e lista as escolhas ainda pendentes.

Fonte: [DESIGN.md §0, §8](../ritmo-design-handoff/DESIGN.md) e [README.md](../ritmo-design-handoff/README.md) do handoff, e a decisão D9 em [decisoes](../decisoes.md).

## Decisões fixadas pelo handoff

| Item | Decisão | Onde está dito |
|---|---|---|
| Linguagem | Rust | DESIGN.md (cabeçalho) |
| UI | Slint, com `global Theme` e componentes em `.slint` | §0, §8 |
| Banco | SQLite local, esquema em [sql/schema.sql](../ritmo-design-handoff/sql/schema.sql) | §0, §6 |
| Plataforma e distribuição | Android, APK | §0 |
| Datas | Data local do aparelho com `chrono::Local` | §8 |
| Fontes | Inter e Space Grotesk, embutidas (`.ttf`, OFL), em `assets/fonts/` (decisão D13, ver [decisoes](../decisoes.md)) | §2.2, §8 |
| Ícones | SVG de traço com `Image { colorize }` | §8 |
| Tema | `Theme.dark` definido pelo Rust a partir de `setting.theme` | §8 |
| Rede | Nenhuma | §1, princípio 5 |

## O que vive em cada lugar

### Rust

- Domínio: programação, progresso, estado, dia, sequência, agregação de nutrientes, conversões de unidade ([dominio](../dominio/programacao.md)).
- Persistência: SQLite, migrations, consultas, agregados diários.
- Casos de uso: o que cada toque faz (registrar água, marcar subtarefa, concluir hábito) e o que precisa ser recalculado depois.
- Preparação de dados para a tela: formatação pt-BR ("1.480", data por extenso, saudação por período) e estruturas já prontas para o Slint.
- Estado de navegação (pilha de sheet, diálogo e tela) e tema efetivo.
- Cálculo do que deve ser agendado como lembrete. O agendamento em si é Android (abaixo).
- Backup (leitura, escrita e validação do arquivo) e seed de desenvolvimento.

### Slint

- Layout, componentes, `Theme`, animações e ícones.
- Propriedades e callbacks. As telas recebem dados prontos e emitem eventos.
- Nenhuma regra de negócio, nenhuma consulta e nenhuma conta de progresso ou sequência em `.slint`.
- `components.slint` do handoff é um esqueleto não compilado: compilar contra o Slint 1.19.1 e corrigir o que quebrar antes de construir telas sobre ele (decisão D10, ver [decisoes](../decisoes.md), e [fluxo de trabalho](../convencoes/fluxo-de-trabalho.md)).

### Android nativo (módulo Kotlin e JNI)

Não são capacidades do Slint nem do Rust puro. Ficam em um módulo Kotlin do projeto Gradle, chamado do Rust pelo crate `jni` (decisão D9). Detalhes em [android](android.md).

| Capacidade | Por que exige o Android | API |
|---|---|---|
| Lembretes e alarmes com o app fechado | Agendamento é do sistema | `AlarmManager` |
| Notificações | Idem | `NotificationManager`, canais de notificação |
| Reagendar após reinício | Exige um receptor de broadcast declarado no manifest, que é uma classe Kotlin | `RECEIVE_BOOT_COMPLETED`, `BroadcastReceiver` |
| Permissão de notificação (Android 13+) | Pedido em tempo de execução pela Activity | `POST_NOTIFICATIONS` |
| Tema do sistema, se o Slint 1.19.1 não expuser | Leitura do modo do sistema | `Configuration.uiMode` |
| Insets (barra de status e de gestos), se o Slint 1.19.1 não expuser | Dimensões vêm do sistema | `WindowInsets` |
| Vibração ao concluir (§2.4, §5.6) | Serviço do sistema | `Vibrator` |
| Seletor de arquivos para exportar e importar (§6.10) | Seletor do sistema | Storage Access Framework |
| Ícone do app | Recursos do APK | `res/` do módulo Android |

## Ferramentas e versões

Decisão D9 (ver [decisoes](../decisoes.md)). Fonte: documentação do Slint 1.19.1 para Android e crates.io, consultados em 2026-11-30.

| Item | Decisão |
|---|---|
| Slint | `=1.19.1` (versão exata), feature `backend-android-activity-06`. O crate de composição é `cdylib` com `android_main` |
| Rust | Toolchain 1.95 ou superior, edition 2024 (exigência do Slint 1.19) |
| SQLite | `rusqlite` com a feature `bundled` |
| Migrations | `rusqlite_migration` 2.x, versão em `PRAGMA user_version`. A tabela `schema_version` do schema.sql não existe no app ([banco](../dados/banco.md)) |
| Build do APK | `cargo-ndk` compila a biblioteca; um projeto Gradle empacota o APK, porque o app precisa de código Kotlin (receptores de alarme e de boot). A Activity é `NativeActivity` ou uma subclasse |
| `minSdk` | 26 (Android 8). Ícone adaptativo nativo, sem PNGs legados |
| Alarmes e notificações | Módulo Kotlin no projeto Gradle (`AlarmManager`, `BroadcastReceiver`, `BOOT_COMPLETED`), chamado do Rust pelo crate `jni` |

Trocar qualquer um destes itens exige decisão do usuário e atualização desta tabela. Subir o Slint, em particular, é decisão explícita: a versão é fixada com `=`.

## Decisões pendentes

Nenhuma destas está fixada pelo handoff nem pelas decisões. Registre a escolha aqui, com a data, no primeiro commit de código que a usar.

| Decisão | Opções conhecidas | Restrições e critérios |
|---|---|---|
| Capacidades do Slint 1.19.1 | Esquema de cores do sistema, insets e `stroke-line-cap` (anel de progresso, §8) | Confirmar quais a versão fixada expõe. O que faltar vai para o módulo Kotlin (tema, insets) ou para alternativa visual (anel) |
| Renderizador do Slint | Software, FemtoVG, Skia | Desempenho do anel e dos gráficos em aparelho de entrada. Tamanho do APK |
| `targetSdk` e ABIs | [PROVISÓRIO](../pendencias.md#android-sdk-abis): `targetSdk` 35 (`compileSdk` 35) e ABIs `arm64-v8a` e `x86_64` | O `minSdk` é 26 (acima). `POST_NOTIFICATIONS` no Android 13+ e borda a borda imposta com `targetSdk` 35+ ([android](android.md)). Sem `armeabi-v7a` nem `x86`. Confirmar com o usuário antes do primeiro APK distribuído |
| Activity | `NativeActivity` pura ou subclasse Kotlin (a decisão D9 aceita as duas) | **[PROVISÓRIO](../pendencias.md#android-activity-subclasse): subclasse** (`MainActivity`), para receber o resultado do seletor de arquivos e pedir a permissão de notificações. Ver [android](android.md) |
| Como o receptor Kotlin alcança o banco com o app fechado | Receptor chama a biblioteca Rust por JNI, ou outra opção | **[PROVISÓRIO](../pendencias.md#android-receptor-so-exibe): o receptor chama o Rust por JNI** para reagendar e para "Concluir"; o Rust reagenda a cada mudança. Ver [android](android.md) |
| Serialização (payload de template, dump de backup) | `serde` com `serde_json` | O formato do payload de template não está definido. Ver [banco](../dados/banco.md) |
| Formato de exportação do backup | Cópia do arquivo SQLite ou dump JSON (o DESIGN.md diz "ou") | Ver [backup](../dominio/backup.md) |
| Modelo de threads | Tudo na thread de UI, ou escrita e consultas pesadas em thread própria | Ver [performance](performance.md) |

## Restrições para qualquer escolha

- Nenhuma dependência que use rede, telemetria ou atualização automática.
- Nenhuma fonte do sistema: Inter e Space Grotesk embutidas.
- Nenhum hex solto em `.slint`: tudo por `Theme`, gerado a partir de [tokens.json](../ritmo-design-handoff/tokens/tokens.json).
- Toda escolha acima deve funcionar em compilação cruzada para Android a partir do ambiente de desenvolvimento.
- Rodar a UI no desktop para iterar mais rápido é permitido como ferramenta de desenvolvimento, nunca como alvo do produto. A ponte Android tem implementação neutra fora do Android ([estrutura do projeto](estrutura-do-projeto.md)).
