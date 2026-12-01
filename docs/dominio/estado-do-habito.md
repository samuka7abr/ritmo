# Estado do hábito no dia

Define como calcular o progresso de um hábito num dia e qual dos estados (concluído, parcial, pendente, não cumprido, não programado, pulado) ele recebe.

Fonte: [DESIGN.md §6.2](../ritmo-design-handoff/DESIGN.md), com apoio de §3 (estados do calendário) e §5.9. As decisões D2, D3, D5 e D6 ([decisoes.md](../decisoes.md)) fecham lacunas e contradições do §6.2.

## Natureza do estado

O estado é calculado a partir dos registros, nunca gravado. O schema não tem coluna de estado. Duas consequências:

- Desfazer um registro (apagar linha de `water_entry`, desmarcar subtarefa, zerar valor) muda o estado sem nenhuma outra escrita.
- A conclusão automática por meta nunca grava `manual_done = 1`. Se gravasse, desmarcar uma subtarefa não faria o hábito voltar a parcial (§6.4).

Entradas da função: o hábito (`habit`), a linha `habit_log` de `(habit_id, d)` se existir, os registros do mecanismo, as metas efetivas (ver abaixo), se `d` é programado ([programacao.md](programacao.md)) e o dia de hoje. Uma linha de `habit_log` sem `value`, sem `manual_done` e com `skipped = 0` equivale a nenhuma linha.

## Progresso por mecanismo

| Mecanismo | Como identificar | Progresso no dia `d` | Fonte dos dados |
|---|---|---|---|
| checkbox | `tracking = 'checkbox'` | 0 ou 1 | `habit_log.value = 1` é marcado, sem linha é 0 (decisão D6, ver ../decisoes.md) |
| subtarefas | `tracking = 'subtasks'` | concluídas / total | linhas de `subtask_log` com `date = d` das subtarefas do hábito, sobre as linhas de `subtask` do hábito |
| contador, duração, quantidade | `tracking` em `counter`, `duration`, `quantity` | `habit_log.value` (0 se não há linha ou `value` é nulo) | `habit_log` |
| hidratação | `kind = 'water'` | soma de `water_entry.ml` com `date = d` | `water_entry` do hábito |
| alimentação | `kind = 'food'` | soma de `meal_nutrient.amount` com `nutrient = 'kcal'`, nas refeições com `date = d` | `meal`, `meal_nutrient` do hábito |

- Em hidratação e alimentação, `habit_log.value` nunca é fonte de progresso. Só existe um hábito de cada um desses tipos, e `water_entry` e `meal` pertencem a ele por `habit_id` (decisão D4).
- `habit_log.value` guarda o acumulado do dia, não o último incremento.
- Metas (`goal_min`, `goal_ideal`) estão na mesma unidade do progresso. Em subtarefas, contam subtarefas (ex.: mínima 4 de 5). Em duração e quantidade, estão em `habit.unit` (sono em `h`, estudos em `min`). O domínio nunca converte entre unidades de hábito.
- "Atingiu a meta" significa `progresso >= meta`. Igualdade conta.
- Refeição sem linha de `kcal` não soma nada ao progresso de alimentação ([alimentacao.md](alimentacao.md)).

### Metas efetivas

O estado usa duas metas, resolvidas antes da comparação:

| Hábito | Meta ideal | Meta mínima |
|---|---|---|
| checkbox | 1 (feito) | 1 |
| alimentação (`kind = 'food'`) | `nutrition_goal` com `nutrient = 'kcal'` (decisão D5) | 80% da meta ideal (decisões D3 e D5) |
| demais | `habit.goal_ideal` | `habit.goal_min`, ou a meta ideal quando `goal_min` é nulo (decisão D3) |

