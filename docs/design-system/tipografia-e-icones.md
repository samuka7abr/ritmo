# Tipografia, ícones e marca

Regras de fonte, escala de texto, uso de ícones SVG e uso da marca (símbolo, lockups, ícone do app).

Fonte: [DESIGN.md §2.2, §8](../ritmo-design-handoff/DESIGN.md), [tokens.json (font, type)](../ritmo-design-handoff/tokens/tokens.json), [README do handoff](../ritmo-design-handoff/README.md), [assets/icons/](../ritmo-design-handoff/assets/icons/), [assets/logo/](../ritmo-design-handoff/assets/logo/), [decisoes.md](../decisoes.md) (D10, D11, D13)

## Fontes

- **Space Grotesk** (display): só para títulos de tela e números grandes. Peso 600. Token `Theme.font-display`.
- **Inter** (corpo): todo o resto. Token `Theme.font-body`.
- Ambas OFL (Google Fonts). Embutir os `.ttf` no app. Nunca usar fonte do sistema.
- Todo texto declara a família por token: o `Label` (`ui/components/text.slint`) aplica família, tamanho, peso e tracking de `Theme.type-*`, e o `RitmoWindow` define a Inter como família padrão da janela ([componentes.md](componentes.md)).

### Embutir as fontes

Os arquivos já estão no repositório, em `assets/fonts/` na raiz (decisão D13, ver [../decisoes.md](../decisoes.md)): `Inter-Variable.ttf` e `SpaceGrotesk-Variable.ttf`, com as licenças OFL ao lado (`Inter-OFL.txt`, `SpaceGrotesk-OFL.txt`). Não há o que baixar. Importar no `.slint` raiz (ex.: `import "../assets/fonts/Inter-Variable.ttf";`, como sugere o cabeçalho de `theme.slint`, com os `.slint` em `ui/`).

Pesos usados: Inter 400, 600, 700 (mais 500 no rótulo inativo da navegação) e Space Grotesk 600. **Verificado no spike (Slint 1.19.1, desktop):** a fonte variável distingue os pesos. Mesma frase em Inter 400/600/700: 260 / 267 / 269 px de largura e tinta crescente (715 mil, 879 mil, 946 mil); Space Grotesk 400 e 700 também renderizam diferentes. Mantidas as variáveis (decisão D13), sem trocar por estáticas. Não verificado em aparelho Android ([componentes.md](componentes.md)).

## Escala

| Token (`tokens.json`) | Família | Tam./peso | Tracking | Uso |
|---|---|---|---|---|
| `display-xl` | Space Grotesk | 34/600 | −2% | Números e destaques grandes (ex.: kcal) |
| `display-l` | Space Grotesk | 30/600 | −2% | Número grande (sem uso específico no DESIGN.md) |
| `screen-title` | Space Grotesk | 28/600 | −2% | Título de tela, saudação |
| `sheet-title` | Space Grotesk | 22/600 | −2% (ver Divergências) | Título de bottom sheet |
| `stat` | Space Grotesk | 24/600 | −2% | Números de tiles |
| `section` | Inter | 17/600 | 0 | Título de seção |
| `card-title` | Inter | 15/600 | 0 | Título de card, nome do hábito |
| `body` | Inter | 14/400, entrelinha 1,5 | 0 | Corpo, descrições, ajuda |
| `button` | Inter | 15/700 | 0 | Texto de botão |
| `caption` | Inter | 12/400 | 0 | Legenda, subtítulo, texto secundário |
| `label-caps` | Inter | 12/700 | +8%, caixa alta | Rótulos como "Recorrência" |
| `micro` | Inter | 11/600 | 0 | Rótulo da navegação, selos mínimos |

- Tracking: aplicar com `letter-spacing` do `Text` (decisão D10; existe no 1.19.1). Em `tokens.json` ele está em em: multiplicar pelo tamanho da fonte para obter px (ex.: −2% em 28 px = −0,56 px). `Theme.type-*` já traz o valor em px.
- Em `Theme`: `type-display-xl`, `type-display-l`, `type-screen-title`, `type-sheet-title`, `type-stat`, `type-section`, `type-card-title`, `type-body`, `type-button`, `type-caption`, `type-label-caps`, `type-micro`, mais os provisórios `type-control` (13/600) e `type-action` (14/700). O `Text` do Slint não tem entrelinha: o 1,5 do `body` não é aplicável.
- Números que mudam (contadores, horários em lista) usam algarismos tabulares. O Slint não expõe `font-features`, então use caixas de largura fixa para esses números, com o texto alinhado dentro da caixa (decisão D10).
- Caixa alta de `label-caps` deve vir no texto (Rust ou literal). Não assumir transformação automática no `Text` do Slint.
- Texto secundário sempre em `text-muted`.

