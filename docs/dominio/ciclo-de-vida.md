# Ciclo de vida do hábito

Define o que acontece quando um hábito é pausado, retomado, arquivado, restaurado, excluído ou duplicado, e como templates funcionam.

Fonte: [DESIGN.md §6.8](../ritmo-design-handoff/DESIGN.md), com apoio de §5.3, §5.13 e §6.1. As decisões D1 e D4 ([decisoes.md](../decisoes.md)) definem o histórico de status e a exclusão de água e refeições.

## Status

`habit.status` aceita `active`, `paused` e `archived`. `habit.status_changed_at` guarda quando o status mudou pela última vez. As telas usam essa data em "Pausado desde 12 nov" e "Arquivado em ...".

O histórico de status vive em `habit_status_period(habit_id, status, from_date, to_date NULL)` (decisão D1, ver ../decisoes.md), com no máximo um período aberto por hábito. `habit.status` é cache do período aberto. A função "programado em `d`" lê os períodos ([programacao.md](programacao.md)).

| Ação | De | Para | Efeito |
|---|---|---|---|
| Pausar | `active` | `paused` | Some do Dashboard e do calendário a partir de hoje. Histórico mantido. |
| Retomar | `paused` | `active` | Volta ao normal. |
| Arquivar | `active` ou `paused` ([PROVISÓRIO](../pendencias.md#arquivar-pausado-direto), P2) | `archived` | Sai das listas e do cálculo dali em diante. O histórico continua nas análises de períodos passados. |
| Restaurar | `archived` | `active` | Volta como ativo. |

Em todas as ações, na mesma transação:

1. Fechar o período aberto com `to_date = hoje − 1`.
2. Abrir um período com o novo status e `from_date = hoje`.
3. Atualizar `habit.status` (cache), `status_changed_at` e `updated_at`.

### Pausar e retomar

- Hábito pausado não é programado ([programacao.md](programacao.md)). Não aparece no Dashboard nem no calendário a partir de hoje.
- O período pausado não conta como não cumprido e não quebra a sequência, nem depois de Retomar: os dias do período `paused` continuam não programados (decisão D1).
- Os registros ficam intactos. Retomar não apaga nem altera nada.
- Lembretes de hábito pausado: ver Em aberto 1.

### Arquivar e restaurar

- Hábito arquivado não é programado. Não aparece nas listas de ativos e não entra no cálculo do dia dali em diante.
- Dias anteriores ao arquivamento continuam nas análises de períodos passados (Analytics, detalhe do hábito), porque o período que os cobre é `active`.
- Restaurar devolve o hábito como `active`. Os dias entre arquivar e restaurar continuam não programados: não viram não cumprido (decisão D1).

## Excluir

- Apaga o hábito e seus registros. O schema faz isso por `ON DELETE CASCADE`.
- A confirmação é obrigatória, sempre. Todo caminho de exclusão (sheet de ações, detalhe do hábito) passa pelo diálogo.
- O diálogo explica quantos registros serão apagados e sugere Arquivar. Botões: Excluir definitivamente, Arquivar, Cancelar (§5.13).
- Em hábito de hidratação ou alimentação, a exclusão apaga também os registros de água e as refeições, como o §6.8 manda (decisão D4, ver ../decisoes.md).

O que o cascade apaga:

| Tabela | Por quê |
|---|---|
| `habit_log` | `habit_id` com cascade |
| `subtask` | `habit_id` com cascade |
| `subtask_log` | cascade a partir de `subtask` |
| `habit_dependency` | cascade nas duas colunas (`habit_id` e `depends_on_id`). Quem dependia do hábito deixa de ser bloqueado por ele. |
| `habit_status_period` | `habit_id` com cascade (decisão D1) |
| `reminder` | `habit_id` com cascade. Os alarmes agendados no Android também devem ser cancelados ([lembretes.md](lembretes.md)). |
| `water_entry` | `habit_id` com cascade (decisão D4). Só existe para o hábito `kind = 'water'`. |
| `meal` | `habit_id` com cascade (decisão D4). Só existe para o hábito `kind = 'food'`. |
| `meal_nutrient` | cascade a partir de `meal` |

O que o cascade **não** apaga: `saved_meal`, `saved_meal_nutrient`, `nutrition_goal` e `template`. São independentes de qualquer hábito (template é snapshot). `meal.saved_meal_id` aponta para a salva, mas apagar a refeição não afeta a salva.

O número mostrado no diálogo deve ser o de registros que o cascade realmente apaga. Para um hábito comum, são as linhas de `habit_log` e de `subtask_log` dele. Para hidratação, somam-se as linhas de `water_entry`. Para alimentação, as de `meal`.

## Duplicar

- Cria um hábito novo com a configuração e as subtarefas do original.
- Nome: `"<nome> (cópia)"`.
- **Sem registros**: nenhuma linha em `habit_log` ou `subtask_log` para o hábito novo. O original não muda.
- Tem `id`, `created_at` e `updated_at` novos.

Caso de teste: duplicar "Upper Body" (5 subtarefas, 12 dias de registros) gera "Upper Body (cópia)" com as mesmas 5 subtarefas (nome, detalhe, posição), zero registros, e o original com seus 12 dias intactos.

## Templates

- Tabela `template(id, name, description, payload, builtin, created_at)`. `payload` é JSON.
- Template é um **snapshot** da configuração e das subtarefas de um ou mais hábitos. Não tem registros. Depois de salvo, é independente: editar ou excluir o hábito de origem não o altera.
- Salvar template: botão "Salvar template" do formulário e ação "Salvar como template" da sheet de ações.
- "Usar" cria hábitos novos a partir do payload, um por hábito do snapshot, sem registros.
- Os templates sugeridos do primeiro uso (§5.13) e os da seção Templates (§5.3) usam o mesmo mecanismo. `builtin = 1` marca os que vêm com o app.

## Casos de teste

| # | Cenário | Resultado esperado |
|---|---|---|
| 1 | Pausar hoje um hábito diário | Não programado de hoje em diante. Dias anteriores ficam como estavam. |
| 2 | Retomar um hábito pausado | `status = 'active'`. Volta a ser programado nos dias seguintes. |
| 3 | Arquivar e depois restaurar | `status = 'active'`. Registros intactos. |
| 4 | Excluir hábito com subtarefas, registros e dependências | `habit`, `habit_status_period`, `subtask`, `subtask_log`, `habit_log`, `reminder` e `habit_dependency` apagados. Dependentes desbloqueados. |
| 5 | Duplicar hábito "Leitura" | "Leitura (cópia)", mesma configuração, zero registros. |
| 6 | Salvar template de um hábito, depois excluir o hábito | O template continua existindo e pode ser usado. |
| 7 | Usar template de 2 hábitos | 2 hábitos novos, sem registros. |
| 8 | Pausar hoje (2026-11-30) um hábito ativo desde 2026-11-01 | Período `active` fecha em 2026-11-29 e abre `paused` em 2026-11-30 (`to_date` nulo). `habit.status = 'paused'`. |
| 9 | Retomar em 2026-11-20 o hábito pausado desde 2026-11-10 | Período `paused` fecha em 2026-11-19 e abre `active` em 2026-11-20. Os dias 10 a 19 continuam não programados. |
| 10 | Arquivar e restaurar depois de 10 dias | Os 10 dias do período `archived` não são programados nem viram não cumprido. Os dias anteriores ao arquivamento seguem nas análises. |
| 11 | Há sempre no máximo um período aberto por hábito | Depois de qualquer sequência de ações, uma única linha de `habit_status_period` com `to_date` nulo. |
| 12 | Excluir o hábito de hidratação com 5 linhas de `water_entry` | `habit`, `habit_status_period` e as 5 linhas de `water_entry` apagados. O diálogo conta as 5 linhas. |
| 13 | Excluir o hábito de alimentação com 3 refeições (cada uma com `meal_nutrient`) | `habit`, as 3 `meal` e seus `meal_nutrient` apagados. `saved_meal` e `nutrition_goal` intactos. |

## Em aberto

Escolhas provisórias implementadas em `lifecycle.rs` (numeração dos itens abaixo). Valem até o usuário decidir; ao decidir, remova a marca e o item.

- **[PROVISÓRIO](../pendencias.md#start-date-retroativo) — primeiro período:** um hábito novo abre o período `active` em `start_date` (`initial_period`), como sugere o seed.
- **[PROVISÓRIO](../pendencias.md#lembretes-dias-programados) — item 1:** lembretes de hábito pausado ou arquivado não disparam. Ver [lembretes.md](lembretes.md).
- **[PROVISÓRIO](../pendencias.md#arquivar-pausado-direto) — item 2, P2:** pausar parte só de `active`, retomar de `paused`, restaurar de `archived`; arquivar parte de `active` e de `paused` (não obriga retomar antes). O período `paused` fecha em `hoje − 1` e o `archived` abre hoje; se o pausar foi hoje, o período `paused` vazio é descartado (item 6). Transição inválida é erro tipado (`LifecycleError::InvalidTransition`). Implementado em `LifecycleAction::accepts`, com testes no domínio; o menu de ações oferece `Retomar` e `Arquivar` num pausado.
- **[PROVISÓRIO](../pendencias.md#duplicar-copia-direta) — item 3:** duplicar copia configuração e subtarefas. Não copia lembretes nem dependências. A cópia nasce `active`, com `start_date` = hoje (não gera dias passados não cumpridos), no fim da lista, e só mantém `end_date` se ela ainda não passou.
- **[PROVISÓRIO](../pendencias.md#template-payload-formato) — item 4:** `TemplateSnapshot` (versão 1, sem serde por enquanto) com a configuração e as subtarefas de cada hábito, sem lembretes nem dependências. Template `builtin` não é editado nem excluído. O formato do `payload` ainda precisa ser fechado.
- **[PROVISÓRIO](../pendencias.md#template-tudo-ou-nada) — item 5:** duplicar o hábito de hidratação ou de alimentação, ou usar um template que o contém quando o tipo já existe, é rejeitado (`LifecycleError::KindAlreadyExists`). O uso de template é tudo ou nada.
- **[PROVISÓRIO](../pendencias.md#status-mesmo-dia) (onda 1, confirmado na sessão C como P1) — item 6:** mudar o status no mesmo dia em que o período abriu (ou antes dele) descarta esse período, que não cobriu nenhum dia. Se o período anterior termina em hoje − 1 com o novo status, ele é reaberto. Pausar e retomar no mesmo dia devolve exatamente os períodos de antes.

1. **Lembretes de hábito pausado ou arquivado.** O §6.8 não diz se param de disparar. Ver [lembretes.md](lembretes.md).
2. **Pausar ou arquivar a partir de outro status.** O handoff define Pausar de ativo e Arquivar de ativo. Não diz se um hábito pausado pode ser arquivado diretamente.
3. **Campos copiados ao duplicar.** O §6.8 diz "configuração + subtarefas". O handoff não diz se lembretes (`reminder`) e dependências (`habit_dependency`) fazem parte da configuração, nem qual `status`, `start_date` e `sort_order` a cópia recebe.
4. **Conteúdo do template.** Não há formato definido para `payload` (campos, versão do formato). Não está dito se inclui lembretes e dependências, nem como representar dependência entre hábitos do mesmo template. Também não está dito se templates `builtin` podem ser editados ou excluídos.
5. **Duplicar ou usar template de um hábito `water` ou `food`.** A D4 permite um só hábito de cada tipo, contando os não excluídos (inclusive pausados e arquivados). Não está dito o que acontece ao duplicar o hábito de hidratação ou de alimentação, nem ao usar um template que o contém, quando ele já existe.
6. **Duas mudanças de status no mesmo dia.** Pelo D1, cada ação fecha o período aberto em `hoje − 1`. Pausar e retomar no mesmo dia, ou mudar o status de um hábito criado hoje, deixaria um período com `to_date < from_date`. A D1 não diz se esse período é descartado.
