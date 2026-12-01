# Domínio

Regras de negócio do Ritmo: o que é um hábito programado, concluído ou bloqueado, como se calcula um dia e a sequência, como alimentação e hidratação entram na conta. Vale para qualquer tela e para o Android.

Fonte: [DESIGN.md §6](../ritmo-design-handoff/DESIGN.md), com apoio de §3 (estados do calendário), §5 e §7, e de [schema.sql](../ritmo-design-handoff/sql/schema.sql). Onde o handoff tem lacuna ou contradição, valem as [decisões](../decisoes.md) (D1 a D8 tocam o domínio), que têm precedência sobre o DESIGN.md. Os arquivos citam "(decisão Dn, ver ../decisoes.md)" nos pontos em que elas mudam o que o DESIGN.md diz.

## Regra geral

Toda regra desta pasta deve ser implementada na camada de domínio pura (sem UI, sem SQL) e coberta por teste unitário.

- Sem UI: o domínio não conhece Slint, formatação de texto nem cor. Devolve estados e números.
- Sem SQL: o domínio recebe structs já lidas e devolve resultados. Ler e gravar é trabalho da camada de dados (ver `../dados/`).
- Sem relógio: "hoje", "agora" e o fuso entram como parâmetro. O domínio nunca chama `chrono::Local` por conta própria. Sem isso, os casos de teste "hoje x passado x futuro" não são reproduzíveis.
- Cada tabela "Casos de teste" destes arquivos deve virar teste unitário, uma linha por caso.
- Nenhuma tela, consulta SQL ou código Android recalcula uma regra daqui. Todos chamam a mesma função de domínio.

## Convenções de dados

Vêm do cabeçalho de `schema.sql`.

- Datas `'YYYY-MM-DD'`, no dia local do aparelho. Horas `'HH:MM'`. Timestamps ISO-8601.
- Dias da semana em bitmask: dom=1, seg=2, ter=4, qua=8, qui=16, sex=32, sáb=64, todos=127.
- Quantidades de água em `ml` (inteiro). Energia em `kcal`. Conversões para oz e kJ existem só na exibição.

## Cadeia de cálculo

```
programado? (programacao.md)
  -> progresso e estado do hábito no dia (estado-do-habito.md)
    -> % do dia, dia com metas cumpridas, dia perfeito, estado agregado (dia-e-sequencia.md)
      -> sequência atual e recorde (dia-e-sequencia.md)
```

Estado, dia e sequência são derivados. Nenhum deles tem coluna própria no schema. O que se grava são os registros, os overrides (`habit_log.manual_done`, `habit_log.skipped`) e os períodos de status do hábito (`habit_status_period`, decisão D1). O recorde também é derivado (decisão D7).

## Arquivos

| Arquivo | Cobre | Fonte |
|---|---|---|
| [programacao.md](programacao.md) | Quando um hábito ocorre: recorrência, período, histórico de pausa e arquivamento | §6.1, D1 |
| [estado-do-habito.md](estado-do-habito.md) | Progresso por mecanismo, metas efetivas e ordem de precedência dos estados | §6.2, D2, D3, D5, D6 |
| [dia-e-sequencia.md](dia-e-sequencia.md) | % do dia, dia perfeito, dia neutro, estado do calendário, sequência, recorde | §6.3, D7, D8 |
| [subtarefas-e-dependencias.md](subtarefas-e-dependencias.md) | Conclusão automática e manual, bloqueio, ciclos | §6.4, §6.5 |
| [alimentacao.md](alimentacao.md) | Nutriente não informado, totais, médias, macros, kJ, meta de kcal | §6.6, D3, D4, D5 |
| [hidratacao.md](hidratacao.md) | Uma linha por toque, desfazer, meta, oz | §6.7, D3, D4, D7 |
| [ciclo-de-vida.md](ciclo-de-vida.md) | Pausar, arquivar, excluir, duplicar, templates | §6.8, D1, D4 |
| [lembretes.md](lembretes.md) | Lembretes por hábito e por intervalo, globais, não perturbe | §6.9, D7 |
| [backup.md](backup.md) | Exportar, importar, apagar tudo | §6.10, D7 |

## Divergências e pontos em aberto

O DESIGN.md é a fonte da verdade, salvo onde uma [decisão](../decisoes.md) o substitui. Quando o schema diverge dele, o arquivo afetado segue o DESIGN.md e registra a diferença na seção "Divergências com o schema". Quando o próprio handoff é ambíguo ou se contradiz, o arquivo não decide: lista o ponto em "Em aberto". Um teste só deve afirmar um resultado marcado como em aberto depois que a decisão for tomada e escrita aqui. Itens fechados por uma decisão saem dessas seções.

