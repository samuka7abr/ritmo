# Subtarefas e dependências

Define como subtarefas concluem um hábito (automática e manualmente) e como uma dependência bloqueia um hábito no dia.

Fonte: [DESIGN.md §6.4 e §6.5](../ritmo-design-handoff/DESIGN.md), com apoio de §5.8 e §5.9. As decisões D6 e D7 ([decisoes.md](../decisoes.md)) fecham o valor de `manual_done` ao desfazer e a duração da sessão.

## Subtarefas

Tabelas: `subtask(id, habit_id, position, name, detail)` e `subtask_log(subtask_id, date, done_at)`.

### Registro

- Marcar uma subtarefa no dia `d` insere uma linha em `subtask_log` com `date = d` e `done_at` preenchido. Desmarcar apaga a linha. A chave `(subtask_id, date)` impede duplicata.
- Progresso = linhas de `subtask_log` de `d` / linhas de `subtask` do hábito ([estado-do-habito.md](estado-do-habito.md)).
- A ordem de exibição segue `subtask.position`.
- A meta mínima (`goal_min`) conta subtarefas. Em "Upper Body", `goal_min = 4` de 5 (§7). Fica atingida quando as concluídas são `>= goal_min`.
- Validação ao salvar: pelo menos uma subtarefa quando `tracking = 'subtasks'`, e `goal_min <= goal_ideal` (§5.8).

### Conclusão automática

- `auto_complete = 1` (padrão): marcar todas as subtarefas deixa o hábito **concluído** (regra 4 do §6.2).
- A conclusão automática é derivada. Nunca grava `manual_done = 1`.
- Desmarcar uma subtarefa depois faz o hábito voltar a **parcial**, porque a regra 4 deixa de valer. Se o progresso zerar, vira pendente (hoje) ou não cumprido (passado).
- Exceção: com `manual_done = 1` o hábito continua concluído.

### Conclusão manual

- "Concluir manualmente" grava `manual_done = 1` em `habit_log` e **não marca nenhuma subtarefa**. `subtask_log` fica intacto. O progresso exibido continua o mesmo (ex.: 3/5) enquanto o estado é concluído.
- O botão da tela de treino alterna para "Desfazer conclusão manual" (§5.9). Desfazer volta `manual_done` para `NULL` (decisão D6, ver ../decisoes.md). O estado passa a seguir o progresso das subtarefas: 3 de 5 volta a parcial.

### Duração da sessão

Decisão D7 (ver ../decisoes.md). A tela de treino mostra a duração da sessão anterior (§5.9). Ela é **derivada**, sem coluna:

- Duração da sessão do dia `d` = maior `done_at` menos menor `done_at` das linhas de `subtask_log` do hábito com `date = d`.
- Com uma só subtarefa feita no dia, a duração é 0. Sem nenhuma linha, não há sessão e não há duração. A conclusão manual não cria `done_at`.
- Desmarcar uma subtarefa apaga a linha dela, e a duração é recalculada sem ela.

### Casos de teste

Hábito com 5 subtarefas, `goal_min = 4`, hoje.

| # | `auto_complete` | Subtarefas feitas | `manual_done` | Estado | Meta mínima atingida |
|---|---|---|---|---|---|
| 1 | 1 | 0 de 5 | nulo | pendente | não |
| 2 | 1 | 3 de 5 | nulo | parcial | não |
| 3 | 1 | 4 de 5 | nulo | parcial | sim |
| 4 | 1 | 5 de 5 | nulo | concluído | sim |
| 5 | 1 | 5 de 5, depois o usuário desmarca uma (4 de 5) | nulo | parcial | sim |
| 6 | 1 | 5 de 5, depois desmarca uma | 1 | concluído | sim |
| 7 | 1 | 3 de 5 | 1 | concluído. `subtask_log` mantém 3 linhas. | sim |
| 8 | 1 | 5 de 5 | 0 | parcial (leitura literal, ver Em aberto 1 de [estado-do-habito.md](estado-do-habito.md)) | sim |
| 9 | 1 | 5 de 5, depois desmarca todas | nulo | pendente | não |
| 10 | 0 | 5 de 5 | nulo | não definido (ver Em aberto 1 abaixo) | não definido |
| 11 | 1 | 3 de 5, depois "Concluir manualmente", depois "Desfazer conclusão manual" | `1`, depois `NULL` | concluído, depois parcial (3/5 intacto) | sim, depois não |

Dia passado, mesmo hábito (decisão D2: o estado segue a meta mínima):

| # | `auto_complete` | Subtarefas feitas | `manual_done` | Estado | Meta mínima atingida |
|---|---|---|---|---|---|
| 12 | 1 | 0 de 5 | nulo | não cumprido | não |
| 13 | 1 | 3 de 5 | nulo | não cumprido | não |
| 14 | 1 | 4 de 5 | nulo | parcial | sim |
| 15 | 1 | 5 de 5 | nulo | concluído | sim |

Duração da sessão (decisão D7), subtarefas de um mesmo dia:

| # | `done_at` das linhas de `subtask_log` do dia | Duração |
|---|---|---|
| 16 | 18:02, 18:20 e 18:47 | 45 min |
| 17 | 18:02 | 0 |
| 18 | nenhuma linha (concluído manualmente) | sem duração |
| 19 | 18:02, 18:20 e 18:47, depois a subtarefa de 18:47 é desmarcada | 18 min |

## Dependências

