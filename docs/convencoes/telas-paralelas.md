# Telas em paralelo

Como o código das telas está dividido: o que é de cada tela, o que é compartilhado e as regras para mexer no compartilhado. A divisão nasceu para várias sessões implementarem telas ao mesmo tempo (onda 2, grupos S1–S4) e continua valendo para qualquer mudança.

Fonte: [navegacao.md](../telas/navegacao.md), [slint.md](slint.md), [estrutura-do-projeto.md](../arquitetura/estrutura-do-projeto.md).

## Estado atual

Todas as telas da tabela abaixo estão integradas na `main`, com dados reais e sem placeholder: Dashboard, Estado vazio, Dia completo, Sheet Novo hábito, Formulário de hábito, Treino, Hidratação, Alimentação, Sheet Nova refeição, Hábitos, Detalhe do hábito, Sheet Ações do hábito, Diálogo de exclusão, Calendário, Analytics e Configurações. O que cada uma decidiu sem confirmação do usuário está em [pendencias.md](../pendencias.md).

## Estrutura de uma tela

- `ui/screens/<tela>.slint`: o `<Tela>State` (global com propriedades que o Rust preenche e callbacks de intenção da tela) e o `<Tela>Screen` (componente que lê só o seu State e o `Nav`);
- `crates/ritmo-ui/src/screens/<tela>.rs`: `bind(ctx)` (liga os callbacks do State) e `refresh(ctx, ...)` (preenche o State);
- a ligação nos arquivos compartilhados (`ui/app.slint`, `screens/mod.rs`).

Fluxo de uma tela: o `Navigator` (Rust) decide a rota → `screens::refresh` preenche o State da camada visível → o `Nav` (global Slint) é escrito → `app.slint` mostra a tela. O `.slint` só exibe e emite callbacks; regra de negócio entra por caso de uso em `ritmo-app`.

## Tela → arquivos que são dela

| Tela | Slint | Rust (UI) | Casos de uso (`ritmo-app/src/usecases/`) | Spec |
|---|---|---|---|---|
| Dashboard | `ui/screens/dashboard.slint` | `crates/ritmo-ui/src/screens/dashboard.rs` | `dashboard.rs` | [dashboard.md](../telas/dashboard.md) |
| Estado vazio | `ui/screens/vazio.slint` | `.../screens/vazio.rs` | `dashboard.rs` | [estados-especiais.md](../telas/estados-especiais.md) |
| Dia completo | `ui/screens/dia-completo.slint` | `.../screens/dia_completo.rs` | `dashboard.rs` | [estados-especiais.md](../telas/estados-especiais.md) |
| Hábitos | `ui/screens/habitos.slint` | `.../screens/habitos.rs` | `habits.rs` | [habitos.md](../telas/habitos.md) |
| Detalhe do hábito | `ui/screens/detalhe-do-habito.slint` | `.../screens/detalhe_do_habito.rs` | `habits.rs` | [detalhe-do-habito.md](../telas/detalhe-do-habito.md) |
| Formulário de hábito | `ui/screens/formulario-de-habito.slint` | `.../screens/formulario_de_habito.rs` | `habits.rs` | [formulario-de-habito.md](../telas/formulario-de-habito.md) |
| Sheet Novo hábito | `ui/screens/sheet-novo-habito.slint` | `.../screens/sheet_novo_habito.rs` | `habits.rs` | [sheet-novo-habito.md](../telas/sheet-novo-habito.md) |
| Sheet Ações do hábito | `ui/screens/menu-do-habito.slint` | `.../screens/menu_do_habito.rs` | `habits.rs` | [estados-especiais.md](../telas/estados-especiais.md) |
| Diálogo de exclusão | `ui/screens/confirmar-exclusao.slint` | `.../screens/confirmar_exclusao.rs` | `habits.rs` | [estados-especiais.md](../telas/estados-especiais.md) |
| Treino | `ui/screens/treino.slint` | `.../screens/treino.rs` | `workout.rs` | [treino.md](../telas/treino.md) |
| Alimentação | `ui/screens/alimentacao.slint` | `.../screens/alimentacao.rs` | `nutrition.rs` | [alimentacao.md](../telas/alimentacao.md) |
| Sheet Nova refeição | `ui/screens/sheet-nova-refeicao.slint` | `.../screens/sheet_nova_refeicao.rs` | `nutrition.rs` | [sheet-nova-refeicao.md](../telas/sheet-nova-refeicao.md) |
| Hidratação | `ui/screens/hidratacao.slint` | `.../screens/hidratacao.rs` | `water.rs` | [hidratacao.md](../telas/hidratacao.md) |
| Calendário | `ui/screens/calendario.slint` | `.../screens/calendario.rs` | `calendar.rs` | [calendario.md](../telas/calendario.md) |
| Analytics | `ui/screens/analytics.slint` | `.../screens/analytics.rs` | `analytics.rs` | [analytics.md](../telas/analytics.md) |
| Configurações | `ui/screens/configuracoes.slint` | `.../screens/configuracoes.rs` | `settings.rs` | [configuracoes.md](../telas/configuracoes.md) |

