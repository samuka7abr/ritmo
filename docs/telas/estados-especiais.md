# Estados especiais

Estado vazio do primeiro uso, tela "Dia completo", sheet de ações do hábito, diálogo de exclusão e listas vazias.

Fonte: [DESIGN.md §5.13, §6.8](../ritmo-design-handoff/DESIGN.md) · [EmptyState](../ritmo-design-handoff/screens/EmptyState.dc.html) · [DayComplete](../ritmo-design-handoff/screens/DayComplete.dc.html) · [HabitMenu](../ritmo-design-handoff/screens/HabitMenu.dc.html) · [ConfirmDelete](../ritmo-design-handoff/screens/ConfirmDelete.dc.html) · [decisoes.md](../decisoes.md) (D2, D4, D7, D8, D12)

## Estado vazio (primeiro uso)

Boas-vindas no lugar do conteúdo do Dashboard enquanto não há hábitos. Referência: [EmptyState.dc.html](../ritmo-design-handoff/screens/EmptyState.dc.html).

### Estrutura (de cima para baixo)

1. **Cabeçalho.** Data por extenso (`Segunda, 30 de novembro`) e título `Boas-vindas` no lugar da saudação por período. Botão ⚙.
2. **Ilustração** de 148 px: três anéis concêntricos incompletos (treino, hidratação, accent), com um check no centro.
3. **Título** `Seu primeiro hábito começa aqui` (Space Grotesk 22) e texto `Crie um hábito, uma rotina de treino ou uma meta de água. O progresso aparece neste painel assim que você registrar algo.`
4. **Botão** `Criar primeiro hábito` (52 de altura, ícone `+`).
5. **Templates sugeridos.** Rótulo `OU COMECE COM UM TEMPLATE` e uma lista de três linhas, cada uma com ícone, nome, descrição e o link `Usar`:

   | Template | Descrição |
   |---|---|
   | `Rotina matinal` | `Água ao acordar, meditação e leitura` |
   | `Treino ABC` | `3 treinos com exercícios como subtarefas` |
   | `Beber 3 L de água` | `Lembretes a cada 2 horas` |

6. **Rodapé** `Sem conta e sem internet: tudo fica salvo neste aparelho.`
7. **Barra inferior** visível, com `Início` ativo ([navegacao.md](navegacao.md)).

### Interações

