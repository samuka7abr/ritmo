# Alimentação

Define como refeições e nutrientes são registrados, somados e mostrados, com a regra de que nutriente não informado nunca vira zero.

Fonte: [DESIGN.md §6.6](../ritmo-design-handoff/DESIGN.md), com apoio de §1 (princípio 4), §5.10, §5.11 e §7. As decisões D3, D4 e D5 ([decisoes.md](../decisoes.md)) definem a meta de kcal, a mínima e a quem a refeição pertence.

## Hábito de alimentação

Decisão D4 (ver ../decisoes.md). Existe no máximo um hábito com `kind = 'food'` (índice único parcial, contando hábitos não excluídos).

- `meal` tem `habit_id NOT NULL REFERENCES habit(id) ON DELETE CASCADE`. Toda refeição pertence ao hábito de alimentação. `meal_nutrient` apaga junto com a refeição.
- "Registro rápido › Refeição" sem o hábito cadastrado abre a criação dele, pré-preenchida, em vez do formulário de refeição.
- Excluir o hábito apaga as refeições e seus nutrientes ([ciclo-de-vida.md](ciclo-de-vida.md)). `saved_meal` não é apagada.

## Regra central

> **Nutriente não informado = ausência de linha em `meal_nutrient`. Nunca grave 0 para "vazio". Um zero digitado pelo usuário é um valor válido e grava `amount = 0`.**

Consequências:

- Campo vazio ou "Não informado" no formulário: nenhum `INSERT` em `meal_nutrient`.
- Ao editar uma refeição e esvaziar um campo: `DELETE` da linha. Nunca `UPDATE ... SET amount = 0`.
- Usuário digita `0`: grava a linha com `amount = 0`. O nutriente conta como informado.
- Valor negativo: rejeitar. O schema tem `CHECK (amount >= 0)` em `meal_nutrient`.
- A leitura nunca usa `COALESCE(amount, 0)` nem trata ausência como zero em soma, média ou barra.
- No domínio, o valor de um nutriente numa refeição deve ser opcional (`Option`), distinto de zero. A regra vale também para `saved_meal_nutrient`: nutriente não informado na refeição salva não gera linha.

Critério de aceite do §9: nutriente vazio nunca aparece como 0 nem entra em total ou média.

## Totais do dia

- Total do nutriente `n` no dia `d` = soma de `meal_nutrient.amount` das refeições de `d` que informaram `n`. Refeições sem a linha ficam fora.
- Mostrar `n` no resumo do dia só se ao menos uma refeição de `d` o informou. A view `v_daily_nutrient` já entrega isso: só tem linha para `(date, nutrient)` com valor, com `total`, `meals_with_value` e `meals_in_day`.
- Nota de cobertura: quando `meals_with_value < meals_in_day`, mostrar "Informadas em X de Y refeições", com `X = meals_with_value` e `Y = meals_in_day`. A segunda frase nomeia a refeição que ficou de fora ("O lanche não entra neste total.", §5.10). Com `X = Y`, sem nota.
- `Y` conta todas as refeições do dia, inclusive as que não informaram nenhum nutriente.
- Calorias seguem a mesma regra. O total de kcal é o progresso do hábito de alimentação ([estado-do-habito.md](estado-do-habito.md)), comparado com a meta e a mínima de "Metas".

### Exemplo com os dados do §7

| Refeição | kcal | P (g) | C (g) | G (g) | F (g) |
|---|---|---|---|---|---|
| Café da manhã 07:40 | 420 | 26 | 38 | 18 | 5 |
| Almoço 12:30 | 720 | 52 | 88 | 16 | 13 |
| Lanche 16:00 | 340 | 20 | 39 | 10 | sem linha |

| Nutriente | Total do dia | Informado em | Nota |
|---|---|---|---|
| kcal | 1480 | 3 de 3 | nenhuma |
| Proteínas | 98 | 3 de 3 | nenhuma |
| Carboidratos | 165 | 3 de 3 | nenhuma |
| Gorduras | 44 | 3 de 3 | nenhuma |
| Fibras | 18 | 2 de 3 | "Informadas em 2 de 3 refeições. O lanche não entra neste total." |

O lanche não entra como 0 em fibras: o total é 18, somado de duas refeições. Metas do §7: 2.400 kcal, P160, C270, G75, F30.

## Médias de período

Usadas no Analytics.

- A média diária de `n` num período é a média dos totais diários de `n` **só dos dias em que `n` foi informado**. Dia sem linha de `n` não entra, nem como zero. Dia sem nenhuma refeição não entra em média nenhuma.
- Toda média vem com a contagem de dias: "Fibras foram registradas em 18 de 30 dias" (§6.6).
- Dia em que `n` foi informado como `0` entra na média com 0 e conta como dia informado.
- Consulta de referência (comentário de `schema.sql`): `SELECT nutrient, AVG(total), COUNT(*) AS days_with_value FROM v_daily_nutrient WHERE date BETWEEN ? AND ? GROUP BY nutrient`. A lógica deve existir também no domínio, que é quem a testa.

