# Dia, sequência e recorde

Define como os estados dos hábitos viram o resultado de um dia (% do dia, metas cumpridas, dia perfeito, estado no calendário) e como o resultado dos dias vira a sequência atual e o recorde.

Fonte: [DESIGN.md §6.3](../ritmo-design-handoff/DESIGN.md), com apoio de §3 (estados do calendário), §5.1, §5.2 e §7.

## Hábitos que entram no dia

Para um dia `d`, seja `P(d)` o conjunto dos hábitos programados em `d` ([programacao.md](programacao.md)), menos os que estão **pulados** ([estado-do-habito.md](estado-do-habito.md)). Um dia em que todos os programados foram pulados tem `P(d)` vazio e se comporta como dia sem hábito programado.

Tudo abaixo usa só `P(d)`. Hábitos bloqueados por dependência entram normalmente ([subtarefas-e-dependencias.md](subtarefas-e-dependencias.md)).

## Resultados do dia

| Resultado | Definição |
|---|---|
| % do dia | hábitos concluídos em `P(d)` / tamanho de `P(d)`. Só concluído conta. Parcial vale 0. |
| Dia com metas cumpridas | `P(d)` não vazio e todo hábito de `P(d)` tem a meta mínima atingida (inclui os concluídos). Conta para a sequência. |
| Dia perfeito | `P(d)` não vazio e todo hábito de `P(d)` está concluído (meta ideal ou conclusão manual). |

Todo dia perfeito é um dia com metas cumpridas. O contrário não vale: um dia em que um hábito atingiu só a mínima mantém a sequência, mas não é perfeito.

## Estado agregado no calendário

Avalie em ordem. A primeira regra que se aplica define o estado do dia.

| # | Condição | Estado do dia |
|---|---|---|
| 1 | `P(d)` vazio | não programado (ver Em aberto 2) |
| 2 | dia perfeito | concluído |
| 3 | todo hábito de `P(d)` está não cumprido | não cumprido |
| 4 | `d` é futuro | pendente |
| 5 | qualquer outro caso | parcial |

O estado agregado serve só para exibir o calendário. A sequência nunca lê esse estado. Ela usa "dia com metas cumpridas", que é outra coisa: um dia agregado como parcial pode manter a sequência (todos na mínima) ou quebrá-la (um hábito abaixo da mínima).

## Sequência atual

Cada dia recebe um dos três resultados para a sequência:

| Resultado | Quando |
|---|---|
| cumprido | dia com metas cumpridas |
| falhou | `P(d)` não vazio e o dia não teve as metas cumpridas |
| neutro | `P(d)` vazio |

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

Dia neutro nunca quebra nem soma. Isso cobre dias sem hábito programado, dias em que todos os programados foram pulados e dias em que os hábitos estavam pausados ([programacao.md](programacao.md)).

A sequência deve ser recalculada a cada mudança que afete hoje: marcar ou desmarcar hábito, adicionar ou desfazer água, marcar subtarefa. O critério de aceite do §9 exige atualização imediata.

## Recorde

- O recorde é a maior sequência histórica, calculada com os mesmos resultados cumprido, falhou e neutro.
- Uma corrida cresce em dia cumprido, não muda em dia neutro e termina em dia que falhou.
- O recorde nunca é menor que a sequência atual. Se a atual passa o maior valor anterior, o recorde acompanha.
- O handoff permite guardar o recorde ao fechar cada dia ou recalculá-lo. O schema não tem onde guardá-lo (ver Divergências). Qualquer que seja a escolha, o valor devolvido deve ser igual ao do recálculo completo.

## Casos de teste

### Resultado do dia

Cada linha lista os estados dos hábitos em `P(d)`. Abreviações: conc = concluído, parc = parcial, nc = não cumprido, pend = pendente. "min" indica meta mínima atingida.

