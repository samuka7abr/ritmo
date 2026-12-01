# Sheet Nova refeição

Cria ou edita uma refeição, com todos os nutrientes opcionais.

Fonte: [DESIGN.md §5.11, §6.6](../ritmo-design-handoff/DESIGN.md) · [screens/MealSheet.dc.html](../ritmo-design-handoff/screens/MealSheet.dc.html) · [decisoes.md](../decisoes.md) (D4, D5)

## Referência visual

[MealSheet.dc.html](../ritmo-design-handoff/screens/MealSheet.dc.html). Sheet alto: o painel começa 64 px abaixo do topo e deixa a tela de baixo coberta pelo scrim. Abre sobre [Alimentação](alimentacao.md) ou, pelo Registro rápido, sobre a aba de origem do (+) ([sheet-novo-habito.md](sheet-novo-habito.md)).

## Como abre

`Nav.open-meal-sheet(id)` (já existe em [navegacao.md](navegacao.md)): `0` abre a criação, qualquer outro id abre a edição dessa refeição (Alimentação, toque no cartão de refeição). Não foi preciso mudar `Nav` nem `Navigator`: a rota `Sheet::Meal(Option<MealId>)` já carrega o id. Id que não existe (refeição excluída) abre como uma nova.

## Estrutura (de cima para baixo)

1. **Cabeçalho.** Alça de 40×5, título `Nova refeição` (Space Grotesk 22) e ✕ de 44 (`Fechar`). Na edição o título é `Editar refeição`.
2. **Refeições salvas.** Rótulo `Usar refeição salva` e chips com rolagem horizontal (38 de altura, ícone de marcador de página, nome). No exemplo: `Café padrão`, `Pós-treino`, `Marmita frango`, `Sopa de legumes`. O chip escolhido ganha borda accent (mais grossa) e fundo `accent-soft`. Sem nenhuma refeição salva, a seção não aparece.
3. **Nome e Horário.** `Nome` (2/3 da largura) e `Horário` (1/3), campos de 48 de altura.
4. **Nutrientes.** Título `Nutrientes` e à direita `Todos opcionais`. Grade de duas colunas, com um quadrado da cor do nutriente no rótulo:
   - `Calorias` (ocupa as duas colunas, destaque, unidade `kcal`, ou `kJ` com `unit.energy` em kJ).
   - `Proteínas`, `Carboidratos`, `Gorduras`, `Fibras` (unidade `g`).
   - Cada campo tem placeholder `Não informado` (17/700 quando preenchido) e teclado decimal.
   - Os extras (`Sódio` em `mg`, `Açúcar` em `g`) entram numa linha própria, do primeiro para o segundo, cada um com ✕ de 44 (`Remover Sódio`).
5. **`Outro nutriente (sódio, açúcar…)`** (accent, com `+`). Acrescenta o próximo extra ainda não adicionado (sódio, depois açúcar). O link some quando não há mais extras. O schema prevê `sodium` e `sugar` como nutrientes não embutidos.
6. **Aviso** com ícone de informação: `Campos vazios não contam como zero e ficam fora dos totais do dia.`
7. **Prévia do total.** Card com `Depois de adicionar` e `2.090 / 2.400 kcal`, e barra de 8 px com duas camadas: o total atual (sólido) e o total com esta refeição (a 45% de opacidade, token `meal-preview-opacity`).
8. **Checkbox** de 24: `Salvar como refeição reutilizável` (desmarcado ao abrir).
9. **`Excluir refeição`** (só na edição): botão de texto destrutivo no fim do conteúdo.
10. **Rodapé fixo:** `Cancelar` (secundário) e `Adicionar refeição` (primário, mais largo; `Salvar` na edição), ambos de 52 de altura. O conteúdo (itens 2 a 9) rola; cabeçalho e rodapé ficam parados.

## Interações

| Toque | Resultado |
|---|---|
| Chip de refeição salva | copia nome e nutrientes da refeição salva para os campos, editáveis ([alimentacao.md](../dominio/alimentacao.md)); marca o chip. Nutriente ausente na salva fica vazio. A hora não muda |
| Campo de nutriente | digita um valor (vírgula ou ponto). Apagar o campo volta a `Não informado` |
| `Outro nutriente` | acrescenta um campo de nutriente extra |
| ✕ de um extra | remove o campo e esvazia o valor |
| Checkbox `Salvar como refeição reutilizável` | liga ou desliga |
| `Adicionar refeição` / `Salvar` | valida, grava e fecha o sheet. Desabilitado enquanto houver erro |
| `Excluir refeição` | exclui a refeição e fecha, sem confirmação extra |
| `Cancelar`, ✕, voltar do Android, Escape | fecha sem gravar |

