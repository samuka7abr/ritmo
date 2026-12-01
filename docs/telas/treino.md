# Treino (subtarefas)

Executa o treino do dia marcando exercícios um a um, com conclusão automática ou manual.

Fonte: [DESIGN.md §5.9, §6.4](../ritmo-design-handoff/DESIGN.md) · [screens/Workout.dc.html](../ritmo-design-handoff/screens/Workout.dc.html) · [decisoes.md](../decisoes.md) (D6, D7)

## Referência visual

[Workout.dc.html](../ritmo-design-handoff/screens/Workout.dc.html). O exemplo é Upper Body (segunda, 18:30), com três de cinco exercícios feitos. Tela empilhada, sem barra inferior ([navegacao.md](navegacao.md)). A tela serve para qualquer hábito com mecanismo de subtarefas (o treino é o caso de uso).

## Estrutura (de cima para baixo)

1. **Cabeçalho.** Seta de voltar (`Voltar`), título `Treino` (16/600) e ⋮ (`Mais ações`).
2. **Card hero** (raio 24, sombra só no claro):
   - Anel de 84 px, traço 8, com `3/5` no centro (Space Grotesk 22). Na cor de treino durante o andamento, em accent quando concluído.
   - Dia da semana e horário (`Segunda-feira · 18:30`), nome em Space Grotesk 26 e selo `Em andamento` (partial) ou `Concluído` (accent-soft).
   - Linha `3 de 5 exercícios concluídos` e, à direita, `Meta mínima: 4`. Barra de 8 px com o mesmo progresso e a mesma cor do anel.
3. **Banner de conclusão** (só quando concluído, accent-soft, com check): `Treino concluído automaticamente` ou `Treino concluído manualmente`, e abaixo `Sequência mantida · 13 dias`.
4. **Exercícios.** Título `Exercícios` (15/600) e uma linha por exercício (mínimo 66 de altura, raio 18, linha inteira tocável):
   - Checkbox de 28 (raio 9). Feito: cor de treino com check. Vazio: borda `line`.
   - Nome 15/600 (text-muted quando feito) e detalhe 12 muted (`4 séries × 10 · 60 kg`).
   - Marcadores de séries à direita: uma barrinha de 6×18 por série, na cor de treino quando o exercício está feito, `surface-2` quando não.
5. **Botão de conclusão manual** (52 de altura, largura total) com texto auxiliar embaixo: `O hábito conclui sozinho ao marcar todos os exercícios.`
6. **Observações.** Card com rótulo em caixa alta `OBSERVAÇÕES` e o texto.
7. **Sessões anteriores.** Card com título e linhas: data (`Segunda, 23 nov`), `52 min · todas as séries`, cinco pontos (um por exercício, na cor de treino quando feito) e `5/5` à direita.

### Botão de conclusão manual

| Situação | Rótulo | Aparência | Ação |
|---|---|---|---|
| Em andamento, sem conclusão manual | `Concluir treino manualmente` | primário (accent) | marca conclusão manual |
| Concluído manualmente | `Desfazer conclusão manual` | secundário | desfaz a conclusão manual |
| Concluído automaticamente | `Treino concluído` | secundário | nenhuma |

## Interações

| Toque | Resultado |
|---|---|
| Linha de exercício | marca ou desmarca o exercício (grava ou apaga `subtask_log` do dia). O hábito recalcula na hora. |
| Último exercício marcado | com `auto_complete` ligado, o hábito conclui sozinho: anel e barra viram accent, selo `Concluído`, banner aparece |
| Desmarcar um exercício depois | o hábito volta a parcial, a menos que haja conclusão manual ([subtarefas-e-dependencias.md](../dominio/subtarefas-e-dependencias.md)) |
| `Concluir treino manualmente` | grava `manual_done = 1` sem marcar as subtarefas. Anel e barra ficam cheios em accent e o selo vira `Concluído`. A contagem `3/5` continua mostrando o que foi marcado. |
| `Desfazer conclusão manual` | `manual_done` volta para `NULL` (sem override) e o estado volta ao automático (decisão D6, ver [../decisoes.md](../decisoes.md)) |
| ⋮ | Sheet Ações do hábito ([estados-especiais.md](estados-especiais.md)) |
| Seta de voltar | volta ao Dashboard (única entrada) |

A tela recalcula e atualiza o Dashboard na hora, incluindo sequência. Vibração curta ao concluir, se ligada em [Configurações](configuracoes.md).

