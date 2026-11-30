# Acessibilidade

Regras de alvo de toque, contraste, estado sem depender de cor, redução de animação, leitor de tela e áreas seguras.

Fonte: [DESIGN.md §1, §2.1, §2.3, §2.4, §8, §9](../ritmo-design-handoff/DESIGN.md), [tokens.json](../ritmo-design-handoff/tokens/tokens.json), [Components.dc.html](../ritmo-design-handoff/screens/Components.dc.html), [Calendar.dc.html](../ritmo-design-handoff/screens/Calendar.dc.html)

## Alvo de toque

**Nenhum alvo de toque menor que 44×44** (critério de aceite do DESIGN.md §9). Token `Theme.touch-min`.

O visual pode ser menor que 44 desde que a área tocável tenha pelo menos 44×44. No Slint, isso significa um `TouchArea` maior que o elemento desenhado. Confirmar que o toque fora dos limites do pai chega ao filho (sem `clip: true` em ancestrais).

| Componente | Visual | Situação |
|---|---|---|
| `CheckCircle` | 44 | Ok |
| `IconButton` | 44×44 | Ok |
| `Fab` | 64×64 | Ok |
| `NavItem` | altura mínima 56 | Ok |
| `DayCell` | 44×48 | Ok |
| Ação do `Snackbar` | 100×52 | Ok |
| Botões principal e secundário | altura 52 | Ok |
| Subtarefa | checkbox 28, linha inteira tocável | Ok, desde que a linha tenha ≥ 44 de altura |
| `Chip` de filtro | altura 36 | Área de 44 de altura implementada (`TouchArea` maior que o visual) |
| Botão inline "+250 ml" | 76×36 | Área de 44 de altura implementada |
| `Toggle` | 52×32 | Área de 44 de altura implementada |
| `SubtaskCheckbox` | 28 | Área 44×44 implementada (a linha inteira deve ser tocável na tela) |
| Item do `Segmented` | 40 | Área cobre os 48 de altura do trilho |
| Círculos de dia da semana (formulário) | 42 | Ampliar a área para 44 |
| Marcador da semana | 24 | Não é alvo; o toque é no cabeçalho do dia |
| Heatmap | 10 ou 15 | Não interativo |

As quatro linhas "ampliar" são conflitos entre medidas do DESIGN.md (chip 36 em §3, toggle 52×32, círculos 42 em §5.8) e o critério de 44 em §9. A regra aplicada aqui: manter o visual e ampliar a área tocável. Em aberto: confirmar com o autor do design.

## Contraste

- `text-muted` deve passar 4.5:1 nos dois temas (DESIGN.md §2.1). Isso é uma regra de projeto: nenhum valor de `text-muted` pode ser alterado sem conferir.
- Medido para este guia (fórmula WCAG 2.x, sobre cada fundo):

| Fundo | Light | Dark |
|---|---|---|
| `bg` | 5,69 | 7,44 |
| `surface` | 6,17 | 6,85 |
| `surface-2` | 5,38 | 6,15 |
| `sheet` | 5,85 | 6,98 |

- Texto sobre `accent` usa `on-accent`: 5,35:1 no Light e 10,05:1 no Dark.
- Pontos abaixo de 4,5:1 (medidos, Light): `partial` como texto sobre `surface-2` (4,37) e número em `missed` sobre `missed-soft` (cerca de 4,19, com o fundo suave composto sobre `bg`). Evitar texto pequeno nessas combinações. O `DayCell` não cumprido usa exatamente a segunda. Em aberto: decidir (por exemplo, número em `text` no estado não cumprido, mantendo borda e fundo em `missed`).
- Texto de estado e de erro nunca fica só na cor: acompanha ícone ou palavra.

## Estado não depende só de cor

- Os cinco estados do calendário têm forma própria. O dia neutro (sem hábito programado) usa o visual de não programado, tracejado (decisão D8, ver [../decisoes.md](../decisoes.md)). Ver [estados-visuais.md](estados-visuais.md).
- Hábito bloqueado: cadeado (`assets/icons/lock.svg`, decisão D11) mais o texto "Depois de <hábito>". O cadeado nunca é o único sinal.
- Ações destrutivas (Excluir, Apagar tudo) usam `missed` e também texto explícito; o diálogo de exclusão explica o que será apagado.
- Gráficos de barra: meta mínima e meta ideal são linhas tracejadas rotuladas; "acima da meta" nas barras de kcal usa a cor de gordura, então o valor numérico deve aparecer em texto.
- Heatmap: 5 níveis por luminosidade, com legenda "Menos → Mais" e o percentual de dias cumpridos em texto ao lado.
- Categorias: o nome da categoria acompanha o ícone ou o ponto de cor em chips e legendas.

## Redução de animação

Respeitar a configuração do sistema de remover animações. Detalhes e fallback em [movimento.md](movimento.md).

## Leitor de tela

- Todo controle só com ícone (`IconButton`, `Fab`, voltar, menu de ações, editar, configurações) precisa de rótulo acessível. O `Fab` tem rótulo padrão; o voltar/fechar do `ScreenHeader` também. O `IconButton` usa o `accessible-label` embutido do Slint: a tela deve preenchê-lo.
- Padrão de rótulo das telas de referência: células de calendário como "<data>, <estado>" (ex.: "30 nov, Parcial"); anéis com o percentual; toggles com "ligado/desligado".
- Papéis usados: `button`, `checkbox`, `switch`, `tab`, `tab-list`, `progress-indicator`, `groupbox`. Todos existem e compilam no Slint 1.19.1 (spike, [componentes.md](componentes.md)), junto com `accessible-checkable`, `accessible-checked`, `accessible-enabled`, `accessible-item-selected` e `accessible-action-default`.
- Não verificado: se o backend Android do Slint repassa essas propriedades ao TalkBack. Tratar como risco até testar em aparelho.

## Insets e áreas seguras

- Respeitar a barra de status no topo e a barra de gestos embaixo (DESIGN.md §8).
- A barra de navegação tem 88 px e fica **acima** da área de gestos: altura total = 88 + inset inferior. O `NavBar` soma `bottom-inset`; a tela o liga a `Window.safe-area-insets.bottom`. `BottomSheet` também tem `bottom-inset`.
- Bottom sheets e snackbars também não podem ficar sob a barra de gestos: somar o inset inferior ao padding.
- Telas empilhadas sem barra inferior: o conteúdo rola até o limite da área de gestos, sem ficar escondido sob ela.
- Fonte dos insets: o Slint 1.19.1 expõe `Window.safe-area-insets` (`out`, com `top`, `bottom`...). Não verificado que o backend Android o preenche; se não preencher, o Rust lê os insets do Android por JNI e os publica em `Theme` ou numa global própria.
- O botão/gesto voltar do Android fecha sheet, depois diálogo, depois tela empilhada, nessa ordem.

## Não especificado no DESIGN.md

- Escala de fonte do sistema (texto maior): não definida. Em aberto.
- Foco por teclado e navegação por switch: não definidos.