Ao gravar:

- `meal` recebe nome, horário, data (hoje na criação; a própria data na edição) e `habit_id` do hábito de alimentação (decisão D4, ver [../decisoes.md](../decisoes.md)). Sem esse hábito, gravar abre a criação dele (mesma regra do Registro rápido).
- Cada campo preenchido vira uma linha em `meal_nutrient`. Campo vazio não gera linha. Zero digitado é valor válido e gera linha com `amount = 0`.
- Na edição, campo esvaziado apaga a linha (`diff_amounts`); nunca vira `amount = 0`.
- Com a opção de reutilizável ligada, grava também `saved_meal` e `saved_meal_nutrient`, só com os nutrientes informados.
- A [Alimentação](alimentacao.md) e o [Dashboard](dashboard.md) atualizam na hora (anel de kcal, barras de macros, hábito Alimentação): o `Navigator` relê a tela de baixo ao fechar o sheet.

## Dados exibidos e origem

| Item | Origem |
|---|---|
| Chips de refeição salva | `saved_meal` |
| Campos de nutriente e unidades | `nutrient_def` (`label`, `unit`, `sort_order`); calorias seguem `unit.energy` |
| Prévia | total de kcal do dia mais o valor digitado, contra a meta de kcal de `nutrition_goal` (decisão D5); na edição, sem o kcal antigo da refeição editada |
| Cor dos nutrientes | proteínas = estudos, carboidratos = alimentação, gorduras = treino, fibras = accent. Calorias usa a cor do texto e sódio usa a cor de sono, no `.dc.html`. Açúcar: `text-muted` |

