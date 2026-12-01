# Hábitos (gerenciamento)

Lista e gerencia todos os hábitos (ativos, pausados, arquivados) e os templates.

Fonte: [DESIGN.md §5.3, §6.8](../ritmo-design-handoff/DESIGN.md) · [screens/Habits.dc.html](../ritmo-design-handoff/screens/Habits.dc.html)

## Referência visual

[Habits.dc.html](../ritmo-design-handoff/screens/Habits.dc.html). A prop `tab` (`ativos`, `pausados`, `arquivados`) escolhe a aba inicial. Aba `Hábitos` ativa na barra ([navegacao.md](navegacao.md)).

## Estrutura (de cima para baixo)

1. **Cabeçalho.** Título `Hábitos`, subtítulo com contagens (`10 ativos · 2 pausados · 3 arquivados`) e botão ⚙.
2. **Busca.** Campo de 48 de altura, raio 14, ícone de lupa, placeholder `Buscar por nome ou categoria`. Rótulo de acessibilidade `Buscar hábitos`.
3. **Segmentado `Ativos n | Pausados n | Arquivados n`.** O número vem em text-muted ao lado do rótulo.
4. **Chips de categoria** com rolagem horizontal: `Todos`, `Genérico`, `Treino`, `Alimentação`, `Hidratação`, `Leitura`, `Estudos`, `Sono`. Cada um tem um ponto na cor da categoria. Selecionado: fundo `text`, texto `bg`.
5. **Linha de contagem e filtro Tipo.** À esquerda `N hábitos` (ou `1 hábito`), com ` em <Categoria>` quando há categoria filtrada. À direita o botão `Tipo: todos`, com ícone de filtro.
6. **Lista de itens.**
7. **Seção Templates.**

### Item da lista

Card de raio 18. Da esquerda para a direita:

- Ícone da categoria em quadrado de 42.
- Nome 15/600.
- Recorrência (12 muted), ex.: `Semanal · Seg · 18:30`, `Diário · registro às 06:30`, `Seg a Sex · 08:00`.
- Selo do mecanismo, ex.: `Subtarefas · 5`, `Duração · 45 min`, `Checkbox`, `Quantidade · 2.400 kcal`, `Contador · 3 L`.
- Mini-barras dos últimos 14 dias (4 px de largura, até 14 de altura): cheia na cor da categoria quando concluído, meio tom quando parcial, cor `line` quando nada.
- À direita, a taxa de 30 dias (Space Grotesk 17) com a legenda `30 dias` embaixo.
- ⋮ no fim (`Mais ações para <nome>`).

Variações por aba:

| Aba | Recorrência | Direita | Botão | Outros |
|---|---|---|---|---|
| Ativos | recorrência normal | taxa de 30 dias e `30 dias` | só ⋮ | |
| Pausados | `Pausado desde 12 nov` | `—` e o nome da categoria | `Retomar` | |
| Arquivados | `Arquivado em 14 set` | `—` e o nome da categoria | `Restaurar` | card com 80% de opacidade |

### Templates

- Título `Templates` (17/600) e à direita `Reutilize rotinas prontas`.
- Cards horizontais de 168 de largura: até três ícones de categoria (26 px), nome, subtítulo (`3 treinos · 18 exercícios`, `Água, meditação e leitura`, `Sono 8h + sem telas`).
- Último card tracejado de 120 de largura: `Novo template`, com ícone `+`.

## Interações

| Toque | Resultado |
|---|---|
| Área do item (ícone, nome, taxa) | [Detalhe do hábito](detalhe-do-habito.md) |
| ⋮ | Sheet Ações do hábito ([estados-especiais.md](estados-especiais.md)) |
| `Retomar` | hábito pausado volta a ativo, na hora, sem confirmação desenhada. Fecha o período pausado em `hoje − 1` e abre um período ativo a partir de hoje (decisão D1, ver [../decisoes.md](../decisoes.md)) |
| `Restaurar` | hábito arquivado volta a ativo, na hora, sem confirmação desenhada. Mesmo efeito de períodos (decisão D1) |
| Aba do segmentado | troca a lista. O filtro de categoria volta para `Todos`. |
| Chip de categoria | filtra a lista da aba atual. A contagem da linha reflete o filtro. |
| `Tipo: todos` | abre o filtro de tipo (não desenhado) |
| Card de template ou `Novo template` | Formulário no `.dc.html` (ver Em aberto) |
| ⚙ | [Configurações](configuracoes.md) |