Tabela: `habit_dependency(habit_id, depends_on_id)`. Significa: `habit_id` só fica disponível depois que `depends_on_id` for concluído no dia.

### Bloqueio

Um hábito H está **bloqueado** no dia `d` quando existe uma dependência de H cujo estado em `d` não é **concluído** (§6.2, incluindo conclusão manual). Com várias dependências, todas precisam estar concluídas.

Efeito na interface: check desabilitado, cadeado no lugar do check e subtítulo "Depois de <hábito>" (§5.1).

O bloqueio:

- Não é um estado. É um atributo calculado por dia, ao lado do estado.
- **Não altera o cálculo de "não cumprido"**. Um hábito bloqueado e sem progresso em dia passado é não cumprido, entra em `P(d)` e pode quebrar a sequência.
- Some assim que as dependências ficam concluídas e volta se uma delas for desmarcada.

### Ciclos

- Ao salvar um hábito (ou sua lista de dependências), o domínio deve rejeitar qualquer ciclo: A depende de A, A depende de B e B de A, ou qualquer cadeia mais longa que volte ao início.
- O `CHECK (habit_id <> depends_on_id)` do schema só cobre a dependência de um hábito sobre si mesmo. Ciclos maiores precisam da validação no domínio.
- A verificação percorre todas as linhas de `habit_dependency` mais as arestas que se está salvando.
- Dependências que formam losango (A depende de B e C, B depende de C) não são ciclo e são válidas.

### Exclusão

Excluir um hábito apaga, por cascade, as linhas de `habit_dependency` em que ele aparece nas duas colunas. Quem dependia dele deixa de ser bloqueado por ele ([ciclo-de-vida.md](ciclo-de-vida.md)).

### Casos de teste

H depende de B. Hoje, salvo indicação.

| # | Situação | H bloqueado? |
|---|---|---|
| 1 | B concluído por meta | não |
| 2 | B concluído por `manual_done = 1` | não |
| 3 | B parcial | sim |
| 4 | B pendente | sim |
| 5 | B não cumprido (dia passado) | sim |
| 6 | H depende de B e C, B concluído, C pendente | sim |
| 7 | H depende de B e C, ambos concluídos | não |
| 8 | B estava concluído e o usuário o desmarca | passa a sim |
| 9 | Dia passado, B não cumprido, H sem registro | H é **não cumprido** (o bloqueio não muda o estado) |

Ciclos, ao salvar:

| # | Arestas existentes | Aresta nova | Resultado |
|---|---|---|---|
| 10 | nenhuma | A depende de A | rejeitar |
| 11 | A depende de B | B depende de A | rejeitar |
| 12 | A depende de B, B depende de C | C depende de A | rejeitar |
| 13 | A depende de B, A depende de C | B depende de C | aceitar |
| 14 | A depende de B | C depende de B | aceitar |

## Em aberto

Escolhas provisórias implementadas em `subtasks.rs` (numeração dos itens abaixo). Valem até o usuário decidir; ao decidir, remova a marca e o item.

- **[PROVISÓRIO](../pendencias.md#treino-auto-complete-desligado) — item 1:** com `auto_complete = 0` nada conclui por conta própria, só a conclusão manual. O progresso e a meta mínima continuam valendo: 5 de 5 com `auto_complete = 0` fica parcial, com meta mínima atingida (caso 10).
- **[PROVISÓRIO](../pendencias.md#subtarefas-lista-atual) — item 2:** o progresso usa sempre as subtarefas atuais, sem histórico da lista. Uma meta mínima maior que o total atual é limitada ao total.
- **[PROVISÓRIO](../pendencias.md#dependencia-bloqueio) — item 3:** leitura literal do §6.5. Dependência que não está concluída no dia bloqueia, mesmo se estiver pulada, não programada, pausada ou arquivada. `is_blocked` recebe o conjunto de hábitos concluídos do dia e não distingue o motivo.
- **[PROVISÓRIO](../pendencias.md#dependencia-bloqueio) — item 7:** o subtítulo cita a primeira dependência pendente, na ordem em que as arestas chegam (`first_blocking`).

1. **Subtarefas com `auto_complete = 0`.** A regra 4 do §6.2 cita "todas as subtarefas, se `auto_complete`". O handoff não diz o que acontece com todas marcadas e `auto_complete = 0`: só a conclusão manual conclui, ou `goal_ideal` (em subtarefas) pode concluir.
2. **Editar a lista de subtarefas.** Adicionar ou remover subtarefas muda o "total" de dias passados, porque o progresso usa as subtarefas atuais. Remover uma apaga os `subtask_log` dela (`ON DELETE CASCADE`). O handoff não diz se o histórico deve ser preservado.
3. **Dependência não aplicável no dia.** O handoff não diz se bloqueia o hábito quando a dependência é pulada, não programada no dia (por exemplo, dependência semanal e dependente diário), pausada ou arquivada.
4. **Alcance do bloqueio.** O §6.5 descreve só o check desabilitado. Não diz se o bloqueio também impede registrar progresso (subtarefas, +250 ml, valor de contador) nem a ação "Concluir" da notificação.
5. **Dependência desmarcada depois.** Se B é desmarcado depois que H já foi concluído, o handoff não diz se H continua concluído.
6. **Bloqueio em dias passados.** O §6.5 diz "no dia". Não esclarece se a edição de um dia passado também respeita o bloqueio.
7. **Texto com várias dependências.** O subtítulo é "Depois de <hábito>". O handoff não diz qual nome mostrar quando há mais de uma dependência pendente.
