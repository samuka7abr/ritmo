# Hidratação

Define como a água é registrada (uma linha por toque), desfeita e convertida em conclusão automática do hábito de hidratação.

Fonte: [DESIGN.md §6.7](../ritmo-design-handoff/DESIGN.md), com apoio de §5.12 e §7.

## Registro

Tabela: `water_entry(id, date, time, ml, created_at)`, com `ml INTEGER CHECK (ml > 0)`.

- Cada toque em um botão de adição cria **uma** linha. Dois toques de 250 ml são duas linhas de 250, nunca uma de 500 e nunca um `UPDATE` no total.
- `date` é a data local do aparelho no momento do toque. `time` é `'HH:MM'` local. Um toque depois da meia-noite pertence ao novo dia.
- O progresso do hábito de hidratação vem só de `water_entry`. `habit_log.value` não participa ([estado-do-habito.md](estado-do-habito.md)).
- Adições rápidas do §5.12: +100 ml, +250 ml, +500 ml, +1 L (1000 ml). O card do Dashboard tem +250 e +500. A linha do hábito tem +250 ml inline.
- Quantidade personalizada: inteiro maior que 0, em ml. Zero e negativo são rejeitados (`CHECK (ml > 0)`).
- Cada adição mostra a snackbar "+250 ml adicionado · Desfazer".

## Desfazer

- Desfazer é apagar a linha de `water_entry`, nunca gravar uma linha negativa.
- A snackbar apaga a linha criada por aquele toque, identificada pelo `id`. Não apaga "a última por horário".
- A lista "Registros de hoje" (mais recente no topo) permite apagar qualquer linha.
- Depois de qualquer inserção ou remoção, estado do hábito, anel, barra e sequência devem ser recalculados na hora (critério de aceite do §9).

## Meta e conclusão

- Total do dia = soma de `ml` das linhas do dia (`v_daily_water.total_ml`).
- Meta = `habit.goal_ideal` do hábito `kind = 'water'` (ex.: 3000). Ver Em aberto 1.
- Total `>= meta`: o hábito fica **concluído automaticamente** (regra 4 do §6.2). Igualdade conta. Acima da meta continua concluído.
- A conclusão é derivada, não gravada. Apagar uma linha que leve o total abaixo da meta tira o hábito de concluído sem nenhuma outra escrita.
- `manual_done` segue as regras gerais de [estado-do-habito.md](estado-do-habito.md).
- Restante = meta menos total, só para exibição.

## Unidade oz

- `water_entry.ml` guarda sempre ml. Oz existe só na exibição: `oz = ml / 29,5735` (1 oz = 29,5735 ml).
- Exemplos: 250 ml = 8,45 oz. 3000 ml = 101,44 oz.
- Quando `unit.water = 'oz'`, o valor digitado em oz é convertido para ml inteiro antes de gravar.

## Evolução (Analytics e tela de Hidratação)

- "Dias com meta cumprida" = dias com total `>= meta`.
- A média diária e o tratamento de dias sem registro estão em Em aberto 3.

## Casos de teste

Meta 3000 ml. O dado vem do §7: entradas de hoje 500, 250, 500, 250, 250.

| # | Situação | Total | Estado |
|---|---|---|---|
| 1 | entradas 500, 250, 500, 250, 250 | 1750 | parcial |
| 2 | o caso 1 mais +1 L | 2750 | parcial |
| 3 | o caso 2 mais +250 | 3000 | concluído (igualdade conta) |
| 4 | o caso 3, desfazendo o +250 | 2750 | parcial |
| 5 | dois toques de +250 | 500, em **duas** linhas | n/a |
| 6 | entradas id1 = 500, id2 = 250, id3 = 250, desfazer id2 | 750 (id1 e id3 intactas) | parcial |
| 7 | nenhuma entrada, dia atual | 0 | pendente |
| 8 | nenhuma entrada, dia passado programado | 0 | não cumprido |
| 9 | total 3500 | 3500 | concluído (sem teto) |
| 10 | tentativa de gravar `ml = 0` ou `ml = -100` | n/a | rejeitada |
| 11 | caso 3 com `manual_done = 0` | 3000 | parcial (leitura literal, ver Em aberto 1 de [estado-do-habito.md](estado-do-habito.md)) |
| 12 | 250 ml exibido em oz | n/a | 8,45 oz, e 250 continua gravado |

## Em aberto

1. **Qual coluna é a meta.** O §7 dá só "3.000 ml". O handoff não diz se vive em `goal_ideal`, em `goal_min` ou em ambos. Vale a mesma pendência de meta única de [estado-do-habito.md](estado-do-habito.md).
2. **Arredondamento de oz para ml.** `water_entry.ml` é inteiro. 8 oz = 236,588 ml. O handoff não diz se arredonda, trunca ou aceita decimal. Também não diz como ficam os botões rápidos quando a unidade é oz.
3. **Média diária com dia sem registro.** O princípio 4 do §1 proíbe dado inventado. Um dia sem nenhuma entrada de água pode contar como 0 ml na média ou ficar de fora. O handoff define a regra só para nutrientes.
4. **Relação com `habit.step_value`.** O schema descreve `step_value` como incremento de um toque. O handoff não diz se o +250 ml inline vem de `step_value` ou é fixo.
5. **Mais de um hábito `kind = 'water'`.** `water_entry` não tem `habit_id`. Vários hábitos de hidratação compartilhariam a mesma água. O handoff não prevê nem proíbe.