## Ícones

- 45 SVGs de traço no handoff (`docs/ritmo-design-handoff/assets/icons/`, somente leitura), viewBox 24×24, `stroke="#000000"`, traço 2, pontas e junções arredondadas, sem preenchimento.
- Os ícones do app vivem em `assets/icons/` na raiz do repositório (decisão D13): os 45 do handoff e o `lock.svg` (decisão D11), no mesmo padrão. `ui/icons.slint` (`global Icons`) expõe cada um como `image` (`Icons.check`, `Icons.cat-water`...), com `Icons.category(c)` e `Icons.by-name(nome)`. Ícone novo = SVG novo em `assets/icons/` + uma linha em `icons.slint`.
- Cor sempre por `colorize` com token. Nunca editar o SVG para trocar cor.

```slint
Image { source: @image-url("../assets/icons/check.svg"); colorize: Theme.on-accent; width: 20px; height: 20px; }
```

- Sempre fixar `width` e `height` do `Image`. Sem isso o Slint usa 24×24.
- Tamanhos: 20 (listas), 22 (navegação), 16–18 (inline). O `+` do FAB usa 26 (esqueleto e `NavBar.dc.html`; o DESIGN.md não cita).
- Cor por contexto: ativo `accent`, inativo `text-muted`, sobre `accent` `on-accent`, ícone de categoria `category-color(c)`, destrutivo `missed`.
- Ícone sozinho (sem texto) precisa de rótulo de acessibilidade. Ver [acessibilidade.md](acessibilidade.md).
- Ícone novo deve seguir a convenção dos existentes: 24×24, `#000000`, traço 2, pontas redondas.

### Inventário

