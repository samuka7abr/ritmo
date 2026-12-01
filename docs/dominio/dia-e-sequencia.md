# Dia, sequência e recorde

Define como os estados dos hábitos viram o resultado de um dia (% do dia, metas cumpridas, dia perfeito, estado no calendário) e como o resultado dos dias vira a sequência atual e o recorde.

Fonte: [DESIGN.md §6.3](../ritmo-design-handoff/DESIGN.md), com apoio de §3 (estados do calendário), §5.1, §5.2 e §7. As decisões D2, D7 e D8 ([decisoes.md](../decisoes.md)) fecham lacunas do §6.3.

## Hábitos que entram no dia

Para um dia `d`, seja `P(d)` o conjunto dos hábitos programados em `d` ([programacao.md](programacao.md)), menos os que estão **pulados** ([estado-do-habito.md](estado-do-habito.md)). Um dia em que todos os programados foram pulados tem `P(d)` vazio e é um **dia neutro**, igual ao dia sem hábito programado.

Tudo abaixo usa só `P(d)`. Hábitos bloqueados por dependência entram normalmente ([subtarefas-e-dependencias.md](subtarefas-e-dependencias.md)).

## Resultados do dia

| Resultado | Definição |
|---|---|
| % do dia | hábitos concluídos em `P(d)` / tamanho de `P(d)`. Só concluído conta. Parcial vale 0. Com `P(d)` vazio não há valor: a tela mostra "—", nunca 0% (decisão D8, ver ../decisoes.md). |
| Dia com metas cumpridas | `P(d)` não vazio e todo hábito de `P(d)` tem a meta mínima atingida (inclui os concluídos). Conta para a sequência. |
| Dia perfeito | `P(d)` não vazio e todo hábito de `P(d)` está concluído (meta ideal ou conclusão manual). |
| Dia neutro | `P(d)` vazio (decisão D8). Não é cumprido nem falhou. |

Todo dia perfeito é um dia com metas cumpridas. O contrário não vale: um dia em que um hábito atingiu só a mínima mantém a sequência, mas não é perfeito.

Em dia passado, o estado do hábito já segue a meta mínima (decisão D2): o hábito é concluído, parcial (mínima atingida) ou não cumprido. Logo, um dia passado tem as metas cumpridas quando nenhum hábito de `P(d)` está não cumprido. O critério do hábito é o mesmo da sequência.

### Dia neutro

Decisão D8 (ver ../decisoes.md). Dia sem nenhum hábito programado (`P(d)` vazio):

- Estado agregado **neutro**, com o visual de não programado (tracejado).
- % do dia "—".
- Fora da sequência: não soma nem quebra.
- Fora de todos os denominadores: "% dos dias com metas cumpridas" (§5.1), contagem de "dias perfeitos" (§5.5) e heatmap. No heatmap, o dia neutro é desenhado como não programado, sem nível de intensidade.
- Hábito pausado ou arquivado não está programado nos dias do período ([programacao.md](programacao.md), decisão D1). Se era o único, o dia é neutro.

## Estado agregado no calendário

Avalie em ordem. A primeira regra que se aplica define o estado do dia.

| # | Condição | Estado do dia |
|---|---|---|
| 1 | `P(d)` vazio | **neutro** (visual de não programado, decisão D8) |
| 2 | dia perfeito | concluído |
| 3 | todo hábito de `P(d)` está não cumprido | não cumprido |
| 4 | `d` é hoje ou futuro e nenhum hábito de `P(d)` tem progresso (todos pendentes) | pendente (decisão D8) |
| 5 | qualquer outro caso | parcial |

O §6.3 diz "futuro → pendente; resto → parcial". A regra 4 estende o pendente a hoje sem nenhum progresso, que é o que o §3 define: o §3 vale sobre o §6.3 (decisão D8). Hoje com algum progresso, mesmo parcial, não é pendente.

O estado agregado serve só para exibir o calendário. A sequência nunca lê esse estado. Ela usa "dia com metas cumpridas", que é outra coisa: um dia agregado como parcial pode manter a sequência (todos na mínima) ou quebrá-la (um hábito abaixo da mínima).

## Sequência atual

Cada dia recebe um dos três resultados para a sequência:

