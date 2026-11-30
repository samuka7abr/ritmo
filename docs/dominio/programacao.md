# Programação

Define em quais dias um hábito ocorre. Todo cálculo de estado, dia e sequência começa aqui.

Fonte: [DESIGN.md §6.1](../ritmo-design-handoff/DESIGN.md).

## Regra

Um hábito está **programado** no dia `d` quando as quatro condições valem ao mesmo tempo:

1. `status = 'active'`.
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
- Passar de `end_date` não muda `status`. O hábito só deixa de ser programado. O handoff não prevê arquivamento automático.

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

## Pausado e arquivado

`status = 'paused'` e `status = 'archived'` tornam o hábito não programado. O período pausado não conta como não cumprido e não quebra a sequência. Detalhes de pausar, retomar e arquivar em [ciclo-de-vida.md](ciclo-de-vida.md).

## Uso

Dashboard, calendário, % do dia, dia com metas cumpridas e sequência chamam a mesma função "programado em `d`". Nenhuma delas reimplementa a regra.

## Casos de teste

Referência: 2026-11-30 é segunda-feira.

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
| 18 | daily, mask 127, `status = 'paused'` | 2026-11-30 | não |
| 19 | daily, mask 127, `status = 'archived'` | 2026-11-30 | não |

## Divergências com o schema

**Pausa e arquivamento não têm histórico.** O §6.1 define "programado" com `status = active`, mas `habit.status` guarda só o estado atual, e `habit.status_changed_at` guarda só a última transição. Isso quebra dois requisitos do DESIGN.md.

- Num hábito hoje pausado ou arquivado, a regra literal torna todos os dias passados "não programados". O histórico some. O §6.8 manda manter o histórico e o §5.4 manda mostrá-lo.
- Num hábito já retomado, a regra literal olha `status = 'active'` e trata o período da pausa como dias programados sem registro. Eles viram "não cumprido" e quebram a sequência. O §6.1 diz o contrário.

O que deve valer, qualquer que seja a modelagem:

1. Dias anteriores à pausa ou ao arquivamento são avaliados pela recorrência normal.
2. Dias dentro de um período de pausa são não programados, mesmo depois de Retomar.
3. Dias após o arquivamento são não programados. Dias anteriores continuam nas análises de períodos passados.

O schema atual não permite cumprir os itens 2 e 3 para hábitos que já mudaram de status mais de uma vez. Como registrar os períodos fica pendente (ver Em aberto).

## Em aberto

- **Modelagem do histórico de pausas e arquivamento.** O handoff não define. Precisa de uma decisão em `../dados/` antes de implementar o cálculo de dias passados.
- **`monthly` com dia 29, 30 ou 31 em mês mais curto.** O handoff não diz se o hábito cai no último dia do mês ou simplesmente não ocorre.
- **`month_days` vazio, com valores fora de 1 a 31 ou repetidos.** Só a validação de semanal é descrita (§5.8). Também não há validação para `monthly` sem dia nem para `daily` com `weekdays_mask = 0`.
- **`start_date` no passado.** O formulário exige início e não o restringe. Um início retroativo cria dias programados sem registro, que viram "não cumprido" e quebram a sequência. O handoff não diz se isso é intencional nem qual é o valor padrão do campo.