| Grupo | Arquivos |
|---|---|
| Categorias (7) | `cat-generic`, `cat-workout`, `cat-food`, `cat-water`, `cat-reading`, `cat-study`, `cat-sleep` |
| Mecanismos (5) | `mech-checkbox`, `mech-counter`, `mech-duration`, `mech-quantity`, `mech-subtasks` |
| Navegação | `home`, `calendar`, `habits`, `analytics`, `plus`, `settings`, `chevron-left`, `chevron-right`, `chevron-down`, `more-vertical`, `x` |
| Ações | `check`, `edit`, `copy`, `trash`, `archive`, `pause`, `skip`, `undo`, `download`, `upload`, `search`, `filter`, `link`, `grip` |
| Informação | `bell`, `bookmark`, `clock`, `database`, `flame`, `info`, `template`, `trophy` |
| Só no projeto | `lock` (hábito bloqueado, decisão D11), em `assets/icons/lock.svg` |
| Seletor de ícone do formulário de hábito | `cat-workout` (Halter), `flame` (Chama), `heart` (Coração), `cat-generic` (Alvo), `zap` (Raio), `timer` (Cronômetro). `heart`, `zap` e `timer` são do projeto, com os traços do `HabitForm.dc.html` ([PROVISÓRIO](../pendencias.md#form-icones-cores), ver [formulario-de-habito.md](../telas/formulario-de-habito.md)) |

Categorias e mecanismos têm ícone próprio; não reaproveitar um no lugar do outro.

## Marca e logo

### Símbolo

Anel de progresso aberto em 70° no canto superior direito, com um ponto na abertura (o dia de hoje completando a sequência).

- Grade 100×100, raio 34, traço 14 com pontas arredondadas, ponto Ø16 em (74,04; 25,96).
- **Abaixo de 32 px usar a versão bold:** traço 16, ponto Ø18.
- Verde da marca `#0B7A53`, menta `#A8EBC8` (tokens `brand.green`, `brand.mint`).

### Arquivos e quando usar

Os 13 SVGs de `docs/ritmo-design-handoff/assets/logo/` estão copiados em `assets/logo/` (nenhuma tela os usa ainda).

| Arquivo | Uso |
|---|---|
| `mark-light.svg` | Símbolo sobre fundo claro (traço `ink`, ponto verde) |
| `mark-dark.svg` | Símbolo sobre fundo escuro (traço claro, ponto no verde do Dark) |
| `mark-brand.svg` | Símbolo branco com ponto menta sobre o verde da marca |
| `mark-mono.svg` | Uma cor só, preto, para tingir com `colorize` |
| `mark-bold-light.svg`, `mark-bold-mono.svg` | Versão bold, abaixo de 32 px |
| `lockup-light.svg`, `lockup-dark.svg`, `lockup-brand.svg` | Símbolo + "ritmo" |
| `ic_launcher_background/foreground/monochrome.svg`, `playstore-512.svg` | Ícone do app e Play Store |

Não existe `mark-bold-dark` nem `mark-bold-brand`. Abaixo de 32 px sobre fundo escuro ou verde, usar `mark-bold-mono` com `colorize` (perde a cor distinta do ponto). Em aberto: criar as variantes se a distinção do ponto for necessária.

### Regras

- Área de proteção: x = 2 × Ø do ponto, em qualquer escala (`screens/LogoVersoes.dc.html`).
- Tamanho mínimo: lockup completo com 96 px de largura. Símbolo abaixo de 32 px: versão bold.
- A marca nunca funciona como acento de UI nem como ícone de tela.

### Lockups com texto

- Os `lockup-*.svg` têm 330×100. O texto "ritmo" é `<text>` em Space Grotesk 600, tamanho 78, tracking −3,5, ao lado do símbolo (escala 0,92).
- **Converter o texto em curvas antes de usar fora do app** (DESIGN.md §8). Dentro do app, não usar esses SVGs em `Image` sem converter: o `<text>` depende da fonte disponível no renderizador e pode não aparecer. Não verificado no Slint.

### Ícone do app (Android)

- Adaptativo 108×108: fundo verde da marca chapado, primeiro plano com o símbolo na zona segura (translate 20,5 e escala 0,67), camada monocromática para o ícone temático do Android 13+.
- Copiar `android/res/drawable/*.xml` e `android/res/mipmap-anydpi-v26/*.xml` para o `res/` do APK. `android:icon="@mipmap/ic_launcher"` e `android:roundIcon="@mipmap/ic_launcher_round"`.
- Android abaixo de 8: gerar PNGs a partir de `playstore-512.svg`.

## Divergências

Vale o DESIGN.md.

1. **Tracking do título de sheet:** DESIGN.md §2.2 aplica −2% a todo título Space Grotesk; `tokens.json` define −1% em `sheet-title`. Usar −2%.
2. **Escala fora do DESIGN.md:** o esqueleto e as telas usam 13/600 (Chip, Segmented, DayCell), 12/600 (botão +250 ml) e 14/700 (ação do Snackbar), combinações que não existem na escala. Em aberto: formalizar um token de controle 13/600 ou normalizar para a escala. **[PROVISÓRIO](../pendencias.md#type-control-action):** `Theme.type-control` (13/600) em Chip, Segmented, DayCell e no botão +250 ml, e `Theme.type-action` (14/700) na ação do Snackbar, nos blocos de água e no `TextButton`.
3. **Rótulo da navegação:** `NavBar.dc.html` e `components.slint` usam 11/500 (inativo) e 11/700 (ativo); o DESIGN.md define `micro` 11/600. **[PROVISÓRIO](../pendencias.md#nav-label-peso):** 11 px com peso 700 no ativo e 500 no inativo (o peso reforça o estado, que não depende só de cor). Em aberto.
4. **Espessura de traço dos ícones:** os SVGs têm traço 2 fixo. As telas de referência desenham com 1,9 (ícones de categoria), 2,2/1,8 (navegação ativa/inativa), 2,4 (FAB) e 2,6–3 (check e ×). O DESIGN.md não especifica. Usar os SVGs como estão; `colorize` não muda espessura.
5. **Cor do cadeado:** o ícone existe (`assets/icons/lock.svg`, decisão D11), mas a cor no hábito bloqueado não está definida. Usar `text-muted` até decisão ([estados-visuais.md](estados-visuais.md)).
