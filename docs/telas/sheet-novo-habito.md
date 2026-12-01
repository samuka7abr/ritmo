# Sheet Novo hábito

Ponto único de criação: escolher o tipo do hábito ou registrar uma refeição ou água sem criar hábito.

Fonte: [DESIGN.md §5.7](../ritmo-design-handoff/DESIGN.md) · [screens/CreateSheet.dc.html](../ritmo-design-handoff/screens/CreateSheet.dc.html) · [decisoes.md](../decisoes.md) (D4)

## Referência visual

[CreateSheet.dc.html](../ritmo-design-handoff/screens/CreateSheet.dc.html). O desenho mostra a tela de baixo (aqui, um esqueleto do Dashboard) coberta pelo scrim e o sheet colado embaixo. O sheet abre sobre qualquer uma das quatro abas.

## Estrutura (de cima para baixo)

1. **Scrim** sobre a tela atual (`#121613` a 45% no claro, `#000` a 62% no escuro).
2. **Painel** com raio 28 no topo, fundo `sheet`, padding 10/20/28, alça de 40×5 centralizada.
3. **Cabeçalho.** Título `Novo hábito` (Space Grotesk 24), subtítulo `Escolha o tipo. Você ajusta tudo no próximo passo.` e botão ✕ de 44 (círculo surface-2, `Fechar`).
4. **Grade 2×4** de cartões de tipo (mínimo 96 de altura, raio 18). Cada um tem ícone em quadrado de 36 (cor da categoria com alpha), nome 14/600 e descrição de uma linha 12 muted:

   | Cartão | Descrição |
   |---|---|
   | `Genérico` | `Checkbox, contador ou duração` |
   | `Treino` | `Exercícios como subtarefas` |
   | `Alimentação` | `Refeições, calorias e macros` |
   | `Hidratação` | `Meta diária de água` |
   | `Leitura` | `Páginas ou minutos por dia` |
   | `Estudos` | `Sessões com duração` |
   | `Sono` | `Horas dormidas e horário` |
   | `Usar template` | `Rotinas salvas por você` |

5. **Registro rápido.** Rótulo em caixa alta (`REGISTRO RÁPIDO`) e dois botões lado a lado de 48 de altura: `Refeição` (ícone de alimentação) e `Água` (ícone de gota).

## Interações

| Toque | Resultado |
|---|---|
| Cartão de tipo (qualquer um, menos `Usar template`) | [Formulário de hábito](formulario-de-habito.md), pré-preenchido com o tipo |
| `Usar template` | [Hábitos](habitos.md), seção Templates |
| `Refeição` | [Sheet Nova refeição](sheet-nova-refeicao.md), se já existe o hábito de Alimentação. Sem ele, [Formulário de hábito](formulario-de-habito.md) de criação, pré-preenchido com o tipo Alimentação (decisão D4, ver [../decisoes.md](../decisoes.md)) |
| `Água` | tela [Hidratação](hidratacao.md), se já existe o hábito de Hidratação. Sem ele, Formulário de criação pré-preenchido com o tipo Hidratação e meta de 3.000 ml (decisão D4) |
| ✕ ou voltar do Android | fecha o sheet e volta à aba de origem |

O sheet entra de baixo em 280 ms (`cubic-bezier(.2,.8,.2,1)`), com fade no scrim ([DESIGN.md §2.4](../ritmo-design-handoff/DESIGN.md)). Ao tocar numa ação que leva a outra tela, o sheet fecha.

## Dados exibidos e origem

Conteúdo estático: os oito tipos e dois atalhos. O único dado do banco é a existência dos hábitos de Alimentação e de Hidratação (não excluídos), que decide o destino de `Refeição` e `Água`. Existe no máximo um hábito de cada um desses tipos (decisão D4).

Os sete tipos correspondem aos valores de `habit.kind` e `habit.category` do schema (`generic`, `workout`, `food`, `water`, `reading`, `study`, `sleep`).

## Estados

- **Aberto.** Único estado. Sem variação de conteúdo.
- **Carregando e vazio.** Não se aplicam.
- **Erro de validação.** Não se aplica.

## Textos exatos

Todos os da estrutura: `Novo hábito`, `Escolha o tipo. Você ajusta tudo no próximo passo.`, os oito nomes e descrições, `Registro rápido`, `Refeição`, `Água`, `Fechar`.

## Implementação

- Tela: `ui/screens/sheet-novo-habito.slint` (herda `BottomSheet`; a altura do painel segue o conteúdo, com 28 de respiro embaixo como no design) e `crates/ritmo-ui/src/screens/sheet_novo_habito.rs`.
- Cartões de tipo comuns (`Genérico`, `Treino`, `Leitura`, `Estudos`, `Sono`) chamam `Nav.open-form-create(<tipo>)`. `Alimentação`, `Hidratação`, `Refeição` e `Água` chamam o Rust, que pergunta a `habit_form::new_habit_target` (caso de uso testado com o store em memória, decisão D4) e navega.
- Textos e medidas de `CreateSheet.dc.html`: título em Space Grotesk 24 (`type-stat`), cartão com ícone em quadrado de 36 (`Theme.icon-box-m`, raio 12 em vez de 11), descrições que quebram em duas linhas quando não cabem (como no design).

## Divergências / Em aberto

Os pontos abaixo seguem o plano da onda 2. Todos estão **[PROVISÓRIO](../pendencias.md#area-formulario)S** até o usuário confirmar.

- **Destino ao fechar.** O `.dc.html` volta ao Dashboard. **[PROVISÓRIO](../pendencias.md#sheet-destino-pilha) (P-S3):** segue a pilha ([navegacao.md](navegacao.md)): ✕, scrim e voltar do Android fecham o sheet e voltam à aba de onde veio o (+). Ação que leva a outra tela fecha o sheet e a tela entra na pilha sobre essa aba, então voltar cai nela.
- **Cartões `Alimentação` e `Hidratação` com o hábito já criado.** Só pode existir um hábito de cada tipo (decisão D4). **[PROVISÓRIO](../pendencias.md#registro-rapido-cartao-existente) (P-S1):** o cartão leva ao mesmo destino do Registro rápido: `Alimentação` abre o sheet Nova refeição e `Hidratação` abre a tela Hidratação. Hábito pausado ou arquivado conta como existente (só excluir libera o tipo). Sem o hábito, abre o formulário de criação pré-preenchido (hidratação com 3.000 ml).
- **Retorno do Registro rápido.** **[PROVISÓRIO](../pendencias.md#sheet-destino-pilha) (P-S3):** depois de salvar uma refeição ou fechar Hidratação, o usuário volta para a aba de origem (a pilha decide, [navegacao.md](navegacao.md)).
- **Toque no scrim.** **[PROVISÓRIO](../pendencias.md#scrim-fecha) (P-S2):** fecha o sheet.
- **Descrição de `Usar template`.** **[PROVISÓRIO](../pendencias.md#sheet-usar-template) (P-S4):** o texto do design (`Rotinas salvas por você`) fica como está e o toque abre a aba Hábitos. Rolar até a seção Templates fica por conta da tela Hábitos; a lista de templates embutidos também (não é desta tela).
