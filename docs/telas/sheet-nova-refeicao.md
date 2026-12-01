# Sheet Nova refeição

Cria ou edita uma refeição, com todos os nutrientes opcionais.

Fonte: [DESIGN.md §5.11, §6.6](../ritmo-design-handoff/DESIGN.md) · [screens/MealSheet.dc.html](../ritmo-design-handoff/screens/MealSheet.dc.html) · [decisoes.md](../decisoes.md) (D4, D5)

## Referência visual

[MealSheet.dc.html](../ritmo-design-handoff/screens/MealSheet.dc.html). Sheet alto: o painel começa 64 px abaixo do topo e deixa a tela de baixo coberta pelo scrim. Abre sobre [Alimentação](alimentacao.md) ou, pelo Registro rápido, sobre a aba de origem do (+) ([sheet-novo-habito.md](sheet-novo-habito.md)).

## Estrutura (de cima para baixo)

1. **Cabeçalho.** Alça de 40×5, título `Nova refeição` (Space Grotesk 22) e ✕ de 44 (`Fechar`).
2. **Refeições salvas.** Rótulo `Usar refeição salva` e chips com rolagem horizontal (38 de altura, ícone de marcador de página, nome). No exemplo: `Café padrão`, `Pós-treino`, `Marmita frango`, `Sopa de legumes`. O chip escolhido ganha borda accent.
3. **Nome e Horário.** `Nome` (2/3 da largura) e `Horário` (1/3), campos de 48 de altura.
4. **Nutrientes.** Título `Nutrientes` e à direita `Todos opcionais`. Grade de duas colunas, com um quadrado da cor do nutriente no rótulo:
   - `Calorias` (ocupa as duas colunas, destaque, unidade `kcal`).
   - `Proteínas`, `Carboidratos`, `Gorduras`, `Fibras` (unidade `g`).
   - Cada campo tem placeholder `Não informado` (17/700 quando preenchido) e teclado decimal.
5. **`Outro nutriente (sódio, açúcar…)`** (accent, com `+`). Acrescenta um campo (no exemplo, `Sódio` em `mg`). O schema prevê `sodium` e `sugar` como nutrientes não embutidos.
6. **Aviso** com ícone de informação: `Campos vazios não contam como zero e ficam fora dos totais do dia.`
7. **Prévia do total.** Card com `Depois de adicionar` e `2.090 / 2.400 kcal`, e barra de 8 px com duas camadas: o total atual (sólido) e o total com esta refeição (a 45% de opacidade).
8. **Checkbox** de 24: `Salvar como refeição reutilizável`.
9. **Rodapé:** `Cancelar` (secundário) e `Adicionar refeição` (primário, mais largo), ambos de 52 de altura.

## Interações

| Toque | Resultado |
|---|---|
| Chip de refeição salva | copia nome e nutrientes da refeição salva para os campos, editáveis ([alimentacao.md](../dominio/alimentacao.md)) |
| Campo de nutriente | digita um valor. Apagar o campo volta a `Não informado`. |
| `Outro nutriente` | acrescenta um campo de nutriente extra |
| Checkbox `Salvar como refeição reutilizável` | liga ou desliga |
| `Adicionar refeição` | grava a refeição e fecha o sheet |
| `Cancelar`, ✕, voltar do Android | fecha sem gravar |

Ao gravar:

- `meal` recebe nome, horário, data do dia mostrado e `habit_id` do hábito de alimentação (decisão D4, ver [../decisoes.md](../decisoes.md)). O sheet só abre com esse hábito cadastrado; sem ele, o Registro rápido abre a criação do hábito ([sheet-novo-habito.md](sheet-novo-habito.md)).
- Cada campo preenchido vira uma linha em `meal_nutrient`. Campo vazio não gera linha. Zero digitado é valor válido e gera linha com `amount = 0`.
- Com a opção de reutilizável ligada, grava também `saved_meal` e `saved_meal_nutrient`, só com os nutrientes informados.
- A [Alimentação](alimentacao.md) e o [Dashboard](dashboard.md) atualizam na hora (anel de kcal, barras de macros, hábito Alimentação).

## Dados exibidos e origem

| Item | Origem |
|---|---|
| Chips de refeição salva | `saved_meal` |
| Campos de nutriente e unidades | `nutrient_def` (`label`, `unit`, `sort_order`) |
| Prévia | total de kcal do dia mais o valor digitado, contra a meta de kcal de `nutrition_goal` (decisão D5) |
| Cor dos nutrientes | proteínas = estudos, carboidratos = alimentação, gorduras = treino, fibras = accent. Calorias usa a cor do texto e sódio usa a cor de sono, no `.dc.html`. |

A prévia só soma calorias. Se `Calorias` está vazio, a prévia mostra o total atual do dia sem acréscimo (regra: vazio não conta).

## Estados

- **Criação.** Campos vazios com placeholder `Não informado`.
- **Edição.** Campos com os valores da refeição. Título e botão não estão desenhados.
- **Refeição salva escolhida.** Campos preenchidos, editáveis.
- **Erro de validação.** Não definido (ver Em aberto).
- **Carregando.** Não há. Dados locais.

## Textos exatos

`Nova refeição`, `Usar refeição salva`, `Nome`, `Horário`, `Nutrientes`, `Todos opcionais`, `Calorias`, `Proteínas`, `Carboidratos`, `Gorduras`, `Fibras`, `Não informado`, `Outro nutriente (sódio, açúcar…)`, `Campos vazios não contam como zero e ficam fora dos totais do dia.`, `Depois de adicionar`, `Salvar como refeição reutilizável`, `Cancelar`, `Adicionar refeição`.

## Divergências / Em aberto

- **Chip de refeição salva no `.dc.html`.** O toque só marca o chip, e não preenche os campos. Vale o §6.6: copiar nome e nutrientes.
- **Validação.** O design não define nada. Nome é obrigatório? Horário válido? Valor não numérico ou negativo (o `CHECK` do schema exige `amount >= 0`)? Separador decimal (vírgula ou ponto)? Quantos nutrientes extras? Mensagens de erro?
- **Refeição sem nenhum nutriente.** Pode ser gravada só com nome e horário?
- **Valores iniciais.** O `.dc.html` abre com `Jantar`, `20:00` e valores preenchidos (exemplo). Na criação, nome e horário começam vazios ou com sugestão (horário atual)? Data da refeição quando o dia mostrado não é hoje.
- **Salvar como reutilizável.** Vem marcado no `.dc.html`. Esse padrão vale? Se a opção estiver ligada e já existir refeição salva com o mesmo nome, sobrescreve, duplica ou avisa?
- **Modo edição.** O §4 diz "criar/editar", mas o `.dc.html` só desenha a criação. Título, texto do botão e a ação de excluir a refeição não estão desenhados.
- **Prévia na edição.** Deve descontar o valor antigo da refeição editada para não contar em dobro.
- **Outro nutriente.** A lista de escolha (sódio, açúcar) não está desenhada. O `.dc.html` acrescenta direto `Sódio`. Como o usuário escolhe qual, e como remove o campo extra?
- **Retorno.** Depois de `Adicionar refeição`, para onde volta quando o sheet veio do (+)? O `.dc.html` sempre volta para Alimentação ([navegacao.md](navegacao.md)).
- **Teclado e rolagem.** O sheet é alto. Comportamento com o teclado aberto (rodapé fixo, rolagem) não está definido.