Os pontos que seguem em aberto com maior efeito no cálculo:

- `manual_done = 0` ignora só a conclusão automática ou todo o progresso automático. Ver [estado-do-habito.md](estado-do-habito.md).
- Hábito sem meta ideal (`goal_ideal` nulo). Ver [estado-do-habito.md](estado-do-habito.md).
- `monthly` com dia 29, 30 ou 31 em mês mais curto. Ver [programacao.md](programacao.md).
- Qual `from_date` tem o primeiro período de status de um hábito novo, e `start_date` retroativo. Ver [programacao.md](programacao.md).

## Glossário

| Termo | Nome no schema | Significado |
|---|---|---|
| Hábito | `habit` | Algo que o usuário acompanha. Tem tipo, mecanismo, programação, metas e status. |
| Tipo | `habit.kind` | `generic`, `workout`, `food`, `water`, `reading`, `study`, `sleep`. Para `food` e `water` define de onde vem o progresso. |
| Mecanismo | `habit.tracking` | Como o progresso é medido: `checkbox`, `subtasks`, `counter`, `duration`, `quantity`. |
| Registro (log) | `habit_log`, `subtask_log`, `water_entry`, `meal`, `meal_nutrient` | Linha que guarda algo feito num dia. `habit_log` tem no máximo uma linha por hábito por dia. `water_entry` e `meal` pertencem ao hábito (`habit_id`, decisão D4). |
| Progresso | sem coluna | Número calculado por mecanismo para um dia. Ver [estado-do-habito.md](estado-do-habito.md). |
| Programado | derivado de `habit_status_period`, `start_date`, `end_date`, `frequency`, `weekdays_mask`, `month_days` | O hábito ocorre naquele dia. Ver [programacao.md](programacao.md). |
| Período de status | `habit_status_period` | Intervalo em que o hábito esteve `active`, `paused` ou `archived`. No máximo um período aberto por hábito (decisão D1). `habit.status` é cache do período aberto. |
| Meta mínima | `habit.goal_min` | Mantém a sequência e separa "parcial" de "não cumprido" em dia passado. Para checkbox, igual à ideal. `goal_min` nulo vale a ideal (decisão D3). Em alimentação, 80% da meta de kcal (decisão D5). |
| Meta ideal | `habit.goal_ideal` | Conta como concluído e como dia perfeito. Em alimentação vem de `nutrition_goal` (decisão D5). |
| Conclusão manual | `habit_log.manual_done` | `NULL` sem override, `1` concluído manualmente, `0` desmarcado manualmente (decisão D6). No checkbox, o "feito" é `habit_log.value = 1`, não `manual_done`. |
| Concluído | sem coluna | Estado: conclusão manual, ou meta ideal atingida (todas as subtarefas, se `auto_complete`). |
| Parcial | sem coluna | Estado: há progresso, mas o hábito não está concluído. Em dia passado, só com a meta mínima atingida (decisão D2). |
| Pendente | sem coluna | Estado: programado, sem progresso, hoje ou futuro. |
| Não cumprido | sem coluna | Estado: programado, dia passado, abaixo da meta mínima, inclusive sem progresso (decisão D2). |
| Não programado | sem coluna | Estado: o hábito não ocorre naquele dia. |
| Pulado | `habit_log.skipped = 1` | Estado: "Pular hoje". Sai do cálculo do dia, como não programado. |
| Dia com metas cumpridas | sem coluna | Todo hábito programado atingiu ao menos a meta mínima (ou foi concluído). Conta para a sequência. |
| Dia perfeito | sem coluna | Todo hábito programado está concluído (meta ideal). |
| Dia neutro | sem coluna | Nenhum hábito programado no dia (ou todos pulados). Fora da sequência e de todos os denominadores. Visual de não programado, % do dia "—" (decisão D8). |
| Sequência | sem coluna | Dias consecutivos com metas cumpridas. "Sequência atual" termina hoje ou ontem. |
| Recorde | sem coluna (ver [dia-e-sequencia.md](dia-e-sequencia.md)) | Maior sequência já registrada. Calculado, nunca armazenado (decisão D7). |
| Bloqueado | `habit_dependency` | Hábito com dependência ainda não concluída no dia. Não é um estado, é um atributo do dia. |
| Pausado, arquivado | `habit_status_period.status` (cache em `habit.status`) | `paused` e `archived`. Hábito fora da programação nos dias do período. Ver [ciclo-de-vida.md](ciclo-de-vida.md). |
| Template | `template` | Snapshot JSON de um ou mais hábitos. |
