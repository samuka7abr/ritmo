# Hidratação

Define como a água é registrada (uma linha por toque), desfeita e convertida em conclusão automática do hábito de hidratação.

Fonte: [DESIGN.md §6.7](../ritmo-design-handoff/DESIGN.md), com apoio de §5.12 e §7. As decisões D3, D4 e D7 ([decisoes.md](../decisoes.md)) definem a meta mínima, a quem a água pertence e o lembrete por intervalo.

## Registro

Tabela: `water_entry(id, habit_id, date, time, ml, created_at)`, com `ml INTEGER CHECK (ml > 0)` e `habit_id NOT NULL REFERENCES habit(id) ON DELETE CASCADE` (decisão D4, ver ../decisoes.md).

- Existe no máximo um hábito com `kind = 'water'` (índice único parcial, contando hábitos não excluídos). Toda linha de `water_entry` pertence a ele. Excluir o hábito apaga as linhas ([ciclo-de-vida.md](ciclo-de-vida.md)).
- "Registro rápido › Água" sem o hábito cadastrado abre a criação dele, pré-preenchida (3.000 ml), em vez de registrar.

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
- Meta ideal = `habit.goal_ideal` do hábito `kind = 'water'` (seed: 3000 ml).
- Meta mínima = `habit.goal_min`, ou a meta ideal quando `goal_min` é nulo (decisão D3, ver ../decisoes.md). Seed: 2400 ml.
- Total `>= meta ideal`: o hábito fica **concluído automaticamente** (regra 4 do §6.2). Igualdade conta. Acima da meta continua concluído.
- Em dia passado, total `>= meta mínima` e abaixo da ideal é parcial, e abaixo da mínima é não cumprido (decisão D2, [estado-do-habito.md](estado-do-habito.md)).
- A conclusão é derivada, não gravada. Apagar uma linha que leve o total abaixo da meta tira o hábito de concluído sem nenhuma outra escrita.
- `manual_done` segue as regras gerais de [estado-do-habito.md](estado-do-habito.md).
- Restante = meta menos total, só para exibição.

## Unidade oz

- `water_entry.ml` guarda sempre ml. Oz existe só na exibição: `oz = ml / 29,5735` (1 oz = 29,5735 ml).
- Exemplos: 250 ml = 8,45 oz. 3000 ml = 101,44 oz.
- Quando `unit.water = 'oz'`, o valor digitado em oz é convertido para ml inteiro antes de gravar.

## Evolução (Analytics e tela de Hidratação)

- "Dias com meta cumprida" = dias com total `>= meta ideal`.
- A média diária e o tratamento de dias sem registro estão em Em aberto 2 ([PROVISÓRIO](../pendencias.md#hidratacao-dias-sem-registro) H7: dia sem registro fica de fora, nunca vira zero).
- Janela da tela de Hidratação ([PROVISÓRIO](../pendencias.md#hidratacao-dias-sem-registro) H7): Semana = 7 dias e Mês = 30 dias, terminando hoje. Funções puras em `water.rs`: `range_dates`, `average_ml`, `goal_days`, `chart_max_ml` e `evolution`.

## Lembrete

O "lembrete a cada 2h" do §7 é um lembrete por intervalo (decisão D7, ver ../decisoes.md): `reminder.interval_minutes` e a janela `window_start`/`window_end`. Seed do hábito de hidratação: a cada 120 minutos, das 09:00 às 21:00. Regras em [lembretes.md](lembretes.md).

## Casos de teste

Meta ideal 3000 ml, mínima 2400 ml (seed). Hoje, salvo indicação. O dado vem do §7: entradas de hoje 500, 250, 500, 250, 250.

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
| 13 | total 2400, hoje | 2400 | parcial, mínima atingida |
| 14 | total 2400, dia passado | 2400 | parcial, mínima atingida (decisão D2) |
| 15 | total 1750, dia passado | 1750 | não cumprido (decisão D2) |
| 16 | total 3000, dia passado | 3000 | concluído |
| 17 | hábito criado sem `goal_min`, meta ideal 3000, total 2999, dia passado | 2999 | não cumprido (mínima = ideal, decisão D3) |
| 18 | tentativa de criar um segundo hábito `kind = 'water'` | n/a | rejeitada (decisão D4) |
| 19 | excluir o hábito de hidratação com 5 linhas de `water_entry` | n/a | as 5 linhas são apagadas |

## Em aberto

Escolhas provisórias implementadas em `water.rs` e `units.rs` (numeração dos itens abaixo). Valem até o usuário decidir; ao decidir, remova a marca e o item.

- **[PROVISÓRIO](../pendencias.md#hidratacao-entrada) — item 1:** oz digitado vira ml inteiro arredondado ao mais próximo (8 oz = 237 ml); resultado menor que 1 ml é rejeitado. Os botões rápidos ficam em ml (100, 250, 500, 1000) e só o rótulo é convertido para oz.
- **[PROVISÓRIO](../pendencias.md#hidratacao-entrada) — item 3:** o toque inline usa `habit.step_value` quando for pelo menos 1, senão 250 ml (`inline_step_ml`). Os botões da sheet de hidratação são fixos.
- **[PROVISÓRIO](../pendencias.md#hidratacao-dias-sem-registro) (onda 2, H7) — item 2:** a média diária é a média dos totais dos dias **com registro** no período (7 ou 30 dias terminando hoje), arredondada ao ml mais próximo (`average_ml`). Dia sem nenhum registro fica de fora da média e vira lacuna no gráfico, nunca um zero inventado. Sem nenhum dia com registro, não há média (a tela mostra `—`). `Meta cumprida` (`goal_days`) conta os dias com total na meta ideal ou acima; dia sem registro não conta.
- **[PROVISÓRIO](../pendencias.md#hidratacao-meta-superada) (onda 2, H6):** o percentual da meta é arredondado ao mais próximo e passa de 100 com a meta superada (`percent_of_goal`); o copo para em 100% (`fill_fraction`).
- **[PROVISÓRIO](../pendencias.md#hidratacao-entrada):** a quantidade digitada ignora tudo que não é dígito (`digits_only`); vazio ou zero não grava; número que não cabe em `i64` é `AmountTooLarge` (`parse_ml_input`). Não há teto menor.

1. **Arredondamento de oz para ml.** `water_entry.ml` é inteiro. 8 oz = 236,588 ml. O handoff não diz se arredonda, trunca ou aceita decimal. Também não diz como ficam os botões rápidos quando a unidade é oz.
2. **Média diária com dia sem registro.** O princípio 4 do §1 proíbe dado inventado. Um dia sem nenhuma entrada de água pode contar como 0 ml na média ou ficar de fora. O handoff define a regra só para nutrientes.
3. **Relação com `habit.step_value`.** O schema descreve `step_value` como incremento de um toque. O handoff não diz se o +250 ml inline vem de `step_value` ou é fixo.
