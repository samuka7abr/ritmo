# Alimentação

Resumo do dia de calorias e nutrientes, refeições do dia, refeições salvas, evolução e histórico.

Fonte: [DESIGN.md §5.10, §6.6](../ritmo-design-handoff/DESIGN.md) · [screens/Nutrition.dc.html](../ritmo-design-handoff/screens/Nutrition.dc.html) · [decisoes.md](../decisoes.md) (D3, D4, D5)

## Referência visual

[Nutrition.dc.html](../ritmo-design-handoff/screens/Nutrition.dc.html). Tela empilhada, sem barra inferior ([navegacao.md](navegacao.md)). Regra central: nutriente não informado é ausência de linha em `meal_nutrient`, nunca zero ([alimentacao.md](../dominio/alimentacao.md)).

## Estrutura (de cima para baixo)

1. **Cabeçalho.** Seta de voltar, título `Alimentação` (Space Grotesk 22) e botão de data (`Hoje, 30 nov`, ícone de calendário). **[PROVISÓRIO](../pendencias.md#alimentacao-data-historico-sem-acao) (A7):** o botão só exibe o dia, sem ação; a tela é só de hoje.
2. **Card de calorias** (raio 24):
   - Anel de 128 px (caixa; o anel desenhado é o de 120, traço 11), com o total consumido (`1.480`) e `de 2.400 kcal`, na cor de alimentação. Com `unit.energy = kJ`, os valores aparecem convertidos (`6.192`, `de 10.042 kJ`).
   - À direita: `Restam` com o valor (`920 kcal`) e `Refeições` com a contagem do dia (`3`). **[PROVISÓRIO](../pendencias.md#alimentacao-planejadas) (A2):** sem `de 4 planejadas`.
3. **Nutrientes registrados.** Título (o link `Editar metas` fica **oculto**, [PROVISÓRIO](../pendencias.md#alimentacao-editar-metas) A1). Uma linha por nutriente **que tenha pelo menos um valor no dia**: quadrado com a cor do nutriente, nome, `98 g / 160 g` e barra de 8 px. Quando o nutriente não foi informado em todas as refeições, nota abaixo da barra: `Informadas em 2 de 3 refeições. Fora deste total: Lanche.` ([PROVISÓRIO](../pendencias.md#alimentacao-nota-cobertura) A3; ver Em aberto).
4. **Distribuição.** Donut de 104 px (proteínas, carboidratos, gorduras) e legenda com a % de cada um (`27%`, `46%`, `27%`). Percentuais por kcal derivadas, P×4, C×4, G×9, sobre a soma das três.
5. **Refeições de hoje.** Título (17/600) e `Toque para editar`. Um card por refeição: horário (tabular), nome 15/600, descrição de uma linha, kcal à direita (`420 kcal`) e chips só dos nutrientes informados (`Prot 26 g`, `Carb 38 g`, `Gord 18 g`, `Fibras 5 g`). Por último, uma linha tracejada `Adicionar refeição` (54 de altura).
6. **Refeições salvas.** Título e `Adicione com um toque`. Rolagem horizontal de cards de 150 de largura: nome, `420 kcal · 4 nutrientes` (ou `380 kcal · P 35 g`) e botão `+ Adicionar`.
7. **Últimos 7 dias.** Card com `Média 2.236 kcal`, sete barras (`T Q Q S S D S`), linha de meta com o rótulo `meta 2.400`. Barra acima da meta na cor de gorduras. Barra do dia em andamento tracejada.
8. **Histórico.** Linhas por dia: data (`Domingo, 29 nov`), resumo (`4 refeições · P 138 g · C 240 g`), total (`2.110 kcal`) e seta.

Cores dos nutrientes: proteínas = cor de estudos, carboidratos = cor de alimentação, gorduras = cor de treino, fibras = accent ([DESIGN.md §2.1](../ritmo-design-handoff/DESIGN.md)).

## Interações

| Toque | Resultado |
|---|---|
| Seta de voltar | volta à tela de origem (Dashboard) |
| Botão de data | sem ação ([PROVISÓRIO](../pendencias.md#alimentacao-data-historico-sem-acao), A7): só exibe `Hoje, <d> <mês>` |
| `Editar metas` | oculto ([PROVISÓRIO](../pendencias.md#alimentacao-editar-metas), A1): não há destino |
| Card de refeição | [Sheet Nova refeição](sheet-nova-refeicao.md) em modo edição (`Nav.open-meal-sheet(id)`) |
| `Adicionar refeição` | Sheet Nova refeição em modo criação (`Nav.open-meal-sheet(0)`) |
| `+ Adicionar` de refeição salva | cria uma refeição de hoje, com a hora atual, copiando nome e nutrientes da refeição salva, editável depois ([alimentacao.md](../dominio/alimentacao.md)). Sem snackbar; a tela recarrega ([PROVISÓRIO](../pendencias.md#alimentacao-adicionar-um-toque), A9). Sem o hábito de alimentação, abre a criação dele (D4) |
| Linha do Histórico | sem ação ([PROVISÓRIO](../pendencias.md#alimentacao-data-historico-sem-acao), A7); a seta fica só como forma |

Ao fechar o sheet de refeição, a tela recarrega: o `Navigator` refaz o `refresh` da camada de baixo a cada mudança de navegação.

## Dados exibidos e origem

| Item | Origem |
|---|---|
| Total de kcal do dia, anel, `Restam` | soma de `meal_nutrient.amount` onde `nutrient = 'kcal'`, contra a meta de `nutrition_goal`. A meta de kcal tem fonte única: `habit.goal_ideal` e `goal_min` ficam nulos no hábito de alimentação (decisão D5, ver [../decisoes.md](../decisoes.md)) |
| Linhas de nutrientes, `X de Y refeições` | `v_daily_nutrient` (`total`, `meals_with_value`, `meals_in_day`) |
| Donut | P, C e G do dia, kcal derivadas |
| Refeições do dia | `meal` do hábito de alimentação (`meal.habit_id`, decisão D4), e `meal_nutrient` para chips e kcal. A descrição de uma linha vem de `meal.description` (porta `meal_descriptions`; só o seed a preenche, nenhuma tela a edita) |
| Refeições salvas | `saved_meal`, `saved_meal_nutrient` |
| Últimos 7 dias, média, histórico | agregados por dia, só dias com dado: `v_daily_nutrient` (kcal) e `meal` dos 7 dias anteriores ([alimentacao.md](../dominio/alimentacao.md)). Regras no domínio: `kcal_ring`, `coverage_note_text`, `saved_meal_summary`, `kcal_week`, `meal_history`; leitura única em `nutrition_overview` |
| Metas | `nutrition_goal` (`kcal`, `protein`, `carbs`, `fat`, `fiber`) |

Regras que a tela deve cumprir:

- Total do dia de um nutriente soma só as refeições que o informaram.
- Nutriente sem nenhuma refeição no dia não ganha linha, e nunca aparece como 0.
- Zero digitado pelo usuário é valor válido e conta.
- Chips da refeição mostram só nutrientes informados.
- Unidade kJ: converte só na exibição (1 kcal = 4,184 kJ). O banco guarda kcal.
- O progresso do hábito Alimentação usa a soma de kcal do dia ([estado-do-habito.md](../dominio/estado-do-habito.md)), contra a meta de `nutrition_goal`. A mínima é 80% dessa meta (decisão D3).
- Esta tela só existe com o hábito de alimentação cadastrado. Sem ele, o Registro rápido abre a criação dele ([sheet-novo-habito.md](sheet-novo-habito.md), decisão D4).

## Estados

- **Dia sem refeições.** Não desenhado. [PROVISÓRIO](../pendencias.md#alimentacao-listas-vazias) (A4, A12, A13): anel vazio com `—` no centro e em `Restam`, `Refeições` `0`, os cards `Nutrientes registrados` e `Distribuição` somem (não se inventam zeros), fica só a linha `Adicionar refeição`.
- **Nutriente informado em parte das refeições.** Nota `Informadas em X de Y refeições.` mais o nome das refeições que ficaram de fora.
- **Refeição sem kcal.** `—` à direita do cartão, sem unidade ([PROVISÓRIO](../pendencias.md#alimentacao-kcal-ausente), A4).
- **Acima da meta.** `Restam` `0 kcal` e anel cheio ([PROVISÓRIO](../pendencias.md#alimentacao-acima-da-meta), A6).
- **Sem meta de kcal.** Centro do anel só com a unidade, `Restam` `—`, anel vazio, sem linha de meta no gráfico ([PROVISÓRIO](../pendencias.md#alimentacao-kcal-ausente), A14).
- **Hoje.** A barra de hoje nos `Últimos 7 dias` é tracejada (em andamento).
- **Falha ao ler.** Cartão com a mensagem na cor de não cumprido (`Theme.missed`), como na tela de Treino.
- **Carregando.** Não há. Dados locais.
- **Erro de validação.** Só no [Sheet Nova refeição](sheet-nova-refeicao.md).

## Textos exatos

`Alimentação`, `Hoje, 30 nov`, `Restam`, `Refeições`, `de 4 planejadas` (não usado, A2), `Nutrientes registrados`, `Editar metas` (oculto, A1), `Informadas em 2 de 3 refeições. Fora deste total: Lanche.` (A3; o design traz `O lanche não entra neste total.`), `Distribuição`, `Refeições de hoje`, `Toque para editar`, `Adicionar refeição`, `Refeições salvas`, `Adicione com um toque`, `+ Adicionar`, `Últimos 7 dias`, `Média N kcal`, `meta 2.400`, `Histórico`, `Prot`, `Carb`, `Gord`, `Fibras`.

## Divergências / Em aberto

Cada decisão marcada [PROVISÓRIO](../pendencias.md#area-alimentacao) está implementada como descrito e a marca `A<n>` aparece no código (`ui/screens/alimentacao.slint`, `crates/ritmo-ui/src/screens/alimentacao.rs` e o domínio). Valem até o usuário decidir; ao decidir, remova a marca e o item.

- **[PROVISÓRIO](../pendencias.md#alimentacao-editar-metas) (A1) — `Editar metas`.** Oculto. O `.dc.html` leva ao Formulário de hábito, que não tem campos de metas de macronutrientes (elas vivem em `nutrition_goal`). Qual é o destino e a tela de edição de metas?
- **[PROVISÓRIO](../pendencias.md#alimentacao-planejadas) (A2) — `3 de 4 planejadas`.** `Refeições` mostra só a contagem do dia (`3`). Não existe "refeições planejadas" no schema nem no formulário. Vem de onde? A lista de Hábitos também mostra `Diário · 4 refeições`.
- **[PROVISÓRIO](../pendencias.md#alimentacao-nota-cobertura) (A3) — Nota de fibras.** `Informadas em 2 de 3 refeições. Fora deste total: Lanche.` Com várias refeições de fora: `Lanche e Jantar.` e `Lanche, Ceia e Jantar.` (nomes na ordem de horário). Nomes iguais aparecem repetidos (`Lanche e Lanche`). Função pura `coverage_note_text` no domínio. O design traz `O lanche não entra neste total.`
- **[PROVISÓRIO](../pendencias.md#alimentacao-kcal-ausente) (A4) — Refeição sem kcal.** `—` à direita do cartão. Dia sem nenhuma kcal informada: centro do anel `—`, `Restam` `—` e anel vazio. Zero digitado conta como informado (`0` e `Restam` com a meta inteira).
- **[PROVISÓRIO](../pendencias.md#alimentacao-donut-incompleto) (A5) — Donut incompleto.** Usa os macros informados sobre a soma deles; macro ausente aparece `—` na legenda e não tem fatia; sem nenhum macro (ou soma 0) o card `Distribuição` some (domínio: `macro_distribution`).
- **[PROVISÓRIO](../pendencias.md#alimentacao-acima-da-meta) (A6) — `Restam` acima da meta.** `Restam` `0 kcal`, anel cheio (`kcal_ring`).
- **[PROVISÓRIO](../pendencias.md#alimentacao-data-historico-sem-acao) (A7) — Seletor de data e Histórico.** O botão de data só exibe `Hoje, <d> <mês>`, sem ação; a tela é só de hoje. As linhas do Histórico não têm ação (a seta fica só como forma). Seletor de data, título `Refeições de hoje` em outro dia e criar ou editar em dia passado ou futuro seguem em aberto.
- **[PROVISÓRIO](../pendencias.md#alimentacao-historico) (A8) — Histórico.** Os dias dos 7 anteriores a hoje (janela de calendário, sem hoje) que têm refeição, do mais recente ao mais antigo. Resumo: `N refeições` (`1 refeição`) e até dois entre P, C, G e F, nessa ordem de prioridade, só os informados no dia (`P 138 g · C 240 g`); total de kcal do dia ou `—` (`meal_history`). Alternativa não escolhida: os 7 últimos dias com refeição, sem limite de janela.
- **[PROVISÓRIO](../pendencias.md#alimentacao-adicionar-um-toque) (A9) — `+ Adicionar` com um toque.** A refeição entra com a hora atual, sem snackbar; o botão tem 44 de altura (o desenho tem 36). Gerenciar refeições salvas (renomear, excluir) segue fora.
- **[PROVISÓRIO](../pendencias.md#alimentacao-cartao-salva) (A10) — Cartão de refeição salva.** Subtítulo `420 kcal · N nutrientes`, com N os nutrientes informados além de kcal (`1 nutriente`); sem kcal, `N nutrientes`; só kcal, `640 kcal` (`saved_meal_summary`). **Divergência do seed:** o `.dc.html` e o seed contam kcal entre os nutrientes (`Café padrão` = `4 nutrientes`, com kcal e P, C, G); pela regra do A10 ele mostra `420 kcal · 3 nutrientes`.
- **[PROVISÓRIO](../pendencias.md#alimentacao-ultimos-7-dias) (A11) — Média de `Últimos 7 dias`.** 7 dias terminando hoje; dia sem kcal informada fica sem barra e fora da média; a média só conta os dias fechados (sem hoje) com kcal informada; sem nenhum, `Média —` (`kcal_week`). Escala do gráfico: a meta vezes 7/6 (2.400 vira 2.800, como no `.dc.html`) ou o maior dia, o que for maior. A barra de hoje (tracejada) usa a cor de gorduras se passou da meta (A17).
- **[PROVISÓRIO](../pendencias.md#alimentacao-nutrientes-registrados) (A12) — Nutrientes registrados.** Só proteínas, carboidratos, gorduras e fibras (as que têm cor no design); sódio e açúcar não aparecem na tela nem nos chips. Nutriente sem meta em `nutrition_goal`: só o valor (`52 g`), sem `/ meta` e sem barra. Sem nenhum dos quatro informado, o card some.
- **[PROVISÓRIO](../pendencias.md#alimentacao-listas-vazias) (A13) — Listas vazias.** Sem refeição salva, a seção `Refeições salvas` some. Sem refeição hoje, só a linha `Adicionar refeição`.
- **[PROVISÓRIO](../pendencias.md#alimentacao-kcal-ausente) (A14) — Sem meta de kcal.** Ver Estados.
- **[PROVISÓRIO](../pendencias.md#alimentacao-listas-vazias) (A15) — Histórico vazio.** O card some.
- **[PROVISÓRIO](../pendencias.md#alimentacao-chips-grade) (A16) — Chips.** Os chips de nutriente informado quebram em grade de três por linha (dois se a largura útil for menor que 262 px). O Slint não tem layout com quebra automática por conteúdo.
- **[PROVISÓRIO](../pendencias.md#alimentacao-acima-da-meta) (A17) — Hoje acima da meta.** A barra tracejada de hoje usa a cor de gorduras (a das barras acima da meta).
- **[PROVISÓRIO](../pendencias.md#alimentacao-cartao-salva) (A18) — Descrição do cartão.** Lida de `meal.description` por uma porta nova (`meal_descriptions`); só o seed a preenche, nenhuma tela a edita (o Sheet Nova refeição não tem esse campo), então refeições criadas no app não têm a linha.
- **[PROVISÓRIO](../pendencias.md#alimentacao-numeros-rotulos) (A19) — Números e rótulos.** `meta 2.400` sem unidade, como no design; texto do rótulo do gráfico em `10`→`11` (`Theme.type-micro` em negrito; o design usa 10/700, fora da escala). Botão de data de 40, `Theme.date-button-height`. Tokens novos em `ui/theme.slint` listados em [tokens.md](../design-system/tokens.md).
