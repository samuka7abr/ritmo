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
| `Tipo: todos` | abre um sheet simples com `Todos`, `Checkbox`, `Subtarefas`, `Contador`, `Duração` e `Quantidade`; escolher filtra a lista da aba e o rótulo vira `Tipo: <mecanismo>` ([PROVISÓRIO](../pendencias.md#habitos-filtro-tipo), P5) |
| Campo de busca | filtra a aba atual por nome ou nome da categoria, a cada letra ([PROVISÓRIO](../pendencias.md#habitos-busca), P6) |
| Card de template | cria os hábitos do template direto, sem Formulário ([PROVISÓRIO](../pendencias.md#template-card-cria-direto), P9) |
| `Novo template` | [Formulário](formulario-de-habito.md) de criação ([PROVISÓRIO](../pendencias.md#template-card-cria-direto), P9) |
| ⚙ | [Configurações](configuracoes.md) |

Destino vindo do sheet (+): "Usar template" abre esta aba na seção Templates ([sheet-novo-habito.md](sheet-novo-habito.md)).

## Dados exibidos e origem

| Item | Origem |
|---|---|
| Lista e abas | `habit.status` (`active`, `paused`, `archived`), ordem por `sort_order`. Ver [ciclo-de-vida.md](../dominio/ciclo-de-vida.md). |
| "Pausado desde", "Arquivado em" | início do período aberto em `habit_status_period` (o mesmo dia de `habit.status_changed_at`) |
| Recorrência | `frequency`, `weekdays_mask`, `month_days`, `time_of_day` ([programacao.md](../dominio/programacao.md)) |
| Selo do mecanismo | `tracking`, `unit`, `goal_ideal`, número de subtarefas. Alimentação: a meta de kcal vem de `nutrition_goal`, não de `goal_ideal` (decisão D5) |
| Mini-barras de 14 dias, taxa de 30 dias | estado do hábito por dia ([estado-do-habito.md](../dominio/estado-do-habito.md)). Caso de uso `habits_overview`; a taxa é `completion_rate` do domínio |
| Templates | tabela `template` ([../dados/banco.md](../dados/banco.md)) |

Efeitos de pausar, arquivar, restaurar e retomar estão em [ciclo-de-vida.md](../dominio/ciclo-de-vida.md): pausado não é programado e não quebra sequência. Arquivado sai do cálculo dali em diante e continua nas análises passadas.

## Estados

- **Lista vazia numa aba.** Texto curto centralizado em text-muted, ex.: `Nenhum hábito pausado`. Ver [estados-especiais.md](estados-especiais.md). Aba Ativos vazia: `Nenhum hábito ativo`.
- **Busca ou filtro sem resultado.** `Nenhum hábito encontrado`, no mesmo padrão ([PROVISÓRIO](../pendencias.md#habitos-busca), P6).
- **Erro ao ler os hábitos.** Lista vazia com `Não foi possível carregar os hábitos.` O erro vai para o log.
- **Carregando.** Não há. Dados locais.
- **Erro de validação.** Não se aplica.

## Textos exatos

`Hábitos`, `Buscar por nome ou categoria`, `Ativos`, `Pausados`, `Arquivados`, `Todos`, `Tipo: todos`, `Retomar`, `Restaurar`, `Pausado desde <data>`, `Arquivado em <data>`, `Templates`, `Reutilize rotinas prontas`, `Novo template`, `30 dias`. Acrescentados na sessão C: `Nenhum hábito ativo`, `Nenhum hábito encontrado`, `Tipo de hábito` (título do sheet do filtro), `Tipo: <mecanismo>`.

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

Decisões provisórias da sessão C (valem até o usuário decidir; ao decidir, remova a marca e o item):

- **[PROVISÓRIO](../pendencias.md#habitos-filtro-tipo): P5, filtro Tipo.** "Tipo" é o mecanismo: `Todos`, `Checkbox`, `Subtarefas`, `Contador`, `Duração`, `Quantidade`. O botão abre um sheet de escolha simples, local à tela: ele cobre só a área acima da barra inferior e o voltar do Android não o fecha (só o scrim ou uma escolha). Hidratação conta como Contador e alimentação como Quantidade, como no selo.
- **[PROVISÓRIO](../pendencias.md#habitos-busca): P6, busca.** Filtra só a aba atual, por nome ou nome da categoria, sem diferenciar maiúsculas nem acentos. Sem resultado: `Nenhum hábito encontrado`. Aba sem hábitos: `Nenhum hábito ativo`, `Nenhum hábito pausado` ou `Nenhum hábito arquivado`. Trocar de aba mantém a busca e o tipo e zera só a categoria. Os filtros ficam enquanto o app está aberto.
- **[PROVISÓRIO](../pendencias.md#habitos-mini-barras): P7, mini-barras.** Os estados reais dos últimos 14 dias, hoje à direita, inclusive em pausados e arquivados. Concluído = barra cheia na cor da categoria (14); parcial = meia altura e meio tom; pendente, não cumprido, pulado e não programado = barra baixa em `line`. Forma (altura) + cor.
- **[PROVISÓRIO](../pendencias.md#habito-taxa-30-dias): taxa de 30 dias (P11).** Concluídos ÷ programados não pulados nos últimos 30 dias, contando hoje. Hoje só entra se já estiver concluído. Parcial (mínima atingida) conta como programado, não como concluído. Sem nenhum dia contável: `—`. Pausados e arquivados mostram `—` e o nome da categoria (`.dc.html`).
- **[PROVISÓRIO](../pendencias.md#status-sem-confirmacao): P8, Retomar e Restaurar.** Na hora, sem confirmação nem snackbar; a lista recarrega.
- **[PROVISÓRIO](../pendencias.md#template-card-cria-direto): P9, templates.** Tocar num card chama `use_template`: cria um hábito por hábito do snapshot, sem Formulário, e a tela vai à aba Ativos, sem filtros. Se não der (por exemplo, o template tem hidratação e ela já existe), abre o Formulário a partir do template (`open-form-template`). `Novo template` abre o Formulário de criação (`open-form-create("generic")`). A foundation não traz templates embutidos: só aparecem os salvos pelo usuário (e o card `Novo template`). Sem rolagem até a seção.
- **[PROVISÓRIO](../pendencias.md#habitos-textos-derivados): textos derivados.** Recorrência: `Diário`, `Semanal · Seg`, `Seg a Sex`, `Seg, Qua, Sex`, `Sáb e Dom`, `Mensal · dias 1, 15`, mais ` · HH:MM` quando há horário (o `.dc.html` mostra variantes por mecanismo, como `registro às 06:30` e `4 refeições`; não adotadas). Selo: `Checkbox`, `Subtarefas · N`, `Contador · 3 L` (água em ml ou L, sem oz), `Quantidade · 2.400 kcal`, `<Mecanismo> · <meta> <unidade>` e `mín. <meta>` quando só há a mínima. Subtítulo e linha de contagem com singular e zero (`1 ativo`, `0 hábitos`). Card de template: a descrição, ou `N hábitos · M subtarefas`.
- **[PROVISÓRIO](../pendencias.md#habitos-medidas): medidas.** Ícone do item em 40 (`category-icon`; o `.dc.html` usa 42), ⋮ em 44×44, `Retomar`/`Restaurar` em 44 de altura (o `.dc.html` usa 36), chip `Todos` sem o ponto, campo de busca com lupa como componente local (o `TextField` compartilhado não tem ícone). A taxa fica ao lado do nome e da recorrência, e o selo e as barras ocupam a linha de baixo inteira. Nos pausados e arquivados falta largura (taxa, `Retomar`/`Restaurar` e ⋮ dividem o lado direito): o texto é cortado com reticências, e o `.dc.html` quebra em mais linhas. Tokens novos em `theme.slint` (`spark-height`, `template-card-width`, `template-new-width`, `template-icon`, `opacity-archived`, `opacity-spark-partial`).