- Em alimentação, `habit.goal_ideal` e `habit.goal_min` ficam nulos. A meta de kcal tem uma fonte só: `nutrition_goal` ([alimentacao.md](alimentacao.md)). Com 2.400 kcal, a mínima é 1.920.
- Seed de hidratação: ideal 3.000 ml, mínima 2.400 ml (`goal_min` preenchido). Um hábito de hidratação criado sem mínima tem mínima = ideal.
- `goal_min` nulo vale `goal_ideal` para todo mecanismo que tem meta. Para o hábito, atingir a mínima e atingir a ideal passam a ser a mesma coisa.

## Ordem de precedência

A ordem importa. Avalie de cima para baixo e pare na primeira regra que se aplica. Trocar duas regras muda o resultado, como mostram os casos 13, 14, 18 e 23 da tabela de testes.

A tabela abaixo substitui as regras 5 e 6 do §6.2 (decisão D2, ver ../decisoes.md): em dia passado, o estado segue a meta mínima.

| # | Condição | Resultado |
|---|---|---|
| 1 | `manual_done = 1` | **concluído**. A conclusão manual sempre vence, inclusive sobre `skipped = 1`. |
| 2 | `manual_done = 0` | O usuário desmarcou. Ignora a conclusão automática (a regra 4) e segue para a regra 3. |
| 3 | `skipped = 1` | **pulado**. Fora do cálculo do dia, como não programado. Vence a meta atingida. |
| 4 | Progresso `>= goal_ideal`, ou todas as subtarefas feitas com `auto_complete = 1` | **concluído** (só chega aqui se a regra 2 não o excluiu) |
| 5 | Dia passado e progresso `>= goal_min` | **parcial**, com meta mínima atingida |
| 6 | Dia passado e progresso `< goal_min` (inclui 0) | **não cumprido** |
| 7 | Hoje ou futuro e progresso `> 0` | **parcial**. Marca também "meta mínima atingida" se progresso `>= goal_min`. |
| 8 | Hoje ou futuro e sem progresso | **pendente** |
| 9 | Hábito não programado em `d` | **não programado** |

Em termos do §6.2:

| Dia | Progresso | Estado |
|---|---|---|
| passado | `>= goal_ideal` | concluído |
| passado | `>= goal_min` e `< goal_ideal` | parcial (mínima atingida) |
| passado | `< goal_min` (inclui 0) | não cumprido |
| hoje | `>= goal_ideal` | concluído |
| hoje | `> 0` e `< goal_ideal` | parcial |
| hoje ou futuro | 0 | pendente |

As regras 1 a 8 só se aplicam quando o hábito é programado em `d`. Sem essa pré-condição, as regras 6 e 8 devolveriam não cumprido ou pendente para todo dia não programado. Dia futuro nunca vira não cumprido (princípio 4 do DESIGN.md). O critério que define "não cumprido" no hábito é o mesmo que define a falha da sequência ([dia-e-sequencia.md](dia-e-sequencia.md)).

Com `manual_done = 0`, o progresso pode estar acima da ideal sem a regra 4 valer. Nesse caso a regra 5 (passado) ou a regra 7 (hoje) devolve parcial, ver Em aberto 1.

### Meta mínima atingida

Não é um estado. É um indicador calculado junto com o estado:

- concluído: sempre verdadeiro.
- parcial: em dia passado, sempre verdadeiro (a regra 5 só devolve parcial com a mínima atingida). Hoje, verdadeiro se progresso `>= goal_min`.
- pendente, não cumprido: falso.
- pulado, não programado: não se aplica, o hábito sai do cálculo do dia.

[dia-e-sequencia.md](dia-e-sequencia.md) usa esse indicador para decidir se o dia teve as metas cumpridas.

## Escrita de `value`, `manual_done` e `skipped`

Decisão D6 (ver ../decisoes.md).

