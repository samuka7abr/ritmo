# Componentes

Catálogo dos componentes base do app, com a especificação do design, a API real em `ui/` e o resultado do spike do Slint 1.19.1.

Fonte: [DESIGN.md §3](../ritmo-design-handoff/DESIGN.md), [screens/Components.dc.html](../ritmo-design-handoff/screens/Components.dc.html), [screens/NavBar.dc.html](../ritmo-design-handoff/screens/NavBar.dc.html), [decisoes.md](../decisoes.md) (D10–D13). O esqueleto original está em [slint/components.slint](../ritmo-design-handoff/slint/components.slint) (somente leitura, não compilado).

> **Estado (onda 1):** os componentes vivem em `ui/components/*.slint`, reexportados por `ui/components.slint`, e compilam com o Slint `=1.19.1`. A galeria `ui/gallery.slint` mostra todos em Light e Dark: `cargo run -p ritmo-ui --example gallery` (alterna o tema por um toggle, controlado pelo Rust). Itens marcados **[PROVISÓRIO](../pendencias.md#area-design-system) (onda 1)** são decisões tomadas sem doc e devem ser confirmadas.

## Regras

1. Componente recebe dados por propriedades e devolve eventos por `callback`. Não acessa banco, não calcula estado de hábito, não conhece regra de negócio.
2. Toda cor, fonte, raio, espaço, tamanho e duração vem de `Theme` ([tokens.md](tokens.md)). Nenhum hex, nenhuma família de fonte literal. Exceções forçadas pelo compilador: curvas de `animate` e o padrão de `stroke-dash-array` são literais (ver "Resultado do spike").
3. Estado do componente que também existe no modelo (feito, ligado, aba ativa, aberto) tem dono único: o Rust. O componente reflete por propriedade `in` e avisa por callback com o valor pedido; não guarda cópia nem faz `root.checked = !root.checked`. Exceção: `TextField.text`, que é `in-out` porque o campo guarda o que o usuário digita.
4. Alvo de toque mínimo 44×44 ([acessibilidade.md](acessibilidade.md)). Quando o visual é menor, o `TouchArea` é maior que o visual.
5. Mesmo visual em Light e Dark; só os tokens mudam. Componente não lê `Theme.dark`.
6. Todo texto passa por `Label` (família, tamanho, peso e tracking vêm do token `Theme.type-*`).
7. Componente novo só depois de checar esta tabela e as telas em `screens/`.

## Arquivos

| Arquivo | Conteúdo |
|---|---|
| `ui/theme.slint` | `global Theme`: todos os tokens, `dark`, `reduce-motion` |
| `ui/types.slint` | Enums (`Category`, `DayStatus`, `Tab`, `BadgeTone`, `HeaderLeading`, `RingSize`, `HeatKind`) e structs (`TextStyle`, `HeatCell`, `QuickAmount`) |
| `ui/icons.slint` | `global Icons`: os 46 SVGs de `assets/icons/` como `image`, `Icons.category(c)` e `Icons.by-name(nome)` |
| `ui/components.slint` | Reexporta todos os componentes |
| `ui/components/text.slint` | `Label` |
| `ui/components/glyphs.slint` | `Icon`, `CategoryIcon` |
| `ui/components/shapes.slint` | `DashedBorder` |
| `ui/components/lines.slint` | `DashedLine` |
| `ui/components/surfaces.slint` | `Card`, `HeroCard`, `Badge`, `MetricTile` |
| `ui/components/buttons.slint` | `PrimaryButton`, `SecondaryButton`, `TextButton`, `IconButton`, `Fab` |
| `ui/components/selection.slint` | `CheckCircle`, `SubtaskCheckbox`, `Toggle`, `Chip`, `Segmented` |
| `ui/components/progress.slint` | `ProgressBar`, `ProgressRing`, `Heatmap` |
| `ui/components/habits.slint` | `StatusMarker`, `DayCell`, `HabitRow`, `WaterQuickAdd` |
| `ui/components/navigation.slint` | `NavBar`, `ScreenHeader` |
| `ui/components/feedback.slint` | `Snackbar`, `BottomSheet`, `ConfirmDialog` |
| `ui/components/forms.slint` | `TextField` |
| `ui/components/window.slint` | `RitmoWindow` (janela base: fonte padrão e fundo) |

O `.slint` raiz (`app.slint`, `gallery.slint`) precisa reexportar `Theme` e os enums/structs que o Rust usa: `export { Theme } from "theme.slint"; export { Category, DayStatus, Tab } from "types.slint";`.

## Catálogo e API real

Propriedades são `in` (o Rust escreve) salvo indicação. `@children` = aceita filhos. Callbacks com nome de intenção.

| Componente | Especificação (DESIGN.md §3) | Propriedades | Callbacks |
|---|---|---|---|
| `Card` | `surface`, borda 1 px `line`, raio 22, padding 16 | `content-padding` (16), `content-spacing` (12), `@children` (empilha na vertical) | — |
| `HeroCard` (herda `Card`) | Card hero: raio 24, sombra só no Light | igual ao `Card` | — |
| `Badge` | Selo textual | `text`, `tone` (`BadgeTone`: neutral, accent, partial, missed), `icon` (opcional) | — |
| `MetricTile` | Tile de métrica: `surface-2`, raio 16, padding 12 | `label`, `value`, `unit`, `icon`, `icon-tint`, `wrap-label` (o rótulo quebra em duas linhas em vez de ser cortado e o conteúdo fica no topo; usado pelo Dashboard) | — |
| `PrimaryButton` | `accent`, texto `on-accent` 15/700, altura 52, raio 16 | `text`, `enabled` (true), `destructive` (false: fundo `missed`, texto `on-missed`) | `clicked()` |
| `SecondaryButton` | Borda `line`, transparente; destrutivo em `missed` | `text`, `destructive` | `clicked()` |
| `TextButton` | Só texto ("+ Adicionar", "Cancelar"), mínimo 44 | `text`, `muted` (false: `accent`; true: `text-muted`) | `clicked()` |
| `IconButton` | 44×44, raio 14, `surface` + borda | `icon`, `tint`, `bordered` (true); preencha `accessible-label` | `clicked()` |
| `Fab` | 64×64, raio 22, `accent`, borda 4 px na cor `bg`, sobe 30 px | — (rótulo de acessibilidade padrão) | `clicked()` |
| `CheckCircle` | Círculo 44; vazio = borda 2 px `line`; feito = `accent` + check | `checked`, `locked` (cadeado, sem toque) | `toggled(bool)` (valor pedido) |
| `SubtaskCheckbox` | Quadrado 28, raio 9; feito = cor da categoria + check | `checked`, `category` | `toggled(bool)` |
| `Toggle` | 52×32, knob 26; área 52×44 | `on` | `toggled(bool)` |
| `Chip` | Altura 36, raio 18; selecionado = fundo `text`, texto `bg`; área 44 | `text`, `selected`, `has-dot`, `category` (cor do ponto de 8 px) | `clicked()` |
| `Segmented` | Trilho `surface-2`, raio 16, padding 4, altura 48; item ativo `segmented-active` | `options` (`[string]`), `current` (int) | `selected(int)` |
| `ProgressBar` | Altura 4–8, trilho `surface-2`, preenchimento na cor da categoria | `value` (0..1), `tint`, `thickness` (6) | — |
| `ProgressRing` | 120/84/40 px, traço 11/8/3, topo, horário, ponta redonda | `value` (0..1), `ring-size` (`RingSize`: large, medium, small), `tint`, `track`; `@children` centralizado | — |
| `Heatmap` | Células 15 px (dashboard) ou 10 px (anual), 5 níveis, futuros tracejados, hoje com contorno `text` de 2 px (1 px no compacto) | `cells` (`[HeatCell]`: `kind`, `level` 0..4, `today`), `rows` (7), `compact` | — |
| `StatusMarker` | Círculo de estado (legenda 26, semana 24) | `status` (`DayStatus`), `size` (26), `label` (número do dia; troca ícone por texto) | — |
| `DayCell` | Círculo 38 + anel de seleção 2 px `text` + ponto "hoje"; 44×48 | `day`, `status`, `selected`, `today`, `outside-month`; `accessible-label` ("30 nov, Parcial") | `clicked()` |
| `HabitRow` | Ícone 40, nome 15/600, subtítulo 12, barra se parcial, check 44 | `name`, `subtitle`, `category`, `icon` (padrão: da categoria), `progress`, `done`, `locked`, `show-quick-add`, `quick-add-label`, `check-label` e `quick-add-a11y-label` (rótulos de acessibilidade do check e do botão inline: `Concluir <hábito>` / `Desmarcar <hábito>` e `Adicionar 250 ml de água`; vazios = sem rótulo próprio) | `opened()`, `toggled(bool)`, `quick-add()` |
| `WaterQuickAdd` | Blocos +100/+250/+500/+1 L, fundo `category-soft(water)` | `amounts` (`[QuickAmount]`: `label` já formatado, `ml` canônico) | `add-water(int)` (ml) |
| `NavBar` | 5 slots iguais; ativo = pílula `accent-soft` 56×32; altura 88 + inset | `active` (`Tab`), `bottom-inset` | `navigate(Tab)`, `create()` |
| `ScreenHeader` | Título + voltar/fechar + ações | `title`, `overline`, `leading` (`HeaderLeading`: none, back, close), `large` (28 ou 22); `@children` = ações à direita | `back()`, `close()` |
| `Snackbar` | Altura 52, raio 16, cores invertidas, ação "Desfazer" | `message`, `action` ("Desfazer"; vazio esconde) | `action-clicked()` |
| `BottomSheet` | Scrim + painel raio 28 no topo, alça 40×5, entrada 280 ms | `open`, `sheet-height` (600, [PROVISÓRIO](../pendencias.md#sheet-altura-fixa)), `bottom-inset`; `@children` | `dismissed()` (só o scrim) |
| `ConfirmDialog` | Diálogo centralizado (ícone, título, texto, dica, 3 ações) | `open`, `title`, `message`, `hint`, `confirm-text`, `alternate-text`, `cancel-text` ("Cancelar"), `icon`, `destructive` (true) | `confirmed()`, `alternated()`, `cancelled()` |
| `TextField` | Altura 48, raio 14; foco `accent`; erro `missed` | `text` (**in-out**), `label`, `placeholder`, `error`, `input-type`, `enabled` | `edited(string)`, `accepted(string)` |

Auxiliares:

| Componente | Papel | Propriedades |
|---|---|---|
| `Label` | `Text` com estilo da escala | `text-style` (`Theme.type-*`, padrão `type-body`); `color` padrão `text` |
| `Icon` | `Image` tingida por `colorize` (decorativa para leitor de tela) | `source`, `tint`, `size` (20) |
| `CategoryIcon` | Quadrado 40, raio 12, fundo `category-soft`, ícone 20 | `category`, `icon` (padrão: `Icons.category`); `width`/`height` mudam o tamanho |
| `DashedBorder` | Borda tracejada de retângulo/círculo; ocupa a caixa inteira do elemento, em qualquer proporção | `radius`, `thickness` (2), `tint` (`line`) |
| `DashedLine` | Linha horizontal tracejada (traço 4, vão 3): marcas do copo e linhas de meta dos gráficos | `tint` (`line`); a espessura é o `height` (padrão `border-strong`) e o comprimento é o `width` |
| `RitmoWindow` | Base de janela: `default-font-family`, fundo `bg` | herda `Window` |
| `Icons` (global) | Registro dos ícones | `Icons.check` etc.; `category(Category)`, `by-name(string)` |

### Notas por componente

- **Botões e campos:** botão 52 e campo de texto 48. Diferenças nos `.dc.html` (botões de 48, input de 44 ou 50) são ignoradas (decisão D12, ver [../decisoes.md](../decisoes.md)).
- **Check de hábito:** vazio usa borda `line`, não `text-muted`. Bloqueado: cadeado `assets/icons/lock.svg` (decisão D11) em `text-muted`, sem toque, e o subtítulo "Depois de <hábito>" vem do Rust ([estados-visuais.md](estados-visuais.md)). **[PROVISÓRIO](../pendencias.md#check-cadeado-sem-callback) (onda 1):** o toque no cadeado não emite nada; se a tela quiser explicar o bloqueio, falta um callback.
- **FAB:** o recorte de 4 px na cor `bg` é obrigatório. No Slint a borda é desenhada dentro do retângulo, então `border-width: 4px` com `border-color: Theme.bg` reproduz o recorte (verificado na galeria). Sem sombra nem brilho.
- **Chip:** o ponto de 8 px colorido é opcional (`has-dot` + `category`). Área tocável de 44 de altura.
- **Segmentado:** item ativo em `segmented-active` (Light: `surface`; Dark: `#2A2F2C`, só em `theme.slint`). Sem sombra. A área de cada item cobre os 48 de altura.
- **Anel:** `ring-size` escolhe diâmetro e traço juntos. Em 100% desenha o anel cheio; abaixo, arco com ponta redonda. O traço é centrado em `(lado − traço) / 2`, alinhado ao trilho (verificado visualmente).
- **Linha de hábito:** a barra só aparece quando 0 < progresso < 1 e o hábito não está concluído. Concluído: nome em `text-muted`, sem barra e sem o botão inline. O botão "+250 ml" é só de hidratação (`show-quick-add`).
- **Borda tracejada:** o `Path` do Slint 1.19.1 encaixa o viewbox em `(largura − t) × (altura − t)` preservando a proporção (`contain`). Por isso o viewbox do `DashedBorder` é a caixa do traço central (`viewbox-x/y` = t/2, `viewbox-width/height` = `largura − t` / `altura − t`): a escala fica 1:1 e a borda cobre o elemento inteiro. Com o viewbox `0..largura × 0..altura`, formas largas (a linha `Adicionar refeição`) encolhiam cerca de 7 px por lado. Não compense o tamanho nas telas; passe `width`/`height` do próprio elemento.
- **Linha tracejada:** `DashedLine` é feita de retângulos (traço de `space-xs`, vão de `space-xs − border-thin`, como o padrão 4/3 do `DashedBorder`). Um `Path` reto, sem altura, não desenha no Slint 1.19.1, e um `Path` com viewbox `largura × espessura` sai com uma fração do comprimento. A espessura é o `height` de quem usa (1 nas marcas do copo, 1,5 nas linhas de meta); o `y` é do centro da linha (`y: ... - self.height / 2`). Não crie cópia local na tela.
- **Célula de calendário:** o dia neutro (sem nenhum hábito programado) usa `DayStatus.unscheduled`, tracejado (decisão D8). Ver "Célula com número" em [estados-visuais.md](estados-visuais.md).
- **Bloco de adição rápida de água:** fundo `Theme.category-soft(Category.water)` (10% Light, 15% Dark), texto e ícone em `category-color(water)`. Sem hex próprio (decisão D12). `label` já vem formatado na unidade do usuário; `ml` é canônico.
- **Navegação:** altura 88 + `bottom-inset` (inset da barra de gestos; ligar a `Window.safe-area-insets.bottom`, que existe no Slint 1.19.1). Item ativo em `accent`, inativo em `text-muted`, rótulo 11 px. Não use `clip` em ancestrais: o FAB sobe 30 px acima da barra e recebe toque ali (verificado com toque sintético).
- **Bottom sheet:** o painel não fecha ao tocar dentro; só o scrim fecha. Voltar do Android fecha sheet, depois diálogo, depois tela (responsabilidade do Rust). Entrada 280 ms `cubic-bezier(.2,.8,.2,1)` e fade do scrim; sem animação com `Theme.reduce-motion`.
- **Diálogo:** sem animação (o [movimento.md](movimento.md) não a lista).
- **Snackbar:** sem temporizador nem posição. O Rust mostra/esconde e a tela posiciona acima da `NavBar`/inset. A área da ação tem no mínimo 44 de largura.
- **Campo de texto:** placeholder e erro em texto (o erro nunca vem só em cor). Para campo numérico use `input-type: InputType.number` (ou `decimal`).

## Resultado do spike 1.19.1

Spike do passo 2.0 do [fluxo de trabalho](../convencoes/fluxo-de-trabalho.md) (decisão D10), feito em Linux (winit + femtovg) com a galeria. A galeria renderizou todos os componentes em Light e Dark (capturas por `Window::take_snapshot`, conferidas visualmente).

### As três confirmações

| Pergunta | Resultado |
|---|---|
| `stroke-dash-array` existe no `Path`? | **Sim**, e renderiza no femtovg (também existe `stroke-dash-offset`). Só aceita **literais de comprimento** (`[4px, 3px]`): não aceita token nem expressão. O tracejado fica em `DashedBorder` (`ui/components/shapes.slint`) com padrão 4 px traço / 3 px vão. **Não** foi preciso o SVG `ring-dashed.svg`. |
| Fonte variável distingue 400/600/700? | **Sim**, no desktop (femtovg). Inter: largura da mesma frase 260 / 267 / 269 px e tinta 715 mil / 879 mil / 946 mil (400 < 600 < 700). Space Grotesk 400 vs 700: tinta 1,03 mi vs 1,37 mi na captura; as larguras (309 / 308 px) quase não mudam porque os avanços da fonte são parecidos entre pesos, mas o desenho é visivelmente diferente. Mantidas as fontes variáveis (D13). **Não verificado em aparelho Android.** |
| `duration` de `animate` aceita expressão? | **Sim**, avaliada em tempo de execução: com `duration: Theme.reduce-motion ? 0ms : 300ms` a sonda andou 0 → 137 → 200 px em 300 ms e, com `reduce-motion` ligado, saltou para o valor final na hora. Por isso `Theme.motion-*` são `duration` calculadas e `reduce-motion` zera todas. |

### Outras confirmações

- `Window` tem `default-font-family`, `default-font-size` e `default-font-weight`: o `RitmoWindow` fixa a Inter.
- `Text` tem `letter-spacing` (tracking da escala) e o `Path` tem `stroke-line-cap: round` (ponta do anel).
- `Window.safe-area-insets` existe (insets de barra de status e de gestos). **Não verificado no backend Android.**
- Papéis de acessibilidade `button`, `checkbox`, `switch`, `tab`, `tab-list`, `progress-indicator`, `groupbox`, `image`, `text` e propriedades `accessible-checkable`, `accessible-checked`, `accessible-enabled`, `accessible-item-selected`, `accessible-action-default` existem e compilam.
- Nomes `enabled`, `on`, `icon` e o enum `Tab` não colidem. Colidem: `padding` e `spacing` como propriedade própria de componente (erro "Cannot override property"; o `Card` usa `content-padding` e `content-spacing`) e `accessible-role: text;` em componente que tem propriedade `text` (usar `AccessibleRole.text`).
- Propriedade do tipo `easing` não é exposta na API pública do 1.19.1 (aviso do compilador), então as curvas ficam literais em cada `animate` (`ease-out`; o sheet usa `cubic-bezier(0.2, 0.8, 0.2, 1)`).
- `Flickable.viewport-y` está obsoleto: usar `content-y`.
- `Color.darker(f)` divide o brilho (HSV) por `1 + f`: `darker(0.12)` reduz ~10,7%. Para exatamente 12% seria `darker(0.136)`. Mantido 0,12 do handoff.
- `Path` com `viewbox` de 1 unidade = 1 px mantém o `stroke-width` em px (sem escala), então trilho e arco do anel coincidem. Comandos dinâmicos com `\{...}` funcionam.
- Toque fora dos limites do pai chega ao filho (sem `clip`): o FAB (30 px acima da `NavBar`) recebeu clique sintético. As áreas estendidas (Chip, Toggle, +250 ml, subtarefa) usam o mesmo mecanismo, mas só o FAB tem teste.
- Build em desktop: as features padrão do Slint puxam `fontconfig`; sem `libfontconfig-devel`/`fontconfig.pc` o `cargo build` falha em `yeslogic-fontconfig-sys`. No ambiente do spike foi contornado com um `fontconfig.pc` falso fora do repositório (`PKG_CONFIG_PATH`). O build Android não usa isso.

### Pontos do esqueleto corrigidos

Os 26 pontos da lista original do handoff foram tratados assim.

| # | Ponto | Resolução |
|---|---|---|
| 1 | `IconButton`: `accessible-label` próprio colidia | Propriedade própria removida; a tela preenche o `accessible-label` embutido |
| 2 | `x`/`y` em filho de layout (`Chip`, `HabitRow`) | Envolvidos em `VerticalLayout { alignment: center; ... }` |
| 3 | Callback `changed` | Renomeado: `toggled(bool)` (Toggle, CheckCircle) e `selected(int)` (Segmented) |
| 4 | Fonte variável e pesos | Pesos 400/600/700 distintos (ver acima); Android a conferir |
| 5 | `font-family` ausente | `Label` aplica a família por token; `RitmoWindow` define a padrão |
| 6 | `ProgressRing` | Traço em px (viewbox 1:1), `stroke-line-cap: round`, 100% como anel cheio, animação 250 ms |
| 7 | Papéis de acessibilidade | Existem e compilam (TalkBack: ver pendências) |
| 8 | Sombras | Só o `HeroCard` (uma camada, Light); sombra do segmentado removida |
| 9 | `darker(0.12)` | Confirmado (≈ −10,7%, ver acima) |
| 10 | `text: root.day` | `"\{root.day}"` |
| 11 | `duration` com expressão | Confirmado; tokens `motion-*` com `reduce-motion` |
| 12 | Caminhos `@image-url`/`import` | Relativos ao `.slint`: `../../assets/...` em `ui/components/`, `../assets/...` em `ui/` |
| 13 | Nomes que colidem | Ver acima (`padding`/`spacing`, `AccessibleRole.text`) |
| 14 | Bordas tracejadas | `DashedBorder` com `stroke-dash-array` |
| 15 | `heatmap` em ternário | Compila e funciona; `Theme.heat-color(nivel)` |
| 16 | Estado duplicado | Todas as propriedades de estado são `in` + callback |
| 17 | `DayCell` incompleto | `StatusMarker` com os 5 estados (meio preenchido, ×, check, tracejado); pendente com borda `text-muted` |
| 18 | `Segmented` com hex e `Theme.dark` | Token `segmented-active`, sem sombra |
| 19 | Brilho do `Fab` | Removido |
| 20 | `NavBar` | 5 slots iguais por posição calculada; FAB desenhado e tocável fora da barra; `bottom-inset` |
| 21 | `BottomSheet` | Animação de entrada e fade do scrim, `open`, inset inferior |
| 22 | Alvos abaixo de 44 | `TouchArea` de no mínimo 44 (Chip, Toggle, +250 ml, subtarefa, itens do segmentado) |
| 23 | `HabitRow` bloqueado e rótulos | `locked` com cadeado; `accessible-label` com nome e subtítulo |
| 24 | Literais | Valores movidos para `Theme`; restam só os literais forçados pelo compilador |
| 25 | `Snackbar` | Largura da ação por conteúdo (≥ 44); sem temporizador por desenho (Rust) |
| 26 | Tracking e números | `letter-spacing` via `Theme.type-*`; sem algarismos tabulares (caixas de largura fixa onde o número muda) |

## Pontos a verificar

O que ainda não foi verificado.

1. **Aparelho Android:** pesos da fonte variável, `Window.safe-area-insets`, e se o backend repassa os papéis de acessibilidade ao TalkBack ([acessibilidade.md](acessibilidade.md)). Tudo acima foi medido no desktop.
2. **Comparação com os `.dc.html`:** a galeria foi conferida em Light e Dark contra as medidas e o DESIGN.md, mas não houve render lado a lado de `Components.dc.html` e `NavBar.dc.html`. Em particular a sombra do card hero (duas camadas no design, uma no Slint) e o `darker(0.12)` do toque.
3. **Áreas de toque estendidas:** confirmadas por construção e pelo teste do FAB; falta toque sintético ou em aparelho em Chip, Toggle, +250 ml e subtarefa.
4. **Contraste:** `partial` como texto sobre `surface-2` e número em `missed` sobre `missed-soft` ficam abaixo de 4,5:1 ([acessibilidade.md](acessibilidade.md)). O `Badge` e o `DayCell` evitam a combinação usando `text` para o texto ([PROVISÓRIO](../pendencias.md#partial-half), abaixo).
5. **Entrelinha:** o `Text` do Slint não tem `line-height`; o `body` (14/400, entrelinha 1,5) é renderizado com a entrelinha padrão da fonte.

## Decisões provisórias (onda 1)

**[PROVISÓRIO](../pendencias.md#componentes-onda-1) (onda 1):** decisões tomadas sem doc. Confirmar com o usuário.

1. `HeroCard` é um componente à parte (e não um `hero: bool` no `Card`): a sombra não liga por flag sem custo de camada em todo card.
2. `Card` empilha os filhos na vertical com `content-padding` 16 e `content-spacing` 12 (o esqueleto deixava o padding por conta de quem usa).
3. `TextButton` (não estava no catálogo) para "+ Adicionar" e "Cancelar".
4. `Badge`: texto em `text` nos tons coloridos (contraste), fundo `*-soft`, ícone opcional na cor do tom. `StatusMarker` é um componente extra para legenda e visão Semana.
5. `DayCell` com número: o número usa `text` (`on-accent` no concluído, `text-muted` no não programado) e a metade cheia do parcial usa o token novo `partial-half` (`partial` a 50%), para o número continuar legível ([PROVISÓRIO](../pendencias.md#partial-half)). Sem número (`StatusMarker` puro) a metade usa `partial` cheio, como no design.
6. Tipografia: `type-control` 13/600 (Chip, Segmented, DayCell, botão +250 ml) e `type-action` 14/700 (ação do Snackbar, blocos de água, `TextButton`) como tokens, até a decisão sobre a escala ([tipografia-e-icones.md](tipografia-e-icones.md)) ([PROVISÓRIO](../pendencias.md#type-control-action)). Rótulo da navegação 11 px com peso 700 ativo e 500 inativo ([PROVISÓRIO](../pendencias.md#nav-label-peso)).
7. Movimento: `motion-control` único de 160 ms para check e toggle (DESIGN.md: 150–180 ms) ([PROVISÓRIO](../pendencias.md#motion-control)); `opacity-pressed` 0,7 para o toque nos botões sem fundo próprio ([PROVISÓRIO](../pendencias.md#opacity-pressed)).
8. Raio 12 virou o token `radius-item` (quadrado de ícone e item do segmentado); `radius-subtask` 9 ([PROVISÓRIO](../pendencias.md#radius-item)).
9. Grade de 4: padding do chip 16 (design 14), espaço da linha de hábito 12 (design 10), margem da barra 4 (design 6), alça do sheet a 8 px do topo (design 10).
10. `Icons.by-name(nome)` mapeia o nome do arquivo para a imagem (chave vinda do Rust/banco); nome desconhecido devolve `cat-generic`.
11. `TextField`: `text` in-out; borda de foco/erro de 2 px (design 1,5).
12. `ConfirmDialog`: tocar no scrim cancela; sem animação; ícone de 48 (`Theme.dialog-icon`) ([PROVISÓRIO](../pendencias.md#scrim-fecha)).
13. `BottomSheet.sheet-height` fixo (padrão 600), sem altura pelo conteúdo ([PROVISÓRIO](../pendencias.md#sheet-altura-fixa)).
14. `WaterQuickAdd` com ícone de gota (tela Hidratação), bloco de 76 de altura e raio 18, como no DESIGN.md §5.12.
15. `MetricTile`: valor em `stat` 24 (DESIGN.md), não os 20 do `Main.dc.html`.
16. `NavBar.bottom-inset`: a tela liga a `Window.safe-area-insets.bottom`.
17. `Heatmap`: células tipadas (`HeatCell` com `kind`, `level`, `today`); hoje com contorno `text`; futuros e neutros tracejados em `line` ([PROVISÓRIO](../pendencias.md#heatmap-hoje-borda)).

## Divergências

Vale o DESIGN.md.

1. **Altura do segmentado:** o DESIGN.md só dá raio 16 e padding 4. `components.slint` usa 48. As telas Calendário, Hábitos e Analytics usam itens de 40 (total 48); `Components.dc.html` mostra itens de 38. Usado 48.
2. **Sombra do FAB e do segmentado:** removidas ([tokens.md](tokens.md)).
3. **Fonte 13/600** em Chip, Segmented e DayCell: ver [tipografia-e-icones.md](tipografia-e-icones.md).
