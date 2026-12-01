# Convenções de Slint

Regras para os arquivos `.slint` da interface.

Fonte: [DESIGN.md §2, §3, §8](../ritmo-design-handoff/DESIGN.md), [`slint/`](../ritmo-design-handoff/slint/), [`../decisoes.md`](../decisoes.md) (D9, D10, D13).

## Tema e valores

- Toda cor, fonte, espaço e raio vem de `Theme` (origem: [`theme.slint`](../ritmo-design-handoff/slint/theme.slint)). Nunca hex, tamanho de fonte ou raio solto numa tela.
- Token novo: adicione no `Theme` (`ui/theme.slint`), nas duas variantes (Light e Dark), e documente em [`../design-system/tokens.md`](../design-system/tokens.md). O `tokens.json` do handoff é somente leitura.
- `Theme.dark` é controlado pelo Rust. A UI não decide o tema sozinha.

## Componentes

- Telas são montadas com os componentes base de [`../design-system/componentes.md`](../design-system/componentes.md). Antes de criar um componente novo, verifique se um existente com uma propriedade resolve.
- Os componentes vivem em `ui/components/*.slint` (reexportados por `ui/components.slint`) e compilam no Slint 1.19.1: o spike do passo 2.0 de [`fluxo-de-trabalho.md`](fluxo-de-trabalho.md) (decisão D10) está feito, com o resultado em [`../design-system/componentes.md`](../design-system/componentes.md). O `components.slint` do handoff (somente leitura) é só referência.

## Estrutura de `ui/` e build

O app compila e roda com todas as telas integradas (`cargo run -p ritmo`).

| Arquivo | Papel |
|---|---|
| `ui/app.slint` | Janela do app (`AppWindow`, 390×844): casca de navegação, tecla voltar, e reexport de `Theme`, `Nav` e dos `<Tela>State` para o Rust |
| `ui/nav.slint` | Enums `Screen`, `Sheet`, `Dialog` e o global `Nav` (estado escrito pelo Rust, callbacks de intenção) |
| `ui/screens/<tela>.slint` | Uma por tela: `export global <Tela>State` e `export component <Tela>Screen` |
| `ui/gallery.slint` | Galeria de componentes (debug), reexportada pelo `app.slint`: `cargo run -p ritmo-ui --example gallery` |

- **Build:** `crates/ritmo-ui/build.rs` compila `ui/app.slint` com `slint_build::compile`; o Rust acessa os tipos gerados por `slint::include_modules!()` na raiz de `ritmo-ui` (`AppWindow`, `Nav`, `Theme`, `DashboardState`...). Não há macro `slint!` nem outro ponto de entrada.
- **Estado por tela:** cada tela tem o seu global `<Tela>State`, preenchido por `crates/ritmo-ui/src/screens/<tela>.rs` (`refresh`) e com os callbacks ligados em `bind`. A tela lê só o seu State e o `Nav`. Propriedade que o Rust só escreve é `in`; use `in-out` quando o Rust também precisa ler (ex.: o modelo de uma lista que ele atualiza linha a linha).
- **Struct e enum novos** que o Rust usa precisam ser exportados no `ui/app.slint` (`export { ... } from "screens/<tela>.slint";`), senão o gerador não os expõe.
- **Navegação:** a tela chama `Nav.open-*`, `Nav.select-tab`, `Nav.back` etc. Nunca muda o estado de navegação sozinha; o `Navigator` em Rust é a única fonte da verdade ([`../telas/navegacao.md`](../telas/navegacao.md)).
- **Sheet e diálogo** são componentes que herdam `BottomSheet` / `ConfirmDialog` e se abrem por `Nav.sheet` / `Nav.dialog`; o `app.slint` os põe por cima, preenchendo a janela (`width: parent.width; height: parent.height;`).
- **Voltar:** `Escape` (desktop) e `Key.Back` (Android) viram `Nav.back()` no `FocusScope` raiz do `app.slint`. `Nav.back()` devolve `false` quando não há nada a fechar; o handler então rejeita a tecla e o backend Android encerra a Activity.
- **Divisão por tela** e arquivos compartilhados: [`telas-paralelas.md`](telas-paralelas.md).
- Em desktop o Slint puxa `fontconfig`; sem `libfontconfig-devel` o `.cargo/config.toml` aponta o `PKG_CONFIG_PATH` para o stub em `tools/pkgconfig` (ver o README dessa pasta). O build Android não usa isso.
- Estados visuais (concluído, parcial etc.) sempre pelos mesmos componentes, conforme [`../design-system/estados-visuais.md`](../design-system/estados-visuais.md).

## Lógica

- `.slint` não contém regra de negócio. Percentuais, estados, sequência e totais chegam calculados do Rust. A UI só exibe e emite callbacks.
- Callbacks com nomes de intenção (`toggle-habit(id)`, `add-water(ml)`), não de gesto (`clicked-row-3`).

## Ícones e fontes

- Assets do app ficam em `assets/` na raiz do repositório: `assets/fonts/` e `assets/icons/` (decisão D13). Com os `.slint` em `ui/`, o caminho é `../assets/...`. Os assets do handoff são copiados para lá quando forem usados; `docs/ritmo-design-handoff/` continua somente leitura.
- Ícones: `Image { source: @image-url("../assets/icons/<nome>.svg"); colorize: Theme.<cor>; }`. Veja [`../design-system/tipografia-e-icones.md`](../design-system/tipografia-e-icones.md).
- Fontes embutidas (`assets/fonts/Inter-Variable.ttf`, `assets/fonts/SpaceGrotesk-Variable.ttf`), importadas no `.slint` raiz. Nunca fonte do sistema. Se o Slint não distinguir os pesos da fonte variável, trocar por estáticas (decisão D13).

## Texto e desenho

- Tracking (−2% nos títulos Space Grotesk, +8% em `label-caps`): `letter-spacing` do `Text`, em px (em × tamanho da fonte). Decisão D10.
- Números tabulares: o Slint não expõe `font-features`. Para números que mudam (contadores, horários em lista), use caixas de largura fixa. Decisão D10.
- Tracejado (não programado, dia neutro, dias futuros do heatmap): `Path` com `stroke-dash-array`. Se a propriedade não existir na 1.19.1, SVG de anel tracejado com `colorize`. Decisão D10.
- Ponta arredondada de traço: `stroke-line-cap: round` (valores `butt`, `round`, `square`).

## Layout

- Largura de referência 390 px lógicos, margem lateral 20.
- Alvo de toque mínimo 44×44 ([`../design-system/acessibilidade.md`](../design-system/acessibilidade.md)).
- Respeitar insets de status bar e barra de gestos ([`../arquitetura/android.md`](../arquitetura/android.md)).
