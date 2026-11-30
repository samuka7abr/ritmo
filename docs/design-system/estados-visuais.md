# Estados visuais

Visual e uso dos cinco estados do calendário e do hábito, mais o estado bloqueado. Devem ser idênticos em todo lugar do app.

Fonte: [DESIGN.md §3 (Estados do calendário), §5.1, §6.2, §6.3, §6.5](../ritmo-design-handoff/DESIGN.md), [Components.dc.html](../ritmo-design-handoff/screens/Components.dc.html), [Calendar.dc.html](../ritmo-design-handoff/screens/Calendar.dc.html), [theme.slint](../ritmo-design-handoff/slint/theme.slint)

## Regras

1. **Forma + cor.** Cada estado se distingue pela forma mesmo sem ver cor: cheio com check, meio preenchido, só borda, borda com ×, tracejado vazio.
2. **Um visual por estado, em todo lugar:** célula do mês, marcador da semana, legenda, detalhe do hábito, selos. Nenhuma tela cria variação própria de cor ou forma.
3. **A UI não calcula estado.** Ela recebe o `DayStatus` já calculado pelo domínio (regras em DESIGN.md §6.2 e §6.3) e só desenha.
4. Todo estado tem nome textual acessível (ver [acessibilidade.md](acessibilidade.md)).

## Os cinco estados

Enum `DayStatus { done, partial, pending, missed, unscheduled }` em `theme.slint`.

| Estado | `DayStatus` | Forma | Cores (tokens) | Quando |
|---|---|---|---|---|
| Concluído | `done` | Círculo cheio com check | Fundo `accent`, check `on-accent` | Todos os hábitos programados atingiram a meta ideal, ou conclusão manual |
| Parcial | `partial` | Borda de 2 px e círculo preenchido pela metade | Borda e metade `partial`, outra metade `partial-soft` | Algum progresso, mas nem tudo concluído |
| Pendente | `pending` | Só borda de 2 px, sem preenchimento nem ícone | Borda `text-muted` | Programado, hoje ou futuro, sem conclusão |
| Não cumprido | `missed` | Borda de 2 px, fundo suave e × | Fundo `missed-soft`, borda e × `missed` | Dia passado, programado, abaixo da meta mínima |
| Não programado | `unscheduled` | Borda tracejada de 2 px, vazio | Borda `line` | O hábito não ocorre naquele dia |

Detalhes da referência (`Components.dc.html`, função `mark`):

- O meio preenchimento do parcial é um conic-gradient: começa no topo, sentido horário, metade em `partial` e o resto em `partial-soft`.
- Os ícones são `check.svg` e `x.svg`, em traço grosso, dentro do marcador.
- Marcador na legenda: 26 px. Marcador da visão Semana: 24 px.

## Onde cada estado aparece

| Contexto | Regra |
|---|---|
| Visão Semana (hábito × dia) | Marcador de 24 px com o visual completo. Toque no cabeçalho do dia seleciona (DESIGN.md §5.2); o marcador de 24 px não é descrito como alvo de toque. |
| Visão Mês | Círculo de 38 px com o número do dia. Estado agregado do dia (ver abaixo). Dias do mês seguinte a 55% de opacidade. Seleção: anel de 2 px `text`. Hoje: ponto de 4 px `accent` abaixo. |
| Legenda | Os cinco estados, com o visual completo. |
| Card do dia selecionado | Selo textual: "Metas cumpridas", "Parcial", "Não cumprido", "Programado". |
| Histórico do hábito | Selo textual Ideal, Mínima ou Não cumprido. |
| Dashboard, faixa de 7 dias | Não usa estes estados: anel de 40 px com % do dia; hoje = círculo `accent` cheio. |
| Heatmap | Escala própria de 5 níveis (`Theme.heatmap`). Dias futuros tracejados em `line`, hoje com contorno. |

Estado agregado do dia (DESIGN.md §6.3): dia perfeito → concluído; todos os hábitos programados não cumpridos → não cumprido; dia futuro → pendente; qualquer outro caso → parcial.

No Mês, o número do dia ocupa o círculo e substitui o ícone (check, ×). A forma do círculo (cheio, meio preenchido, só borda, fundo suave com borda) continua obrigatória. Isso é uma interpretação para conciliar o DESIGN.md com `Calendar.dc.html`; confirmar ao implementar.

## Hábito bloqueado

Não é um valor de `DayStatus`. Vale para a linha de hábito (`HabitRow`) quando há dependência não concluída no dia (DESIGN.md §5.1, §6.5).

- Ícone de cadeado no lugar do check.
- Check desabilitado: o toque não conclui.
- Subtítulo "Depois de <hábito>".
- Não muda o cálculo de "não cumprido".
- O DESIGN.md diz que este estado não está desenhado. Cor do cadeado não definida: usar `text-muted` até decisão. O ícone não existe em `assets/icons/` (ver [tipografia-e-icones.md](tipografia-e-icones.md)).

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

1. **Célula do mês em `Calendar.dc.html` e `DayCell` do esqueleto:** mostram só o número, com parcial = `partial-soft` cheio + borda (mesma forma do não cumprido, só muda a cor) e pendente com borda `line`. O DESIGN.md exige parcial meio preenchido e pendente com borda `text-muted`. Seguir o DESIGN.md. O `DayCell` também não desenha "não programado" tracejado.
2. **"Não cumprido": §3 contra §6.2.** O §3 diz "dia passado, programado, abaixo da meta mínima". O §6.2 diz que progresso > 0 já é parcial e que só dia passado sem progresso é não cumprido. O DESIGN.md §5.4 também pinta de vermelho a barra "abaixo da meta mínima". Em aberto: perguntar qual regra vale. Até lá, a UI consome o estado calculado pelo domínio e não recalcula.
3. **"Pulado"** (§6.2) sai do cálculo do dia como não programado, mas o DESIGN.md não define visual próprio. Em aberto: até decisão, tratar como não programado no calendário.
4. **`Theme.status-color`:** devolve `text-muted` para pendente e não programado. A borda tracejada de não programado é `line` e o ícone/texto é `text-muted`; não usar `status-color` para a borda.