A prévia só soma calorias. Se `Calorias` está vazio, a prévia mostra o total atual do dia sem acréscimo (regra: vazio não conta). Sem meta de kcal, mostra só o total (`2.090 kcal`) e a barra some. Dia sem nenhuma kcal informada: a prévia mostra `0 / 2.400 kcal`, enquanto a tela Alimentação mostra `—` ([PROVISÓRIO](../pendencias.md#nova-refeicao-previa-sem-kcal)).

## Estados

- **Criação.** Nome vazio, horário atual, campos de nutriente vazios com placeholder `Não informado`.
- **Edição.** Campos com os valores da refeição; título `Editar refeição`, botão `Salvar`, `Excluir refeição`.
- **Refeição salva escolhida.** Campos preenchidos, editáveis; chip com borda accent.
- **Erro de validação.** Mensagem curta em `missed` sob o campo (`Informe o nome`, `Horário inválido`, `Valor inválido`), borda do campo em `missed`, botão primário desabilitado.
- **Erro ao gravar.** Mensagem de armazenamento acima do rodapé; o sheet continua aberto.
- **Carregando.** Não há. Dados locais.

## Textos exatos

`Nova refeição`, `Usar refeição salva`, `Nome`, `Horário`, `Nutrientes`, `Todos opcionais`, `Calorias`, `Proteínas`, `Carboidratos`, `Gorduras`, `Fibras`, `Não informado`, `Outro nutriente (sódio, açúcar…)`, `Campos vazios não contam como zero e ficam fora dos totais do dia.`, `Depois de adicionar`, `Salvar como refeição reutilizável`, `Cancelar`, `Adicionar refeição`.

Sem texto no design ([PROVISÓRIO](../pendencias.md#nova-refeicao-textos)): `Editar refeição`, `Salvar`, `Excluir refeição`, `Informe o nome`, `Horário inválido`, `Valor inválido`, `Remover <nutriente>` (rótulo de acessibilidade do ✕), `HH:MM` (placeholder do horário).

## Divergências / Em aberto

Decisões **[PROVISÓRIO](../pendencias.md#area-alimentacao)**, implementadas e marcadas no código. Valem até o usuário decidir; ao decidir, remova a marca.

- **[S1 — Validação.](../pendencias.md#nova-refeicao-validacao)** Nome obrigatório (sem espaços nas pontas). Horário `HH:MM` de 00:00 a 23:59 (`H:MM` também vale). Nutriente aceita vírgula ou ponto como decimal e deve ser maior ou igual a zero (negativo, letras e dois separadores são erro). Erro vira a mensagem curta sob o campo; o do nome só aparece depois de o usuário mexer no campo (a criação abre sem erro) e o botão primário fica desabilitado enquanto houver erro. Regra no domínio (`validate_meal_form`).
- **[S2 — Refeição sem nenhum nutriente.](../pendencias.md#nova-refeicao-validacao)** Pode ser gravada só com nome e horário.
- **[S3 — Valores iniciais.](../pendencias.md#nova-refeicao-valores-iniciais)** Nome vazio, horário atual do relógio do app, data de hoje (o sheet não conhece o dia mostrado da Alimentação, que só existe para hoje).
- **[S4 — Salvar como reutilizável.](../pendencias.md#nova-refeicao-salvar-reutilizavel)** Desmarcado ao abrir (o `.dc.html` abre marcado). Com o nome de uma refeição salva que já existe, cria outra; não sobrescreve nem avisa. A refeição é gravada antes da salva.
- **[S5 — Modo edição.](../pendencias.md#nova-refeicao-edicao)** Título `Editar refeição`, botão `Salvar`, `Excluir refeição` (sem confirmação extra). A prévia desconta o kcal antigo da refeição editada. Campo esvaziado apaga a linha. A data e a origem (`saved_meal_id`) não mudam. A opção de reutilizável continua disponível.
- **[S6 — Outro nutriente.](../pendencias.md#nova-refeicao-outro-nutriente)** Acrescenta o próximo extra do catálogo ainda não adicionado (sódio, depois açúcar). Cada extra tem ✕ de 44; remover esvazia o valor. O link some sem extras. Extra com valor na refeição editada ou na salva já aparece. Cor do açúcar: `text-muted` (o `.dc.html` só colore o sódio).
- **[S7 — Retorno.](../pendencias.md#sheet-destino-pilha)** Depois de gravar ou excluir, o sheet fecha e volta para quem abriu (Alimentação ou a aba do (+)).
- **[S8 — Teclado e rolagem.](../pendencias.md#nova-refeicao-teclado)** O conteúdo rola (`Flickable`) e o rodapé fica fixo. O comportamento exato com o teclado do Android ainda precisa de teste em aparelho.
- **[S9 — Chip de refeição salva.](../pendencias.md#nova-refeicao-chip-salva)** Toque copia nome e nutrientes (ausente fica vazio), marca o chip e grava `saved_meal_id` na refeição criada. Tocar de novo copia de novo. Vale o §6.6, não o `.dc.html` (que só marca o chip).
- **[S10 — Prévia.](../pendencias.md#nova-refeicao-previa)** Só calorias. `Calorias` vazio ou inválido: total atual sem acréscimo. Sem meta de kcal: só o total e a barra some. A barra para em cheio acima da meta.
- **[kJ.](../pendencias.md#nova-refeicao-kj)** Com `unit.energy` em kJ o campo de calorias, a prévia e o rótulo usam kJ; o valor digitado é convertido (`kJ / 4,184`) antes de gravar, sem arredondar. Ao editar, o kcal gravado aparece em kJ com até 2 casas, então gravar sem mexer pode mudar o kcal em até 0,002.
- Se a gravação encontra o hábito de alimentação ausente (D4), o sheet fecha e abre a criação do hábito de alimentação.

Divergências do `.dc.html` (visuais, por tokens e decisões de design system):

- O `.dc.html` abre com `Jantar`, `20:00` e valores de exemplo, com o checkbox marcado e `Sódio` já adicionado. A implementação abre vazia (S3, S4, S6).
- Medidas fora da escala viram o token mais próximo: gaps de 6/10 viram 8/12, padding de 10/14 vira 10/16, o raio do checkbox (7) vira 9 (`radius-subtask`), o ✕ é o `IconButton` de 44 (raio 14, não círculo), o rótulo dos campos é 12/600 (`type-caption` em semibold) e o placeholder `Não informado` é 14/400 (o design não diz o tamanho). O chip de 38 é `chip-height` (36) + 2.
- O campo `Nome` tem borda de foco (accent, 2 px) só quando focado, não sempre; o `.dc.html` o mostra focado.
- O painel mede `altura da janela − 64`, no lugar dos 936 fixos do quadro de 1000.
- Na edição, o título, o botão e `Excluir refeição` não estão desenhados.