Exemplos de média de fibras:

| Dia 1 | Dia 2 | Dia 3 | Média | Informada em |
|---|---|---|---|---|
| total 18 | sem linha | total 12 | 15 (não 10) | 2 de 3 dias |
| total 18 | informado como 0 | total 12 | 10 | 3 de 3 dias |

## Refeição salva

- Tabelas: `saved_meal(id, name, created_at)` e `saved_meal_nutrient(saved_meal_id, nutrient, amount)`.
- Ao usar uma refeição salva, o app **copia** o nome e os nutrientes para a nova refeição (`meal`, `meal_nutrient`). A cópia é editável. Nutriente ausente na salva fica ausente na refeição, nunca vira 0.
- `meal.saved_meal_id` aponta para a origem. Não há vínculo vivo: editar a refeição não altera a salva, e apagar a salva só zera `saved_meal_id` (`ON DELETE SET NULL`). Refeições já registradas não mudam.
- "Salvar como refeição reutilizável" (§5.11) grava `saved_meal` e uma linha de `saved_meal_nutrient` só para cada nutriente informado.
- Hora e data não fazem parte da refeição salva. Cada refeição nova tem a sua.

## Distribuição de macros

- Calorias derivadas por macro: proteínas `P × 4`, carboidratos `C × 4`, gorduras `G × 9`.
- Participação de cada macro = suas kcal derivadas / soma das três.
- Usa os totais do dia da seção "Totais do dia" (só refeições que informaram). Não usa as kcal digitadas e não as reconcilia. Fibras e outros nutrientes ficam fora.

Com o exemplo do §7:

| Macro | Total (g) | kcal derivadas | Participação |
|---|---|---|---|
| Proteínas | 98 | 392 | 27,1% |
| Carboidratos | 165 | 660 | 45,6% |
| Gorduras | 44 | 396 | 27,3% |
| Soma | | 1448 | 100% |

As 1448 kcal derivadas diferem das 1480 kcal digitadas. É esperado.

## Unidade de energia

- Armazenar sempre em kcal: `meal_nutrient` com `nutrient = 'kcal'`, `nutrition_goal`, metas de hábito.
- kJ existe só na exibição: `kJ = kcal × 4,184`. Exemplo: 2.400 kcal = 10.041,6 kJ; 1.480 kcal = 6.192,3 kJ.
- Quando `unit.energy = 'kJ'`, o valor digitado em kJ é convertido para kcal (`kJ / 4,184`) antes de gravar. Os demais nutrientes (g, mg) não mudam.

## Metas

`nutrition_goal(nutrient, daily_target)`. Valores do §7: kcal 2400, protein 160, carbs 270, fat 75, fiber 30.

A meta de kcal tem **fonte única** (decisão D5, ver ../decisoes.md):

- `nutrition_goal` com `nutrient = 'kcal'` guarda a meta de kcal. O hábito de alimentação lê a meta dali, e o anel da tela de alimentação usa o mesmo valor.
- `habit.goal_ideal` e `habit.goal_min` ficam nulos para `kind = 'food'`.
- A meta ideal do hábito é a meta de kcal. A meta mínima é **80% da meta de kcal** (decisões D3 e D5). Seed: 2.400 kcal de meta, 1.920 kcal de mínima.

Estado do hábito com meta 2.400 e mínima 1.920 (regras de [estado-do-habito.md](estado-do-habito.md)):

| Total de kcal do dia | Hoje | Dia passado |
|---|---|---|
| 0 | pendente | não cumprido |
| 1480 | parcial, abaixo da mínima | não cumprido |
| 1920 | parcial, mínima atingida | parcial, mínima atingida |
| 2400 | concluído | concluído |

## Divergências com o schema

- **`saved_meal_nutrient` sem `CHECK (amount >= 0)`.** Só `meal_nutrient` tem a restrição. O domínio deve validar `amount >= 0` antes de gravar nas duas tabelas.

## Em aberto

Escolhas provisórias implementadas em `nutrition.rs` e `units.rs` (numeração dos itens abaixo). Valem até o usuário decidir; ao decidir, remova a marca e o item.

