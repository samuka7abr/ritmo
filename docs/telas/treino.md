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
| Observações | `habit_log.note` de hoje, só leitura. [PROVISÓRIO](../pendencias.md#treino-observacoes), ver Em aberto |
| Sessões anteriores | dias anteriores do mesmo hábito: data, duração e quantas subtarefas feitas. A duração é derivada: último `subtask_log.done_at` menos o primeiro, entre as subtarefas do dia. Sem coluna própria (decisão D7). [PROVISÓRIO](../pendencias.md#treino-sessoes-anteriores), ver Em aberto |
| Marcadores de séries | inteiro inicial de `subtask.detail` no formato `N séries`. [PROVISÓRIO](../pendencias.md#treino-marcadores-series), ver Em aberto |

## Implementação

- Leitura: `workout::workout_view(app, habit_id)` ([`workout.rs`](../../crates/ritmo-app/src/usecases/workout.rs)) devolve a tela inteira para hoje (estado, contagens, exercícios, nota, sessões, sequência). Escrita: `checkin::toggle_subtask`, `complete_manually` e `undo_manual_completion`, que também vibram ao concluir (se ligado em Configurações) e reagendam os alarmes.
- Regras no domínio ([`subtasks.rs`](../../crates/ritmo-domain/src/subtasks.rs)): `series_count` (marcadores), `completion_kind` (automática, manual ou em andamento), `previous_sessions` (dias e contagens das sessões).
- UI: [`treino.slint`](../../ui/screens/treino.slint) só exibe; [`treino.rs`](../../crates/ritmo-ui/src/screens/treino.rs) formata os textos e liga os callbacks `toggle-exercise(id)`, `complete-manually()` e `undo-manual()`. Depois de cada ação o State é recarregado; o Dashboard atualiza ao voltar.
- Falha ao carregar ou gravar: o card de mensagem (`Não foi possível carregar o treino.` / `Não foi possível atualizar o treino. Tente de novo.`) aparece no lugar do conteúdo ou acima dele. Não está no `.dc.html`.

## Estados

- **Em andamento.** Anel e barra na cor de treino, selo `Em andamento`, sem banner, botão primário.
- **Concluído (automático).** Anel e barra em accent, selo `Concluído`, banner `Treino concluído automaticamente`, botão `Treino concluído`.
- **Concluído (manual).** Igual, com banner `Treino concluído manualmente` e botão `Desfazer conclusão manual`.
- **Nenhum exercício marcado.** O `.dc.html` não desenha o 0/N. O selo segue `Em andamento` e o anel fica vazio.
- **Concluído (manual) com `auto_complete` desligado.** Só a conclusão manual conclui. Marcar todos os exercícios deixa o hábito em andamento (anel cheio pela contagem, selo `Em andamento`, botão primário) e o texto auxiliar some ([PROVISÓRIO](../pendencias.md#treino-auto-complete-desligado), ver Em aberto).
- **Sem nota ou sem sessões anteriores.** O card de Observações e o de Sessões anteriores somem ([PROVISÓRIO](../pendencias.md#treino-observacoes), ver Em aberto).
- **Bloqueado por dependência.** Não desenhado nem tratado nesta tela ([PROVISÓRIO](../pendencias.md#treino-bloqueado), ver Em aberto).
- **Carregando e erro de validação.** Não se aplicam. Falha de leitura ou escrita no banco mostra a mensagem descrita em Implementação.

## Textos exatos

`Treino`, `Segunda-feira · 18:30`, `Em andamento`, `Concluído`, `N de M exercícios concluídos`, `Meta mínima: N`, `Treino concluído automaticamente`, `Treino concluído manualmente`, `Sequência mantida · N dias`, `Exercícios`, `Concluir treino manualmente`, `Desfazer conclusão manual`, `Treino concluído`, `O hábito conclui sozinho ao marcar todos os exercícios.`, `Observações`, `Sessões anteriores`.

## Divergências / Em aberto

Decisões marcadas [PROVISÓRIO](../pendencias.md#area-treino) foram tomadas na implementação sem resposta do usuário e valem até ele decidir (ao decidir, remova a marca e a entrada em [pendencias.md](../pendencias.md#area-treino)).

- **⋮ no cabeçalho.** Está no `.dc.html` e o §4 só lista ⋮ em Hábitos e Detalhe. Mantido.
- **`Sequência mantida · 13 dias`.** O número é fixo no `.dc.html` (12 mais hoje). Concluir o treino sozinho só soma hoje à sequência se todos os outros hábitos do dia também cumpriram a meta mínima (§6.3). **[PROVISÓRIO](../pendencias.md#treino-sequencia) (T1):** `N` é a sequência atual calculada pelo domínio (`today::streaks`): inclui hoje só se hoje cumpriu (no seed, concluir o Upper Body mostra `12 dias`). Com `N = 0` a linha some; com `N = 1` o texto é `1 dia`. Confirmar o texto quando hoje ainda não cumpriu.
- **`auto_complete` desligado.** O texto auxiliar `O hábito conclui sozinho…`, o banner `automaticamente` e o botão `Treino concluído` assumem auto-conclusão. **[PROVISÓRIO](../pendencias.md#treino-auto-complete-desligado) (T2):** com `auto_complete = 0` marcar todos não conclui (o estado vem do domínio, caso 10 de [subtarefas-e-dependencias.md](../dominio/subtarefas-e-dependencias.md)), o texto auxiliar some e só a conclusão manual conclui (banner `manualmente`, botão `Desfazer conclusão manual`). A UI não tem regra própria.
- **Marcadores de séries.** O `.dc.html` só pinta as barrinhas junto com o exercício. **[PROVISÓRIO](../pendencias.md#treino-marcadores-series) (T3):** não marcáveis. A quantidade é o inteiro inicial de `subtask.detail` no formato `N séries` (`4 séries × 10 · 60 kg` vale 4; também aceita `série`, espaços e caixa alta); sem esse padrão (`3 × 45 s`), sem marcadores. Teto de 12 marcadores por exercício (`MAX_SERIES_MARKERS`, também [PROVISÓRIO](../pendencias.md#treino-marcadores-series)). Função `series_count` no domínio.
- **Observações.** O texto do exemplo (`Descanso de 90 s entre séries. Aumentar a carga do supino na próxima semana.`) difere da descrição do hábito no Formulário. **[PROVISÓRIO](../pendencias.md#treino-observacoes) (T4):** é o `habit_log.note` de hoje, só leitura (nota só de espaços conta como vazia); sem nota, o card some. Onde a nota nasce e como se edita segue em aberto: nenhuma tela edita `habit_log.note` hoje.
- **Sessões anteriores.** A duração (`52 min`) é derivada de `subtask_log.done_at` (decisão D7). `todas as séries` e `rosca pulada` não têm origem no schema: não há representação para exercício pulado. **[PROVISÓRIO](../pendencias.md#treino-sessoes-anteriores) (T5):** até 4 dias anteriores a hoje com ao menos uma subtarefa do hábito marcada, do mais recente para o mais antigo (dia só com conclusão manual não é sessão). Data `Segunda, 23 nov`. Duração em minutos inteiros (trunca os segundos); uma só subtarefa ou menos de 1 min vira `—`. Texto: `todas as séries` se todas as subtarefas foram feitas, senão `N de M exercícios` (o `rosca pulada` do `.dc.html` não existe). Um ponto por exercício, na ordem da lista, na cor de treino se feito naquele dia; `N/M` à direita. Sem sessões, o card some. M é o total atual de subtarefas (progresso usa a lista atual, item [PROVISÓRIO](../pendencias.md#subtarefas-lista-atual) 2 de subtarefas-e-dependencias.md).
- **Entrada só pelo Dashboard.** Hábitos e Analytics levam ao Detalhe. Abrir o Treino de um dia passado ou futuro (pelo Calendário, por exemplo) não está definido. Esta tela só trabalha em hoje (a data vem do relógio do app).
- **Hábito bloqueado por dependência.** Os exercícios ficam desabilitados? Não desenhado. **[PROVISÓRIO](../pendencias.md#treino-bloqueado) (T6):** não tratado nesta tela; os exercícios continuam marcáveis (o alcance do bloqueio está em aberto, item 4 de subtarefas-e-dependencias.md).
- **Selo com 0 exercícios.** O `.dc.html` usa `Em andamento` sempre que não está concluído, inclusive com 0/N. Pode ser que o estado devesse ser `Pendente`. **[PROVISÓRIO](../pendencias.md#treino-selo-zero) (T7):** `Em andamento`.
- **Dia completo fora do Dashboard.** Concluir o último hábito pendente do dia aqui não abre a tela "Dia completo": o gatilho é do Dashboard e segue em aberto em [navegacao.md](navegacao.md) ("Dia completo disparado fora do Dashboard").
- **Título 22 em vez de 16/600.** O `.dc.html` e a estrutura acima pedem `Treino` em 16/600. O `ScreenHeader` só tem 28 e 22 (Space Grotesk), então a tela usa 22 como as outras telas empilhadas. Resolver no componente.
- **Medidas sem token.** Nome do treino em 24 (`type-stat`) em vez de 26; selo `Badge` (11/600, raio 10) em vez do pill 12/700; padding da linha de exercício 12 em vez de 12/14; altura mínima da linha 68 (alvo 44 + 2 × 12) em vez de 66; borda do exercício feito em `category-soft` (10% Light, 15% Dark) em vez de 33%; marcadores de séries 6×18 com vão de 3 derivados de `bar-height` e `heatmap-gap`; título do banner em `accent` (o `.dc.html` usa `accent-text`, token sem uso definido). Todos sem valor solto, só tokens existentes.