| Ação do usuário | Efeito em `habit_log` |
|---|---|
| Marcar o check de um hábito checkbox (inclui a ação "Concluir" da notificação) | linha com `value = 1` |
| Desmarcar o check de um hábito checkbox | apaga a linha |
| "Concluir hoje" ou "Concluir manualmente" | `manual_done = 1` |
| "Desfazer conclusão manual" (§5.9) | `manual_done = NULL` |
| Desmarcar um hábito (não checkbox) que estava concluído por meta automática | `manual_done = 0` |
| "Pular hoje" | `skipped = 1` |

`manual_done` é tri-estado:

| Valor | Significado |
|---|---|
| `NULL` | sem override. Vale o cálculo automático. |
| `1` | concluído manualmente |
| `0` | desmarcado manualmente |

No checkbox, marcar o check grava `value = 1`, não `manual_done`. O progresso 1 atinge a meta ideal e conclui pela regra 4.

Em subtarefas, "Concluir manualmente" não toca em `subtask_log` ([subtarefas-e-dependencias.md](subtarefas-e-dependencias.md)).

As transições de `manual_done` não cobertas aqui estão em Em aberto.

## Casos de teste

Referência: hoje = 2026-11-30, passado = 2026-11-27, futuro = 2026-12-02. Todos os hábitos são programados no dia, salvo o caso 32.

Hábitos usados:

- A: checkbox.
- L: quantidade em páginas, `goal_min` 10, `goal_ideal` 20.
- S: subtarefas, 5 subtarefas, `goal_min` 4, `auto_complete = 1`.
- W: hidratação, `goal_ideal` 3000, `goal_min` 2400 (seed).
- F: alimentação, meta de kcal em `nutrition_goal` 2400, mínima 1920. `goal_ideal` e `goal_min` do hábito nulos.
- Z: duração em `h`, `goal_min` 7, `goal_ideal` 8.
- E: duração em `min`, `goal_ideal` 45, `goal_min` nulo (mínima = ideal).

| # | Hábito | Registro do dia | Dia | Estado | Meta mínima atingida |
|---|---|---|---|---|---|
| 1 | A | `value = 1` | hoje | concluído (regra 4) | sim |
| 2 | A | nenhum | hoje | pendente | não |
| 3 | A | nenhum | passado | não cumprido | não |
| 4 | A | nenhum | futuro | pendente | não |
| 5 | A | `value = 1` | passado | concluído | sim |
| 6 | L | `value = 20` | hoje | concluído (regra 4) | sim |
| 7 | L | `value = 12` | hoje | parcial | sim |
| 8 | L | `value = 5` | hoje | parcial | não |
| 9 | L | `value = 5` | passado | não cumprido (D2: abaixo da mínima) | não |
| 10 | L | nenhum | passado | não cumprido | não |
| 11 | L | `value = 10` | hoje | parcial (igualdade atinge a mínima) | sim |
| 12 | L | `manual_done = 1`, `value` nulo | hoje | concluído | sim |
| 13 | L | `manual_done = 1`, `skipped = 1` | hoje | concluído (regra 1 antes da 3) | sim |
| 14 | L | `manual_done = 0`, `value = 20` | hoje | parcial (leitura literal, ver Em aberto 1) | sim |
| 15 | L | `manual_done = 0`, sem progresso | hoje | pendente | não |
| 16 | L | `manual_done = 0`, sem progresso | passado | não cumprido | não |
| 17 | L | `skipped = 1`, sem progresso | hoje | pulado | não se aplica |
| 18 | L | `skipped = 1`, `value = 20` | hoje | pulado (regra 3 antes da 4) | não se aplica |
| 19 | L | `manual_done = 0`, `skipped = 1` | hoje | pulado | não se aplica |
| 20 | S | 3 de 5 feitas | hoje | parcial | não |
| 21 | S | 4 de 5 feitas | hoje | parcial | sim |
| 22 | S | 5 de 5 feitas | hoje | concluído (regra 4) | sim |
| 23 | S | 5 de 5 feitas, `manual_done = 0` | hoje | parcial (leitura literal, ver Em aberto 1) | sim |
| 24 | S | 3 de 5 feitas, `manual_done = 1` | hoje | concluído. O progresso exibido continua 3/5. | sim |
| 25 | W | soma 1750 ml | hoje | parcial | não |
| 26 | W | soma 3000 ml | hoje | concluído | sim |
| 27 | W | nenhuma entrada | passado | não cumprido | não |
| 28 | F | refeições com 420, 720 e 340 kcal (soma 1480) | hoje | parcial | não (1480 < 1920) |
| 29 | F | uma refeição sem linha de `kcal` | hoje | pendente (progresso 0) | não |
| 30 | Z | `value = 7.0833` (7h05) | hoje | parcial | sim |
| 31 | E | `value = 45` | hoje | concluído | sim |
| 31b | E | `value = 44` | hoje | parcial | não (mínima = ideal, D3) |
| 32 | hábito semanal de segunda, sem linha | terça | qualquer | não programado | não se aplica |