| Resultado | Quando |
|---|---|
| cumprido | dia com metas cumpridas |
| falhou | `P(d)` não vazio e o dia não teve as metas cumpridas |
| neutro | `P(d)` vazio (dia neutro, decisão D8) |

Cálculo:

1. Comece com `n = 0`.
2. Percorra os dias de ontem para trás. Cumprido soma 1 a `n`. Neutro não soma e não interrompe. Falhou interrompe a contagem.
3. Pare também no dia mais antigo com dado (a menor `habit.start_date`).
4. Depois, se hoje é cumprido, some 1 a `n`.

Regras de hoje:

- Hoje cumprido entra na sequência.
- Hoje em andamento (hábitos ainda pendentes ou abaixo da mínima) não soma e **não quebra**. A sequência continua valendo até ontem.
- Hoje sem hábito programado é neutro.
- Hoje é o único dia em que "falhou" ainda não é definitivo. Só vira falha quando passa.

Dia neutro nunca quebra nem soma. Isso cobre dias sem hábito programado, dias em que todos os programados foram pulados e dias em que os hábitos estavam pausados ou arquivados ([programacao.md](programacao.md), decisão D1).

A sequência deve ser recalculada a cada mudança que afete hoje: marcar ou desmarcar hábito, adicionar ou desfazer água, marcar subtarefa. O critério de aceite do §9 exige atualização imediata.

## Recorde

- O recorde é a maior sequência histórica, calculada com os mesmos resultados cumprido, falhou e neutro.
- Uma corrida cresce em dia cumprido, não muda em dia neutro e termina em dia que falhou.
- O recorde nunca é menor que a sequência atual. Se a atual passa o maior valor anterior, o recorde acompanha.
- O recorde **não é armazenado** (decisão D7, ver ../decisoes.md). Ele é calculado a partir dos agregados diários ([../arquitetura/performance.md](../arquitetura/performance.md)). O valor devolvido deve ser igual ao do recálculo completo sobre os resultados diários.

## Casos de teste

### Resultado do dia

Cada linha lista os estados dos hábitos em `P(d)`. Abreviações: conc = concluído, parc = parcial, nc = não cumprido, pend = pendente. "min" indica meta mínima atingida. Em dia passado, parcial é sempre "parc (min)" (decisão D2). "sem min" só existe hoje.

| # | Hábitos em `P(d)` | Dia | % do dia | Metas cumpridas | Perfeito | Estado agregado |
|---|---|---|---|---|---|---|
| 1 | conc, conc | passado | 100% | sim | sim | concluído |
| 2 | conc, parc (min) | passado | 50% | sim | não | parcial |
| 3 | conc, nc | passado | 50% | não | não | parcial |
| 4 | nc, nc | passado | 0% | não | não | não cumprido |
| 5 | nc, parc (min) | passado | 0% | não | não | parcial |
| 6 | pend, pend | futuro | 0% | não | não | pendente |
| 7 | conc, pend | hoje | 50% | não | não | parcial |
| 8 | pend, pend | hoje | 0% | não | não | pendente (decisão D8) |
| 9 | parc (min) | hoje | 0% | sim | não | parcial |
| 10 | parc (sem min) | hoje | 0% | não | não | parcial |
| 11 | conc, parc (sem min) | hoje | 50% | não | não | parcial |
| 12 | conc, pulado | passado | 100% | sim | sim | concluído |
| 13 | conc por `manual_done = 1` com progresso abaixo da mínima | passado | 100% | sim | sim | concluído |
| 14 | pulado, pulado | passado | "—" | não | não | neutro (decisão D8) |
| 15 | nenhum programado | qualquer | "—" | não | não | neutro (decisão D8) |
| 16 | pulado, pulado | hoje | "—" | não | não | neutro (decisão D8) |