| Toque | Resultado |
|---|---|
| `Criar primeiro hábito` | [Sheet Novo hábito](sheet-novo-habito.md) (`Nav.open-create-sheet`) |
| `Usar` em um template | **[PROVISÓRIO](../pendencias.md#template-usar-formulario):** [Formulário de hábito](formulario-de-habito.md) em modo template (`Nav.open-form-template(id)`), como no `.dc.html` (ver Em aberto). A linha inteira é tocável |
| ⚙ | [Configurações](configuracoes.md) |
| (+) da barra | Sheet Novo hábito |

### Dados e estados

- Os templates sugeridos são templates embutidos (`template.builtin = 1`, [../dados/banco.md](../dados/banco.md)), lidos do banco por `usecases::day_complete::empty_state_templates`. Ícone e cor da linha são do primeiro hábito do template. **[PROVISÓRIO](../pendencias.md#templates-builtin-conteudo):** os três do design (`Rotina matinal`, `Treino ABC`, `Beber 3 L de água`) entram se existirem por nome, nessa ordem; se faltar algum, completa com os primeiros templates embutidos por `id`. Templates do usuário nunca entram. **Hoje o banco não traz templates embutidos** (banco.md, pendência 8): sem eles, a seção `OU COMECE COM UM TEMPLATE` inteira some.
- **[PROVISÓRIO](../pendencias.md#estado-vazio-criterio) — critério:** é "primeiro uso" quando não existe nenhum hábito não excluído (`usecases::day_complete::is_first_use`). Hábitos pausados e arquivados contam como existentes. Excluir o último hábito volta a mostrar o estado vazio. Quem liga a tela é o `DashboardState.empty`, do Dashboard.
- Sem carregando e sem erro. Se o banco não responder, a lista de templates fica vazia.

## Tela "Dia completo"

Celebra o dia fechado. Referência: [DayComplete.dc.html](../ritmo-design-handoff/screens/DayComplete.dc.html). Quando e quantas vezes aparece: [navegacao.md](navegacao.md) ("Dia completo uma vez por dia").

### Estrutura (de cima para baixo)

Tela cheia, sem barra inferior. O fundo usa o token `accent-soft` (decisão D12, ver [../decisoes.md](../decisoes.md)). **[PROVISÓRIO](../pendencias.md#dia-completo-cartoes):** os cartões usam o token `surface` (o `.dc.html` usa um tom esverdeado próprio, ver Em aberto). A data usa `accent` (o `accent-text` não tem uso definido). Os círculos dos dias usam o token `day-circle` (38) em vez dos 34 do `.dc.html`.

1. **✕** no canto superior direito (44, `Fechar`).
2. **Ilustração** de 200 px: três anéis completos (treino, hidratação, accent cheio com check) e um anel pontilhado externo. Rótulo `Todos os anéis completos`.
3. **Data** em caixa alta (`SEGUNDA, 30 DE NOVEMBRO`, accent), título `Dia completo` (Space Grotesk 34) e `Você concluiu os 8 hábitos de hoje.`
4. **Card de sequência.** Chama e `13 dias seguidos` à esquerda (`1 dia seguido` no singular), `Recorde: 34` à direita. Embaixo, sete círculos, um por dia, com a letra do dia. O de hoje é accent cheio com contorno. Cada círculo mostra o **estado real** do dia (forma + cor): check quando o dia cumpriu as metas, × em missed quando não cumpriu, tracejado quando nenhum hábito estava programado.
5. **Três tiles:** `Treino` (`5/5`), `Água` (`3,0 L`) e `Calorias` (`2.380`). Água na unidade escolhida em Configurações (`101,4 oz`); calorias em kJ levam a unidade (`9.958 kJ`). **[PROVISÓRIO](../pendencias.md#dia-completo-tiles-sem-dado):** tile sem hábito programado hoje mostra `—`.
6. **Botões** no rodapé: `Ver resumo do dia` (primário, 52) e `Voltar ao início` (texto, 48).

### Interações

| Toque | Resultado |
|---|---|
| `Ver resumo do dia` | [Calendário](calendario.md) na visão Dia, com hoje |
| `Voltar ao início`, ✕, voltar do Android | [Dashboard](dashboard.md) |

### Dados

Caso de uso: `usecases::day_complete::day_complete_view`. A UI formata.

| Item | Origem |
|---|---|
| `os N hábitos de hoje` (`o 1 hábito` no singular) | hábitos programados hoje, sem os pulados ([dia-e-sequencia.md](../dominio/dia-e-sequencia.md)) |
| `N dias seguidos`, `Recorde` | sequência atual e recorde ([dia-e-sequencia.md](../dominio/dia-e-sequencia.md), `today::streaks`) |
| Sete círculos | últimos 7 dias, até hoje, do mais antigo ao de hoje. Estado de cada um: resultado do dia para a sequência (metas cumpridas, não cumpridas ou neutro) |
| Treino | subtarefas feitas / total de hoje, somando os treinos programados e não pulados |
| Água | soma de `water_entry` do dia ([hidratacao.md](../dominio/hidratacao.md)), só com hábito de hidratação programado hoje |
| Calorias | soma de kcal do dia ([alimentacao.md](../dominio/alimentacao.md)), só com hábito de alimentação programado hoje |
| Já exibida hoje | chave `ui.day_complete_shown_on` em `setting` (decisão D7). Regra em [navegacao.md](navegacao.md) |

## Sheet "Ações do hábito"

Menu de ações de um hábito. Referência: [HabitMenu.dc.html](../ritmo-design-handoff/screens/HabitMenu.dc.html).

### Estrutura (de cima para baixo)

Sheet colado embaixo, sobre scrim, com alça e **sem** botão ✕.

1. **Cabeçalho do hábito.** Ícone de 48, nome (17/700) e linha `Quantidade · diário · 21:30` (mecanismo, recorrência, horário).
2. **Dois botões** lado a lado (48 de altura): `Concluir hoje` (primário, com check) e `Pular hoje` (secundário, com seta).
3. **Lista de ações** em card, cada linha com ícone, rótulo 15/600 e, em algumas, subtítulo:

   | Ação | Subtítulo | O que faz |
   |---|---|---|
   | `Editar` | | [Formulário](formulario-de-habito.md) em modo edição |
   | `Duplicar` | `Cria uma cópia com as mesmas configurações` | cópia do hábito e das subtarefas, `<nome> (cópia)`, sem registros ([ciclo-de-vida.md](../dominio/ciclo-de-vida.md)) |
   | `Salvar como template` | `Reutilize em novos hábitos` | grava snapshot JSON em `template` |
   | `Ver histórico` | | [Detalhe do hábito](detalhe-do-habito.md) |
   | `Pausar` | `Some do dia sem quebrar a sequência` | pausa o hábito |
   | `Arquivar` | `Mantém o histórico e remove da lista` | arquiva o hábito |
   | `Excluir` (texto em missed) | | [diálogo de exclusão](#diálogo-de-exclusão) |

### Interações e regras

- Abre pelo ⋮ de [Hábitos](habitos.md), do [Detalhe](detalhe-do-habito.md) e do [Treino](treino.md).
- `Concluir hoje` marca conclusão manual do dia (`habit_log.manual_done = 1`). `Pular hoje` grava `habit_log.skipped = 1`: o dia sai do cálculo e não quebra a sequência ([estado-do-habito.md](../dominio/estado-do-habito.md)).
- `Pausar`, `Arquivar` e `Excluir`: [ciclo-de-vida.md](../dominio/ciclo-de-vida.md). Pausado some do Dashboard e do calendário a partir de hoje. Arquivado sai das listas e do cálculo dali em diante.
- Toda ação fecha o sheet, e a tela de baixo (Hábitos, Detalhe ou Treino) recarrega.
- Conforme o status do hábito, `Pausar` vira `Retomar` (pausado) e `Arquivar` vira `Restaurar` (arquivado). Um pausado também pode ser arquivado direto. Ver "Em aberto" (P2, P17).
- `Concluir hoje` e `Pular hoje` ficam desligados (texto em text-muted, sem toque) se o hábito não é programado hoje, com a linha `Hoje este hábito não está programado.` sob os botões.
- `Duplicar` não está disponível para hidratação e alimentação (um hábito de cada, D4): a linha fica desligada e o subtítulo diz `Só pode existir um hábito deste tipo`.

## Diálogo de exclusão

Confirmação antes de apagar um hábito. Referência: [ConfirmDelete.dc.html](../ritmo-design-handoff/screens/ConfirmDelete.dc.html).

### Estrutura

Diálogo central (`alertdialog`) sobre scrim, raio 28, com margem de 24 dos lados:

1. Ícone de lixeira em quadrado de 48 (fundo missed-soft, ícone missed).
2. Título `Excluir “Leitura”?` (Space Grotesk 22). O nome do hábito entra entre aspas.
3. Texto `O hábito e os 214 registros do histórico serão apagados deste aparelho. Não é possível desfazer.`
4. Caixa de sugestão com ícone de arquivo: `Prefere arquivar? O hábito sai da lista e o histórico continua nas análises.` (`arquivar` em negrito).
5. Três botões empilhados: `Excluir definitivamente` (missed cheio, 50), `Arquivar` (secundário, 50) e `Cancelar` (texto muted, 44).

### Interações e regras

| Toque | Resultado |
|---|---|
| `Excluir definitivamente` | apaga o hábito e seus registros (cascade) e volta à tela de origem (ver "Em aberto", P20). Em Hidratação e Alimentação, `water_entry` e `meal` do hábito também são apagados (decisão D4, ver [../decisoes.md](../decisoes.md)) |
| `Arquivar` | arquiva o hábito e volta à tela de origem (P20) |
| `Cancelar`, voltar do Android | fecha o diálogo e fica na tela de baixo (Detalhe ou Hábitos) |

- A exclusão sempre passa por este diálogo, oferecendo Arquivar ([ciclo-de-vida.md](../dominio/ciclo-de-vida.md)).
- `214` é o número de registros do hábito, calculado na hora de abrir (`deletion_count`). `1 registro` no singular; com zero, o texto fica `O hábito será apagado deste aparelho. Não é possível desfazer.` (P19).
- Hábito já arquivado: some a caixa `Prefere arquivar?` e o botão `Arquivar`.
- `arquivar` não sai em negrito na caixa: o `Text` do Slint não mistura pesos.
- Origem: sheet de ações e botão `Excluir hábito` do Detalhe.
- Ordem de fechamento no voltar: sheet, diálogo, tela ([navegacao.md](navegacao.md)).

## Listas vazias

| Onde | Texto |
|---|---|
| Hábitos, aba Pausados sem itens | `Nenhum hábito pausado` (texto curto, centralizado, text-muted) |
| Hábitos, aba Arquivados sem itens | mesmo padrão, por analogia: `Nenhum hábito arquivado` |
| Hábitos, aba Ativos sem itens | mesmo padrão: `Nenhum hábito ativo` ([PROVISÓRIO](../pendencias.md#habitos-busca), P6) |
| Hábitos, busca ou filtro sem resultado | mesmo padrão: `Nenhum hábito encontrado` ([PROVISÓRIO](../pendencias.md#habitos-busca), P6) |
| Analytics sem dados no período | KPIs com `—` e o texto `Registre alguns dias para ver tendências` |

Telas com possível estado vazio que o design não desenha: [Hábitos](habitos.md) (aba Ativos sem itens, busca ou filtro sem resultado), [Alimentação](alimentacao.md) (dia sem refeições), [Hidratação](hidratacao.md) (sem registros), [Detalhe](detalhe-do-habito.md) (sem histórico), [Calendário](calendario.md) e [Dashboard](dashboard.md) (conteúdo do dia sem hábitos programados; o estado neutro e o visual tracejado já estão definidos, decisão D8), [Treino](treino.md) (sem sessões anteriores).

## Divergências / Em aberto

Estado vazio. Escolhas provisórias implementadas (valem até o usuário decidir; ao decidir, remova a marca e o item):

- **[PROVISÓRIO](../pendencias.md#estado-vazio-criterio) — critério.** Nenhum hábito não excluído; pausados e arquivados contam como existentes; excluir o último hábito volta ao estado vazio.
- **[PROVISÓRIO](../pendencias.md#template-usar-formulario) — `Usar`.** Abre o Formulário em modo template, como no `.dc.html`. O §6.8 diz que "Usar" cria hábitos a partir do template. `Treino ABC` tem três treinos. Cria os três ou abre um formulário por treino? Ver [habitos.md](habitos.md).
- **[PROVISÓRIO](../pendencias.md#templates-builtin-conteudo) — templates.** Os embutidos são os do banco; os três do design têm prioridade por nome e o resto completa por `id`. Sem templates embutidos a seção some. Quais são os embutidos de verdade ainda não está definido (banco.md, pendência 8).
- **Títulos.** `Boas-vindas` no lugar da saudação por período não está no §5.13. Está no `.dc.html`. Manter.

Dia completo. Escolhas provisórias implementadas (valem até o usuário decidir; ao decidir, remova a marca e o item):

- **[PROVISÓRIO](../pendencias.md#dia-completo-cartoes) — cartões.** O fundo é `accent-soft` (decisão D12), mas os cartões usam um tom esverdeado próprio no `.dc.html`, que não está nos tokens do §2. Usa-se o token `surface`. Qual token usar neles? Ver [../design-system/tokens.md](../design-system/tokens.md).
- **[PROVISÓRIO](../pendencias.md#dia-completo-tiles-sem-dado) — tiles condicionais.** O tile do hábito que o dia não tem programado mostra `—` (não some).
- **[PROVISÓRIO](../pendencias.md#dia-completo-medidas) — medidas.** Círculos de 38 (token `day-circle`) em vez de 34; texto de apoio em 14 (o `.dc.html` usa 15); data em `accent`.
- **Destino de `Ver resumo do dia`.** O `.dc.html` aponta para `CalendarDay.dc.html`, que não existe no pacote. Usa-se o Calendário na visão Dia, com hoje (`Nav.open-calendar-day("")`). [PROVISÓRIO](../pendencias.md#dia-completo-resumo-hoje).

Ainda em aberto (do Dashboard e da navegação, não desta tela):

- **Conclusão fora do Dashboard.** Quando o último hábito é concluído em outra tela. Ver [navegacao.md](navegacao.md).
- **Hábito parcial.** O §5.13 diz "quando o último hábito pendente é concluído". Pela decisão D2, um hábito de hoje com progresso > 0 e abaixo da ideal é parcial, não concluído, então a tela não abre enquanto houver parcial. Confirmar.

Sheet de ações:

- **`Duplicar`** abre o Formulário no `.dc.html`. O §6.8 descreve cópia direta, e vale o §6.8 (precedência do DESIGN.md sobre o `.dc.html`): o sheet e o [Detalhe](detalhe-do-habito.md) fazem a mesma cópia direta ([D14](../decisoes.md#d14-duplicar-é-cópia-direta-provisório), [PROVISÓRIO](../pendencias.md#duplicar-copia-direta)).
- **`Salvar como template`** não pede nome nem confirma. O `.dc.html` leva a Hábitos.
- **Hábito pausado ou arquivado.** `Pausar` e `Arquivar` viram `Retomar` e `Restaurar`? `Concluir hoje` e `Pular hoje` valem para hábito não programado hoje, pausado ou arquivado? Não desenhado.
- **Feedback.** Há snackbar após `Concluir hoje`, `Pular hoje`, `Pausar` ou `Arquivar` (com `Desfazer`)? Não desenhado.
- **Toque no scrim.** Fecha o sheet? Ver [navegacao.md](navegacao.md).
- **[PROVISÓRIO](../pendencias.md#duplicar-copia-direta): P3, Duplicar.** Cópia direta, sem Formulário: configuração e subtarefas (nome, detalhe, posição), sem lembretes, dependências nem registros; ativo, `start_date` = hoje, no fim da lista, nome `<nome> (cópia)`. Indisponível para água e alimentação (D4). O sheet fecha, sem snackbar; o `Duplicar` do Detalhe usa o mesmo caso de uso (`habits::duplicate_habit`).
- **[PROVISÓRIO](../pendencias.md#salvar-como-template-direto): P18, Salvar como template e feedback.** Grava o snapshot com o nome do hábito, sem pedir nome. Nenhuma ação do sheet mostra snackbar. Tocar no scrim fecha o sheet.
- **[PROVISÓRIO](../pendencias.md#menu-pausado-arquivado): P17, hábito pausado ou arquivado.** Pausado: `Retomar` e `Arquivar`. Arquivado: `Restaurar`. `Concluir hoje` e `Pular hoje` só valem se o hábito é programado hoje (`is_scheduled`): ficam desligados em pausado, arquivado, antes do início, depois do fim e em dia fora da recorrência. Os subtítulos de `Retomar` (`Volta ao dia a partir de hoje`) e `Restaurar` (`Volta para a lista de ativos`) não estão no desenho.
- **[PROVISÓRIO](../pendencias.md#arquivar-pausado-direto): P2, arquivar um pausado.** Vale direto, sem retomar antes. Ver [ciclo-de-vida.md](../dominio/ciclo-de-vida.md).

Diálogo de exclusão:

- **O que conta como registro.** `214 registros` são linhas de `habit_log`? Entram `subtask_log`? Para Hidratação e Alimentação, entram `water_entry` e `meal` (que são apagados junto, decisão D4)? Ver [ciclo-de-vida.md](../dominio/ciclo-de-vida.md).
- **Singular, plural e zero.** `1 registro`, `0 registros`: texto não definido.
- **Cancelar.** O `.dc.html` volta ao Detalhe. Siga a pilha: volta à tela de onde o diálogo abriu.
- **Aspas.** O título usa aspas curvas (`“Leitura”`). Manter como no desenho.
- **Destino após excluir ou arquivar.** O `.dc.html` leva a Hábitos. Se a exclusão vem do Detalhe aberto pelo Dashboard, volta para onde?
- **[PROVISÓRIO](../pendencias.md#exclusao-contagem): P19, contagem do diálogo.** Linhas de `habit_log` + `subtask_log`, mais `water_entry` no hábito de hidratação e `meal` no de alimentação: o que o cascade apaga. `1 registro` no singular; zero troca o texto por `O hábito será apagado deste aparelho. Não é possível desfazer.`
- **[PROVISÓRIO](../pendencias.md#exclusao-destino): P20, destino depois de excluir ou arquivar.** Fecha o diálogo e tira da pilha as telas do hábito (Detalhe e Treino). Com isso, volta a Hábitos se o fluxo começou lá (a aba ou o Detalhe aberto dela); se o Detalhe veio de outra tela, volta a essa tela. Erro ao gravar: só fecha o diálogo.

Listas vazias:

- **`Nenhum hábito arquivado`.** O §5.13 só cita o texto de pausados ("Nenhum hábito pausado"). O de arquivados é por analogia.
