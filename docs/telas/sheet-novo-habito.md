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

## Divergências / Em aberto

- **Destino ao fechar.** O `.dc.html` volta ao Dashboard. Siga a pilha: volta à aba de onde veio o (+) ([navegacao.md](navegacao.md)).
- **Cartões `Alimentação` e `Hidratação` com o hábito já criado.** Só pode existir um hábito de cada tipo (decisão D4). Tocar no cartão nesse caso abre o hábito existente, fica desabilitado ou avisa? Não definido.
- **Retorno do Registro rápido.** Depois de salvar uma refeição ou fechar Hidratação, o usuário volta para a aba de origem ou fica em Alimentação e Hidratação? Ver [navegacao.md](navegacao.md).
- **Toque no scrim.** Fecha o sheet? Não definido.
- **Descrição de `Usar template`.** `Rotinas salvas por você` sugere só templates do usuário. A tela Hábitos e o estado vazio mostram também templates prontos (Rotina matinal, Treino ABC). Quais templates embutidos existem?
