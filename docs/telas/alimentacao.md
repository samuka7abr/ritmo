# Alimentação

Resumo do dia de calorias e nutrientes, refeições do dia, refeições salvas, evolução e histórico.

Fonte: [DESIGN.md §5.10, §6.6](../ritmo-design-handoff/DESIGN.md) · [screens/Nutrition.dc.html](../ritmo-design-handoff/screens/Nutrition.dc.html) · [decisoes.md](../decisoes.md) (D3, D4, D5)

## Referência visual

[Nutrition.dc.html](../ritmo-design-handoff/screens/Nutrition.dc.html). Tela empilhada, sem barra inferior ([navegacao.md](navegacao.md)). Regra central: nutriente não informado é ausência de linha em `meal_nutrient`, nunca zero ([alimentacao.md](../dominio/alimentacao.md)).

## Estrutura (de cima para baixo)

1. **Cabeçalho.** Seta de voltar, título `Alimentação` (Space Grotesk 22) e botão de data (`Hoje, 30 nov`, ícone de calendário) que abre o seletor de data.
2. **Card de calorias** (raio 24):
   - Anel de 128 px, traço 11, com o total consumido (`1.480`) e `de 2.400 kcal`, na cor de alimentação.
   - À direita: `Restam` com o valor (`920 kcal`) e `Refeições` com `3 de 4 planejadas`.
3. **Nutrientes registrados.** Título e link `Editar metas` (accent). Uma linha por nutriente **que tenha pelo menos um valor no dia**: quadrado com a cor do nutriente, nome, `98 g / 160 g` e barra de 8 px. Quando o nutriente não foi informado em todas as refeições, nota abaixo da barra: `Informadas em 2 de 3 refeições. O lanche não entra neste total.`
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
| Botão de data | seletor de data (não desenhado). Troca o dia mostrado. |
| `Editar metas` | Formulário no `.dc.html` (ver Em aberto) |
| Card de refeição | [Sheet Nova refeição](sheet-nova-refeicao.md) em modo edição |
| `Adicionar refeição` | Sheet Nova refeição em modo criação |
| `+ Adicionar` de refeição salva | cria uma refeição copiando nome e nutrientes da refeição salva, editável depois ([alimentacao.md](../dominio/alimentacao.md)) |
| Linha do Histórico | ver Em aberto |

## Dados exibidos e origem

| Item | Origem |
|---|---|
| Total de kcal do dia, anel, `Restam` | soma de `meal_nutrient.amount` onde `nutrient = 'kcal'`, contra a meta de `nutrition_goal`. A meta de kcal tem fonte única: `habit.goal_ideal` e `goal_min` ficam nulos no hábito de alimentação (decisão D5, ver [../decisoes.md](../decisoes.md)) |
| Linhas de nutrientes, `X de Y refeições` | `v_daily_nutrient` (`total`, `meals_with_value`, `meals_in_day`) |
| Donut | P, C e G do dia, kcal derivadas |
| Refeições do dia | `meal` do hábito de alimentação (`meal.habit_id`, decisão D4), e `meal_nutrient` para chips e kcal |
| Refeições salvas | `saved_meal`, `saved_meal_nutrient` |
| Últimos 7 dias, média, histórico | agregados por dia, só dias com dado ([alimentacao.md](../dominio/alimentacao.md)) |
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

- **Dia sem refeições.** Não desenhado. Pela regra, sem nutriente informado, o card `Nutrientes registrados` não tem linhas e não se inventam zeros.
- **Nutriente informado em parte das refeições.** Nota `Informadas em X de Y refeições.` mais o nome das refeições que ficaram de fora.
- **Hoje.** A barra de hoje nos `Últimos 7 dias` é tracejada (em andamento).
- **Carregando.** Não há. Dados locais.
- **Erro de validação.** Só no [Sheet Nova refeição](sheet-nova-refeicao.md).

## Textos exatos

`Alimentação`, `Hoje, 30 nov`, `Restam`, `Refeições`, `de 4 planejadas`, `Nutrientes registrados`, `Editar metas`, `Informadas em 2 de 3 refeições. O lanche não entra neste total.`, `Distribuição`, `Refeições de hoje`, `Toque para editar`, `Adicionar refeição`, `Refeições salvas`, `Adicione com um toque`, `+ Adicionar`, `Últimos 7 dias`, `Média N kcal`, `meta 2.400`, `Histórico`, `Prot`, `Carb`, `Gord`, `Fibras`.

## Divergências / Em aberto

- **`Editar metas`.** O `.dc.html` leva ao Formulário de hábito, que não tem campos de metas de macronutrientes (elas vivem em `nutrition_goal`). Qual é o destino e a tela de edição de metas?
- **`3 de 4 planejadas`.** Não existe "refeições planejadas" no schema nem no formulário. Vem de onde? A lista de Hábitos também mostra `Diário · 4 refeições`.
- **Nota de fibras.** O texto fixo cita `O lanche`. É montado com o nome das refeições sem o dado. Como fica com duas ou mais refeições (plural) e com nomes iguais?
- **Refeição sem kcal.** Todos os nutrientes são opcionais, inclusive calorias. A kcal à direita do card não está desenhada para esse caso (some, `—`?). O mesmo vale para os totais.
- **Donut incompleto.** O §6.6 calcula sobre a soma das três. Se só um ou dois macros foram informados no dia, o donut aparece com o que existe, ou some?
- **`Restam` acima da meta.** Quando passa de 2.400, o texto e o anel mudam? Não desenhado.
- **Seletor de data.** Não desenhado. As seções `Refeições de hoje` e `Últimos 7 dias` acompanham o dia escolhido? O título `Refeições de hoje` muda em outro dia? Adicionar ou editar refeição em dia passado ou futuro é permitido?
- **Histórico.** A seta sugere abrir o dia. Não há handler. O resumo mostra só dois nutrientes por dia no exemplo (`P 138 g · C 240 g`, `P 151 g · G 92 g`). Qual regra escolhe quais?
- **`+ Adicionar` com um toque.** A refeição entra com qual horário (agora)? Há feedback (snackbar com desfazer)? Não desenhado. Gerenciar refeições salvas (renomear, excluir) também não.
- **Cartão de refeição salva.** O subtítulo alterna entre `4 nutrientes` e `P 35 g` no exemplo. A regra não está definida.
- **Média de `Últimos 7 dias`.** O valor do exemplo (2.236) não bate com as barras. Considerar só dias fechados, ou incluir hoje? Dias sem refeição entram?
- **Área tocável do `+ Adicionar`.** O desenho tem 36 de altura. Estender a 44.