Quando o último hábito pendente do dia se conclui aqui, a abertura de "Dia completo" está em [navegacao.md](navegacao.md).

## Dados exibidos e origem

| Item | Origem |
|---|---|
| Nome, dia e horário | `habit.name`, dia de hoje, `habit.time_of_day` |
| Exercícios | `subtask` (`name`, `detail`, `position`) |
| Feito hoje | `subtask_log` do dia |
| `3/5`, anel e barra | concluídas sobre total ([estado-do-habito.md](../dominio/estado-do-habito.md)) |
| `Meta mínima: 4` | `habit.goal_min` |
| Conclusão manual | `habit_log.manual_done`, tri-estado: `NULL` (sem override), `1` (concluído manualmente), `0` (desmarcado manualmente) (decisão D6, [estado-do-habito.md](../dominio/estado-do-habito.md)) |
| `Sequência mantida · N dias` | sequência atual ([dia-e-sequencia.md](../dominio/dia-e-sequencia.md)) |
| Observações | ver Em aberto |
| Sessões anteriores | dias anteriores do mesmo hábito: data, duração e nota, quantas subtarefas feitas. A duração é derivada: último `subtask_log.done_at` menos o primeiro, entre as subtarefas do dia. Sem coluna própria (decisão D7) |

## Estados

- **Em andamento.** Anel e barra na cor de treino, selo `Em andamento`, sem banner, botão primário.
- **Concluído (automático).** Anel e barra em accent, selo `Concluído`, banner `Treino concluído automaticamente`, botão `Treino concluído`.
- **Concluído (manual).** Igual, com banner `Treino concluído manualmente` e botão `Desfazer conclusão manual`.
- **Nenhum exercício marcado.** O `.dc.html` não desenha o 0/N. O selo segue `Em andamento` e o anel fica vazio.
- **Bloqueado por dependência.** Não desenhado (ver Em aberto).
- **Carregando e erro de validação.** Não se aplicam.

## Textos exatos

`Treino`, `Segunda-feira · 18:30`, `Em andamento`, `Concluído`, `N de M exercícios concluídos`, `Meta mínima: N`, `Treino concluído automaticamente`, `Treino concluído manualmente`, `Sequência mantida · N dias`, `Exercícios`, `Concluir treino manualmente`, `Desfazer conclusão manual`, `Treino concluído`, `O hábito conclui sozinho ao marcar todos os exercícios.`, `Observações`, `Sessões anteriores`.

## Divergências / Em aberto

- **⋮ no cabeçalho.** Está no `.dc.html` e o §4 só lista ⋮ em Hábitos e Detalhe. Mantido.
- **`Sequência mantida · 13 dias`.** O número é fixo no `.dc.html` (12 mais hoje). Concluir o treino sozinho só soma hoje à sequência se todos os outros hábitos do dia também cumpriram a meta mínima (§6.3). O texto deve mostrar a sequência atual calculada. Confirmar o texto quando hoje ainda não cumpriu.
- **`auto_complete` desligado.** O texto auxiliar `O hábito conclui sozinho…`, o banner `automaticamente` e o botão `Treino concluído` assumem auto-conclusão. Sem ela, marcar todos os exercícios não conclui. O que muda na tela?
- **Marcadores de séries.** O `.dc.html` só pinta as barrinhas junto com o exercício. As séries não são marcáveis uma a uma. Seguir assim?
- **Observações.** O texto do exemplo (`Descanso de 90 s entre séries. Aumentar a carga do supino na próxima semana.`) difere da descrição do hábito no Formulário. A fonte pode ser `habit_log.note` do dia, mas não há como editar na tela. Onde nasce e como se edita?
- **Sessões anteriores.** A duração (`52 min`) é derivada de `subtask_log.done_at` (decisão D7). `todas as séries` e `rosca pulada` não têm origem no schema: não há representação para exercício pulado. Quantas sessões aparecem (o exemplo mostra quatro)? Sessão com uma subtarefa só dá duração zero: mostrar `—`?
- **Entrada só pelo Dashboard.** Hábitos e Analytics levam ao Detalhe. Abrir o Treino de um dia passado ou futuro (pelo Calendário, por exemplo) não está definido.
- **Hábito bloqueado por dependência.** Os exercícios ficam desabilitados? Não desenhado.
- **Selo com 0 exercícios.** O `.dc.html` usa `Em andamento` sempre que não está concluído, inclusive com 0/N. Pode ser que o estado devesse ser `Pendente`.
