# Estado do hábito no dia

Define como calcular o progresso de um hábito num dia e qual dos estados (concluído, parcial, pendente, não cumprido, não programado, pulado) ele recebe.

Fonte: [DESIGN.md §6.2](../ritmo-design-handoff/DESIGN.md), com apoio de §3 (estados do calendário) e §5.9.

## Natureza do estado

O estado é calculado a partir dos registros, nunca gravado. O schema não tem coluna de estado. Duas consequências:

- Desfazer um registro (apagar linha de `water_entry`, desmarcar subtarefa, zerar valor) muda o estado sem nenhuma outra escrita.
- A conclusão automática por meta nunca grava `manual_done = 1`. Se gravasse, desmarcar uma subtarefa não faria o hábito voltar a parcial (§6.4).

Entradas da função: o hábito (`habit`), a linha `habit_log` de `(habit_id, d)` se existir, os registros do mecanismo, se `d` é programado ([programacao.md](programacao.md)) e o dia de hoje. Uma linha de `habit_log` sem `value`, sem `manual_done` e com `skipped = 0` equivale a nenhuma linha.

## Progresso por mecanismo

| Mecanismo | Como identificar | Progresso no dia `d` | Fonte dos dados |
|---|---|---|---|
| checkbox | `tracking = 'checkbox'` | 0 ou 1 | ver Em aberto |
| subtarefas | `tracking = 'subtasks'` | concluídas / total | linhas de `subtask_log` com `date = d` das subtarefas do hábito, sobre as linhas de `subtask` do hábito |
| contador, duração, quantidade | `tracking` em `counter`, `duration`, `quantity` | `habit_log.value` (0 se não há linha ou `value` é nulo) | `habit_log` |
| hidratação | `kind = 'water'` | soma de `water_entry.ml` com `date = d` | `water_entry` |
| alimentação | `kind = 'food'` | soma de `meal_nutrient.amount` com `nutrient = 'kcal'`, nas refeições com `date = d` | `meal`, `meal_nutrient` |

- Em hidratação e alimentação, `habit_log.value` nunca é fonte de progresso.
- `habit_log.value` guarda o acumulado do dia, não o último incremento.
- Metas (`goal_min`, `goal_ideal`) estão na mesma unidade do progresso. Em subtarefas, contam subtarefas (ex.: mínima 4 de 5). Em duração e quantidade, estão em `habit.unit` (sono em `h`, estudos em `min`). O domínio nunca converte entre unidades de hábito.
- Para checkbox, meta mínima = ideal = feito.
- "Atingiu a meta" significa `progresso >= meta`. Igualdade conta.
- Refeição sem linha de `kcal` não soma nada ao progresso de alimentação ([alimentacao.md](alimentacao.md)).

## Ordem de precedência

A ordem importa. Avalie de cima para baixo e pare na primeira regra que se aplica. Trocar duas regras muda o resultado, como mostram os casos 13, 14, 18 e 23 da tabela de testes.

| # | Condição | Resultado |
|---|---|---|
| 1 | `manual_done = 1` | **concluído**. A conclusão manual sempre vence, inclusive sobre `skipped = 1`. |
| 2 | `manual_done = 0` | O usuário desmarcou. Ignora a conclusão automática (a regra 4) e segue para a regra 3. |
| 3 | `skipped = 1` | **pulado**. Fora do cálculo do dia, como não programado. Vence a meta atingida. |
| 4 | Progresso `>= goal_ideal`, ou todas as subtarefas feitas com `auto_complete = 1` | **concluído** (só chega aqui se a regra 2 não o excluiu) |
| 5 | Progresso `> 0` | **parcial**. Marca também "meta mínima atingida" se progresso `>= goal_min`. |
| 6 | Sem progresso | hoje ou futuro: **pendente**. Passado: **não cumprido**. |
| 7 | Hábito não programado em `d` | **não programado** |

As regras 1 a 6 só se aplicam quando o hábito é programado em `d`. Sem essa pré-condição, a regra 6 devolveria pendente ou não cumprido para todo dia não programado. Dia futuro nunca vira não cumprido (princípio 4 do DESIGN.md).

### Meta mínima atingida

Não é um estado. É um indicador calculado junto com o estado:

- concluído: sempre verdadeiro.
- parcial: verdadeiro se progresso `>= goal_min`.
- pendente, não cumprido: falso.
- pulado, não programado: não se aplica, o hábito sai do cálculo do dia.

[dia-e-sequencia.md](dia-e-sequencia.md) usa esse indicador para decidir se o dia teve as metas cumpridas.

## Escrita de `manual_done` e `skipped`

| Ação do usuário | Efeito em `habit_log` |
|---|---|
| Marcar o check, "Concluir hoje", "Concluir manualmente" | `manual_done = 1` |
| Desmarcar um hábito que estava concluído por meta automática | `manual_done = 0` |
| "Pular hoje" | `skipped = 1` |

Em subtarefas, "Concluir manualmente" não toca em `subtask_log` ([subtarefas-e-dependencias.md](subtarefas-e-dependencias.md)).

As demais transições estão em Em aberto.

## Casos de teste

Referência: hoje = 2026-11-30, passado = 2026-11-27, futuro = 2026-12-02. Todos os hábitos são programados no dia, salvo o caso 32.

Hábitos usados:

- A: checkbox.
- L: quantidade em páginas, `goal_min` 10, `goal_ideal` 20.
- S: subtarefas, 5 subtarefas, `goal_min` 4, `auto_complete = 1`.
- W: hidratação, `goal_ideal` 3000, `goal_min` nulo.
- F: alimentação, `goal_ideal` 2400.
- Z: duração em `h`, `goal_min` 7, `goal_ideal` 8.
- E: duração em `min`, `goal_ideal` 45, `goal_min` nulo.

