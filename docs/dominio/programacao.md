# Programação

Define em quais dias um hábito ocorre. Todo cálculo de estado, dia e sequência começa aqui.

Fonte: [DESIGN.md §6.1](../ritmo-design-handoff/DESIGN.md), com a decisão D1 ([decisoes.md](../decisoes.md)) para o histórico de status.

## Regra

Um hábito está **programado** no dia `d` quando as quatro condições valem ao mesmo tempo:

1. O período de status que cobre `d` tem `status = 'active'` (decisão D1, ver ../decisoes.md). O §6.1 diz `habit.status = 'active'`, o que só enxerga o status de hoje. Ver "Períodos de status".
2. `start_date <= d`.
3. `end_date IS NULL` ou `d <= end_date`.
4. A recorrência aceita `d`, conforme a tabela.

| `frequency` | Coluna usada | Aceita `d` quando |
|---|---|---|
| `daily` | `weekdays_mask` (padrão 127) | o bit do dia da semana de `d` está ligado |
| `weekly` | `weekdays_mask` | o bit do dia da semana de `d` está ligado |
| `monthly` | `month_days` (ex.: `'1,15'`) | o dia do mês de `d` está na lista |

- `daily` e `weekly` fazem a mesma conta. A diferença é de rótulo ("Semanal · Seg · 18:30") e de validação: semanal exige pelo menos um dia (§5.8).
- `monthly` ignora `weekdays_mask`.
- `time_of_day` não participa da programação. Serve para ordenar a lista e para lembretes.
- `start_date` e `end_date` são inclusivos.
- Passar de `end_date` não muda o status. O hábito só deixa de ser programado. O handoff não prevê arquivamento automático.

## Bitmask de dias da semana

| Dia | Bit |
|---|---|
| domingo | 1 |
| segunda | 2 |
| terça | 4 |
| quarta | 8 |
| quinta | 16 |
| sexta | 32 |
| sábado | 64 |
| todos | 127 |

O bit de uma data é `1 << n`, com `n = 0` para domingo até `n = 6` para sábado. A configuração `week.first_day` muda só a ordem de exibição. Nunca deve mudar os bits gravados.

## Períodos de status

Decisão D1 (ver ../decisoes.md). O status do hábito tem histórico na tabela `habit_status_period(habit_id, status, from_date, to_date NULL)`.

- Cada linha é um período de `status` (`active`, `paused` ou `archived`) de `from_date` até `to_date`, ambos inclusivos. `to_date` nulo é o período aberto, que vai de `from_date` em diante.
- Cada hábito tem no máximo um período aberto.
- Pausar, arquivar, retomar e restaurar fecham o período aberto em `hoje − 1` e abrem outro a partir de `hoje` ([ciclo-de-vida.md](ciclo-de-vida.md)).
- `habit.status` continua existindo como cache do período aberto, para listas e filtros. A função "programado em `d`" lê os períodos, nunca `habit.status`.
- Um dia sem período que o cubra não é programado.

Consequências, que o cálculo deve cumprir:

1. Dias anteriores à pausa ou ao arquivamento são avaliados pela recorrência normal, porque o período que os cobre é `active`.
2. Dias dentro de um período `paused` são não programados, mesmo depois de Retomar. Não viram "não cumprido" e não quebram a sequência.
3. Dias de um período `archived` são não programados. Dias anteriores continuam nas análises de períodos passados. Restaurar não torna programados os dias que ficaram arquivados.

A tabela entra por migration nova (ver `../dados/`).

## Uso

Dashboard, calendário, % do dia, dia com metas cumpridas e sequência chamam a mesma função "programado em `d`". Nenhuma delas reimplementa a regra.

## Casos de teste

Referência: 2026-11-30 é segunda-feira. Salvo indicação, o hábito tem um único período `active`, aberto, que cobre os dias testados.

