# Estados visuais

Visual e uso dos cinco estados do calendário e do hábito, mais o dia neutro e o estado bloqueado. Devem ser idênticos em todo lugar do app.

Fonte: [DESIGN.md §3 (Estados do calendário), §5.1, §6.2, §6.3, §6.5](../ritmo-design-handoff/DESIGN.md), [Components.dc.html](../ritmo-design-handoff/screens/Components.dc.html), [Calendar.dc.html](../ritmo-design-handoff/screens/Calendar.dc.html), [theme.slint](../ritmo-design-handoff/slint/theme.slint), [decisoes.md](../decisoes.md) (D2, D8, D10, D11)

## Regras

1. **Forma + cor.** Cada estado se distingue pela forma mesmo sem ver cor: cheio com check, meio preenchido, só borda, borda com ×, tracejado vazio.
2. **Um visual por estado, em todo lugar:** célula do mês, marcador da semana, legenda, detalhe do hábito, selos. Nenhuma tela cria variação própria de cor ou forma.
3. **A UI não calcula estado.** Ela recebe o `DayStatus` já calculado pelo domínio (regras em DESIGN.md §6.2 e §6.3, com as decisões D2 e D8 de [../decisoes.md](../decisoes.md)) e só desenha.
4. Todo estado tem nome textual acessível (ver [acessibilidade.md](acessibilidade.md)).
5. **Tracejado** (não programado, dia neutro, dias futuros do heatmap): `Path` com `stroke-dash-array` (decisão D10). **Confirmado no spike:** a propriedade existe no Slint 1.19.1 e renderiza; só aceita literais (`[4px, 3px]`). Está em `DashedBorder` ([componentes.md](componentes.md)); o SVG de anel tracejado não foi necessário.

## Os cinco estados

Enum `DayStatus { done, partial, pending, missed, unscheduled }` em `theme.slint`.

| Estado | `DayStatus` | Forma | Cores (tokens) | Quando |
|---|---|---|---|---|
| Concluído | `done` | Círculo cheio com check | Fundo `accent`, check `on-accent` | Todos os hábitos programados atingiram a meta ideal, ou conclusão manual |
| Parcial | `partial` | Borda de 2 px e círculo preenchido pela metade | Borda e metade `partial`, outra metade `partial-soft` | Hoje: progresso > 0 e abaixo da ideal. Dia passado: meta mínima atingida e abaixo da ideal |
| Pendente | `pending` | Só borda de 2 px, sem preenchimento nem ícone | Borda `text-muted` | Programado, hoje ou futuro, sem progresso |
| Não cumprido | `missed` | Borda de 2 px, fundo suave e × | Fundo `missed-soft`, borda e × `missed` | Dia passado, programado, abaixo da meta mínima (inclui progresso 0) |
| Não programado | `unscheduled` | Borda tracejada de 2 px, vazio | Borda `line` | O hábito não ocorre naquele dia. Também o dia neutro (ver abaixo) |

Detalhes da referência (`Components.dc.html`, função `mark`):

- O meio preenchimento do parcial é um conic-gradient: começa no topo, sentido horário, metade em `partial` e o resto em `partial-soft`.
- Os ícones são `check.svg` e `x.svg`, em traço grosso, dentro do marcador.
- Marcador na legenda: 26 px. Marcador da visão Semana: 24 px.

Implementação: `StatusMarker` (`ui/components/habits.slint`) desenha os cinco estados em qualquer tamanho (legenda 26, semana 24, mês 38); o `DayCell` o usa com o número do dia.

