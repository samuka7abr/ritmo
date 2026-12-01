# Tokens

Como localizar, nomear e usar os tokens de cor, tipografia, espaço, raio, tamanho e sombra, e como o Rust controla o tema.

Fonte: [DESIGN.md §2](../ritmo-design-handoff/DESIGN.md), [tokens/tokens.json](../ritmo-design-handoff/tokens/tokens.json), [slint/theme.slint](../ritmo-design-handoff/slint/theme.slint), [decisoes.md](../decisoes.md) (D10, D12, D13)

## Onde estão

| Arquivo | Papel |
|---|---|
| `tokens/tokens.json` | Fonte dos valores (Light e Dark). Não replicar os valores em docs nem em código. |
| `ui/theme.slint` | `export global Theme` com os tokens como propriedades. É o único jeito de uma tela ler um token. Parte de `slint/theme.slint` do handoff (somente leitura). |
| `ui/types.slint` | Enums (`Category`, `DayStatus`, `Tab`...) e structs (`TextStyle`...) usados por `Theme` e pelos componentes. |
| `DESIGN.md §2` | Resumo e regras de uso. Em conflito, vale o DESIGN.md. |

`Theme` espelha `tokens.json` (cores Light e Dark, categorias, macros, heatmap, tipografia, espaço, raios, tamanhos e movimento) e acrescenta os tokens das decisões D12 e da onda 1. Como `docs/ritmo-design-handoff/` é somente leitura, os tokens novos existem só em `ui/theme.slint` (ver "Divergências").

## Como usar

```slint
import { Theme } from "theme.slint";
import { Category, DayStatus } from "types.slint";

Rectangle { background: Theme.surface; border-color: Theme.line; border-radius: Theme.radius-card; }
```

- Nomes em kebab-case, iguais em `tokens.json` e em `Theme`: `surface-2`, `text-muted`, `on-accent`, `radius-card`, `space-l`.
- No Rust, o Slint expõe os nomes em snake_case: `ui.global::<Theme>().set_dark(true)`.
- Cor de categoria: `Theme.category-color(c)` (ícone, barra, gráfico) e `Theme.category-soft(c)` (fundo do quadrado do ícone: a cor com alpha 10% no Light e 15% no Dark).
- Fundo suave de uma cor que não é de categoria (cor do hábito, swatch do formulário): `Theme.tint-soft(cor)`, a mesma regra de alpha (10% Light, 15% Dark). `category-soft(c)` é `tint-soft(category-color(c))`. Nunca repetir `with-alpha(Theme.dark ? 0.15 : 0.10)` numa tela. Função de `Theme`, sem entrada em `tokens.json` (como `category-soft`).
- Cor de estado do dia: `Theme.status-color(s)`. Pendente e não programado caem em `text-muted`.
- Nunca escrever `#RRGGBB`, nome de fonte, `px` de espaço/raio ou `ms` de animação direto numa tela. Os componentes de `ui/components/` seguem isso; restam só os literais que o compilador exige (curva de `animate`, padrão de `stroke-dash-array`, coordenadas dentro do `commands` de um `Path`), listados em [componentes.md](componentes.md) e na Divergência 7.

## Como o Rust controla o tema

- `Theme.dark` é `in-out property <bool>`. Só o Rust escreve nela. Nenhuma tela ou componente altera `Theme.dark` nem decide cor por `Theme.dark`.
- `Theme.reduce-motion` (`in-out`, bool) também é escrita só pelo Rust e zera todas as durações `Theme.motion-*` ([movimento.md](movimento.md)).
- A fonte é `setting.theme`, com valores `light`, `dark` e `system` (padrão `system`, ver `sql/schema.sql`).
- `light` e `dark`: o Rust chama `set_dark(false/true)` ao iniciar e quando o usuário muda a opção em Configurações.
- `system`: o Rust lê o modo do Android e chama `set_dark` com o resultado, reagindo a mudanças enquanto o app está aberto. O Slint expõe o esquema de cores do sistema em versões recentes; se a versão do projeto não expõe, ler `Configuration.uiMode` via JNI.
- Qualquer diferença entre Light e Dark deve virar um token em `Theme`, nunca um `Theme.dark ? a : b` solto em componente.

## Famílias e regra de uso

### Superfícies e texto

