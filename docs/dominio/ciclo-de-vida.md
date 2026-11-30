# Ciclo de vida do hábito

Define o que acontece quando um hábito é pausado, retomado, arquivado, restaurado, excluído ou duplicado, e como templates funcionam.

Fonte: [DESIGN.md §6.8](../ritmo-design-handoff/DESIGN.md), com apoio de §5.3, §5.13 e §6.1.

## Status

`habit.status` aceita `active`, `paused` e `archived`. `habit.status_changed_at` guarda quando o status mudou pela última vez. As telas usam essa data em "Pausado desde 12 nov" e "Arquivado em ...".

| Ação | De | Para | Efeito |
|---|---|---|---|
| Pausar | `active` | `paused` | Some do Dashboard e do calendário a partir de hoje. Histórico mantido. |
| Retomar | `paused` | `active` | Volta ao normal. |
| Arquivar | `active` | `archived` | Sai das listas e do cálculo dali em diante. O histórico continua nas análises de períodos passados. |
| Restaurar | `archived` | `active` | Volta como ativo. |

Em todas as ações, atualizar `status_changed_at` e `updated_at`.

### Pausar e retomar

- Hábito pausado não é programado ([programacao.md](programacao.md)). Não aparece no Dashboard nem no calendário a partir de hoje.
- O período pausado não conta como não cumprido e não quebra a sequência.
- Os registros ficam intactos. Retomar não apaga nem altera nada.
- Lembretes de hábito pausado: ver Em aberto 2.

### Arquivar e restaurar

- Hábito arquivado não é programado. Não aparece nas listas de ativos e não entra no cálculo do dia dali em diante.
- Dias anteriores ao arquivamento continuam nas análises de períodos passados (Analytics, detalhe do hábito).
- Restaurar devolve o hábito como `active`.

### Divergência com o schema: histórico de pausas

As ações acima exigem saber, para um dia passado, se o hábito estava pausado ou arquivado naquele dia. O schema guarda só `status` e a última `status_changed_at`. Detalhes, requisitos e a decisão pendente estão em [programacao.md](programacao.md), seção "Divergências com o schema".

## Excluir

- Apaga o hábito e seus registros. O schema faz isso por `ON DELETE CASCADE`.
- A confirmação é obrigatória, sempre. Todo caminho de exclusão (sheet de ações, detalhe do hábito) passa pelo diálogo.
- O diálogo explica quantos registros serão apagados e sugere Arquivar. Botões: Excluir definitivamente, Arquivar, Cancelar (§5.13).

O que o cascade apaga:

| Tabela | Por quê |
|---|---|
| `habit_log` | `habit_id` com cascade |
| `subtask` | `habit_id` com cascade |
| `subtask_log` | cascade a partir de `subtask` |
| `habit_dependency` | cascade nas duas colunas (`habit_id` e `depends_on_id`). Quem dependia do hábito deixa de ser bloqueado por ele. |
| `reminder` | `habit_id` com cascade. Os alarmes agendados no Android também devem ser cancelados ([lembretes.md](lembretes.md)). |

O que o cascade **não** apaga: `water_entry`, `meal`, `meal_nutrient`, `saved_meal` e `template`. `water_entry` e `meal` não têm `habit_id`. `saved_meal` e `template` são independentes de qualquer hábito (template é snapshot).

O número mostrado no diálogo deve ser o de registros que o cascade realmente apaga. Para um hábito comum, são as linhas de `habit_log` e de `subtask_log` dele.

### Divergência com o schema: água e refeições

O §6.8 diz "apaga hábito e registros (cascade)". Para hábitos `water` e `food`, os registros reais ficam em `water_entry` e `meal`, que o cascade não alcança. Excluir um hábito de hidratação deixaria as linhas de água no banco. O handoff não diz se elas devem sumir. Ver Em aberto 1.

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
| 4 | Excluir hábito com subtarefas, registros e dependências | `habit`, `subtask`, `subtask_log`, `habit_log`, `reminder` e `habit_dependency` apagados. Dependentes desbloqueados. |
| 5 | Duplicar hábito "Leitura" | "Leitura (cópia)", mesma configuração, zero registros. |
| 6 | Salvar template de um hábito, depois excluir o hábito | O template continua existindo e pode ser usado. |
| 7 | Usar template de 2 hábitos | 2 hábitos novos, sem registros. |

## Em aberto

1. **Registros de água e refeições ao excluir hábito `water` ou `food`.** Ver "Divergência com o schema: água e refeições". Também não está definido o que o diálogo conta como "registro" nesses casos.
2. **Lembretes de hábito pausado ou arquivado.** O §6.8 não diz se param de disparar. Ver [lembretes.md](lembretes.md).
3. **Pausar ou arquivar a partir de outro status.** O handoff define Pausar de ativo e Arquivar de ativo. Não diz se um hábito pausado pode ser arquivado diretamente.
4. **Dias entre arquivar e restaurar.** Não está dito se contam como não cumpridos depois de restaurar. É o mesmo problema do histórico de pausas.
5. **Campos copiados ao duplicar.** O §6.8 diz "configuração + subtarefas". O handoff não diz se lembretes (`reminder`) e dependências (`habit_dependency`) fazem parte da configuração, nem qual `status`, `start_date` e `sort_order` a cópia recebe.
6. **Conteúdo do template.** Não há formato definido para `payload` (campos, versão do formato). Não está dito se inclui lembretes e dependências, nem como representar dependência entre hábitos do mesmo template. Também não está dito se templates `builtin` podem ser editados ou excluídos.