**Célula com número (Mês), [PROVISÓRIO](../pendencias.md#partial-half):** o número substitui o ícone (check, ×) e a forma do círculo continua. Para o número seguir legível sobre a metade cheia do parcial, essa metade usa `partial-half` (`partial` a 50%) em vez de `partial` cheio, e o número usa `text` (`on-accent` no concluído, `text-muted` no não programado). Sem número (legenda, visão Semana) a metade é `partial` cheio, como no design. O número em `text` no não cumprido também evita o contraste baixo de `missed` sobre `missed-soft` ([acessibilidade.md](acessibilidade.md)).

### Estado do hábito por dia (decisão D2)

A tabela substitui as regras 5 e 6 do §6.2 e vale para o marcador do hábito (Semana, Detalhe, histórico). O domínio calcula; a UI só desenha ([estado-do-habito.md](../dominio/estado-do-habito.md)).

| Dia | Progresso | Estado |
|---|---|---|
| Passado | ≥ ideal | Concluído |
| Passado | ≥ mínima e < ideal | Parcial (mínima atingida) |
| Passado | < mínima (inclui 0) | Não cumprido |
| Hoje | ≥ ideal | Concluído |
| Hoje | > 0 e < ideal | Parcial |
| Hoje ou futuro | 0 | Pendente |

Conclusão manual (`manual_done`) e pulado vêm antes destas regras. O critério do hábito é o mesmo da sequência. Sem meta mínima, vale mínima = ideal (decisão D3): dia passado abaixo da ideal é não cumprido.

## Dia neutro (decisão D8)

Dia sem nenhum hábito programado:

- Usa o visual de não programado: borda tracejada de 2 px, vazio, borda `line`.
- Percentual do dia: "—".
- Fica fora da sequência e de todos os denominadores (taxa, dias perfeitos, heatmap).

Hoje sem progresso é pendente, e não parcial: o §3 vale sobre o §6.3 (decisão D8).

## Onde cada estado aparece

| Contexto | Regra |
|---|---|
| Visão Semana (hábito × dia) | Marcador de 24 px com o visual completo. Toque no cabeçalho do dia seleciona (DESIGN.md §5.2); o marcador de 24 px não é descrito como alvo de toque. |
| Visão Mês | Círculo de 38 px com o número do dia. Estado agregado do dia (ver abaixo). Dia neutro com o visual de não programado. Dias do mês seguinte a 55% de opacidade. Seleção: anel de 2 px `text`. Hoje: ponto de 4 px `accent` abaixo. |
| Legenda | Os cinco estados, com o visual completo. |
| Card do dia selecionado | Selo textual: "Metas cumpridas", "Parcial", "Não cumprido", "Programado". |
| Histórico do hábito | Selo textual Ideal, Mínima ou Não cumprido. |
| Dashboard, faixa de 7 dias | Não usa estes estados: anel de 40 px com % do dia; hoje = círculo `accent` cheio. Dia neutro: anel tracejado, sem arco de %. |
| Heatmap | Escala própria de 5 níveis (`Theme.heatmap`). Dias futuros tracejados em `line`, hoje com contorno. Dia neutro com o visual de não programado e fora do denominador do percentual. |

Estado agregado do dia (DESIGN.md §6.3, com D8): dia perfeito → concluído; dia passado com todos os hábitos programados não cumpridos → não cumprido; hoje ou futuro sem progresso → pendente; nenhum hábito programado → neutro (visual de não programado); qualquer outro caso → parcial.

No Mês, o número do dia ocupa o círculo e substitui o ícone (check, ×). A forma do círculo (cheio, meio preenchido, só borda, fundo suave com borda) continua obrigatória. Isso é uma interpretação para conciliar o DESIGN.md com `Calendar.dc.html`; confirmar ao implementar.

## Hábito bloqueado

Não é um valor de `DayStatus`. Vale para a linha de hábito (`HabitRow`) quando há dependência não concluída no dia (DESIGN.md §5.1, §6.5).

- Ícone de cadeado no lugar do check: `assets/icons/lock.svg` (24×24, traço 2, pontas arredondadas; decisão D11), tingido por `colorize`.
- Check desabilitado: o toque não conclui. Implementado em `CheckCircle`/`HabitRow` (`locked`).
- Subtítulo "Depois de <hábito>".
- Não muda o cálculo de "não cumprido".
- O DESIGN.md diz que este estado não está desenhado. Cor do cadeado não definida: usar `text-muted` até decisão.

## Estados da linha de hábito (Dashboard)

| Situação | Visual |
|---|---|
| Pendente | Check vazio: círculo de 44 com borda de 2 px `line`. Nome em `text`. |
| Parcial (subtarefas, quantidade, duração, contador, alimentação, hidratação) | Barra de 4 px na cor da categoria, só quando 0 < progresso < 1. Check vazio. |
| Concluído | Check cheio `accent` com `on-accent`. Nome em `text-muted`. Sem barra. |
| Bloqueado | Ver acima. |

O check vazio usa borda `line` e o estado pendente do calendário usa `text-muted`. São componentes diferentes (controle de ação e marcador de estado); manter assim.

## Divergências e lacunas

Vale o DESIGN.md.

1. **Célula do mês em `Calendar.dc.html` e `DayCell` do esqueleto:** mostram só o número, com parcial = `partial-soft` cheio + borda (mesma forma do não cumprido, só muda a cor) e pendente com borda `line`. O DESIGN.md exige parcial meio preenchido e pendente com borda `text-muted`. Seguido o DESIGN.md: o `DayCell` de `ui/` desenha os cinco estados, inclusive o tracejado (e o dia neutro).
2. **"Pulado"** (§6.2) sai do cálculo do dia como não programado, mas o DESIGN.md não define visual próprio. Em aberto: até decisão, tratar como não programado no calendário.
3. **`Theme.status-color`:** devolve `text-muted` para pendente e não programado. A borda tracejada de não programado é `line` e o ícone/texto é `text-muted`; não usar `status-color` para a borda.