| # | Hábito | `d` | Programado? |
|---|---|---|---|
| 1 | daily, mask 127, active, `start_date` 2026-11-01 | 2026-11-30 | sim |
| 2 | o mesmo | 2026-10-31 | não (antes de `start_date`) |
| 3 | o mesmo | 2026-11-01 | sim (início inclusivo) |
| 4 | daily, `end_date` 2026-11-30 | 2026-11-30 | sim (fim inclusivo) |
| 5 | o mesmo | 2026-12-01 | não |
| 6 | daily, `end_date` nulo | 2027-06-01 | sim |
| 7 | weekly, mask 2 (seg) | 2026-11-30 (segunda) | sim |
| 8 | weekly, mask 2 (seg) | 2026-12-01 (terça) | não |
| 9 | weekly, mask 62 (seg a sex) | 2026-11-28 (sábado) | não |
| 10 | weekly, mask 62 (seg a sex) | 2026-11-27 (sexta) | sim |
| 11 | daily, mask 127 | 2026-11-29 (domingo) | sim |
| 12 | weekly, mask 1 (dom) | 2026-11-29 (domingo) | sim |
| 13 | weekly, mask 64 (sáb) | 2026-11-28 (sábado) | sim |
| 14 | monthly, `month_days` `'1,15'` | 2026-12-15 | sim |
| 15 | monthly, `month_days` `'1,15'` | 2026-12-01 | sim |
| 16 | monthly, `month_days` `'1,15'` | 2026-11-30 | não |
| 17 | monthly, `month_days` `'1,15'`, mask 2 | 2026-12-15 (terça) | sim (a máscara é ignorada) |
| 18 | daily, mask 127, período aberto `paused` desde 2026-11-30 | 2026-11-30 | não |
| 19 | daily, mask 127, período aberto `archived` desde 2026-11-30 | 2026-11-30 | não |

Histórico de status (decisão D1). Hábito daily, mask 127, `start_date` 2026-11-01, com os períodos `active` de 2026-11-01 a 2026-11-09, `paused` de 2026-11-10 a 2026-11-19 e `active` de 2026-11-20 em diante (aberto):

| # | `d` | Programado? |
|---|---|---|
| 20 | 2026-11-09 | sim (último dia ativo antes da pausa) |
| 21 | 2026-11-10 | não (primeiro dia da pausa, início inclusivo) |
| 22 | 2026-11-15 | não (dentro da pausa, mesmo depois de retomado) |
| 23 | 2026-11-19 | não (último dia da pausa, fim inclusivo) |
| 24 | 2026-11-20 | sim (dia da retomada) |
| 25 | 2026-11-30 | sim |

Hábito daily, mask 127, `start_date` 2026-11-01, `active` de 2026-11-01 a 2026-11-14 e `archived` de 2026-11-15 em diante (aberto):

| # | `d` | Programado? |
|---|---|---|
| 26 | 2026-11-14 | sim (anterior ao arquivamento) |
| 27 | 2026-11-15 | não |
| 28 | 2026-11-30 | não |

Hábito weekly, mask 2 (seg), com os períodos do caso 20 a 25:

| # | `d` | Programado? |
|---|---|---|
| 29 | 2026-11-16 (segunda, dentro da pausa) | não (o período vence a recorrência) |
| 30 | 2026-11-23 (segunda, depois da retomada) | sim |
| 31 | 2026-11-24 (terça, depois da retomada) | não (recorrência) |

## Em aberto

- **`monthly` com dia 29, 30 ou 31 em mês mais curto.** O handoff não diz se o hábito cai no último dia do mês ou simplesmente não ocorre. **[PROVISÓRIO](../pendencias.md#programacao-mensal-dia-31):** não ocorre. É a leitura literal do §6.1 ("o dia do mês está em `month_days`") e nunca cria dia "não cumprido" que o usuário não pediu. `schedule::recurrence_accepts` compara o dia do mês com a lista, então 31 não existe em novembro e 29 só existe em fevereiro de ano bissexto.
- **`month_days` vazio, com valores fora de 1 a 31 ou repetidos.** Só a validação de semanal é descrita (§5.8). Também não há validação para `monthly` sem dia nem para `daily` com `weekdays_mask = 0`. **[PROVISÓRIO](../pendencias.md#programacao-config-invalida):** o domínio não valida nem devolve erro: configuração sem nenhum dia aceito nunca é programada, valores fora de 1 a 31 nunca casam e repetidos não mudam o resultado. A validação no formulário continua em aberto.
- **`start_date` no passado e `from_date` do primeiro período.** O formulário exige início e não o restringe. Um início retroativo cria dias programados sem registro, que viram "não cumprido" e quebram a sequência. O handoff não diz se isso é intencional nem qual é o valor padrão do campo. A D1 também não diz qual `from_date` recebe o primeiro período `active` de um hábito novo (data de criação ou `start_date`), o que muda o resultado para dias retroativos. **[PROVISÓRIO](../pendencias.md#start-date-retroativo):** `schedule::is_scheduled` exige as duas condições (`start_date <= d` e um período que cubra `d`), então vale a mais restritiva e dia sem período nunca é programado. Quem grava o primeiro período decide o `from_date`: a opção conservadora é a data de criação, que não gera dias retroativos "não cumprido". O seed usa `start_date` porque gera o histórico de propósito.
