# Convenções de Slint

Regras para os arquivos `.slint` da interface.

Fonte: [DESIGN.md §2, §3, §8](../ritmo-design-handoff/DESIGN.md), [`slint/`](../ritmo-design-handoff/slint/), [`../decisoes.md`](../decisoes.md) (D9, D10, D13).

## Tema e valores

- Toda cor, fonte, espaço e raio vem de `Theme` (origem: [`theme.slint`](../ritmo-design-handoff/slint/theme.slint)). Nunca hex, tamanho de fonte ou raio solto numa tela.
- Token novo: adicione em `tokens.json` e no `Theme` juntos, nas duas variantes (Light e Dark). Detalhes em [`../design-system/tokens.md`](../design-system/tokens.md).
- `Theme.dark` é controlado pelo Rust. A UI não decide o tema sozinha.

## Componentes

- Telas são montadas com os componentes base de [`../design-system/componentes.md`](../design-system/componentes.md). Antes de criar um componente novo, verifique se um existente com uma propriedade resolve.
- O `components.slint` do handoff é esqueleto não compilado. Ao trazê-lo para o projeto, compile, corrija contra o Slint 1.19.1 e só então construa telas em cima. Isso é o spike do passo 2.0 de [`fluxo-de-trabalho.md`](fluxo-de-trabalho.md) (decisão D10).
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