Exemplo com os dados do §7, hoje = 2026-11-30 (segunda). Programados: Meditação (conc), Sono (parc, min), Estudos (conc), Creatina (conc), Upper Body (parc, 3 de 5, sem min), Alimentação (parc), Hidratação (parc), Leitura (conc, 20 páginas). Lower Body (quarta) e Full Body (sexta) não são programados hoje. Resultado: 4 de 8, 50%, sem metas cumpridas (Upper Body, 3 de 5, está abaixo da mínima de 4. Alimentação, 1.480 kcal, está abaixo da mínima de 1.920. Hidratação, 1.750 ml, está abaixo da mínima de 2.400), não perfeito, estado parcial (há progresso, decisão D8). A sequência atual de 12 do §7 conta até ontem e não inclui hoje. O handoff não declara esses valores como esperados. O exemplo é derivado das regras.

### Sequência

Notação: dias do mais antigo para ontem, depois `|`, depois hoje. C = dia cumprido, F = dia que falhou, N = dia neutro. Para hoje: C = já cumpriu, A = em andamento (ainda não cumpriu), N = neutro.

| # | Dias | Sequência atual |
|---|---|---|
| 1 | C C C \| A | 3 |
| 2 | C C C \| C | 4 |
| 3 | C C F \| A | 0 |
| 4 | C C F \| C | 1 |
| 5 | F C C \| A | 2 |
| 6 | C N C \| A | 2 |
| 7 | C C \| N | 2 |
| 8 | C N N N \| C | 2 |
| 9 | N N \| C | 1 |
| 10 | N N N \| N | 0 |
| 11 | F \| A | 0 |
| 12 | (sem histórico) \| C | 1 |
| 13 | C C C \| C, depois o usuário desmarca um hábito de hoje | 4, depois 3 |

Como um dia vira C, F ou N:

| # | Situação do dia | Resultado |
|---|---|---|
| 14 | um hábito atingiu só a mínima, o resto concluído | C (mantém a sequência, não é perfeito) |
| 15 | dia passado, um hábito com progresso `> 0` abaixo da mínima (não cumprido pela decisão D2) | F |
| 16 | dia passado, um hábito sem progresso, o resto concluído | F |
| 17 | um hábito pulado, o resto concluído | C |
| 18 | todos os programados pulados | N |
| 19 | único hábito programado estava num período `paused` ou `archived` (decisão D1, ver [programacao.md](programacao.md)) | N |
| 20 | hábito bloqueado por dependência e não feito | F (o bloqueio não muda "não cumprido") |
| 21 | hábito concluído por `manual_done = 1` com progresso abaixo da mínima | C |
| 22 | dia passado, hábito de meta única (`goal_min` nulo, mínima = ideal) com 44 de 45 min, o resto concluído | F (decisão D3) |

### Recorde

| # | Histórico | Atual | Recorde |
|---|---|---|---|
| 1 | corrida de 34 dias, um dia que falhou, 12 dias cumpridos até ontem, hoje em andamento | 12 | 34 |
| 2 | maior corrida anterior 34, sequência atual chega a 40 | 40 | 40 |
| 3 | C C C C C F C C C \| A | 3 | 5 |
| 4 | (sem histórico) \| C | 1 | 1 |
| 5 | sem nenhum dia com hábito | 0 | 0 |

O caso 1 reproduz o §7: sequência atual 12, recorde 34.

## Em aberto

1. **Selo "Metas cumpridas" do card do dia (§5.2).** O handoff não diz se corresponde ao dia com metas cumpridas (mínima) ou ao estado concluído (perfeito). O domínio não precisa decidir: `DaySummary` expõe `goals_met()` e `is_perfect()` separados, e a tela escolhe um.
2. **% do dia e níveis do heatmap.** O heatmap tem 5 níveis (§3). A regra que converte o resultado do dia em nível não está no handoff. O dia neutro não tem nível (decisão D8).
3. **Série de resumos com lacunas, repetições e datas futuras.** O handoff supõe um resumo por dia. **[PROVISÓRIO](../pendencias.md#serie-resumos):** dia sem resumo dentro da série vale como neutro (não soma, não quebra). Resumos depois de hoje são ignorados. Com data repetida, o último resumo da lista vence. A ordem da lista não importa.
4. **Recorde com hoje em andamento.** **[PROVISÓRIO](../pendencias.md#recorde-hoje):** o recorde usa as mesmas regras da sequência atual. Hoje cumprido soma à corrida. Hoje em andamento não soma e, por ser o último dia, não altera o maior valor. Logo o recorde nunca fica abaixo da sequência atual.