Dia passado com a meta mínima (decisão D2):

| # | Hábito | Registro do dia | Dia | Estado | Meta mínima atingida |
|---|---|---|---|---|---|
| 33 | L | `value = 20` | passado | concluído | sim |
| 34 | L | `value = 12` | passado | parcial | sim |
| 35 | L | `value = 10` | passado | parcial (igualdade atinge a mínima) | sim |
| 36 | L | `value = 9` | passado | não cumprido (um abaixo da mínima) | não |
| 37 | L | `manual_done = 0`, `value = 20` | passado | parcial (leitura literal, ver Em aberto 1) | sim |
| 38 | S | 3 de 5 feitas | passado | não cumprido | não |
| 39 | S | 4 de 5 feitas | passado | parcial | sim |
| 40 | S | 5 de 5 feitas | passado | concluído | sim |
| 41 | W | soma 1750 ml | passado | não cumprido | não |
| 42 | W | soma 2400 ml | passado | parcial | sim |
| 43 | W | soma 2400 ml | hoje | parcial | sim |
| 44 | F | soma 1480 kcal | passado | não cumprido | não |
| 45 | F | soma 1920 kcal | passado | parcial | sim |
| 46 | F | soma 2400 kcal | hoje | concluído | sim |
| 47 | Z | `value = 6.5` | passado | não cumprido | não |
| 48 | Z | `value = 7.0833` | passado | parcial | sim |
| 49 | E | `value = 44` | passado | não cumprido (mínima = ideal, D3) | não |
| 50 | E | `value = 45` | passado | concluído | sim |

Checkbox e `manual_done` (decisão D6):

| # | Hábito | Registro do dia | Dia | Estado | Meta mínima atingida |
|---|---|---|---|---|---|
| 51 | A | check marcado e depois desmarcado (linha apagada) | hoje | pendente | não |
| 52 | A | check marcado e depois desmarcado (linha apagada) | passado | não cumprido | não |
| 53 | L | `manual_done = 1`, `value = 5`, depois "Desfazer conclusão manual" (`manual_done` volta a `NULL`) | hoje | parcial | não |
| 54 | L | `manual_done = 1`, sem progresso, depois "Desfazer conclusão manual" | passado | não cumprido | não |

Os casos 13, 14, 18 e 23 existem para travar a ordem. Um teste que embaralhe as regras deve falhar neles.

## Divergências com o schema