Destino vindo do sheet (+): "Usar template" abre esta aba na seção Templates ([sheet-novo-habito.md](sheet-novo-habito.md)).

## Dados exibidos e origem

| Item | Origem |
|---|---|
| Lista e abas | `habit.status` (`active`, `paused`, `archived`), ordem por `sort_order`. Ver [ciclo-de-vida.md](../dominio/ciclo-de-vida.md). |
| "Pausado desde", "Arquivado em" | `habit.status_changed_at` |
| Recorrência | `frequency`, `weekdays_mask`, `month_days`, `time_of_day` ([programacao.md](../dominio/programacao.md)) |
| Selo do mecanismo | `tracking`, `unit`, `goal_ideal`, número de subtarefas. Alimentação: a meta de kcal vem de `nutrition_goal`, não de `goal_ideal` (decisão D5) |
| Mini-barras de 14 dias, taxa de 30 dias | estado do hábito por dia ([estado-do-habito.md](../dominio/estado-do-habito.md)) |
| Templates | tabela `template` ([../dados/banco.md](../dados/banco.md)) |

Efeitos de pausar, arquivar, restaurar e retomar estão em [ciclo-de-vida.md](../dominio/ciclo-de-vida.md): pausado não é programado e não quebra sequência. Arquivado sai do cálculo dali em diante e continua nas análises passadas.

## Estados

- **Lista vazia numa aba.** Texto curto centralizado em text-muted, ex.: `Nenhum hábito pausado`. Ver [estados-especiais.md](estados-especiais.md).
- **Busca ou filtro sem resultado.** Não desenhado.
- **Carregando.** Não há. Dados locais.
- **Erro de validação.** Não se aplica.

## Textos exatos

`Hábitos`, `Buscar por nome ou categoria`, `Ativos`, `Pausados`, `Arquivados`, `Todos`, `Tipo: todos`, `Retomar`, `Restaurar`, `Pausado desde <data>`, `Arquivado em <data>`, `Templates`, `Reutilize rotinas prontas`, `Novo template`, `30 dias`.

## Divergências / Em aberto

- **Subtítulo do cabeçalho.** `10 ativos · 2 pausados · 3 arquivados` não está no §5.3. Está no `.dc.html`. Manter.
- **Filtro "Tipo".** O botão aparece sem opções e sem handler. "Tipo" é o mecanismo de acompanhamento (Checkbox, Subtarefas, Contador, Duração, Quantidade) ou o tipo de hábito? As categorias já têm chips.
- **Busca.** Procura só na aba atual ou em todas? Sem handler no `.dc.html`. Resultado vazio não desenhado.
- **Templates.** O `.dc.html` leva tanto o card quanto `Novo template` ao Formulário. O §6.8 diz que "Usar" cria hábitos a partir do template. Para um template de vários hábitos (Push · Pull · Legs), cria todos de uma vez ou um formulário por hábito? E como se cria um template novo a partir desta tela? Ver também "Salvar template" em [formulario-de-habito.md](formulario-de-habito.md).
- **Rolagem até Templates.** O §4 diz que "Usar template" leva a Hábitos (seção Templates). Rola até a seção, destaca, ou só abre a aba?
- **Templates de exemplo.** Os templates desta tela (Push · Pull · Legs, Rotina matinal, Higiene do sono) diferem dos do estado vazio (Rotina matinal, Treino ABC, Beber 3 L de água). Quais são os embutidos?
- **Área do ⋮.** O `.dc.html` desenha 36×44. Estender a área tocável para 44×44.
- **Retomar e Restaurar.** Há confirmação ou snackbar? Não desenhado.
- **Taxa de pausados e arquivados.** O `.dc.html` mostra `—` e o nome da categoria. O §5.3 só cita a taxa de 30 dias. Seguir o `.dc.html`.
- **Mini-barras de pausados e arquivados.** O `.dc.html` desenha barras de exemplo nos primeiros dias e vazias depois. O que mostrar de fato não está definido.
- **Reordenar.** A lista usa `sort_order`, mas não há reordenação desenhada.
