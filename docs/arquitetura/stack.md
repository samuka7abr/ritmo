# Stack

Fixa as tecnologias do Ritmo, a divisão de responsabilidades entre Rust, Slint e Android nativo, e lista as escolhas que o handoff não decide.

Fonte: [DESIGN.md §0, §8](../ritmo-design-handoff/DESIGN.md) e [README.md](../ritmo-design-handoff/README.md) do handoff.

## Decisões fixadas pelo handoff

| Item | Decisão | Onde está dito |
|---|---|---|
| Linguagem | Rust | DESIGN.md (cabeçalho) |
| UI | Slint, com `global Theme` e componentes em `.slint` | §0, §8 |
| Banco | SQLite local, esquema em [sql/schema.sql](../ritmo-design-handoff/sql/schema.sql) | §0, §6 |
| Plataforma e distribuição | Android, APK | §0 |
| Datas | Data local do aparelho com `chrono::Local` | §8 |
| Fontes | Inter e Space Grotesk, embutidas (`.ttf`, OFL) | §2.2, §8 |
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
- `components.slint` do handoff é um esqueleto não compilado: conferir contra a versão escolhida do Slint antes de construir telas sobre ele.

### Android nativo (JNI, Java ou Kotlin)

Não são capacidades do Slint nem do Rust puro. Detalhes em [android](android.md).

| Capacidade | Por que exige o Android | API |
|---|---|---|
| Lembretes e alarmes com o app fechado | Agendamento é do sistema | `AlarmManager` |
| Notificações | Idem | `NotificationManager`, canais de notificação |
| Reagendar após reinício | Exige um receptor de broadcast declarado no manifest, que é uma classe Java ou Kotlin | `RECEIVE_BOOT_COMPLETED`, `BroadcastReceiver` |
| Permissão de notificação (Android 13+) | Pedido em tempo de execução pela Activity | `POST_NOTIFICATIONS` |
| Tema do sistema, se o Slint da versão escolhida não expuser | Leitura do modo do sistema | `Configuration.uiMode` |
| Insets (barra de status e de gestos), se o Slint não expuser | Dimensões vêm do sistema | `WindowInsets` |
| Vibração ao concluir (§2.4, §5.6) | Serviço do sistema | `Vibrator` |
| Seletor de arquivos para exportar e importar (§6.10) | Seletor do sistema | Storage Access Framework |
| Ícone do app | Recursos do APK | `res/` |

## Decisões pendentes

Nenhuma destas está fixada pelo handoff. Registre a escolha aqui, com a data, no primeiro commit de código que a usar.

| Decisão | Opções conhecidas | Restrições e critérios |
|---|---|---|
| Versão do Slint | A definir | Precisa do backend Android. Preferir a que exponha o esquema de cores do sistema, insets e `stroke-line-cap` (anel de progresso, §8). Confirmar se o `components.slint` compila |
| Renderizador do Slint | Software, FemtoVG, Skia | Desempenho do anel e dos gráficos em aparelho de entrada. Tamanho do APK |
| Crate de SQLite | `rusqlite` (com SQLite embutido via feature `bundled`), `sqlx`, `diesel` | Compilar para Android; `PRAGMA foreign_keys` por conexão; modo WAL; API de backup. Sem necessidade de async (banco local) |
| Execução das migrations | `rusqlite_migration`, `refinery`, `sqlx migrate`, runner próprio | Ligação com a tabela `schema_version` do schema.sql. Ver [banco](../dados/banco.md) |
| Build do APK | `cargo-apk`, `xbuild`, `cargo-ndk` + projeto Gradle | Precisa empacotar classes Java ou Kotlin (receptores de alarme e boot), `res/` do ícone e o `AndroidManifest`. Verificar se a ferramenta compila e empacota código Java ou Kotlin; se não, não atende a [android](android.md) sozinha |
| Ponte JNI | Crate `jni` com `ndk-context` ou `android-activity`; módulo Kotlin com API mínima chamada via JNI | Quanto código Android fica em Rust e quanto em Kotlin. Ver [android](android.md) |
| Versão mínima e alvo do Android (`minSdk`, `targetSdk`) e ABIs | A definir | O design prevê PNG de ícone para Android anterior ao 8 e `POST_NOTIFICATIONS` no 13+ |
| Edição do Rust e versão mínima do compilador | A definir | Compatibilidade com a versão escolhida do Slint |
| Serialização (payload de template, dump de backup) | `serde` com `serde_json` | O formato do payload de template não está definido. Ver [banco](../dados/banco.md) |
| Formato de exportação do backup | Cópia do arquivo SQLite ou dump JSON (o DESIGN.md diz "ou") | Ver [backup](../dominio/backup.md) |
| Modelo de threads | Tudo na thread de UI, ou escrita e consultas pesadas em thread própria | Ver [performance](performance.md) |

## Restrições para qualquer escolha

- Nenhuma dependência que use rede, telemetria ou atualização automática.
- Nenhuma fonte do sistema: Inter e Space Grotesk embutidas.
- Nenhum hex solto em `.slint`: tudo por `Theme`, gerado a partir de [tokens.json](../ritmo-design-handoff/tokens/tokens.json).
- Toda escolha acima deve funcionar em compilação cruzada para Android a partir do ambiente de desenvolvimento.
- Rodar a UI no desktop para iterar mais rápido é permitido como ferramenta de desenvolvimento, nunca como alvo do produto. A ponte Android tem implementação neutra fora do Android ([estrutura do projeto](estrutura-do-projeto.md)).