| # | Hábitos em `P(d)` | Dia | % do dia | Metas cumpridas | Perfeito | Estado agregado |
|---|---|---|---|---|---|---|
| 1 | conc, conc | passado | 100% | sim | sim | concluído |
| 2 | conc, parc (min) | passado | 50% | sim | não | parcial |
| 3 | conc, parc (sem min) | passado | 50% | não | não | parcial |
| 4 | conc, nc | passado | 50% | não | não | parcial |
| 5 | nc, nc | passado | 0% | não | não | não cumprido |
| 6 | nc, parc (sem min) | passado | 0% | não | não | parcial |
| 7 | pend, pend | futuro | 0% | não | não | pendente |
| 8 | conc, pend | hoje | 50% | não | não | parcial |
| 9 | pend, pend | hoje | 0% | não | não | em aberto (ver Em aberto 3) |
| 10 | parc (min) | hoje | 0% | sim | não | parcial |
| 11 | conc, pulado | passado | 100% | sim | sim | concluído |
| 12 | conc por `manual_done = 1` com progresso abaixo da mínima | passado | 100% | sim | sim | concluído |
| 13 | pulado, pulado | passado | indefinido | não | não | não programado (ver Em aberto 1 e 2) |
| 14 | nenhum programado | qualquer | indefinido | não | não | não programado (ver Em aberto 1 e 2) |

Exemplo com os dados do §7, hoje = 2026-11-30 (segunda). Programados: Meditação (conc), Sono (parc, min), Estudos (conc), Creatina (conc), Upper Body (parc, 3 de 5, sem min), Alimentação (parc), Hidratação (parc), Leitura (conc, 20 páginas). Lower Body (quarta) e Full Body (sexta) não são programados hoje. Resultado: 4 de 8, 50%, sem metas cumpridas (Upper Body está abaixo da mínima de 4), não perfeito, estado parcial. A sequência atual de 12 do §7 conta até ontem e não inclui hoje. O handoff não declara esses valores como esperados. O exemplo é derivado das regras.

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
| 15 | um hábito parcial abaixo da mínima | F |
| 16 | um hábito não cumprido, o resto concluído | F |
| 17 | um hábito pulado, o resto concluído | C |
| 18 | todos os programados pulados | N |
| 19 | único hábito programado estava pausado | N (depende do histórico de pausas, ver [programacao.md](programacao.md)) |
| 20 | hábito bloqueado por dependência e não feito | F (o bloqueio não muda "não cumprido") |
| 21 | hábito concluído por `manual_done = 1` com progresso abaixo da mínima | C |

### Recorde

| # | Histórico | Atual | Recorde |
|---|---|---|---|
| 1 | corrida de 34 dias, um dia que falhou, 12 dias cumpridos até ontem, hoje em andamento | 12 | 34 |
| 2 | maior corrida anterior 34, sequência atual chega a 40 | 40 | 40 |
| 3 | C C C C C F C C C \| A | 3 | 5 |
| 4 | (sem histórico) \| C | 1 | 1 |
| 5 | sem nenhum dia com hábito | 0 | 0 |

O caso 1 reproduz o §7: sequência atual 12, recorde 34.

## Divergências com o schema

- **Recorde sem coluna.** O schema não tem tabela nem chave de `setting` para o recorde. O §8 prevê "view ou tabela de cache" para agregados diários, sem defini-la. O formato do armazenamento fica para `../dados/`.

## Em aberto

1. **% do dia com `P(d)` vazio.** A divisão é indefinida. O handoff não diz se a tela mostra "—", 0% ou omite o anel.
2. **Estado agregado de dia sem hábito programado.** O §6.3 não nomeia. "Não programado" é o único estado do §3 que cabe, mas o §3 o define por hábito ("o hábito não ocorre naquele dia").
3. **Hoje sem nenhum progresso.** O §3 define pendente como "programado, hoje ou futuro, sem conclusão". O §6.3 diz "futuro → pendente; resto → parcial". Lido literalmente, hoje com tudo pendente cairia em parcial, o que contradiz o §3 e a definição de parcial ("algum progresso").
4. **Selo "Metas cumpridas" do card do dia (§5.2).** O handoff não diz se corresponde ao dia com metas cumpridas (mínima) ou ao estado concluído (perfeito).
5. **Dias neutros em contagens.** O handoff não diz se dias sem hábito programado entram no denominador de "% dos dias com metas cumpridas" (§5.1) nem na contagem de "dias perfeitos" (§5.5).
6. **% do dia e níveis do heatmap.** O heatmap tem 5 níveis (§3). A regra que converte o resultado do dia em nível não está no handoff.
7. **Armazenar ou recalcular o recorde.** Ver "Divergências com o schema".