A coluna de casos de uso é o arquivo de área em `crates/ritmo-app/src/usecases/` onde a tela acrescenta funções. As leituras e escritas comuns já existem em `today.rs` (visão do dia, resumos, sequência), `checkin.rs` (registrar progresso) e `reminders.rs`: use-as pelo `ctx.app`, sem editá-las (ver as regras abaixo). `settings.rs` guarda também a chave de "Dia completo exibido hoje". Cada spec em `docs/telas/` é da tela correspondente (atualize-a junto com o código).

## Grupos da onda 2 (histórico)

Como a onda 2 dividiu as telas. As faixas de migration ficaram reservadas; as migrations aplicadas hoje são `0001` (fundação) e `0400` (agregados do Analytics).

| Grupo | Telas | Faixa de migration |
|---|---|---|
| S1 "Hoje" | Dashboard, Estado vazio, Dia completo | `0002`–`0009` |
| S2 "Hábitos" | Hábitos, Detalhe do hábito, Formulário de hábito, Sheet Novo hábito, Ações do hábito, Diálogo de exclusão | `0010`–`0019` |
| S3 "Registro" | Treino, Alimentação, Sheet Nova refeição, Hidratação | `0020`–`0029` |
| S4 "Visão" | Calendário, Analytics, Configurações | `0030`–`0039` |

## Arquivos compartilhados

Não são de nenhuma tela. Mudança só pelas regras da próxima seção.

| Área | Arquivos |
|---|---|
| Janela e navegação (Slint) | `ui/app.slint`, `ui/nav.slint` |
| Tema, tipos, ícones, componentes | `ui/theme.slint`, `ui/types.slint`, `ui/icons.slint`, `ui/components.slint`, `ui/components/**`, `assets/**` |
| UI em Rust | `crates/ritmo-ui/src/lib.rs`, `nav.rs`, `ctx.rs`, `format.rs`, `theme.rs`, `screens/mod.rs`, `build.rs` |
| Composição | `crates/ritmo/**` |
| Aplicação | `crates/ritmo-app/src/ports/**`, `memory/**`, `app.rs`, `error.rs`, `usecases/{today,checkin,reminders,engine}.rs` (função nova só de forma aditiva, regra 6) |
| Persistência | `crates/ritmo-storage/src/repo/**`, `crates/ritmo-storage/migrations/**` |
| Docs transversais | `docs/decisoes.md`, `docs/pendencias.md`, `docs/telas/navegacao.md`, `docs/design-system/**`, `docs/convencoes/**` |

## Regras