- **[PROVISÓRIO](../pendencias.md#alimentacao-donut-incompleto) — item 1:** macro ausente nunca vira zero. Ele fica `None` na distribuição e os outros dividem a soma dos informados (`MacroDistribution::is_partial` avisa a tela). Se nenhum macro foi informado, ou a soma das kcal derivadas é 0, não há distribuição.
- **[PROVISÓRIO](../pendencias.md#alimentacao-medias-periodo) — item 2:** N é o número de dias do período até hoje, inclusive. Dias futuros não entram no denominador (`PeriodAverage::days_in_period`).
- **[PROVISÓRIO](../pendencias.md#nova-refeicao-kj) — item 3:** a entrada em kJ é convertida para kcal sem arredondar, o que preserva a ida e volta com a exibição.
- **[PROVISÓRIO](../pendencias.md#alimentacao-adicionar-um-toque) — item 4:** a refeição salva usada com um toque recebe a hora atual, passada por quem chama (`MealDraft::from_saved`).
- **[PROVISÓRIO](../pendencias.md#alimentacao-nota-cobertura) — item 5:** o domínio entrega os ids de todas as refeições que ficaram de fora do total (`NutrientDay::omitted_meals`, por horário). **[PROVISÓRIO](../pendencias.md#alimentacao-nota-cobertura) (onda 2, tela Alimentação, A3):** o texto vem de `coverage_note_text`: `Informadas em 2 de 3 refeições. Fora deste total: Lanche.`; com várias, `Lanche e Jantar.` e `Lanche, Ceia e Jantar.` (ordem de horário; nomes iguais ficam repetidos).
- **[PROVISÓRIO](../pendencias.md#alimentacao-nutrientes-registrados) — item 6:** `sodium` e `sugar` seguem a mesma regra dos demais em totais e médias. Só têm meta se houver linha em `nutrition_goal`. **[PROVISÓRIO](../pendencias.md#alimentacao-nutrientes-registrados) (onda 2, A12):** a tela de Alimentação não os mostra (só proteínas, carboidratos, gorduras e fibras, que têm cor no design).
- **[PROVISÓRIO](../pendencias.md#alimentacao-kcal-ausente) (onda 2, tela Alimentação, A4 e A6) — anel de calorias:** `kcal_ring(total, meta)`. Sem kcal informada (`None`) ou sem meta, o anel fica vazio e `Restam` é ausente (`—`). Na meta ou acima dela, o anel fica cheio e `Restam` é 0. Zero digitado é kcal informada: o anel fica vazio e `Restam` é a meta inteira.
- **[PROVISÓRIO](../pendencias.md#alimentacao-cartao-salva) (onda 2, A10) — subtítulo da refeição salva:** `saved_meal_summary` entrega a kcal (se informada) e quantos nutrientes foram informados **além de kcal** (`420 kcal · 3 nutrientes`; `1 nutriente`; sem kcal, `N nutrientes`). O handoff e o seed contam kcal entre os nutrientes (`Café padrão` = `4 nutrientes`).
- **[PROVISÓRIO](../pendencias.md#alimentacao-ultimos-7-dias) (onda 2, A11) — últimos 7 dias:** `kcal_week` devolve 7 dias terminando hoje (do mais antigo a hoje). Dia sem kcal informada fica sem barra. A média é a dos dias fechados (sem hoje) com kcal informada, sem zeros inventados; sem nenhum, ausente. Escala: meta × 7/6 ou o maior dia. Dia acima da meta de kcal marcado (`above_goal`).
- **[PROVISÓRIO](../pendencias.md#alimentacao-historico) (onda 2, A8) — histórico:** `meal_history` lista os dias dos 7 anteriores a hoje (janela de calendário) que têm refeição, do mais recente ao mais antigo, com a contagem de refeições, até dois nutrientes por prioridade proteínas, carboidratos, gorduras, fibras (só os informados no dia) e o total de kcal (`None` se nenhuma refeição o informou).

1. **Macro ausente na distribuição.** Se um dos três macros não foi informado no dia, o handoff não diz se a distribuição mostra os outros dois sobre a soma deles, mostra o ausente como zero (o que contraria a regra central) ou some. Se a soma das três é 0, também não diz o que mostrar.
2. **Denominador de "em X de N dias".** O handoff não diz se N é o período inteiro, os dias até hoje ou só os dias com refeição.
3. **Arredondamento da entrada em kJ.** Converter kJ digitado para kcal gera decimais. O handoff não define se arredonda antes de gravar.
4. **Hora ao adicionar refeição salva "com um toque" (§5.10).** `meal.time` é obrigatório e a refeição salva não tem hora. Não está dito se usa a hora atual.
5. **Nota com mais de uma refeição de fora.** O handoff só mostra o exemplo com uma ("O lanche não entra neste total."). Não define o texto para duas ou mais.
6. **Nutrientes extras.** `nutrient_def` inclui `sodium` e `sugar` (não embutidos) e a tela tem "+ Outro nutriente". A regra central vale para eles. O handoff não diz se têm meta ou aparecem nas médias do Analytics.