| Token | Regra |
|---|---|
| `bg` | Fundo das telas. Também a cor do recorte de 4 px do FAB. |
| `surface` | Cards e linhas de hábito. |
| `surface-2` | Trilhas de barra e anel de progresso, tiles, fundo do controle segmentado. |
| `segmented-active` | Item ativo do controle segmentado. Light: `surface`. Dark: `#2A2F2C`. Token novo (decisão D12, ver [../decisoes.md](../decisoes.md)), já em `Theme`; falta em `tokens.json` (somente leitura). |
| `sheet` | Só bottom sheets. |
| `line` | Bordas de 1 px e divisórias. Borda tracejada de "não programado". Borda de checkbox vazio. |
| `scrim` | Fundo atrás de sheets e diálogos. |
| `text` | Texto principal. Fundo do chip selecionado. |
| `text-muted` | Texto secundário, ícone inativo, borda de "pendente". Passa 4.5:1 nos dois temas sobre `bg`, `surface`, `surface-2` e `sheet`. |

### Acento e estados

| Token | Regra |
|---|---|
| `accent` | Único acento. Progresso, ação primária, concluído, item ativo da navegação, hoje. |
| `on-accent` | Obrigatório para texto e ícone sobre `accent`. |
| `accent-soft` | Pílula atrás do ícone ativo da navegação (56×32). Fundo da tela "Dia completo" (decisão D12, ver [../decisoes.md](../decisoes.md)). |
| `accent-text` | Existe em `tokens.json` e `theme.slint`, mas o DESIGN.md não define onde usar. Em aberto: não usar até haver decisão. |
| `partial`, `partial-soft` | Só o estado parcial. |
| `partial-half` | **[PROVISÓRIO](../pendencias.md#partial-half) (onda 1):** `partial` a 50%. Metade cheia do `DayCell` com número ([estados-visuais.md](estados-visuais.md)). |
| `missed`, `missed-soft`, `on-missed` | Não cumprido e ações destrutivas (Excluir, Apagar tudo). `on-missed` é o texto sobre `missed` cheio. |
| `toggle-off`, `toggle-knob-off` | Toggle desligado. Ligado usa `accent` e `on-accent`. |
| `snackbar`, `snackbar-text`, `snackbar-action` | Snackbar com cores invertidas ao tema. |
| `preview-light-*`, `preview-dark-*`, `preview-system-ink` | Miniaturas de tema de Configurações › Aparência (`bg`, `card`, `ink`, `accent` de cada tema, mais o cinza da miniatura "Sistema"). Constantes, iguais nos dois modos: cada miniatura mostra a paleta do próprio tema, não a do tema atual. Só em `Theme`; faltam em `tokens.json` (somente leitura). |

### Categorias

Sete categorias: genérico, treino, alimentação, hidratação, leitura, estudos, sono. Enum `Category`.

- Uso permitido: ícone da categoria (com fundo `category-soft`), barra de progresso do hábito, gráficos e legendas deles.
- Exceções previstas no design: checkbox de subtarefa concluída (cor da categoria + check, DESIGN.md §3) e o ponto de 8 px do chip de categoria.
- Bloco de adição rápida de água (tela Hidratação): fundo na cor da categoria hidratação com alpha (10% no Light, 15% no Dark, o mesmo de `category-soft(water)`) e texto na cor cheia `category-color(water)`. Sem hex próprio (decisão D12, ver [../decisoes.md](../decisoes.md)).
- Proibido: botão, link, fundo de card, texto corrido, qualquer coisa que compita com o acento.
- Genérico usa a mesma cor do `accent`. Isso é intencional.

### Macros (alimentação)

`macro-protein`, `macro-carbs`, `macro-fat`, `macro-fiber`. Mapeamento fixo: proteínas = cor de estudos, carboidratos = cor de alimentação, gorduras = cor de treino, fibras = `accent`. Usar só em barras e donut de nutrientes. Gordura também marca "acima da meta" nas barras diárias de kcal.

### Heatmap

`Theme.heatmap[0..4]`: cinco níveis. Índice 0 = sem registro ou 0%; 4 = 100%. Dias futuros: transparente com borda tracejada em `line` (`Path` com `stroke-dash-array`, decisão D10, ver [estados-visuais.md](estados-visuais.md)). Hoje: com contorno. Células de 15 px (dashboard) ou 10 px (anual), gap 3/2, raio 4/3.

### Outros tokens de `tokens.json`

- `habit-color-picker`: 8 swatches do formulário de hábito (inclui rosa, fora das categorias). Não existe em `Theme`.
- `brand` (`green`, `mint`, `ink`): só para marca, ícone do app e lockups. Nunca para UI de tela.

### Tipografia

`font-display` (Space Grotesk) e `font-body` (Inter) existem em `Theme`. A escala completa está em `tokens.json` (`type`) e em [tipografia-e-icones.md](tipografia-e-icones.md). Em `Theme` cada estilo é um `TextStyle` (`Theme.type-screen-title`, `Theme.type-body`...) com família, tamanho, peso e tracking em px; os componentes o aplicam pelo `Label`. Nunca usar fonte do sistema. Os arquivos estão em `assets/fonts/` (`Inter-Variable.ttf` e `SpaceGrotesk-Variable.ttf`, decisão D13) e são importados por `ui/theme.slint`.

### Espaço

Grade de 4. Margem lateral padrão `page-x` = 20 (referência de 390 px de largura).

| Token | px | Uso |
|---|---|---|
| `xs` | 4 | Padding do segmentado; espaço entre linhas de texto na linha de hábito |
| `s` | 8 | Sem regra própria no DESIGN.md; ajuste dentro da grade de 4 |
| `m` | 12 | Padding da linha de hábito; entre ícone e texto |
| `l` | 16 | Padding de card |
| `xl` | 20 | Margem lateral, padding de sheet |
| `xxl` | 24 | Sem regra própria no DESIGN.md; ajuste dentro da grade de 4 |
| `section` | 28 | Entre seções |

`xxs` = 2 (`space-xxs`) está em `Theme` e em `tokens.json`, mas não no DESIGN.md.

### Raios

| Token | px | Uso |
|---|---|---|
| `chip` | 10 | Selos e controles pequenos das telas (não o chip de filtro) |
| `input` | 14 | Campo de texto, botão de ícone |
| `button` | 16 | Botões, segmentado, snackbar |
| `row` | 18 | Linha de hábito |
| `card` | 22 | Card, FAB |
| `hero` | 24 | Card hero (resumo do dia) |
| `sheet` | 28 | Topo do bottom sheet |
| `pill` | 999 | `radius-pill`, sem uso |
| `item` | 12 | **[PROVISÓRIO](../pendencias.md#radius-item) (onda 1):** quadrado de ícone de categoria e item do segmentado (fora da escala do DESIGN.md) |
| `subtask` | 9 | Checkbox de subtarefa (DESIGN.md §3) |

O chip de filtro (altura 36) usa raio 18, que é metade da altura, não um token.

### Tamanhos

| Token | px | Uso |
|---|---|---|
| `touch-min` | 44 | Menor alvo de toque permitido |
| `button-height` | 52 | Botão principal e secundário (prevalece sobre os `.dc.html`, decisão D12) |
| `input-height` | 48 | Campo de texto (DESIGN.md diz 46–48; vale 48, decisão D12) |
| `nav-height` | 88 | Barra de navegação, sem contar insets |
| `fab` | 64 | Botão central (+), sobe 30 acima da barra |
| `check` | 44 | Círculo de conclusão |
| `category-icon` | 40 | Quadrado do ícone de categoria |

Todos existem em `Theme`, mais os tamanhos dos componentes (toggle, chip, segmentado, snackbar, anéis 120/84/40 com traço 11/8/3, barras 4/6/8, gráfico da Taxa semanal do Dashboard `chart-height` 120 e `chart-bar-max` 92 (**[PROVISÓRIO](../pendencias.md#dashboard-barra-erro), onda 2**), heatmap 15/10, ícones 12/16/20/22/26, bordas 1/2 px) e as opacidades `opacity-outside-month` (0,55) e `opacity-pressed` (0,7, [PROVISÓRIO](../pendencias.md#opacity-pressed)). [PROVISÓRIO](../pendencias.md#habitos-medidas) (sessão C), da lista de Hábitos: `spark-height` (14, altura máxima das mini-barras), `template-card-width` (168), `template-new-width` (120), `template-icon` (26), `opacity-archived` (0,8) e `opacity-spark-partial` (0,5).

### Sombra

- Só no tema claro e só no card hero (resumo do dia do Dashboard). No escuro, o card hero usa a borda `line` e nenhuma sombra.
- Valor em `tokens.json` (`shadow-card`, `none` no Dark). Em `Theme`: `shadow-card-color` (transparente no Dark), `shadow-card-blur` (24) e `shadow-card-offset-y` (8), usados só pelo `HeroCard`.
- No Slint, `drop-shadow-*` aceita uma sombra só; o valor de `tokens.json` tem duas camadas. Foi aproximado pela camada ampla (alpha 5%). Comparação visual contra `screens/Main.dc.html` pendente ([componentes.md](componentes.md)).
- Nenhum outro componente tem sombra (ver Divergências).

## Divergências

Vale o DESIGN.md.

1. **Tokens só em `Theme`, ausentes de `tokens.json`:** `segmented-active` (D12), `partial-half`, `radius-item`, `radius-subtask`, `type-control`, `type-action`, `weight-*`, `motion-control`, `reduce-motion`, `opacity-*`, os tamanhos de componentes, `shadow-card-color/blur/offset-y` (decompõe o `shadow-card`) e os tokens da tela Hidratação (**[PROVISÓRIO](../pendencias.md#hidratacao-medidas), onda 2**): cores derivadas da categoria `water-light`, `water-bar-below`, `water-bar-today`, `water-mark` e `water-fill-opacity`; o estilo `type-display-m` (32/600); as medidas do copo (`vessel-*`) e do gráfico de evolução (`water-chart-*`, `water-goal-line`); e a função `water-drop-size(ml)` (gota de 16, 18, 21 ou 24 conforme o volume); o token do sheet Nova refeição (**[PROVISÓRIO](../pendencias.md#nova-refeicao-previa), onda 2**): `meal-preview-opacity` (0,45), a opacidade da camada "com esta refeição" da barra de prévia; e os tokens da tela Alimentação (**[PROVISÓRIO](../pendencias.md#alimentacao-numeros-rotulos), onda 2**): as cores `food-soft` e `food-text` (fundo e texto do `+ Adicionar` da refeição salva, do `.dc.html`: `alimS` e `alimT`) ([PROVISÓRIO](../pendencias.md#food-soft-hex-proprio)) e `goal-line` (`text` a 45%, linha de meta do gráfico), o estilo `type-figure` (Inter 20/700, valores do cartão de calorias), e as medidas `kcal-ring` (caixa de 128 do anel, que desenha o `ring-large`), `donut-size`/`donut-stroke`/`donut-gap`/`donut-inset` (104, 16, 2 e 4), `swatch`/`swatch-radius` (10 e 3) e `swatch-small`/`swatch-small-radius` (6 e 2), `date-button-height` (40), `meal-card-padding` (14), `meal-time-width` (44), `tag-radius` (8), `meal-chips-three-min` (262, largura útil mínima para três chips por linha), `add-row-height` (54), `saved-card-width` (150), `week-chart-height`/`week-chart-gap`/`week-goal-line` (130, 10 e 1,5), `week-bar-radius`/`week-bar-radius-base` (8 e 4) e `history-row-height` (52). O handoff é somente leitura, então `tokens.json` não foi editado. Todos os tokens de `tokens.json` já estão em `Theme` (inclusive `habit-color-picker` como `habit-colors` e `brand` como `brand-*`). Os tokens de telas e ilustrações dos ajustes finais estão na Divergência 7.
2. **Sombra fora do card hero:** DESIGN.md §2.3 limita sombra ao card hero no claro. `components.slint` e `NavBar.dc.html` dão ao FAB um brilho na cor do acento nos dois temas (alpha 0.28 no Light e 0.22 no Dark em `NavBar.dc.html`; `components.slint` usa 0.28 sempre), e o item ativo do segmentado tem sombra leve no Light. Pela regra, o FAB e o segmentado não têm sombra. Em aberto: se o brilho do FAB for desejado, o DESIGN.md precisa ser atualizado primeiro.
3. **Raio 12** é usado em `CategoryIcon` e no item ativo do `Segmented` (esqueleto e telas), mas não está na escala de raios do DESIGN.md (10, 14, 16, 18, 22, 24, 28). Os raios 9 (checkbox de subtarefa) e 4/3 (heatmap) vêm do DESIGN.md §3. **[PROVISÓRIO](../pendencias.md#radius-item) (onda 1):** `radius-item` = 12. Em aberto: formalizar.
4. **Cartões do "Dia completo":** o `.dc.html` usa um tom esverdeado próprio no fundo e nos cartões. A decisão D12 define só o fundo (`accent-soft`). Em aberto: qual token usar nos cartões ([PROVISÓRIO](../pendencias.md#dia-completo-cartoes)).
5. **Espaço e raio extras em `tokens.json`:** `xxs` = 2 e `pill` = 999 não aparecem no DESIGN.md. Usar só se uma tela precisar.
6. **Tokens de gráfico (tela Analytics), só em `Theme`:** `chart-line-height` (150), `chart-bars-height` (120), `chart-bars-height-compact` (110), `chart-bar-radius` (3), `chart-bar-gap` (3), `chart-spark-height` (28), `chart-spark-radius` (2), `chart-spark-gap` (2), `chart-swatch` (10), `chart-meter` (10), `chart-stroke` (2,5), `chart-stroke-thin` (2), `chart-point` (10), `chart-label-day` (30), `chart-label-value` (36), `chart-label-rate` (40), a opacidade `opacity-chart-muted` (0,4, tom claro das barras) e o estilo `type-stat-compact` (Space Grotesk 18/600, valor dos cartões de metas quantitativas). Medidas do `Analytics.dc.html` sem token no handoff. **[PROVISÓRIO](../pendencias.md#analytics-medidas-tokens):** valores de 26 px do design usam `type-stat` (24).
7. **Tokens de telas e ilustrações (ajustes finais), só em `Theme`:** medidas dos `.dc.html` que estavam soltas nas telas. São constantes, iguais no Light e no Dark; os nomes dizem o que a medida é. **[PROVISÓRIO](../pendencias.md#theme-telas-ilustracoes)** (fora da escala do DESIGN.md, formalizar se virarem regra).
   - Janela: `phone-reference-height` (844), a altura de referência ao lado de `phone-reference-width` (`preferred-height` do `AppWindow`).
   - Configurações › Aparência (miniatura de tema): `theme-preview-height` (62), `theme-preview-title-ratio` (0,4 da largura), `theme-preview-title-height` (6), `theme-preview-line-height` (16), `theme-preview-line-radius` (5), `theme-preview-line-1-y` (20), `theme-preview-line-2-y` (40), `theme-preview-dot-y` (24) e `theme-preview-dot-inset` (20, da borda direita até a ponta esquerda do ponto). Reusam tokens existentes: margem do painel `space-s` (8) e ponto `dot` (8); o raio da barra de título e o do ponto são a metade do lado.
   - Configurações, linhas e segmentado: `settings-row-min-height` (58, linha de grupo e opção do seletor), `unit-segment-item-width` (48) e `unit-segment-item-height` (32, item do segmentado curto ml | oz).
   - Estado vazio: `empty-rings-size` (148, ilustração), `empty-ring-outer-radius` (66), `empty-ring-middle-radius` (48), `empty-ring-inner-radius` (30), `empty-ring-stroke` (10), `empty-check-stroke` (3,5), `empty-text-max-width` (300, texto de boas-vindas) e `template-row-min-height` (62, linha de template).
   - Dia completo: `complete-rings-size` (200, ilustração), `complete-ring-outer-radius` (78), `complete-ring-middle-radius` (61), `complete-ring-stroke` (12), `complete-core-size` (100, miolo `accent`), `complete-check-stroke` (7) e a cor `complete-dots` (`accent` a 40%, anel pontilhado externo; acompanha o tema pelo `accent`). O contorno de hoje no círculo do dia usa `border-strong` + `space-xxs` (2 + 2), sem token novo.
   - Detalhe do hábito (gráfico de 14 dias): `detail-chart-bar-gap` (6), `detail-chart-bar-radius-top` (6), `detail-chart-bar-radius-bottom` (3) e `goal-line-thickness` (1,5, espessura das linhas de meta mínima e ideal). `water-goal-line` e `week-goal-line` têm o mesmo valor e continuam com os nomes de cada tela. `goal-line` (sem sufixo) é a cor da linha de meta da Alimentação, não uma medida.
   - **Exceções (literais que o Slint 1.19.1 exige):** `stroke-dash-array` só aceita literais de comprimento; com token ou expressão o compilador falha (`entries must be non-negative length literals`, testado com `[Theme.x, Theme.y]`). Os padrões ficam escritos no ponto de uso, com um comentário: `[4px, 3px]` em `DashedBorder` (`ui/components/shapes.slint`), `[5px, 5px]` na linha do período anterior da Analytics e `[2px, 10px]` no anel pontilhado do Dia completo. As coordenadas dentro do `commands` dos `Path` (check do Estado vazio e do Dia completo, anel pontilhado do Dia completo) são unidades do viewBox, não px de tela, e ficam na string. Os ângulos `start`/`sweep` dos arcos do Estado vazio são o progresso desenhado, não medida.