1. **Nunca edite arquivo de outra tela.** Precisa de algo de outra tela? Use a interface pública dela: o `Nav` (para navegar) ou um caso de uso em `ritmo-app`.
2. **Navegar = callback que já existe em `Nav`** (`ui/nav.slint`): `select-tab`, `open-habit`, `open-workout`, `open-nutrition`, `open-hydration`, `open-settings`, `open-form-create/edit/template`, `open-create-sheet`, `open-meal-sheet`, `open-habit-menu`, `confirm-delete`, `show-day-complete`, `open-calendar-day`, `close-sheet`, `close-dialog`, `back`. A tela só pede; o `Navigator` decide. Do Rust: `ctx.navigate(|n| n.open_form(...))`.
3. **Cada tela lê só o seu `<Tela>State` e o `Nav`.** Dado de outra tela chega pelo Rust, não pelo `.slint`.
4. **Componente novo de uso único** fica no arquivo `.slint` da própria tela (como o `ManageRow` em `habitos.slint`). Só vira `ui/components/` se duas telas de grupos diferentes precisarem dele.
5. **Componente ou token compartilhado novo, e callback novo em `Nav`, é mudança mínima e aditiva**: acrescenta, não renomeia nem remove, e é anunciada na mensagem do commit (`feat(ui): adiciona X em components.slint (usado por <tela>)`). Token novo vai em `theme.slint`, nas duas variantes (Light e Dark), documentado em [tokens.md](../design-system/tokens.md) (o `tokens.json` do handoff é somente leitura).
6. **Caso de uso novo** = função nova `pub fn nome(app: &App, ...)` em `crates/ritmo-app/src/usecases/<área>.rs` da sua área. Domínio puro continua em `ritmo-domain`, com teste unitário.
7. **Método de porta novo**: acrescente ao trait da área em `ritmo-app/src/ports/<área>.rs`, a implementação em memória (`memory/<área>.rs`) e a do SQLite (`ritmo-storage/src/repo/<área>.rs`), de forma aditiva e no mesmo commit. Trait da área de outro grupo: só o método novo, sem tocar nos existentes.
8. **Migration nova** = número livre que não colida com as faixas acima nem com as aplicadas, nunca editar migration aplicada ([banco.md](../dados/banco.md)).
9. **Nada de valor visual solto** fora de `ui/theme.slint` (cor, fonte, espaço, raio). Estado = forma + cor, alvo de toque mínimo 44×44 ([acessibilidade.md](../design-system/acessibilidade.md)).
10. **Marque o que decidiu sem doc** com `PROVISÓRIO` no código e na spec da tela (na spec, como link `[PROVISÓRIO](../pendencias.md#<slug>)` para a entrada), registre a entrada em [pendencias.md](../pendencias.md) e leve ao usuário. Item "Em aberto" não se decide sozinho ([fluxo-de-trabalho.md](fluxo-de-trabalho.md)).

## Como acrescentar uma tela nova

Fora do escopo da onda 2, mas o caminho é: enum em `ui/nav.slint` + `StackScreen`/`Sheet`/`Dialog` em `nav.rs` + `From` em `nav.rs` + `if` e import/export em `ui/app.slint` + ramo em `screens/mod.rs` (`bind_all` e `refresh`). São edições compartilhadas, aditivas, anunciadas no commit.

## Como rodar

- App: `cargo run -p ritmo` (desktop, 390×844). Escape faz o papel do botão voltar do Android.
- Galeria de componentes (debug): `cargo run -p ritmo-ui --example gallery`.
- Capturas de todas as telas em Light e Dark (precisa de display): `SCREENS_DIR=/tmp/telas cargo run -p ritmo-ui --example screens`; converta com `magick x.ppm x.png`. Use para conferir a sua tela contra o `.dc.html`.
- Testes e lint: `cargo test -p ritmo-ui` (navegação em Rust, formatação, tema, fluxo pelos callbacks do `Nav` com o backend de teste do Slint, e a guarda de alcance dos callbacks do `Nav`), `cargo clippy -p ritmo-ui -p ritmo --all-targets -- -D warnings`.
- Se a sua tela ganhar um callback em `Nav`, o teste `tests/nav_wiring.rs` exige que algum botão em `ui/screens/` ou `ui/app.slint` o chame.
- Vários agentes no mesmo checkout: use `CARGO_TARGET_DIR` próprio (ex.: `target/agent-s2`).