| # | Hábito | Registro do dia | Dia | Estado | Meta mínima atingida |
|---|---|---|---|---|---|
| 1 | A | `manual_done = 1` | hoje | concluído | sim |
| 2 | A | nenhum | hoje | pendente | não |
| 3 | A | nenhum | passado | não cumprido | não |
| 4 | A | nenhum | futuro | pendente | não |
| 5 | A | `manual_done = 1` | passado | concluído | sim |
| 6 | L | `value = 20` | hoje | concluído (regra 4) | sim |
| 7 | L | `value = 12` | hoje | parcial | sim |
| 8 | L | `value = 5` | hoje | parcial | não |
| 9 | L | `value = 5` | passado | parcial pelo §6.2 (ver Em aberto 2) | não |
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
| 25 | W | soma 1750 ml | hoje | parcial | indefinido (ver Em aberto 3) |
| 26 | W | soma 3000 ml | hoje | concluído | sim |
| 27 | W | nenhuma entrada | passado | não cumprido | não |
| 28 | F | refeições com 420, 720 e 340 kcal (soma 1480) | hoje | parcial | indefinido (ver Em aberto 3) |
| 29 | F | uma refeição sem linha de `kcal` | hoje | pendente (progresso 0) | não |
| 30 | Z | `value = 7.0833` (7h05) | hoje | parcial | sim |
| 31 | E | `value = 45` | hoje | concluído | sim |
| 31b | E | `value = 44` | hoje | parcial | indefinido (ver Em aberto 3) |
| 32 | hábito semanal de segunda, sem linha | terça | qualquer | não programado | não se aplica |

Os casos 13, 14, 18 e 23 existem para travar a ordem. Um teste que embaralhe as regras deve falhar neles.

## Divergências com o schema

- **Sete mecanismos no DESIGN.md, cinco no schema.** O §6.2 lista checkbox, subtarefas, contador, duração, quantidade, hidratação e alimentação. `habit.tracking` só aceita os cinco primeiros. Hidratação e alimentação são hábitos com `tracking = 'counter'` e `'quantity'` (pré-preenchimento do §5.8). O único jeito de distingui-los no schema é `habit.kind`. O domínio deve decidir o mecanismo de progresso por `kind = 'water'` e `kind = 'food'` antes de olhar `tracking`.
- **"Sem linha = nada registrado".** O comentário de `habit_log` só vale para checkbox, contador, duração e quantidade. Em subtarefas, hidratação e alimentação o progresso vem de `subtask_log`, `water_entry` e `meal_nutrient`, e pode haver progresso sem nenhuma linha em `habit_log`.
- **Meta de kcal em dois lugares.** A meta de 2.400 kcal pode estar em `habit.goal_ideal` (hábito de alimentação) e em `nutrition_goal.daily_target` com `nutrient = 'kcal'`. O handoff não diz qual manda para o estado do hábito. Ver [alimentacao.md](alimentacao.md).

## Em aberto

1. **O que `manual_done = 0` ignora.** O §6.2 diz "ignora o automático". Lido literalmente, ignora só a conclusão automática (regra 4), e o hábito com meta atingida vira parcial (casos 14 e 23). Também é possível ler que ignora todo progresso automático, e o resultado seria pendente ou não cumprido. A diferença altera "meta mínima atingida" e, por isso, a sequência. A tabela usa a leitura literal.
2. **Rótulo de dia passado com progresso abaixo da meta mínima.** O §6.2 manda parcial (regra 5). O §3 define não cumprido como "dia passado, programado, abaixo da meta mínima", e o §5.4 mostra o selo "Não cumprido" no histórico. Com progresso entre 0 e `goal_min` em dia passado, os dois divergem. A tabela segue o §6.2. Para a sequência isso não muda nada, porque abaixo da mínima o dia não tem metas cumpridas de qualquer forma.
3. **Hábito sem meta mínima ou sem meta ideal.** A tabela do §7 lista meta única para estudos (45 min), alimentação (2.400 kcal) e hidratação (3.000 ml). O handoff só define "mínima = ideal" para checkbox. Para os outros mecanismos não diz o que vale quando `goal_min` é nulo (a mínima é a ideal? nunca é atingida?) nem quando `goal_ideal` é nulo.
4. **Posição da regra 7.** Na lista do §6.2 "não programado" é a última regra. Como pré-condição ela só faz sentido no início. Resta saber o que acontece quando há registro num dia não programado, por exemplo um hábito pausado hoje que já tinha `manual_done = 1`: vale a regra 1 ou o hábito é não programado.
5. **Onde fica o "feito" do checkbox.** O schema permite `habit_log.manual_done = 1` e `habit_log.value = 1`. O handoff diz só "0 ou 1".
6. **Transições de `manual_done`.** Não estão definidos: o valor gravado ao desmarcar um hábito concluído manualmente (`NULL` ou `0`), o valor gravado por "Desfazer conclusão manual" (§5.9), e quando `0` volta a `NULL`. Desmarcar para `NULL` não desfaz a conclusão se a meta automática estiver atingida.
7. **Alimentação sem teto.** A regra 4 usa `>=`. Um dia com 3.500 kcal para meta de 2.400 é concluído. O handoff não prevê teto.
8. **Pular um hábito já concluído manualmente.** A ordem faz `manual_done = 1` vencer, mas o handoff não diz se a tela deve permitir os dois ao mesmo tempo.