- **Sete mecanismos no DESIGN.md, cinco no schema.** O §6.2 lista checkbox, subtarefas, contador, duração, quantidade, hidratação e alimentação. `habit.tracking` só aceita os cinco primeiros. Hidratação e alimentação são hábitos com `tracking = 'counter'` e `'quantity'` (pré-preenchimento do §5.8). O único jeito de distingui-los no schema é `habit.kind`. O domínio deve decidir o mecanismo de progresso por `kind = 'water'` e `kind = 'food'` antes de olhar `tracking`.
- **"Sem linha = nada registrado".** O comentário de `habit_log` só vale para checkbox, contador, duração e quantidade. Em subtarefas, hidratação e alimentação o progresso vem de `subtask_log`, `water_entry` e `meal_nutrient`, e pode haver progresso sem nenhuma linha em `habit_log`. Em contador, duração e quantidade, gravar o valor 0 apaga a linha (`checkin::set_value`), então zero digitado e ausência são a mesma coisa ([PROVISÓRIO](../pendencias.md#zero-explicito-contador)).

## Em aberto

1. **O que `manual_done = 0` ignora.** O §6.2 diz "ignora o automático". Lido literalmente, ignora só a conclusão automática (regra 4), e o hábito com meta atingida vira parcial (casos 14, 23 e 37). Também é possível ler que ignora todo progresso automático, e o resultado seria pendente ou não cumprido. A diferença altera "meta mínima atingida" e, por isso, a sequência. A tabela usa a leitura literal. **[PROVISÓRIO](../pendencias.md#estado-manual-done-zero):** leitura literal. `manual_done = 0` desliga só a regra 4 (conclusão automática). O progresso continua valendo para parcial, para "meta mínima atingida" e para a sequência.
2. **Hábito sem meta ideal.** A tabela do §7 lista meta única para estudos (45 min), alimentação e hidratação, e as decisões D3 e D5 cobrem `goal_min` nulo. O handoff não diz o que vale quando `goal_ideal` é nulo num hábito de contador, duração ou quantidade (nunca é atingida? o hábito só registra?). **[PROVISÓRIO](../pendencias.md#estado-sem-meta-ideal):** sem meta ideal o hábito nunca conclui por meta (só por conclusão manual). Sem meta mínima (e sem ideal para herdar), qualquer progresso maior que zero atinge a mínima: em dia passado fica parcial, e sem progresso fica não cumprido. Meta zero, negativa ou não finita vale como ausente, e a mínima nunca passa da ideal. Em subtarefas sem `goal_ideal`, a ideal é o total quando `auto_complete = 1` e não existe quando `auto_complete = 0`. Hábito de subtarefas sem nenhuma subtarefa fica sem ideal. A barra da UI usa a ideal como referência, depois a mínima, e sem nenhuma meta enche com qualquer progresso (`Progress::fraction`).
3. **Posição da regra 9.** Na lista do §6.2 "não programado" é a última regra. Como pré-condição ela só faz sentido no início. Resta saber o que acontece quando há registro num dia não programado, por exemplo um hábito pausado hoje que já tinha `manual_done = 1`: vale a regra 1 ou o hábito é não programado. **[PROVISÓRIO](../pendencias.md#estado-nao-programado-vence):** não programado vence, inclusive sobre `manual_done = 1`. O hábito fica fora do cálculo do dia, como a D1 pede para dias de pausa e arquivamento.
4. **Transições de `manual_done` fora da D6.** A D6 define "Desfazer conclusão manual" (volta para `NULL`) e o `0` ao desmarcar um hábito concluído por meta. Não está definido o que o check de um hábito não checkbox concluído manualmente grava quando a meta automática também está atingida (`NULL` manteria o hábito concluído), nem quando um `0` volta a `NULL` fora de "Desfazer conclusão manual".
5. **Alimentação sem teto.** A regra 4 usa `>=`. Um dia com 3.500 kcal para meta de 2.400 é concluído. O handoff não prevê teto. **[PROVISÓRIO](../pendencias.md#alimentacao-acima-da-meta):** sem teto, `>=` como está na regra 4.
6. **Pular um hábito já concluído manualmente.** A ordem faz `manual_done = 1` vencer, mas o handoff não diz se a tela deve permitir os dois ao mesmo tempo. **[PROVISÓRIO](../pendencias.md#estado-pular-concluido):** o domínio aceita os dois e `manual_done = 1` vence (caso 13). Se a tela deve impedir a combinação segue em aberto.
