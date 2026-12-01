# Pendências

Este arquivo reúne as decisões que os agentes tomaram sem confirmação do usuário e marcaram PROVISÓRIO nos docs e no código, mais as pendências sem marca. O usuário revisa uma por uma. Cada entrada diz o que foi implementado (**Decidido**), onde está (**Onde**) e o que falta responder (**Pergunta**).

Nenhum agente deve decidir estes pontos sozinho: pergunte ao usuário, registre a resposta em [decisoes.md](decisoes.md) e no doc temático, e remova daqui a entrada no mesmo commit.

Ao decidir um ponto, no mesmo commit:

1. Registre a resposta em [decisoes.md](decisoes.md) (se ela ajusta o handoff) e no doc temático.
2. Tire a marca PROVISÓRIO e o link para esta entrada do doc da tela e do comentário no código.
3. Apague a entrada daqui.

Ao decidir sem doc, o agente marca o doc temático com `[PROVISÓRIO](../pendencias.md#<slug>)` (caminho relativo ao doc), cria a entrada aqui e deixa o comentário PROVISÓRIO no código.

O doc da tela continua dizendo o que a tela faz. Esta lista só guarda o que ainda depende do usuário. Os números de linha do código são do momento da escrita e podem andar.

Áreas: [Navegação](#area-navegacao), [Dashboard](#area-dashboard), [Estado vazio e Dia completo](#area-vazio-dia-completo), [Hábitos, Detalhe, Ações e Exclusão](#area-habitos), [Formulário e Sheet Novo hábito](#area-formulario), [Treino](#area-treino), [Hidratação](#area-hidratacao), [Alimentação e Nova refeição](#area-alimentacao), [Calendário](#area-calendario), [Analytics](#area-analytics), [Configurações](#area-configuracoes), [Backup](#area-backup), [Lembretes e Android](#area-android), [Domínio e dados](#area-dominio), [Design system](#area-design-system), [Processo](#area-processo), [Outras pendências](#area-outras).

## <a id="area-navegacao"></a>Navegação

### <a id="voltar-raiz-dashboard"></a>Voltar na raiz do Dashboard sai do app
- **Decidido:** voltar (seta, tecla ou gesto) fecha, nesta ordem, sheet, diálogo e tela empilhada. Na raiz do Dashboard, sem nada aberto, `Nav.back()` devolve `false` e o backend Android do Slint encerra a Activity. No desktop nada acontece. Confirmado só na leitura do código e no teste headless.
- **Onde:** `docs/telas/navegacao.md` (Decisões provisórias de navegação), `docs/arquitetura/android.md` (Botão voltar), `crates/ritmo-ui/src/nav.rs:96`, `crates/ritmo-ui/src/nav.rs:278`, `ui/nav.slint:69`.
- **Pergunta:** voltar na raiz do Dashboard deve sair do app direto (como hoje) ou pedir confirmação?

### <a id="voltar-raiz-tela-inicial"></a>Tela inicial e voltar na raiz da aba
- **Decidido:** `home.screen` escolhe a aba em que o app abre (`dashboard`, `calendar`, `habits` ou `analytics`; valor desconhecido abre o Dashboard). Voltar na raiz dessa aba ainda vai ao Dashboard antes de sair. O mesmo vale para qualquer aba que não seja o Dashboard.
- **Onde:** `docs/telas/navegacao.md` (Em aberto; Decisões provisórias: "Aba em que o app abre", "Voltar na raiz de outra aba"), `crates/ritmo-ui/src/lib.rs:52`, `crates/ritmo-ui/src/lib.rs:75`, `crates/ritmo-app/src/usecases/settings.rs:44`, `crates/ritmo-ui/src/nav.rs:289`.
- **Pergunta:** voltar na raiz da tela inicial escolhida deve sair do app (sem passar pelo Dashboard)?

### <a id="scrim-fecha"></a>Toque no scrim fecha sheet e cancela diálogo
- **Decidido:** tocar no scrim fecha o sheet (`Nav.close-sheet`) e cancela o diálogo (`Nav.close-dialog`). O `.dc.html` não tem handler no scrim. O `ConfirmDialog` também cancela no scrim. Em Hábitos, o sheet do filtro Tipo fecha só pelo scrim ou por uma escolha.
- **Onde:** `docs/telas/navegacao.md` (Decisões provisórias: "Toque no scrim"), `docs/telas/sheet-novo-habito.md` (Em aberto, P-S2), `docs/telas/estados-especiais.md` (Sheet de ações, P18), `docs/design-system/componentes.md` (Decisões provisórias, item 12), `ui/components/feedback.slint:123`, `ui/nav.slint:10`.
- **Pergunta:** tocar fora do sheet fecha, e tocar fora do diálogo de exclusão cancela? Ou o diálogo só fecha pelos botões?

### <a id="sheet-destino-pilha"></a>Destino ao fechar um sheet e ao voltar de outra tela
- **Decidido:** ✕, scrim e voltar do Android fecham o sheet e voltam à aba de onde veio o (+) (P-S3). Ação que leva a outra tela fecha o sheet e a tela entra na pilha sobre essa aba. Depois de gravar ou excluir uma refeição, o sheet fecha e volta para quem o abriu (Alimentação ou a aba do (+)) (S7). Fechar a Hidratação volta à aba de origem. O `.dc.html` volta ao Dashboard, a Alimentação (Nova refeição) e ao Dashboard (Hidratação).
- **Onde:** `docs/telas/navegacao.md` (Em aberto; Decisões provisórias: "Sheet que leva a outra tela", "Registro rápido"), `docs/telas/sheet-novo-habito.md` (P-S3), `docs/telas/sheet-nova-refeicao.md` (S7), `crates/ritmo-ui/src/nav.rs`.
- **Pergunta:** aceitar a regra de pilha (volta à aba de origem) ou voltar aos destinos fixos do `.dc.html`?

### <a id="registro-rapido-cartao-existente"></a>Cartões Alimentação e Hidratação com o hábito já criado
- **Decidido:** só existe um hábito de cada tipo (D4). Com ele criado (pausado ou arquivado conta como existente), o cartão do tipo leva ao mesmo destino do Registro rápido: `Alimentação` abre o sheet Nova refeição, `Hidratação` abre a tela Hidratação. `Refeição` substitui o sheet Novo hábito pelo sheet Nova refeição; `Água` fecha o sheet e abre Hidratação sobre a aba de origem. Sem o hábito, abre o Formulário de criação pré-preenchido (hidratação com 3.000 ml).
- **Onde:** `docs/telas/sheet-novo-habito.md` (Em aberto, P-S1), `docs/telas/navegacao.md` (Decisões provisórias: "Registro rápido"), `ui/screens/sheet-novo-habito.slint`.
- **Pergunta:** o cartão de um tipo que já existe deve abrir o Registro rápido (como hoje) ou o Detalhe do hábito existente?

### <a id="dia-completo-fora-dashboard"></a>Dia completo disparado fora do Dashboard
- **Decidido:** o `Navigator` aceita `show-day-complete` de qualquer origem. Quem decide o gatilho e o "uma vez por dia" é o Rust. Hoje só o Dashboard dispara. Concluir o último hábito em Treino, Hidratação, Detalhe ou sheet de ações não abre a tela.
- **Onde:** `docs/telas/navegacao.md` (Em aberto; Decisões provisórias: "Dia completo fora do Dashboard"), `docs/telas/treino.md` (Em aberto), `docs/telas/hidratacao.md` (Em aberto), `crates/ritmo-ui/src/nav.rs:220`.
- **Pergunta:** concluir o último hábito fora do Dashboard deve abrir o Dia completo na hora, ao voltar ao Dashboard, ou nunca (só no Dashboard)?

### <a id="trocar-aba-limpa-estado"></a>Trocar de aba limpa pilha, sheet, diálogo e foco do Calendário
- **Decidido:** trocar de aba limpa pilha, sheet, diálogo e o foco do Calendário. Não preserva rolagem nem filtros da aba que saiu.
- **Onde:** `docs/telas/navegacao.md` (Em aberto; Decisões provisórias: "Trocar de aba"), `crates/ritmo-ui/src/nav.rs`.
- **Pergunta:** a aba deve guardar rolagem e filtros ao trocar de aba?

### <a id="navegacao-detalhes"></a>Navegação: detalhes menores
- **Decidido:**
  - `Ver histórico` no sheet de ações aberto sobre o Detalhe do mesmo hábito não empilha outro Detalhe.
  - A linha de hábito do Dashboard abre a tela pelo `kind`: treino abre Treino, alimentação abre Alimentação, hidratação abre Hidratação, o resto abre o Detalhe. No Analytics a linha sempre abre o Detalhe.
  - Treino mantém o ⋮ do `.dc.html`, que o §4 do DESIGN.md não lista.
- **Onde:** `docs/telas/navegacao.md` (Decisões provisórias, últimas linhas da tabela), `docs/telas/treino.md` (Em aberto), `ui/nav.slint:49`.
- **Pergunta:** confirmar os três itens?

## <a id="area-dashboard"></a>Dashboard

### <a id="dashboard-confirmar-desmarcar"></a>Confirmar ao desmarcar é ignorado
- **Decidido:** a configuração `Confirmar ao desmarcar` (`confirm.uncheck`) é gravada, mas não há diálogo de confirmação. `Nav.dialog` só tem a exclusão. Desmarcar é imediato.
- **Onde:** `docs/telas/dashboard.md` (Check da linha), `docs/telas/configuracoes.md` (Regras de cada grupo), `crates/ritmo-app/src/usecases/settings.rs:119`, `crates/ritmo-ui/src/nav.rs:255`.
- **Pergunta:** criar o diálogo de confirmação e ligá-lo à configuração, no Dashboard e nas demais telas que desmarcam?

### <a id="dashboard-manual-done-transicao"></a>Transição de `manual_done` ao tocar no check
- **Decidido:** em hábito que não é checkbox, não concluído (inclui `manual_done = 0`) vira `manual_done = 1`. Concluído por `manual_done = 1` cuja meta ideal não seria atingida sozinha volta a `NULL`. Concluído cuja meta ideal seria atingida sozinha vira `manual_done = 0`. Checkbox segue só a D6. Qualquer escrita que faça o hábito passar a concluído vibra, se `feedback.haptics` estiver ligado.
- **Onde:** `docs/telas/dashboard.md` (Check da linha), `docs/dominio/estado-do-habito.md` (Em aberto, item 4), `docs/arquitetura/estrutura-do-projeto.md` (Decisões PROVISÓRIAS da Aplicação), `crates/ritmo-domain/src/dashboard.rs:207`, `crates/ritmo-app/src/usecases/dashboard.rs:293`, `crates/ritmo-app/src/usecases/checkin.rs:118`.
- **Pergunta:** confirmar essas transições, ou o toque num hábito concluído deve sempre gravar `manual_done = 0`?

### <a id="dashboard-bloqueado"></a>Hábito bloqueado por dependência no Dashboard
- **Decidido:** o check fica desabilitado, com cadeado. O subtítulo cita a primeira dependência não concluída na ordem da lista (horário, sem horário no fim, depois nome). O `+250 ml` fica escondido em hidratação bloqueada. A linha continua navegável. Em hábito já concluído, o check continua ativo mesmo que uma dependência tenha sido desmarcada depois.
- **Onde:** `docs/telas/dashboard.md` (Check da linha; Em aberto), `docs/dominio/subtarefas-e-dependencias.md` (Em aberto, itens 3 e 7), `crates/ritmo-app/src/usecases/dashboard.rs:37`, `crates/ritmo-app/src/usecases/dashboard.rs:40`, `crates/ritmo-app/src/usecases/dashboard.rs:172`, `crates/ritmo-domain/src/dashboard.rs:193`.
- **Pergunta:** confirmar o comportamento do bloqueado (cadeado, `+250 ml` escondido) e que o hábito concluído continua desmarcável?

### <a id="dashboard-taxa-semanal"></a>Taxa semanal: fórmula e variação
- **Decidido:** `% últimos 7 dias` é a média simples dos % diários dos últimos 7 dias, hoje incluso, sem os dias neutros; sem dia não neutro, `—`. A variação em p.p. é essa média menos a dos 7 dias anteriores, arredondada para inteiro; sem base de comparação a linha some. Negativo usa `−` em text-muted, zero fica em text-muted, positivo (`+N p.p. vs semana anterior`) em accent.
- **Onde:** `docs/telas/dashboard.md` (Em aberto), `crates/ritmo-domain/src/dashboard.rs:131`, `crates/ritmo-domain/src/dashboard.rs:152`, `crates/ritmo-ui/src/screens/dashboard.rs:205`.
- **Pergunta:** confirmar a média dos % diários (e não concluídos sobre programados na semana) e as cores da variação?

### <a id="dashboard-heatmap"></a>Heatmap do Dashboard: níveis e `N% dos dias`
- **Decidido:**
  - Níveis: dia neutro ou futuro não tem nível (tracejado); 0% nível 0; 1 a 33% nível 1; 34 a 66% nível 2; 67 a 99% nível 3; 100% nível 4. Qualquer progresso positivo nunca fica no nível 0.
  - `N% dos dias com metas cumpridas` conta os dias passados da janela de 16 semanas com metas cumpridas, hoje fora e sem os neutros; sem dias, `—`.
- **Onde:** `docs/telas/dashboard.md` (Estrutura; Em aberto), `crates/ritmo-domain/src/dashboard.rs:62`, `crates/ritmo-domain/src/dashboard.rs:169`.
- **Pergunta:** confirmar os limites 33/66/99 e que hoje fica fora do `N%`? (O Analytics usa outra regra de níveis: ver [`analytics-niveis-heatmap`](#analytics-niveis-heatmap).)

### <a id="dashboard-textos"></a>Dashboard: data, saudação e subtítulos
- **Decidido:**
  - Data em 12/500 (o `.dc.html` usa 13/500).
  - Saudação: `Bom dia` de 05:00 a 11:59, `Boa tarde` de 12:00 a 17:59, `Boa noite` de 18:00 a 04:59.
  - Subtítulo do checkbox: horário e, sem horário, a nota do dia; sem nenhum, vazio. Subtarefas: `exercícios` no treino e `subtarefas` nos demais. Concluído mostra o progresso (`20 / 20 páginas`).
- **Onde:** `docs/telas/dashboard.md` (Em aberto), `crates/ritmo-ui/src/format.rs:132`, `crates/ritmo-domain/src/dashboard.rs:24`, `crates/ritmo-ui/src/screens/dashboard.rs:317`.
- **Pergunta:** confirmar os horários da saudação e a regra do subtítulo?

### <a id="dashboard-faixa-7-dias"></a>Faixa de 7 dias abre o Calendário
- **Decidido:** tocar num dia da faixa abre o Calendário na visão Dia, com o dia tocado selecionado (`Nav.open-calendar-day(AAAA-MM-DD)`).
- **Onde:** `docs/telas/dashboard.md` (Interações; Em aberto), `ui/nav.slint`, `crates/ritmo-ui/src/nav.rs`.
- **Pergunta:** o toque na faixa deve abrir o Calendário no dia, ou não fazer nada?

### <a id="dashboard-cards-agua-nutricao"></a>Cards Água e Nutrição: casos sem dado
- **Decidido:**
  - Cada card só aparece se o hábito do tipo existe (não excluído) e está ativo. Com um só, ele ocupa a coluna dele. Sem nenhum, a linha some.
  - Água na meta ou acima: `restam 0 L` (nunca negativo). A meta aparece sem zeros à direita (`de 3 L`, `de 2,5 L`).
  - Nutrição sem refeições: `—` (zero digitado aparece `0`). Macro sem valor no dia some; macro informado sem meta mostra só `98g` com a barra vazia; sem meta de kcal a legenda `de … kcal` fica vazia.
  - O `+250 ml` do Dashboard não mostra snackbar. Grava e o card, a linha e o anel atualizam na hora.
- **Onde:** `docs/telas/dashboard.md` (Em aberto), `crates/ritmo-app/src/usecases/dashboard.rs:58`, `crates/ritmo-app/src/usecases/dashboard.rs:88`, `crates/ritmo-ui/src/screens/dashboard.rs:249`, `crates/ritmo-ui/src/screens/dashboard.rs:263`, `crates/ritmo-ui/src/screens/dashboard.rs:282`.
- **Pergunta:** confirmar esses quatro comportamentos? Em especial, o `+250 ml` deve ter snackbar com `Desfazer`, como na tela Hidratação?

### <a id="dashboard-dia-sem-habitos"></a>Hoje sem hábitos programados e hábito pulado
- **Decidido:**
  - Hoje sem hábitos programados: o anel mostra `—` (sem `concluído`), a linha diz `0 de 0 hábitos` e a lista fica vazia, sem texto novo. Tiles e cards seguem normais.
  - Hábito pulado hoje some da lista (já estava fora do cálculo).
- **Onde:** `docs/telas/dashboard.md` (Estados; Em aberto), `crates/ritmo-app/src/usecases/dashboard.rs:102`.
- **Pergunta:** dia sem hábitos deve ter um texto próprio? O pulado deve aparecer na lista com um selo `Pulado`?

### <a id="dashboard-unidades"></a>Dashboard ignora oz e kJ
- **Decidido:** o Dashboard exibe ml, L e kcal mesmo com `unit.water` em oz ou `unit.energy` em kJ.
- **Onde:** `docs/telas/dashboard.md` (Em aberto), `docs/telas/configuracoes.md` (Unidades de medida).
- **Pergunta:** converter a exibição do Dashboard pelas configurações (como Hidratação, Calendário e Dia completo fazem)?

### <a id="dashboard-barra-erro"></a>Dashboard: barra de macro e erro de armazenamento
- **Decidido:**
  - Barra de macro de 4 px (`bar-height-thin`); o §5.1 pede 5 e a escala tem 4, 6 e 8. O gráfico da Taxa semanal usa os tokens `chart-height` (120) e `chart-bar-max` (92).
  - Sem tela ou snackbar de erro desenhados, uma falha ao ler ou gravar vai para o log (`stderr`) e a tela volta a refletir o banco.
- **Onde:** `docs/telas/dashboard.md` (Em aberto), `docs/design-system/tokens.md` (Todos existem em `Theme`), `ui/theme.slint:226`.
- **Pergunta:** manter 4 px ou usar 6? E o erro de armazenamento deve aparecer numa mensagem para o usuário?

### <a id="varredura-sem-agregados"></a>Dashboard e Calendário calculam por varredura
- **Decidido:** sem ler `day_aggregate` e `habit_day_aggregate`, o caso de uso do Dashboard lê a janela do hábito mais antigo até hoje uma vez só (`RangeData`) e calcula faixa, heatmap, Taxa semanal, sequência e recorde dela. O Calendário faz o mesmo (`day_summaries`). Só o Analytics lê os agregados.
- **Onde:** `docs/telas/dashboard.md` (Estrutura, Heatmap), `docs/arquitetura/estrutura-do-projeto.md` (Decisões PROVISÓRIAS da Aplicação), `docs/dados/banco.md` (lacuna 2), `crates/ritmo-app/src/usecases/dashboard.rs:7`, `crates/ritmo-app/src/usecases/engine.rs:6`, `crates/ritmo-app/src/usecases/today.rs:4`, `crates/ritmo-app/src/usecases/today.rs:158`.
- **Pergunta:** migrar Dashboard e Calendário para os agregados já, ou manter a varredura até medir com vários anos de histórico?

### <a id="dashboard-largura-minima"></a>Dashboard em tela estreita (320 dp)
- **Decidido:** nada; observação do usuário, layout não mudado. O Dashboard foi feito para a largura de referência de 390 dp. Em tela de 320 dp, o card e a fileira de dias da semana passam da borda direita. A fileira tem 7 itens de largura fixa `Theme.touch-min` (44): 7 × 44 = 308 px, e com a margem lateral de 20 sobram 280 px.
- **Onde:** `ui/screens/dashboard.slint:105` (`WeekDayItem`, `width: Theme.touch-min`), `ui/screens/dashboard.slint:394` (fileira dos últimos 7 dias) e os cards logo abaixo dela no mesmo arquivo.
- **Pergunta:** qual a largura mínima de tela a suportar (320, 360 dp)? Abaixo da referência, o card e a fileira devem encolher (itens menores que 44, contra a regra de alvo de toque), rolar na horizontal ou quebrar em duas linhas?

## <a id="area-vazio-dia-completo"></a>Estado vazio e Dia completo

### <a id="estado-vazio-criterio"></a>Quando mostrar o estado vazio
- **Decidido:** é "primeiro uso" quando não existe nenhum hábito não excluído (`day_complete::is_first_use`). Pausados e arquivados contam como existentes. Excluir o último hábito volta a mostrar o estado vazio. O Dashboard liga a tela pelo `DashboardState.empty`, a cada `refresh`. `setting` não tem chave de primeiro uso.
- **Onde:** `docs/telas/estados-especiais.md` (Dados e estados; Divergências), `docs/telas/dashboard.md` (Em aberto), `docs/dados/banco.md` (lacuna 4), `crates/ritmo-app/src/usecases/day_complete.rs:17`, `crates/ritmo-ui/src/screens/dashboard.rs:73`.
- **Pergunta:** manter o critério derivado ("sem hábito nenhum") ou criar uma chave `setting` de primeiro uso?

### <a id="template-usar-formulario"></a>`Usar` e card de template abrem o Formulário
- **Decidido:** `Usar` num template do estado vazio abre o Formulário em modo template (`Nav.open-form-template(id)`), como no `.dc.html`; a linha inteira é tocável. O Formulário parte do primeiro hábito do snapshot. `Novo template` abre um Formulário em branco (`0` = novo template). O §6.8 diz que "Usar" cria hábitos a partir do template, e `Treino ABC` tem três treinos.
- **Onde:** `docs/telas/estados-especiais.md` (Interações; Divergências: "Usar"), `docs/telas/formulario-de-habito.md` (Em aberto: "Template"), `docs/telas/navegacao.md` (Decisões provisórias: "Card de template, `Novo template`, `Usar`"), `ui/screens/vazio.slint:312`, `crates/ritmo-ui/src/nav.rs:46`, `crates/ritmo-app/src/usecases/habit_form.rs:68`, `crates/ritmo-ui/src/screens/formulario_de_habito.rs:258`.
- **Pergunta:** `Usar` deve criar os hábitos direto (como o card em Hábitos, ver [`template-card-cria-direto`](#template-card-cria-direto)) ou abrir o Formulário? Para `Treino ABC`, cria os três treinos ou abre um Formulário por treino?

### <a id="templates-builtin-conteudo"></a>Templates de fábrica sem conteúdo
- **Decidido:** nada foi seedado. `docs/dados/seed.md` §8 lista só nome e descrição (`Push · Pull · Legs`, `Treino ABC`, `Rotina matinal`, `Higiene do sono`, `Beber 3 L de água`), sem a configuração dos hábitos (tipo, metas, subtarefas, recorrência). A tabela `template` nasce vazia e o estado vazio mostra a lista de templates vazia (a seção `OU COMECE COM UM TEMPLATE` some). Quando houver builtin, os três do design (`Rotina matinal`, `Treino ABC`, `Beber 3 L de água`) entram por nome, nessa ordem, e o resto completa por `id`. Templates do usuário nunca entram.
- **Onde:** `docs/telas/estados-especiais.md` (Dados e estados; Divergências: "templates"), `docs/dados/seed.md` (§8, Templates embutidos), `docs/dados/banco.md` (lacuna 8), `docs/telas/habitos.md` (Em aberto: P9), `crates/ritmo-app/src/usecases/day_complete.rs:42`, `ui/screens/vazio.slint:297`, `crates/ritmo-ui/tests/settings_and_states.rs:284`.
- **Pergunta:** qual o conteúdo de cada template (tipo, metas, subtarefas e recorrência dos hábitos)? Os mesmos cinco nomes do seed, ou outro conjunto?

### <a id="dia-completo-cartoes"></a>Dia completo: cartões em `surface`
- **Decidido:** o fundo usa `accent-soft` (D12) e os cartões usam `surface`. O `.dc.html` usa um tom esverdeado próprio, que não está nos tokens.
- **Onde:** `docs/telas/estados-especiais.md` (Estrutura; Divergências: "cartões"), `docs/telas/navegacao.md` (Em aberto), `docs/design-system/tokens.md` (Divergências, item 4), `ui/screens/dia-completo.slint:236`.
- **Pergunta:** os cartões ficam em `surface`, ou criar um token para o tom esverdeado?

### <a id="dia-completo-tiles-sem-dado"></a>Dia completo: tile do hábito que o dia não tem
- **Decidido:** o tile de um hábito sem programação hoje (Treino, Água, Calorias) mostra `—` e não some.
- **Onde:** `docs/telas/estados-especiais.md` (Estrutura; Divergências: "tiles condicionais"), `crates/ritmo-ui/src/screens/dia_completo.rs:87`, `crates/ritmo-ui/src/screens/dia_completo.rs:95`, `crates/ritmo-ui/src/screens/dia_completo.rs:107`, `crates/ritmo-app/src/usecases/day_complete.rs:109`, `ui/screens/dia-completo.slint:34`.
- **Pergunta:** o tile sem dado deve mostrar `—` ou sumir?

### <a id="dia-completo-medidas"></a>Dia completo: medidas e cores
- **Decidido:** círculos dos dias de 38 (token `day-circle`) em vez de 34. Texto de apoio em 14 (o `.dc.html` usa 15). Data em `accent` (o `accent-text` não tem uso definido).
- **Onde:** `docs/telas/estados-especiais.md` (Estrutura; Divergências: "medidas"), `ui/theme.slint:359`.
- **Pergunta:** manter 38, 14 e `accent`, ou seguir o `.dc.html` (34, 15)?

### <a id="dia-completo-resumo-hoje"></a>`Ver resumo do dia` abre o Calendário em hoje
- **Decidido:** o `.dc.html` aponta para `CalendarDay.dc.html`, que não existe no pacote. O botão abre o Calendário na visão Dia, com hoje (`Nav.open-calendar-day("")`). `Voltar ao início` e ✕ vão ao Dashboard e limpam a pilha.
- **Onde:** `docs/telas/estados-especiais.md` (Divergências), `docs/telas/navegacao.md` (Decisões provisórias: "Dia completo fora do Dashboard"), `ui/screens/dia-completo.slint:311`.
- **Pergunta:** confirmar o Calendário em hoje como destino de `Ver resumo do dia`?

## <a id="area-habitos"></a>Hábitos, Detalhe, Ações e Exclusão

### <a id="habitos-filtro-tipo"></a>Hábitos: filtro Tipo
- **Decidido:** "Tipo" é o mecanismo: `Todos`, `Checkbox`, `Subtarefas`, `Contador`, `Duração`, `Quantidade`. O botão abre um sheet de escolha simples, local à tela, que cobre só a área acima da barra inferior. O voltar do Android não o fecha (só o scrim ou uma escolha). Hidratação conta como Contador e alimentação como Quantidade, como no selo.
- **Onde:** `docs/telas/habitos.md` (Interações; Em aberto: P5), `ui/screens/habitos.slint:8`, `crates/ritmo-ui/src/screens/habitos/view.rs:4`.
- **Pergunta:** o filtro Tipo é o mecanismo? O voltar do Android deve fechar o sheet do filtro?

### <a id="habitos-busca"></a>Hábitos: busca e listas vazias
- **Decidido:** a busca filtra só a aba atual, por nome ou nome da categoria, a cada letra, sem diferenciar maiúsculas nem acentos. Sem resultado: `Nenhum hábito encontrado`. Aba sem hábitos: `Nenhum hábito ativo`, `pausado` ou `arquivado`. Trocar de aba mantém a busca e o tipo e zera só a categoria. Os filtros ficam enquanto o app está aberto.
- **Onde:** `docs/telas/habitos.md` (Interações; Estados; Em aberto: P6), `docs/telas/estados-especiais.md` (Listas vazias), `crates/ritmo-ui/src/screens/habitos/view.rs:4`.
- **Pergunta:** confirmar o escopo da busca (aba atual, nome e categoria) e os textos de lista vazia?

### <a id="habitos-mini-barras"></a>Hábitos: mini-barras dos 14 dias
- **Decidido:** estados reais dos últimos 14 dias, hoje à direita, inclusive em pausados e arquivados. Concluído é barra cheia na cor da categoria; parcial é meia altura e meio tom; pendente, não cumprido, pulado e não programado são barra baixa em `line`.
- **Onde:** `docs/telas/habitos.md` (Em aberto: P7), `crates/ritmo-app/src/usecases/habits.rs:226`, `crates/ritmo-app/src/usecases/habits.rs:287`, `ui/theme.slint:197`, `ui/theme.slint:273`.
- **Pergunta:** pausados e arquivados devem mostrar os dias reais, ou barras vazias?

### <a id="habito-taxa-30-dias"></a>Taxa de 30 dias de um hábito
- **Decidido:** concluídos ÷ programados não pulados nos últimos 30 dias, contando hoje. Hoje entra só se já concluído. Parcial conta como programado, não como concluído. Sem dia contável: `—`. Em Hábitos, pausados e arquivados mostram `—` e o nome da categoria. No Detalhe, a legenda `+N p.p. vs <mês anterior>` compara a taxa já arredondada com a do mês calendário anterior inteiro (sem dia contável no mês anterior, a legenda some; delta negativo usa `-N` em missed, zero usa `0 p.p.` em muted).
- **Onde:** `docs/telas/habitos.md` (Em aberto: P11), `docs/telas/detalhe-do-habito.md` (Em aberto: P11), `crates/ritmo-domain/src/rate.rs:1`, `crates/ritmo-domain/src/habit_stats.rs:3`, `crates/ritmo-app/src/usecases/habits.rs:231`.
- **Pergunta:** confirmar a janela de 30 dias com hoje só se concluído, e parcial fora do numerador?

### <a id="status-sem-confirmacao"></a>Pausar, Arquivar, Retomar e Restaurar sem confirmação nem snackbar
- **Decidido:** `Retomar` e `Restaurar` agem na hora; a lista recarrega. No Detalhe, `Pausar`, `Arquivar`, `Retomar` e `Restaurar` deixam a tela aberta e já atualizada (o `.dc.html` leva a Hábitos). Nenhuma ação do sheet de ações mostra snackbar (`Concluir hoje`, `Pular hoje`, `Pausar`, `Arquivar`, `Salvar como template`).
- **Onde:** `docs/telas/habitos.md` (Em aberto: P8), `docs/telas/detalhe-do-habito.md` (Em aberto), `docs/telas/estados-especiais.md` (Sheet de ações: P18), `crates/ritmo-ui/tests/detalhe_do_habito.rs:151`, `crates/ritmo-ui/src/screens/menu_do_habito.rs:6`.
- **Pergunta:** essas ações devem mostrar snackbar com `Desfazer`? Pausar e Arquivar pedem confirmação? O Detalhe deve ficar na tela ou ir a Hábitos?

### <a id="arquivar-pausado-direto"></a>Arquivar um hábito pausado
- **Decidido:** pausar parte só de `active`, retomar de `paused`, restaurar de `archived`. Arquivar parte de `active` e de `paused`, direto, sem retomar antes. O período `paused` fecha em `hoje − 1` e o `archived` abre hoje. Transição inválida é erro tipado (`LifecycleError::InvalidTransition`).
- **Onde:** `docs/dominio/ciclo-de-vida.md` (tabela de transições; Em aberto: P2), `docs/telas/estados-especiais.md` (Sheet de ações: P2), `crates/ritmo-domain/src/lifecycle.rs:23`, `crates/ritmo-domain/src/lifecycle.rs:35`, `crates/ritmo-domain/src/lifecycle.rs:57`.
- **Pergunta:** arquivar direto de pausado, ou exigir retomar antes?

### <a id="menu-pausado-arquivado"></a>Sheet de ações de hábito pausado ou arquivado
- **Decidido:** pausado oferece `Retomar` e `Arquivar`; arquivado oferece `Restaurar`. `Concluir hoje` e `Pular hoje` só valem se o hábito é programado hoje (`is_scheduled`): ficam desligados em pausado, arquivado, antes do início, depois do fim e em dia fora da recorrência. Os subtítulos de `Retomar` (`Volta ao dia a partir de hoje`) e `Restaurar` (`Volta para a lista de ativos`) não estão no desenho.
- **Onde:** `docs/telas/estados-especiais.md` (Sheet de ações: P17), `ui/screens/menu-do-habito.slint:5`, `crates/ritmo-ui/src/screens/menu_do_habito.rs:6`.
- **Pergunta:** confirmar as ações por status e os dois subtítulos novos?

### <a id="salvar-como-template-direto"></a>Salvar como template não pede nome
- **Decidido:** `Salvar como template` grava o snapshot com o nome do hábito, sem pedir nome nem confirmar. O `.dc.html` leva a Hábitos.
- **Onde:** `docs/telas/estados-especiais.md` (Sheet de ações: P18), `docs/telas/navegacao.md` (Decisões provisórias), `crates/ritmo-ui/src/screens/menu_do_habito.rs:6`.
- **Pergunta:** pedir o nome do template antes de gravar? E o destino depois de salvar é Hábitos?

### <a id="template-card-cria-direto"></a>Card de template em Hábitos cria os hábitos direto
- **Decidido:** tocar num card chama `use_template`: cria um hábito por hábito do snapshot, sem Formulário, e a tela vai à aba Ativos, sem filtros. Se não der (por exemplo, o template tem hidratação e ela já existe), abre o Formulário a partir do template. `Novo template` abre o Formulário de criação. Sem rolagem até a seção Templates. Só aparecem os templates salvos pelo usuário (não há builtin).
- **Onde:** `docs/telas/habitos.md` (Interações; Em aberto: P9), `crates/ritmo-ui/src/screens/habitos.rs:8`, `docs/dominio/ciclo-de-vida.md` (Em aberto: item 5).
- **Pergunta:** o card deve criar os hábitos direto, ou abrir o Formulário (como o `.dc.html`)? Em template com vários hábitos, cria todos?

### <a id="habitos-textos-derivados"></a>Hábitos: textos derivados da linha
- **Decidido:** recorrência `Diário`, `Semanal · Seg`, `Seg a Sex`, `Seg, Qua, Sex`, `Sáb e Dom`, `Mensal · dias 1, 15`, mais ` · HH:MM` com horário. Selo `Checkbox`, `Subtarefas · N`, `Contador · 3 L` (água em ml ou L, sem oz), `Quantidade · 2.400 kcal`, `<Mecanismo> · <meta> <unidade>` e `mín. <meta>` só com a mínima. Singular e zero (`1 ativo`, `0 hábitos`). Card de template: a descrição, ou `N hábitos · M subtarefas`. O `.dc.html` mostra variantes por mecanismo (`registro às 06:30`, `4 refeições`), não adotadas.
- **Onde:** `docs/telas/habitos.md` (Em aberto: textos derivados), `crates/ritmo-ui/src/screens/habitos/labels.rs:4`.
- **Pergunta:** confirmar esses formatos, ou adotar as variantes por mecanismo do `.dc.html`?

### <a id="habitos-medidas"></a>Hábitos: medidas e tokens novos
- **Decidido:** ícone do item em 40 (`category-icon`; o `.dc.html` usa 42), ⋮ em 44×44, `Retomar` e `Restaurar` com 44 de altura (36 no `.dc.html`), chip `Todos` sem o ponto, campo de busca com lupa como componente local. A taxa fica ao lado do nome e da recorrência. Nos pausados e arquivados falta largura e o texto é cortado com reticências. Tokens novos: `spark-height`, `template-card-width`, `template-new-width`, `template-icon`, `opacity-archived`, `opacity-spark-partial`.
- **Onde:** `docs/telas/habitos.md` (Em aberto: medidas), `docs/design-system/tokens.md` (Todos existem em `Theme`), `ui/theme.slint:197`, `ui/theme.slint:203`, `ui/theme.slint:273`.
- **Pergunta:** aceitar as medidas e os tokens novos? Em pausados e arquivados, quebrar em mais linhas como o `.dc.html`?

### <a id="detalhe-sequencia-recorde"></a>Detalhe: sequência e recorde por hábito
- **Decidido:** as regras da sequência do dia (§6.3) aplicadas a um hábito só. Dia programado, não pulado e com a mínima atingida cumpre. Programado sem a mínima falha. Não programado, pulado ou pausado é neutro. Hoje em andamento não quebra. O recorde é a maior corrida pela mesma regra (`habit_stats::habit_streaks`).
- **Onde:** `docs/telas/detalhe-do-habito.md` (Em aberto: P10), `crates/ritmo-domain/src/habit_stats.rs:3`.
- **Pergunta:** confirmar a regra da sequência por hábito?

### <a id="detalhe-total-media"></a>Detalhe: total, média e dias concluídos
- **Decidido:** total é a soma do progresso diário desde `start_date` até hoje. Média é o total ÷ dias programados e não pulados já passados, mais hoje (hoje entra mesmo sem registro, então a média sobe ao longo do dia). A legenda da média compara com as metas (`Acima da meta ideal`, `Na meta ideal`, `Abaixo da meta ideal`, `Abaixo da meta mínima`). Rótulo do total: `Total lido` se a unidade começa com `pág`, senão `Total acumulado`. Checkbox e subtarefas: o tile de total vira `Dias concluídos` e o de média vira `Dias na meta`.
- **Onde:** `docs/telas/detalhe-do-habito.md` (Em aberto: P12), `crates/ritmo-domain/src/habit_stats.rs:159`, `crates/ritmo-app/src/usecases/habit_detail.rs:155`.
- **Pergunta:** a média deve incluir hoje antes de o dia acabar? Confirmar os rótulos e as legendas?

### <a id="detalhe-media-alimentacao-zero"></a>Detalhe: média de alimentação conta dia sem refeição como 0
- **Decidido:** a média diária do Detalhe soma o progresso de cada dia programado e divide pelos dias contados. Num hábito de alimentação, um dia sem refeição entra com progresso 0 no denominador. A regra 2 do `CLAUDE.md` diz que nutriente não informado é ausência, nunca 0, e não entra em média. O Analytics e a Hidratação já ficam só com os dias com registro.
- **Onde:** `docs/telas/detalhe-do-habito.md` (Em aberto: P12), `crates/ritmo-app/src/usecases/habit_detail.rs:159`, `crates/ritmo-domain/src/habit_stats.rs:166`, `docs/telas/hidratacao.md` (Em aberto: H7), `docs/telas/analytics.md` (decisão 13).
- **Pergunta:** a média do Detalhe deve contar só os dias com registro (como o Analytics), pelo menos em alimentação? Ou manter a conta atual, que penaliza o dia sem registro?

### <a id="detalhe-grafico-14-dias"></a>Detalhe: gráfico dos últimos 14 dias
- **Decidido:** o valor é o progresso do dia no mecanismo. Título `<Unidade> por dia`; checkbox é `Conclusão por dia`, sem linhas de meta. Barra cheia na cor da categoria é meta ideal, clara é entre a mínima e a ideal, `missed` é abaixo da mínima (com um toco de 4 mesmo sem registro), `text-muted` é hoje em andamento. Dia não programado ou pulado não tem barra, só o número. A escala vai até o maior valor ou meta mais 10%. Mínima igual à ideal (D3) vira uma linha só.
- **Onde:** `docs/telas/detalhe-do-habito.md` (Em aberto: P13).
- **Pergunta:** confirmar as cores e o toco de 4 px na barra `missed`?

### <a id="detalhe-mapa-do-mes"></a>Detalhe: mapa do mês
- **Decidido:** só o mês atual, sem navegação. Estados: ideal (cheia), mínima (fundo suave e borda), não cumprido (chapada em `surface-2`), hoje pendente (só borda `text-muted`), não programado, pulado ou futuro (tracejado). Grade de 10 colunas. A legenda `Ideal`, `Mínima`, `Não cumprido` não está no `.dc.html`: foi acrescentada para o mapa não depender só de cor. `N de M dias na meta` conta dias fechados com a mínima atingida sobre dias fechados programados; hoje só se já cumprido; sem dia fechado, `Sem dias fechados`.
- **Onde:** `docs/telas/detalhe-do-habito.md` (Em aberto: P14).
- **Pergunta:** o mapa deve navegar entre meses? Manter a legenda acrescentada?

### <a id="detalhe-historico"></a>Detalhe: histórico
- **Decidido:** os últimos 10 dias programados (hoje incluído), do mais novo para o mais antigo, um por linha, inclusive sem registro (selo `Não cumprido`, hora `Sem registro`, valor `—`). Pulado: selo `Pulado`. Hoje com a mínima: `Mínima`; sem ela: `Pendente`. Dias de pausa ficam de fora. Valor de checkbox `Feito`; de subtarefas `3/5`.
- **Onde:** `docs/telas/detalhe-do-habito.md` (Em aberto: P15).
- **Pergunta:** 10 dias programados é o tamanho certo? Dia sem registro deve aparecer como `Não cumprido`?

### <a id="detalhe-registrado-as"></a>Detalhe: `Registrado às`
- **Decidido:** vem de `habit_log.updated_at`, que muda a cada atualização do dia (inclusive concluir manualmente e pular). Subtarefas usam a última marcação do dia; hidratação, o último toque; alimentação, a última refeição. Exige o método de porta `LogRepo::habit_log_times`, acrescentado de forma aditiva.
- **Onde:** `docs/telas/detalhe-do-habito.md` (Em aberto: `Registrado às`), `crates/ritmo-app/src/ports/logs.rs:40`, `crates/ritmo-app/src/usecases/habit_detail.rs:312`.
- **Pergunta:** a hora de "concluir manualmente" ou "pular" deve contar como hora do registro?

### <a id="detalhe-configuracao"></a>Detalhe: bloco Configuração
- **Decidido:** `Lembrete local`: `HH:MM · N min antes` ou `HH:MM`; vários separados por vírgula; por intervalo `A cada 2 h · 09:00–21:00`; só lembretes ligados; sem nenhum, `Desligado`. `Dependência`: `Depois de <nome>` ou `Nenhuma`. `Período`: `12 mar 2026 · sem término` ou `12 mar 2026 – 30 nov 2026`. `Frequência`: `Diária · todos os dias`, `Semanal · Seg a Sex`, `Mensal · dias 1, 15`. `Meta mínima / ideal` mostra as metas efetivas (D3, D5), uma só se forem iguais, `Sem meta` se nenhuma, e some em checkbox.
- **Onde:** `docs/telas/detalhe-do-habito.md` (Em aberto: P16), `crates/ritmo-ui/src/screens/detalhe_do_habito/text.rs:7`.
- **Pergunta:** confirmar esses formatos?

### <a id="detalhe-status-selo"></a>Detalhe: hábito pausado ou arquivado
- **Decidido:** pausado: `Pausar` vira `Retomar` e `Arquivar` continua. Arquivado: `Arquivar` vira `Restaurar` e `Pausar` fica desabilitado. `Duplicar` fica desabilitado em água e alimentação (D4). O que cada toque faz é decidido pelo status no momento do toque. Hábito pausado ou arquivado ganha um selo `Pausado` ou `Arquivado` em linha própria (o `.dc.html` não desenha esse caso).
- **Onde:** `docs/telas/detalhe-do-habito.md` (Em aberto: P17), `crates/ritmo-ui/src/screens/detalhe_do_habito.rs:9`, `ui/screens/detalhe-do-habito.slint`.
- **Pergunta:** confirmar os botões por status e o selo em linha própria?

### <a id="duplicar-copia-direta"></a>Duplicar faz cópia direta (D14)
- **Decidido:** `Duplicar`, no sheet de ações e no Detalhe, faz a cópia direta do §6.8 do DESIGN.md pelo mesmo caso de uso (`habits::duplicate_habit`), sem abrir o Formulário. Copia configuração e subtarefas (nome, detalhe, posição), nome `<nome> (cópia)`, sem lembretes, dependências nem registros. A cópia nasce ativa, com `start_date` = hoje, no fim da lista, e só mantém `end_date` se ainda não passou. Indisponível para água e alimentação (D4). O sheet fecha e o Detalhe fica no original, já atualizado; nenhum dos dois mostra snackbar. O `.dc.html` (HabitDetail, HabitMenu) abre o Formulário.
- **Onde:** `docs/decisoes.md` (D14), `docs/telas/estados-especiais.md` (Sheet de ações: `Duplicar`, P3), `docs/telas/detalhe-do-habito.md` (Em aberto), `docs/dominio/ciclo-de-vida.md` (Em aberto: item 3), `docs/telas/navegacao.md` (Decisões provisórias: Duplicar), `crates/ritmo-ui/src/screens/detalhe_do_habito.rs:14`, `crates/ritmo-ui/src/screens/detalhe_do_habito.rs:44`, `crates/ritmo-ui/src/screens/menu_do_habito.rs:6`, `crates/ritmo-app/src/usecases/habits.rs:331`, `crates/ritmo-domain/src/lifecycle.rs:380`.
- **Pergunta:** confirmar a cópia direta, ou abrir o Formulário preenchido com a cópia, como no `.dc.html`?

### <a id="exclusao-contagem"></a>Diálogo de exclusão: o que conta como registro
- **Decidido:** a contagem é de linhas de `habit_log` + `subtask_log`, mais `water_entry` no hábito de hidratação e `meal` no de alimentação: o que o cascade apaga. `1 registro` no singular. Zero troca o texto por `O hábito será apagado deste aparelho. Não é possível desfazer.`
- **Onde:** `docs/telas/estados-especiais.md` (Diálogo de exclusão: P19), `crates/ritmo-ui/src/screens/confirmar_exclusao.rs:3`.
- **Pergunta:** confirmar o que entra na contagem e o texto para zero registros?

### <a id="exclusao-destino"></a>Destino depois de excluir ou arquivar
- **Decidido:** fecha o diálogo e tira da pilha as telas do hábito (Detalhe e Treino). Volta a Hábitos se o fluxo começou lá; se o Detalhe veio de outra tela (Dashboard, Analytics), volta a essa tela. Erro ao gravar: só fecha o diálogo. O `.dc.html` leva a Hábitos. A tabela de `navegacao.md` ainda diz que Excluir, Arquivar, Pausar, Salvar como template e Salvar o Formulário vão à aba Hábitos e limpam a pilha; o código (`leave_habit`) segue a regra acima.
- **Onde:** `docs/telas/estados-especiais.md` (Diálogo de exclusão: P20), `docs/telas/navegacao.md` (Decisões provisórias, linha "Excluir, Arquivar, Pausar…"), `crates/ritmo-ui/src/nav.rs:263`, `crates/ritmo-ui/src/screens/confirmar_exclusao.rs:43`, `crates/ritmo-ui/src/nav.rs:610` (o teste ainda descreve o destino antigo, Hábitos).
- **Pergunta:** depois de excluir ou arquivar, voltar à tela de origem (como hoje) ou sempre a Hábitos?

## <a id="area-formulario"></a>Formulário e Sheet Novo hábito

### <a id="form-salvar-botoes"></a>Formulário: dois botões de salvar
- **Decidido:** `Salvar` (barra) e `Criar hábito` (rodapé) são equivalentes. Na edição o título é `Editar hábito` e o rodapé mostra `Salvar`, ao lado de `Salvar template`. Depois de criar, vai a Hábitos; depois de editar, volta à tela de origem.
- **Onde:** `docs/telas/formulario-de-habito.md` (Em aberto: P-F1), `crates/ritmo-ui/src/screens/formulario_de_habito.rs:8`, `crates/ritmo-ui/src/screens/formulario_de_habito.rs:356`, `ui/screens/formulario-de-habito.slint:126`, `crates/ritmo-app/src/usecases/habit_form.rs:10`.
- **Pergunta:** manter os dois botões equivalentes e os destinos depois de salvar?

### <a id="form-diaria-dias"></a>Formulário: Diária com dias desmarcados
- **Decidido:** Diária mostra os sete dias marcados. Tocar num dia troca para Semanal, com o dia tocado desmarcado e os outros mantidos (o `.dc.html` mostra os dias guardados antes). Voltar a Diária marca os sete de novo. Um hábito `daily` carregado com dias desmarcados aparece como Semanal.
- **Onde:** `docs/telas/formulario-de-habito.md` (Em aberto: P-F2), `crates/ritmo-domain/src/habit_form.rs:10`.
- **Pergunta:** confirmar a troca automática para Semanal?

### <a id="form-campos-iniciais"></a>Formulário: nome e início iniciais
- **Decidido:** nome e descrição começam vazios na criação, sem placeholder. O início começa hoje (P-F11).
- **Onde:** `docs/telas/formulario-de-habito.md` (Em aberto: P-F3), `crates/ritmo-domain/src/habit_form.rs:10`.
- **Pergunta:** o nome deve ter placeholder, e o início deve começar hoje?

### <a id="form-editor-exercicio"></a>Formulário: editor de exercício
- **Decidido:** cada subtarefa é uma linha editável no lugar, com nome e detalhe em texto livre (`subtask.detail`), placeholders `Novo exercício` e `Toque para definir séries`. Sem arrastar: a ordem é a de inclusão, e `Arraste para ordenar` e a alça não aparecem. Linha sem nome é descartada ao salvar. O título conta só os exercícios com nome.
- **Onde:** `docs/telas/formulario-de-habito.md` (Em aberto: P-F4), `ui/screens/formulario-de-habito.slint:523`.
- **Pergunta:** o editor precisa de reordenação por arraste?

### <a id="form-subtarefa-detalhe-alvo"></a>Formulário: campo de detalhe da subtarefa com alvo de 24 px
- **Decidido:** o `InlineInput` (nome e detalhe da subtarefa) tem altura `Theme.icon-box-xs` (24 px), a medida do `.dc.html`. Fica abaixo do alvo mínimo de 44 (regra 5 do `CLAUDE.md`).
- **Onde:** `ui/screens/formulario-de-habito.slint:523`, `ui/screens/formulario-de-habito.slint:534`, `ui/screens/formulario-de-habito.slint:616`, `ui/screens/formulario-de-habito.slint:628`, `docs/telas/formulario-de-habito.md` (Estrutura, editor de exercício).
- **Pergunta:** aceitar os 24 px do desenho, ou forçar a área tocável a 44 (a linha da subtarefa cresce ou o toque se estende)?

### <a id="form-seletores-texto"></a>Formulário: horário, datas e lembretes por texto
- **Decidido:** Horário é um campo `HH:MM`. Datas são campos `dd/mm/aaaa`. `+ dia` abre um campo numérico de 1 a 31 (chips em quatro colunas; tocar num chip remove o dia). `Adicionar lembrete` abre um editor embutido com horário `HH:MM` e o toggle `Se ainda estiver pendente`. Lembretes por intervalo já gravados aparecem como `A cada N min · HH:MM–HH:MM` e são preservados ao salvar, sem editor de intervalo. Não há botão de remover lembrete (só desligar). Números aceitam vírgula ou ponto decimal; ponto em grupos de três dígitos (`3.000`) vale como milhar.
- **Onde:** `docs/telas/formulario-de-habito.md` (Em aberto: P-F5), `crates/ritmo-domain/src/habit_form.rs:174`.
- **Pergunta:** confirmar campos de texto no lugar de seletores de horário e data? O lembrete precisa de botão de remover e de editor de intervalo?

### <a id="form-dependencia"></a>Formulário: lista de dependências
- **Decidido:** `Adicionar dependência` lista os hábitos ativos e não excluídos, exceto o próprio e os já escolhidos. A lista de dependências mostra qualquer status. Ciclo é recusado ao salvar (`Essa dependência cria um ciclo.`).
- **Onde:** `docs/telas/formulario-de-habito.md` (Em aberto: P-F6).
- **Pergunta:** hábitos pausados e arquivados podem ser dependência?

### <a id="form-metas-por-mecanismo"></a>Formulário: metas e unidade por mecanismo
- **Decidido:** só a hidratação traz meta inicial (3.000 ml) e passo (250 ml). Os demais valores do `.dc.html` são exemplos: as metas dos outros tipos começam vazias (mínima vazia vale a ideal, D3). Ao trocar o mecanismo, `Unidade` e `Valor por registro` vazios (ou ainda os sugeridos) recebem a sugestão do novo (contador: `vez` e 1; duração: `min`); as metas digitadas ficam. Em subtarefas a mínima é opcional (`N de M`) e a ideal é só leitura (`M de M`). Valor por registro vazio é ausência (o passo padrão vale).
- **Onde:** `docs/telas/formulario-de-habito.md` (Em aberto: "Metas por mecanismo"), `crates/ritmo-domain/src/habit_form.rs:234`, `crates/ritmo-domain/src/habit_form.rs:297`.
- **Pergunta:** confirmar as sugestões de unidade e que as metas começam vazias?

### <a id="form-alimentacao-leitura"></a>Formulário: alimentação mostra as metas só para leitura
- **Decidido:** `Valor por registro` e `Unidade` somem. Os cartões `Meta mínima` e `Meta ideal` mostram, só para leitura, a meta de kcal de `nutrition_goal` e a mínima (80%), ou `—` sem meta. `habit.goal_min` e `goal_ideal` ficam nulos (D5).
- **Onde:** `docs/telas/formulario-de-habito.md` (Em aberto: P-F7).
- **Pergunta:** onde o usuário edita a meta de kcal e as de macros? (Ver [`alimentacao-editar-metas`](#alimentacao-editar-metas).)

### <a id="form-hidratacao-fixa"></a>Formulário: hidratação e alimentação com mecanismo fixo
- **Decidido:** `Valor por registro` de hidratação abre com 250 ml, a meta ideal com 3000 e a mínima vazia (= ideal, D3). Água e alimentação têm mecanismo e unidade fixos (o cartão de mecanismo mostra só o escolhido, com cadeado), porque os registros de água e refeição dependem deles.
- **Onde:** `docs/telas/formulario-de-habito.md` (Em aberto: P-F8), `ui/screens/formulario-de-habito.slint:37`, `ui/screens/formulario-de-habito.slint:1312`, `crates/ritmo-domain/src/habit_form.rs:316`.
- **Pergunta:** confirmar o mecanismo fixo e os valores iniciais da hidratação?

### <a id="form-validacoes"></a>Formulário: validações e textos de erro
- **Decidido:** Mensal sem dia: `Escolha ao menos um dia do mês.` Término antes do início: `O término não pode ser antes do início.` Valor por registro ou meta mínima menor ou igual a zero: `Informe um valor maior que zero.` Unidade vazia: `Informe a unidade.` Meta ideal vazia ou zero: `Informe a meta ideal.` (exceto checkbox, subtarefas e alimentação). Horário inválido: `Use o formato HH:MM.` Data inválida: `Use o formato dd/mm/aaaa.` Dia do mês fora de 1 a 31: `Informe um dia de 1 a 31.` Mínima de subtarefas acima do número de exercícios: `A meta mínima não pode passar da ideal.`
- **Onde:** `docs/telas/formulario-de-habito.md` (Em aberto: P-F9), `docs/dominio/programacao.md` (Em aberto: validação de `month_days`).
- **Pergunta:** confirmar as regras e os textos?

### <a id="form-erros"></a>Formulário: como os erros aparecem
- **Decidido:** borda `missed` no campo e texto em `missed` embaixo. Todos os erros aparecem de uma vez, a tela rola até a seção do primeiro, e a linha `Corrija os campos destacados.` fica sempre à vista acima dos botões do rodapé. Um hábito por tipo (`Já existe um hábito de hidratação.` / `de alimentação.`) e erro de armazenamento aparecem nessa linha. Nada grava com erro.
- **Onde:** `docs/telas/formulario-de-habito.md` (Em aberto: P-F10), `crates/ritmo-ui/src/screens/formulario_de_habito.rs:537`.
- **Pergunta:** confirmar o resumo `Corrija os campos destacados.` e a rolagem até o primeiro erro?

### <a id="form-mudar-mecanismo"></a>Formulário: mudar o mecanismo de um hábito com histórico
- **Decidido:** permitido; os registros ficam como estão. Fora do mecanismo de subtarefas, as subtarefas existentes continuam gravadas (com os registros); as digitadas e abandonadas não viram configuração. As metas ficam como estão. Água e alimentação não mudam de tipo.
- **Onde:** `docs/telas/formulario-de-habito.md` (Em aberto: P-F12), `crates/ritmo-domain/src/habit_form.rs:492`, `crates/ritmo-app/src/usecases/habits.rs:9`.
- **Pergunta:** permitir a troca de mecanismo com histórico (como hoje), ou bloquear, ou avisar?

### <a id="form-descartar-sem-confirmar"></a>Formulário: ✕ e voltar descartam sem confirmar
- **Decidido:** ✕ e o voltar do Android saem do Formulário sem confirmar, descartando as alterações.
- **Onde:** `docs/telas/formulario-de-habito.md` (Em aberto: P-F13), `docs/telas/navegacao.md` (Em aberto; Decisões provisórias: "Fechar o Formulário com alterações").
- **Pergunta:** pedir confirmação ao sair com alterações não salvas?

### <a id="form-salvar-template"></a>Formulário: `Salvar template`
- **Decidido:** exige formulário válido, grava só o template (nome e descrição do hábito; snapshot da configuração e das subtarefas) e volta para Hábitos. Não cria o hábito e não olha D4 (o tipo só é checado ao usar o template).
- **Onde:** `docs/telas/formulario-de-habito.md` (Em aberto: P-F14), `crates/ritmo-ui/src/screens/formulario_de_habito.rs:356`.
- **Pergunta:** o template deve pedir um nome próprio? Salvar template deve voltar a Hábitos?

### <a id="form-icones-cores"></a>Formulário: ícones e cores
- **Decidido:** `habit.icon` guarda o nome do arquivo sem `.svg`. Halter é `cat-workout`, Chama `flame`, Coração `heart`, Alvo `cat-generic`, Raio `zap`, Cronômetro `timer`. `heart`, `zap` e `timer` são arquivos novos em `assets/icons`. O ícone e a cor iniciais de um tipo seguem o seed. Se o ícone do hábito não é um dos seis (ex.: `cat-sleep`), nenhum fica selecionado. Os índices de cor seguem `habit-color-picker` (`Rosa` = 6), gravados em `habit.color_index`. O círculo selecionado ganha anel e check.
- **Onde:** `docs/telas/formulario-de-habito.md` (Em aberto: P-F16, Cores), `docs/design-system/tipografia-e-icones.md` (Ícones, seletor do formulário), `crates/ritmo-domain/src/habit_form.rs:28`.
- **Pergunta:** confirmar o mapeamento dos seis ícones e os três arquivos novos?

### <a id="form-categoria-tipo"></a>Formulário: categoria e tipo
- **Decidido:** o `kind` fica fixo pelo cartão do sheet (ou pelo hábito, na edição). O chip de categoria muda só `category`, sem mexer em ícone nem cor. O cabeçalho mostra `Tipo: <categoria>`.
- **Onde:** `docs/telas/formulario-de-habito.md` (Em aberto: P-F15).
- **Pergunta:** o chip de categoria deve também trocar ícone e cor?

### <a id="sheet-usar-template"></a>Sheet Novo hábito: `Usar template` abre a aba Hábitos
- **Decidido:** o texto do design (`Rotinas salvas por você`) fica como está e o toque fecha o sheet e abre a aba Hábitos (limpa a pilha). Rolar até a seção Templates e a lista de templates embutidos ficam por conta da tela Hábitos.
- **Onde:** `docs/telas/sheet-novo-habito.md` (Em aberto: P-S4), `docs/telas/navegacao.md` (Decisões provisórias: "`Usar template` no sheet Novo hábito"), `ui/screens/sheet-novo-habito.slint:275`.
- **Pergunta:** `Usar template` deve só abrir Hábitos, ou rolar até a seção Templates?

## <a id="area-treino"></a>Treino

### <a id="treino-sequencia"></a>Treino: `Sequência mantida · N dias`
- **Decidido:** `N` é a sequência atual calculada pelo domínio (`today::streaks`): inclui hoje só se hoje cumpriu (no seed, concluir o Upper Body mostra `12 dias`). Com `N = 0` a linha some; com `N = 1` o texto é `1 dia`. O `.dc.html` fixa 13 (12 mais hoje).
- **Onde:** `docs/telas/treino.md` (Em aberto: T1), `crates/ritmo-ui/src/screens/treino.rs:8`.
- **Pergunta:** o texto muda quando hoje ainda não cumpriu a sequência (por exemplo `Mantenha sua sequência`)?

### <a id="treino-auto-complete-desligado"></a>`auto_complete` desligado
- **Decidido:** com `auto_complete = 0` marcar todos os exercícios não conclui. O estado vem do domínio (5 de 5 fica parcial, com a mínima atingida). O texto auxiliar `O hábito conclui sozinho…` some e só a conclusão manual conclui (banner `manualmente`, botão `Desfazer conclusão manual`). Com anel cheio pela contagem, selo `Em andamento` e botão primário.
- **Onde:** `docs/telas/treino.md` (Estados; Em aberto: T2), `docs/dominio/subtarefas-e-dependencias.md` (Em aberto: item 1, caso 10), `crates/ritmo-ui/src/screens/treino.rs:8`.
- **Pergunta:** com `auto_complete` desligado, só a conclusão manual conclui?

### <a id="treino-marcadores-series"></a>Treino: marcadores de séries
- **Decidido:** não são marcáveis. A quantidade é o inteiro inicial de `subtask.detail` no formato `N séries` (`4 séries × 10 · 60 kg` vale 4; aceita `série`, espaços e caixa alta); sem esse padrão (`3 × 45 s`), sem marcadores. Teto de 12 marcadores por exercício (`MAX_SERIES_MARKERS`). O schema não tem coluna para séries.
- **Onde:** `docs/telas/treino.md` (Estrutura; Em aberto: T3), `docs/dados/banco.md` (lacuna 5), `crates/ritmo-domain/src/subtasks.rs:167`, `crates/ritmo-domain/src/subtasks.rs:172`.
- **Pergunta:** os marcadores devem ser marcáveis (com armazenamento)? O teto de 12 serve? O número de séries deve ter campo próprio no Formulário?

### <a id="treino-observacoes"></a>Treino: card de Observações
- **Decidido:** é o `habit_log.note` de hoje, só leitura (nota só de espaços conta como vazia). Sem nota, o card some. Nenhuma tela edita `habit_log.note` hoje.
- **Onde:** `docs/telas/treino.md` (Estrutura; Estados; Em aberto: T4).
- **Pergunta:** onde a nota do dia nasce e como se edita?

### <a id="treino-sessoes-anteriores"></a>Treino: Sessões anteriores
- **Decidido:** até 4 dias anteriores a hoje com ao menos uma subtarefa marcada, do mais recente ao mais antigo (dia só com conclusão manual não é sessão). Data `Segunda, 23 nov`. Duração em minutos inteiros (trunca); uma só subtarefa ou menos de 1 min vira `—`. Texto `todas as séries` se todas as subtarefas foram feitas, senão `N de M exercícios` (o `rosca pulada` do `.dc.html` não existe: não há exercício pulado no schema). Um ponto por exercício, na cor de treino se feito, e `N/M` à direita. Sem sessões, o card some. M é o total atual de subtarefas.
- **Onde:** `docs/telas/treino.md` (Estrutura; Estados; Em aberto: T5), `docs/dominio/subtarefas-e-dependencias.md` (Em aberto: item 2), `crates/ritmo-app/src/usecases/workout.rs:24`.
- **Pergunta:** confirmar 4 sessões e o texto `N de M exercícios`? Exercício pulado precisa existir no schema?

### <a id="treino-bloqueado"></a>Treino: hábito bloqueado por dependência
- **Decidido:** não tratado nesta tela. Os exercícios continuam marcáveis.
- **Onde:** `docs/telas/treino.md` (Estados; Em aberto: T6), `docs/dominio/subtarefas-e-dependencias.md` (Em aberto: item 4).
- **Pergunta:** com o treino bloqueado, os exercícios ficam desabilitados?

### <a id="treino-selo-zero"></a>Treino: selo com 0 exercícios
- **Decidido:** o selo mostra `Em andamento` sempre que não está concluído, inclusive com 0/N, como o `.dc.html`.
- **Onde:** `docs/telas/treino.md` (Em aberto: T7).
- **Pergunta:** com 0 exercícios o selo deve ser `Pendente`?

## <a id="area-hidratacao"></a>Hidratação

### <a id="hidratacao-snackbar"></a>Hidratação: snackbar de adição
- **Decidido:** o snackbar só aparece depois de uma adição (botão rápido ou `Adicionar`), no fluxo da tela (empurra o conteúdo), como no `.dc.html`. Sem timer: some ao desfazer, ao apagar um item da lista e ao sair da tela. `Desfazer` apaga exatamente a linha criada (`entry_id`), não "a última por horário". O erro de armazenamento aparece no snackbar, sem `Desfazer`.
- **Onde:** `docs/telas/hidratacao.md` (Em aberto: H1), `crates/ritmo-ui/src/screens/hidratacao.rs:7`, `ui/screens/hidratacao.slint:8`.
- **Pergunta:** o snackbar deve sumir sozinho após alguns segundos, e flutuar sobre o conteúdo?

### <a id="hidratacao-editar-meta"></a>Hidratação: `Meta 3 L` abre o Formulário
- **Decidido:** o botão abre o Formulário em edição do hábito de hidratação (`Nav.open-form-edit`). A meta mostrada é `goal_ideal` (`Meta 3 L`, `Meta 2,4 L`). Não há editor próprio. Sem o hábito cadastrado, o botão some.
- **Onde:** `docs/telas/hidratacao.md` (Interações; Em aberto: H3), `ui/screens/hidratacao.slint:373`.
- **Pergunta:** a meta deve ser editada num editor próprio da tela, ou pelo Formulário?

### <a id="hidratacao-proximo-lembrete"></a>Hidratação: `Próximo lembrete`
- **Decidido:** é o próximo horário de hoje depois de agora, entre os que o app de fato dispararia (lembrete ligado, chave geral, `only_if_pending`, não perturbe, janela do intervalo da D7). Sem lembrete, ou sem disparo que sobre hoje, a caixa some. Nunca mostra o de amanhã nem `Sem lembretes`.
- **Onde:** `docs/telas/hidratacao.md` (Em aberto: H4), `crates/ritmo-app/src/usecases/water.rs:139`.
- **Pergunta:** a caixa deve mostrar o primeiro lembrete de amanhã quando acabaram os de hoje?

### <a id="hidratacao-unidade-oz"></a>Hidratação: oz só nos totais
- **Decidido:** só a exibição de totais e da meta (`Consumido`, `de ... ·`, `Restante`, `Meta ...`, `Média diária`) segue `unit.water`. Os blocos (`+100 ml`...), o campo (`ml`), os registros da lista e o snackbar continuam em ml; o valor digitado é gravado como ml.
- **Onde:** `docs/telas/hidratacao.md` (Em aberto: H5), `docs/dominio/hidratacao.md` (Em aberto).
- **Pergunta:** os blocos, o campo e a lista também devem seguir a unidade em oz?

### <a id="hidratacao-meta-superada"></a>Hidratação: meta superada
- **Decidido:** o texto mostra a % real (`117%`) e o rótulo de acessibilidade também. O copo para em 100% e `Restante` vira `Meta atingida`.
- **Onde:** `docs/telas/hidratacao.md` (Em aberto: H6), `docs/dominio/hidratacao.md` (Em aberto), `crates/ritmo-domain/src/water.rs:167`, `crates/ritmo-domain/src/water.rs:601`, `crates/ritmo-app/src/usecases/water.rs:44`.
- **Pergunta:** a % deve passar de 100 ou parar em 100%?

### <a id="hidratacao-dias-sem-registro"></a>Hidratação: dia sem registro na evolução e na média
- **Decidido:** dia sem nenhum registro não tem barra (lacuna) e fica fora da média; nunca vira zero. `Média diária` é a média dos totais dos dias com registro, em litros com uma casa; sem nenhum dia, `—`. `Semana` é 7 dias terminando hoje; `Mês`, 30 dias. `Meta cumprida` é `X de 7 dias` ou `X de 30 dias` (dias com total na meta ideal ou acima). Escala: 120% da meta ideal, ou o dia mais alto se passar disso. A média de ml é arredondada ao ml mais próximo.
- **Onde:** `docs/telas/hidratacao.md` (Em aberto: H7), `docs/dominio/hidratacao.md` (Em aberto), `crates/ritmo-domain/src/water.rs:198`, `crates/ritmo-domain/src/water.rs:649`, `crates/ritmo-app/src/usecases/water.rs:159`.
- **Pergunta:** confirmar que dia sem registro fica de fora da média, e as janelas de 7 e 30 dias?

### <a id="hidratacao-entrada"></a>Hidratação: entrada numérica e passo
- **Decidido:** oz digitado vira ml inteiro arredondado ao mais próximo (8 oz = 237 ml); resultado menor que 1 ml é rejeitado. Os botões rápidos ficam em ml (100, 250, 500, 1000) e só o rótulo é convertido. O toque inline usa `habit.step_value` quando for pelo menos 1, senão 250 ml. A quantidade digitada ignora tudo que não é dígito; vazio ou zero não grava; número que não cabe em `i64` é `AmountTooLarge`. Sem teto menor.
- **Onde:** `docs/dominio/hidratacao.md` (Em aberto: itens 1 e 3, entrada numérica), `crates/ritmo-domain/src/water.rs`.
- **Pergunta:** confirmar o arredondamento de oz e que não há teto para a quantidade digitada?

### <a id="hidratacao-medidas"></a>Hidratação: medidas e tokens novos
- **Decidido:** o botão de desfazer de cada item tem área tocável de 44×44 (o `.dc.html` desenha 40×40). Os tokens do copo (`vessel-*`), do gráfico (`water-chart-*`), `type-display-m` (32/600) e as cores derivadas da categoria (`water-light`, `water-bar-below`, `water-bar-today`, `water-mark`) são todos novos em `ui/theme.slint` e marcados PROVISÓRIO. A gota dos blocos cresce com o volume (`water-drop-size`: 16, 18, 21, 24).
- **Onde:** `docs/telas/hidratacao.md` (Em aberto: H2; Diferenças de medida e de token), `docs/design-system/tokens.md` (Divergências, item 1), `ui/theme.slint:278`.
- **Pergunta:** aceitar as medidas e os tokens novos da Hidratação?

## <a id="area-alimentacao"></a>Alimentação e Nova refeição

### <a id="alimentacao-editar-metas"></a>Alimentação: `Editar metas` oculto
- **Decidido:** o link `Editar metas` fica oculto, sem destino. O `.dc.html` leva ao Formulário de hábito, que não tem campos de macronutrientes (as metas vivem em `nutrition_goal`). A tabela de `navegacao.md` ainda diz que o link abre o Formulário em edição do hábito de Alimentação; a tela não o mostra.
- **Onde:** `docs/telas/alimentacao.md` (Estrutura; Interações; Em aberto: A1), `docs/telas/navegacao.md` (Em aberto; Decisões provisórias: "`Editar metas`"), `ui/screens/alimentacao.slint:9`.
- **Pergunta:** qual é o destino de `Editar metas` e onde o usuário edita a meta de kcal e as de macros?

### <a id="alimentacao-planejadas"></a>Alimentação: sem `de 4 planejadas`
- **Decidido:** `Refeições` mostra só a contagem do dia (`3`). Não existe "refeições planejadas" no schema nem no Formulário. A lista de Hábitos também mostra `Diário · 4 refeições`.
- **Onde:** `docs/telas/alimentacao.md` (Estrutura; Em aberto: A2).
- **Pergunta:** de onde vem a contagem planejada, ou fica só a do dia?

### <a id="alimentacao-nota-cobertura"></a>Alimentação: nota de nutriente fora do total
- **Decidido:** `Informadas em 2 de 3 refeições. Fora deste total: Lanche.` Com várias refeições de fora: `Lanche e Jantar.` e `Lanche, Ceia e Jantar.` (nomes na ordem de horário; nomes iguais ficam repetidos). O design traz `O lanche não entra neste total.`. O domínio entrega os ids de todas as refeições que ficaram de fora (`omitted_meals`).
- **Onde:** `docs/telas/alimentacao.md` (Estrutura; Em aberto: A3), `docs/dominio/alimentacao.md` (Em aberto: item 5), `crates/ritmo-domain/src/nutrition.rs:595`.
- **Pergunta:** confirmar o texto da nota e a lista de nomes?

### <a id="alimentacao-kcal-ausente"></a>Alimentação: dia ou refeição sem kcal, e sem meta
- **Decidido:**
  - Refeição sem kcal: `—` à direita do cartão, sem unidade.
  - Dia sem nenhuma kcal informada: centro do anel `—`, `Restam` `—` e anel vazio. Zero digitado conta como informado (`0` e `Restam` com a meta inteira).
  - Sem meta de kcal: centro do anel só com a unidade, `Restam` `—`, anel vazio, sem linha de meta no gráfico.
  - Função `kcal_ring(total, meta)`.
- **Onde:** `docs/telas/alimentacao.md` (Estados; Em aberto: A4, A14), `docs/dominio/alimentacao.md` (Em aberto: A4 e A6), `docs/dados/banco.md` (lacuna 9).
- **Pergunta:** confirmar `—` para kcal ausente, e o desenho do anel sem meta?

### <a id="alimentacao-acima-da-meta"></a>Alimentação: acima da meta de kcal
- **Decidido:** `Restam` `0 kcal` e anel cheio (A6). A barra tracejada de hoje no gráfico dos 7 dias usa a cor de gorduras quando passou da meta (A17). Não há teto: 3.500 kcal para meta de 2.400 conta como concluído.
- **Onde:** `docs/telas/alimentacao.md` (Estados; Em aberto: A6, A17), `docs/dominio/estado-do-habito.md` (Em aberto: item 5).
- **Pergunta:** passar da meta deve ter outro visual ou outro estado do hábito?

### <a id="alimentacao-donut-incompleto"></a>Alimentação: donut com macro ausente
- **Decidido:** o donut usa os macros informados sobre a soma deles. Macro ausente aparece `—` na legenda e não tem fatia. Sem nenhum macro (ou soma 0), o card `Distribuição` some (`macro_distribution`).
- **Onde:** `docs/telas/alimentacao.md` (Em aberto: A5), `docs/dominio/alimentacao.md` (Em aberto: item 1), `crates/ritmo-domain/src/nutrition.rs:322`.
- **Pergunta:** a distribuição deve dividir só entre os macros informados, ou o card some se faltar algum?

### <a id="alimentacao-data-historico-sem-acao"></a>Alimentação: data e Histórico sem ação
- **Decidido:** o botão de data só exibe `Hoje, <d> <mês>`, sem ação, e a tela é só de hoje. As linhas do Histórico não têm ação (a seta fica só como forma). Seletor de data, título `Refeições de hoje` em outro dia e criar ou editar em dia passado ou futuro seguem em aberto.
- **Onde:** `docs/telas/alimentacao.md` (Estrutura; Interações; Em aberto: A7), `ui/screens/alimentacao.slint:179`, `ui/screens/alimentacao.slint:614`.
- **Pergunta:** a tela deve ter seletor de data e abrir um dia do Histórico?

### <a id="alimentacao-historico"></a>Alimentação: janela e resumo do Histórico
- **Decidido:** os dias dos 7 anteriores a hoje (janela de calendário, sem hoje) que têm refeição, do mais recente ao mais antigo. Resumo: `N refeições` e até dois entre P, C, G e F, nessa ordem, só os informados no dia (`P 138 g · C 240 g`); total de kcal do dia ou `—` (`meal_history`). Sem dia com refeição, o card some (A15). Alternativa não escolhida: os 7 últimos dias com refeição.
- **Onde:** `docs/telas/alimentacao.md` (Em aberto: A8, A15), `docs/dominio/alimentacao.md` (Em aberto: A8), `crates/ritmo-domain/src/nutrition.rs:556`, `crates/ritmo-domain/src/nutrition.rs:730`.
- **Pergunta:** a janela é de 7 dias de calendário, ou dos 7 últimos dias com refeição?

### <a id="alimentacao-adicionar-um-toque"></a>Alimentação: `+ Adicionar` com um toque
- **Decidido:** a refeição salva entra com a hora atual (passada por quem chama), sem snackbar. O botão tem 44 de altura (o desenho tem 36). A tela recarrega. Sem o hábito de alimentação, abre a criação dele (D4). Gerenciar refeições salvas (renomear, excluir) segue fora.
- **Onde:** `docs/telas/alimentacao.md` (Interações; Em aberto: A9), `docs/dominio/alimentacao.md` (Em aberto: item 4), `crates/ritmo-domain/src/nutrition.rs:537`.
- **Pergunta:** o `+ Adicionar` deve mostrar snackbar com `Desfazer`? Falta uma tela para gerenciar refeições salvas?

### <a id="alimentacao-cartao-salva"></a>Alimentação: cartão de refeição salva
- **Decidido:** o subtítulo é `420 kcal · N nutrientes`, com N os nutrientes informados além de kcal (`1 nutriente`); sem kcal, `N nutrientes`; só kcal, `640 kcal` (`saved_meal_summary`). O `.dc.html` e o seed contam kcal entre os nutrientes (`Café padrão` = `4 nutrientes`); pela regra a tela mostra `420 kcal · 3 nutrientes`. A descrição vem de `meal.description` (porta `meal_descriptions`); só o seed a preenche e nenhuma tela a edita, então refeições criadas no app não têm a linha.
- **Onde:** `docs/telas/alimentacao.md` (Em aberto: A10, A18), `docs/dominio/alimentacao.md` (Em aberto: A10), `crates/ritmo-domain/src/nutrition.rs:615`.
- **Pergunta:** o N deve incluir kcal (como o design)? O Sheet Nova refeição deve ter campo de descrição?

### <a id="alimentacao-ultimos-7-dias"></a>Alimentação: gráfico dos últimos 7 dias
- **Decidido:** 7 dias terminando hoje. Dia sem kcal informada fica sem barra e fora da média. A média só conta os dias fechados (sem hoje) com kcal informada; sem nenhum, `Média —` (`kcal_week`). Escala: a meta vezes 7/6 (2.400 vira 2.800) ou o maior dia, o que for maior.
- **Onde:** `docs/telas/alimentacao.md` (Em aberto: A11), `docs/dominio/alimentacao.md` (Em aberto: A11), `crates/ritmo-domain/src/nutrition.rs:652`.
- **Pergunta:** a média deve incluir hoje?

### <a id="alimentacao-nutrientes-registrados"></a>Alimentação: quais nutrientes aparecem
- **Decidido:** só proteínas, carboidratos, gorduras e fibras (as que têm cor no design); sódio e açúcar não aparecem na tela nem nos chips. Nutriente sem meta em `nutrition_goal`: só o valor (`52 g`), sem `/ meta` e sem barra. Sem nenhum dos quatro informado, o card some. `sodium` e `sugar` seguem a mesma regra de totais e médias e só têm meta se houver linha em `nutrition_goal`.
- **Onde:** `docs/telas/alimentacao.md` (Em aberto: A12), `docs/dominio/alimentacao.md` (Em aberto: item 6).
- **Pergunta:** sódio e açúcar devem aparecer no resumo do dia?

### <a id="alimentacao-listas-vazias"></a>Alimentação: listas vazias
- **Decidido:** sem refeição salva, a seção `Refeições salvas` some. Sem refeição hoje, só a linha `Adicionar refeição`. Dia sem refeições: anel vazio com `—`, `Refeições` `0`, os cards `Nutrientes registrados` e `Distribuição` somem (não se inventam zeros). Histórico vazio: o card some.
- **Onde:** `docs/telas/alimentacao.md` (Estados; Em aberto: A13, A15), `crates/ritmo-ui/src/screens/alimentacao.rs:10`.
- **Pergunta:** o dia sem refeições deve ter um texto de apoio (`Nenhuma refeição hoje`)?

### <a id="alimentacao-chips-grade"></a>Alimentação: chips em grade de três
- **Decidido:** os chips de nutriente informado quebram em grade de três por linha (dois se a largura útil for menor que 262 px), porque o Slint não tem layout com quebra automática por conteúdo.
- **Onde:** `docs/telas/alimentacao.md` (Em aberto: A16).
- **Pergunta:** aceitar a grade fixa de três chips por linha?

### <a id="alimentacao-numeros-rotulos"></a>Alimentação: números, rótulos e tokens
- **Decidido:** `meta 2.400` sem unidade, como no design. O rótulo do gráfico passa de 10 para 11 (`Theme.type-micro` em negrito; o design usa 10/700, fora da escala). Botão de data de 40 (`Theme.date-button-height`). Tokens novos em `ui/theme.slint`: `kcal-ring`, `donut-*`, `swatch*`, `meal-*`, `week-*`, `history-row-height`, `add-row-height`, `saved-card-width`, `tag-radius`, `goal-line`, `type-figure`.
- **Onde:** `docs/telas/alimentacao.md` (Em aberto: A19), `docs/design-system/tokens.md` (Divergências, item 1), `ui/theme.slint:312`.
- **Pergunta:** aceitar as medidas e os tokens novos da Alimentação?

### <a id="food-soft-hex-proprio"></a>`food-soft` e `food-text` com hex próprio
- **Decidido:** `food-soft` e `food-text` (fundo e texto do `+ Adicionar` da refeição salva) são hex próprios em `ui/theme.slint`, tirados do `.dc.html` (`alimS` e `alimT`). A D12 manda derivar tons de categoria da cor da categoria com alpha (como na água).
- **Onde:** `ui/theme.slint:315`, `ui/theme.slint:316`, `ui/screens/alimentacao.slint:511`, `ui/screens/alimentacao.slint:528`, `docs/design-system/tokens.md` (Divergências, item 1), `docs/decisoes.md` (D12).
- **Pergunta:** derivar `food-soft` e `food-text` de `category-soft(Category.food)` (D12), ou manter os hex próprios?

### <a id="alimentacao-medias-periodo"></a>Alimentação: dias do período nas médias
- **Decidido:** em "informado em X de N dias", N é o número de dias do período até hoje, inclusive. Dias futuros não entram no denominador (`PeriodAverage::days_in_period`).
- **Onde:** `docs/dominio/alimentacao.md` (Em aberto: item 2), `crates/ritmo-domain/src/nutrition.rs:251`.
- **Pergunta:** hoje deve entrar em N antes de o dia acabar?

### <a id="nova-refeicao-textos"></a>Sheet Nova refeição: textos sem design
- **Decidido:** `Editar refeição`, `Salvar`, `Excluir refeição`, `Informe o nome`, `Horário inválido`, `Valor inválido`, `Remover <nutriente>` (rótulo de acessibilidade do ✕) e `HH:MM` (placeholder do horário) não estão no design.
- **Onde:** `docs/telas/sheet-nova-refeicao.md` (Textos exatos), `crates/ritmo-domain/src/nutrition.rs:766`, `ui/screens/sheet-nova-refeicao.slint:9`, `crates/ritmo-ui/src/screens/sheet_nova_refeicao.rs:9`.
- **Pergunta:** confirmar esses textos?

### <a id="nova-refeicao-validacao"></a>Sheet Nova refeição: validação (S1, S2)
- **Decidido:** nome obrigatório (sem espaços nas pontas). Horário `HH:MM` de 00:00 a 23:59 (`H:MM` também vale). Nutriente aceita vírgula ou ponto como decimal e deve ser maior ou igual a zero. O erro do nome só aparece depois de o usuário mexer no campo, e o botão primário fica desabilitado enquanto houver erro. Refeição sem nenhum nutriente pode ser gravada só com nome e horário (S2).
- **Onde:** `docs/telas/sheet-nova-refeicao.md` (Em aberto: S1, S2), `crates/ritmo-domain/src/nutrition.rs:777`, `crates/ritmo-domain/src/nutrition.rs:787`, `crates/ritmo-domain/src/nutrition.rs:835`, `crates/ritmo-app/src/usecases/nutrition.rs:7`.
- **Pergunta:** o nome deve ser obrigatório? Refeição sem nutriente é válida?

### <a id="nova-refeicao-valores-iniciais"></a>Sheet Nova refeição: valores iniciais (S3)
- **Decidido:** nome vazio, horário atual do relógio do app, data de hoje (o sheet não conhece o dia mostrado da Alimentação, que só existe para hoje). O `.dc.html` abre com `Jantar`, `20:00` e valores de exemplo.
- **Onde:** `docs/telas/sheet-nova-refeicao.md` (Em aberto: S3), `crates/ritmo-app/src/usecases/nutrition.rs:272`.
- **Pergunta:** confirmar a abertura vazia?

### <a id="nova-refeicao-salvar-reutilizavel"></a>Sheet Nova refeição: salvar como reutilizável (S4)
- **Decidido:** o checkbox abre desmarcado (o `.dc.html` abre marcado). Com o nome de uma refeição salva que já existe, cria outra, sem sobrescrever nem avisar. A refeição é gravada antes da salva.
- **Onde:** `docs/telas/sheet-nova-refeicao.md` (Em aberto: S4), `crates/ritmo-app/src/usecases/nutrition.rs:327`.
- **Pergunta:** o checkbox abre marcado ou desmarcado? Nome repetido deve avisar ou sobrescrever?

### <a id="nova-refeicao-edicao"></a>Sheet Nova refeição: modo edição (S5)
- **Decidido:** título `Editar refeição`, botão `Salvar`, `Excluir refeição` sem confirmação extra. A prévia desconta o kcal antigo da refeição editada. Campo esvaziado apaga a linha. A data e a origem (`saved_meal_id`) não mudam. A opção de reutilizável continua disponível.
- **Onde:** `docs/telas/sheet-nova-refeicao.md` (Em aberto: S5), `crates/ritmo-app/src/usecases/nutrition.rs:282`, `crates/ritmo-domain/src/nutrition.rs:900`.
- **Pergunta:** `Excluir refeição` deve pedir confirmação?

### <a id="nova-refeicao-outro-nutriente"></a>Sheet Nova refeição: `Outro nutriente` (S6)
- **Decidido:** acrescenta o próximo extra do catálogo ainda não adicionado (sódio, depois açúcar). Cada extra tem ✕ de 44; remover esvazia o valor. O link some sem extras. Extra com valor na refeição editada ou na salva já aparece. Cor do açúcar: `text-muted` (o `.dc.html` só colore o sódio).
- **Onde:** `docs/telas/sheet-nova-refeicao.md` (Em aberto: S6), `crates/ritmo-domain/src/nutrition.rs:876`.
- **Pergunta:** o usuário deve escolher o nutriente extra, em vez de seguir a ordem do catálogo?

### <a id="nova-refeicao-teclado"></a>Sheet Nova refeição: teclado e rolagem (S8)
- **Decidido:** o conteúdo rola (`Flickable`) e o rodapé fica fixo. O comportamento com o teclado do Android não foi testado em aparelho.
- **Onde:** `docs/telas/sheet-nova-refeicao.md` (Em aberto: S8), `ui/screens/sheet-nova-refeicao.slint:372`.
- **Pergunta:** validar em aparelho antes de liberar?

### <a id="nova-refeicao-chip-salva"></a>Sheet Nova refeição: chip de refeição salva (S9)
- **Decidido:** o toque copia nome e nutrientes (ausente fica vazio), marca o chip e grava `saved_meal_id` na refeição criada. Tocar de novo copia de novo. Vale o §6.6, não o `.dc.html` (que só marca o chip).
- **Onde:** `docs/telas/sheet-nova-refeicao.md` (Em aberto: S9).
- **Pergunta:** confirmar o §6.6 (copia os valores ao tocar)?

### <a id="nova-refeicao-previa"></a>Sheet Nova refeição: prévia só de calorias (S10)
- **Decidido:** a prévia só soma calorias. `Calorias` vazio ou inválido: total atual sem acréscimo. Sem meta de kcal: só o total e a barra some. A barra para em cheio acima da meta.
- **Onde:** `docs/telas/sheet-nova-refeicao.md` (Estrutura; Em aberto: S10), `crates/ritmo-app/src/usecases/nutrition.rs:284`, `crates/ritmo-domain/src/nutrition.rs:905`, `ui/theme.slint:355` (`meal-preview-opacity`, 0,45, token novo da camada "com esta refeição").
- **Pergunta:** confirmar que a prévia mostra só calorias?

### <a id="nova-refeicao-previa-sem-kcal"></a>Prévia da Nova refeição mostra `0 / 2.400 kcal` sem kcal no dia
- **Decidido:** quando o dia não tem kcal informada, a prévia do sheet mostra `0 / 2.400 kcal`, porque `kcal_before` é `f64` (0 sem nenhuma kcal informada). A tela Alimentação mostra `—` nesse caso (A4).
- **Onde:** `crates/ritmo-ui/src/screens/sheet_nova_refeicao.rs:188`, `crates/ritmo-ui/src/screens/sheet_nova_refeicao.rs:371`, `crates/ritmo-app/src/usecases/nutrition.rs:283`, `crates/ritmo-app/src/usecases/nutrition.rs:300`, `docs/telas/alimentacao.md` (Em aberto: A4), `docs/telas/sheet-nova-refeicao.md` (Estrutura: prévia).
- **Pergunta:** passar `kcal_before` para `Option` e mostrar `—` quando o dia não tem kcal?

### <a id="nova-refeicao-kj"></a>Energia em kJ: conversão sem arredondar
- **Decidido:** com `unit.energy` em kJ, o campo de calorias, a prévia e o rótulo usam kJ. O valor digitado é convertido para kcal (`kJ / 4,184`) sem arredondar, o que preserva a ida e volta. Ao editar, o kcal gravado aparece em kJ com até 2 casas, então gravar sem mexer pode mudar o kcal em até 0,002.
- **Onde:** `docs/telas/sheet-nova-refeicao.md` (Em aberto: kJ), `docs/dominio/alimentacao.md` (Em aberto: item 3).
- **Pergunta:** arredondar o kcal gravado (por exemplo, a uma casa) para a edição não alterar o valor?

## <a id="area-calendario"></a>Calendário

### <a id="calendario-parcial-pendente"></a>Calendário: parcial e pendente no mês
- **Decidido:** vale o DESIGN.md §3 na grade do Mês, na matriz da Semana e na legenda: parcial com borda `partial` e meio preenchimento; pendente com borda `text-muted`. A grade do `.dc.html` (parcial com fundo suave, pendente com borda `line`) é ignorada.
- **Onde:** `docs/telas/calendario.md` (Em aberto: P21), `docs/design-system/estados-visuais.md`, `ui/screens/calendario.slint`.
- **Pergunta:** confirmar o DESIGN.md sobre o `.dc.html` nesse ponto?

### <a id="calendario-metas-cumpridas"></a>Calendário: `Metas cumpridas` e `N de M dias`
- **Decidido:** o selo `Metas cumpridas` é o estado agregado concluído (dia perfeito, meta ideal). No subtítulo do mês, N é o número de dias do mês até ontem com metas cumpridas (meta mínima, §6.3) e M é o número de dias até ontem que não são neutros. Hoje entra em N e em M só se já cumpriu. Sem dia fechado, `Sem dias fechados`; com M = 1, singular (`1 de 1 dia com metas cumpridas`). Regra: `goals_met_count`.
- **Onde:** `docs/telas/calendario.md` (Em aberto: P22), `crates/ritmo-domain/src/calendar.rs:5`, `crates/ritmo-ui/src/screens/calendario.rs:260`, `crates/ritmo-ui/src/screens/calendario.rs:367`.
- **Pergunta:** o selo `Metas cumpridas` deve usar a meta ideal (como hoje) e o `N de M` a mínima? Hoje entra?

### <a id="calendario-linhas-semana"></a>Calendário: linhas da Semana
- **Decidido:** uma linha por hábito, sem agrupar treinos. Só entram hábitos programados em algum dia da semana. Ordem: por horário, depois pela ordem manual, sem horário no fim. A lista do card segue a mesma ordem.
- **Onde:** `docs/telas/calendario.md` (Em aberto: P23), `crates/ritmo-app/src/usecases/calendar.rs:8`.
- **Pergunta:** confirmar a ordem e a linha por hábito?

### <a id="calendario-outros-meses"></a>Calendário: dias de outros meses na grade
- **Decidido:** a grade do Mês tem semanas inteiras (4 a 6 linhas), com os dias do mês anterior e do seguinte a 55% de opacidade e o estado real do dia. Esses dias não são selecionáveis.
- **Onde:** `docs/telas/calendario.md` (Estrutura; Em aberto: P24), `ui/screens/calendario.slint:255`.
- **Pergunta:** os dias de outros meses devem ser selecionáveis?

### <a id="calendario-navegacao"></a>Calendário: navegação ‹ › sem limite
- **Decidido:** os botões movem o dia selecionado um período para trás ou para frente: um dia (Dia), sete dias (Semana) ou um mês (Mês, com o dia limitado ao fim do mês de destino). Não há limite no passado nem no futuro.
- **Onde:** `docs/telas/calendario.md` (Em aberto: P25).
- **Pergunta:** limitar a navegação (por exemplo, ao início do primeiro hábito)?

### <a id="calendario-neutro-e-pulado"></a>Calendário: dia neutro e hábito pulado
- **Decidido:** dia neutro: célula tracejada, % `—` (D8), selo `Sem hábitos` (muted), tile `Hábitos` com `—` e lista `Nenhum hábito programado`. Um dia só com hábitos pulados também é neutro, mas a lista mostra os pulados. Hábito pulado: na matriz da Semana tem o visual de não programado (tracejado); na lista, o status textual `Pulado` em `text-muted`; fora do `X/Y` do tile. Calorias e Água seguem P31.
- **Onde:** `docs/telas/calendario.md` (Estados; Em aberto: P26, P27), `docs/design-system/estados-visuais.md` (Em aberto: "Pulado"), `crates/ritmo-ui/src/screens/calendario.rs:327`.
- **Pergunta:** confirmar o visual do dia neutro e do pulado?

### <a id="calendario-toque-linha"></a>Calendário: toque na linha da lista
- **Decidido:** a linha da lista do dia não tem ação ao toque (P28).
- **Onde:** `docs/telas/calendario.md` (Em aberto: P28), `ui/screens/calendario.slint:158`.
- **Pergunta:** a linha deve abrir o Detalhe do hábito?

### <a id="calendario-selecao-abertura"></a>Calendário: seleção entre visões e ao abrir a aba
- **Decidido:** a seleção é uma só: trocar de visão mantém o dia, e a Semana abre na semana do dia selecionado (P30). Chegando de outra aba, a tela abre em hoje, na visão Mês. Voltar de Configurações ou fechar um sheet mantém visão e dia. `Ver resumo do dia` e a faixa de 7 dias abrem a visão Dia no dia pedido.
- **Onde:** `docs/telas/calendario.md` (Em aberto: P30, "ao abrir a aba"), `crates/ritmo-ui/src/screens/calendario.rs:82`.
- **Pergunta:** a aba deve abrir sempre em hoje na visão Mês, ou lembrar a última visão?

### <a id="calendario-calorias-agua"></a>Calendário: Calorias e Água do dia
- **Decidido:** Calorias sem refeição com kcal no dia mostra `—` (ausência, nunca 0). Água sem entradas mostra `—` em dia futuro e `0 L` em hoje e no passado. As unidades seguem as configurações (kcal ou kJ, L ou oz).
- **Onde:** `docs/telas/calendario.md` (Em aberto: P31).
- **Pergunta:** Água sem registro em dia passado deve mostrar `0 L` ou `—`?

### <a id="calendario-textos"></a>Calendário: textos fora do design
- **Decidido:**
  - Subtítulo da visão Dia em dia futuro: `Programação do dia`. Subtítulo da Semana em dia neutro: `Sem hábitos no dia selecionado` (e `1 de 1 hábito`). Hoje sem progresso usa o selo `Programado`.
  - Detalhe da linha por mecanismo: subtarefas `3/5 exercícios` (`subtarefas` fora de treino); contador, duração e quantidade `12 / 20 páginas`; água `1,75 / 3 L`; alimentação `1.480 / 2.400 kcal`; checkbox a nota do dia. Dia futuro mostra só a meta.
  - O selo usa o componente `Badge` (11/600, raio 10) em vez da pílula de 12/700 do `.dc.html`.
- **Onde:** `docs/telas/calendario.md` (Em aberto: textos fora do design, detalhe da linha, selo), `crates/ritmo-ui/src/screens/calendario.rs:327`, `crates/ritmo-ui/src/screens/calendario.rs:346`.
- **Pergunta:** confirmar esses textos e o `Badge` no lugar da pílula?

### <a id="calendario-semana-alvo"></a>Calendário: alvo de toque do cabeçalho de dia da Semana
- **Decidido:** o cabeçalho de dia da Semana passou a ocupar a largura toda do card (cerca de 46 px por dia, 44 de altura), e o nome do hábito foi para uma linha acima dos marcadores, com o ponto da categoria. O design tem uma coluna de 104 à esquerda e cerca de 32 px por dia, abaixo do mínimo de 44.
- **Limitação:** os 46 px valem na largura de referência (390 dp). Em tela de 360 dp sobram 296 px para os sete dias (360 − 2 × 20 de margem − 2 × 12 de `content-padding`), e cada dia fica com 42,3 px, ainda abaixo de 44. Trocar o `content-padding` do `WeekCard` para `Theme.space-xs` daria 44,6 px em 360 dp, com menos respiro na borda do card. Não foi mudado.
- **Onde:** `docs/telas/calendario.md` (Estrutura; Em aberto), `ui/screens/calendario.slint:272`.
- **Pergunta:** aceitar o layout novo ou voltar ao do design, com alvo menor que 44? E, para garantir 44 em 360 dp, reduzir o `content-padding` do card da Semana para `Theme.space-xs`?

## <a id="area-analytics"></a>Analytics

### <a id="analytics-periodos"></a>Analytics: períodos correntes e `Período` de 90 dias
- **Decidido:** `Semana` é a semana corrente, começando em `week.first_day`; `Mês`, o mês corrente; `Ano`, o ano corrente; `Período`, os últimos 90 dias até hoje, sem seletor (não está desenhado). O período anterior é a semana, o mês, o ano ou os 90 dias imediatamente antes. Padrão: `Mês`.
- **Onde:** `docs/telas/analytics.md` (Decisões PROVISÓRIAS: 1), `crates/ritmo-domain/src/analytics.rs:26`, `crates/ritmo-domain/src/analytics.rs:56`, `crates/ritmo-domain/src/analytics.rs:138`, `crates/ritmo-ui/src/screens/analytics.rs:8`.
- **Pergunta:** os períodos devem ser os correntes (e não os últimos 7 e 30 dias)? O `Período` deve ter seletor e outro padrão que 90 dias?

### <a id="analytics-dias-fechados"></a>Analytics: só dias fechados e comparação do mesmo tamanho
- **Decidido:** taxa, dias perfeitos, médias e contagens usam os dias antes de hoje. Hoje em andamento nunca é denominador (isso explica o `22 de 29` do exemplo). Dias neutros ficam fora (D8). Hoje só entra na sequência, no contorno do heatmap e na barra em andamento. O período anterior é comparado pelos primeiros dias dele, tantos quantos os dias fechados do atual.
- **Onde:** `docs/telas/analytics.md` (Decisões PROVISÓRIAS: 2, 3), `crates/ritmo-domain/src/analytics.rs:14`.
- **Pergunta:** confirmar que hoje fica fora das contas e que o período anterior é cortado no mesmo tamanho?

### <a id="analytics-taxa-conclusao"></a>Analytics: conta da taxa de conclusão
- **Decidido:** hábitos concluídos sobre hábitos programados, somados nos dias fechados do período (a mesma conta da taxa por hábito e da taxa de cada semana). A variação é em pontos percentuais entre os percentuais já arredondados.
- **Onde:** `docs/telas/analytics.md` (Decisões PROVISÓRIAS: 4), `crates/ritmo-domain/src/analytics.rs:226`.
- **Pergunta:** a taxa deve ser a soma de concluídos sobre programados (como hoje), ou a média dos % diários (como o Dashboard)?

### <a id="analytics-dias-perfeitos"></a>Analytics: dias perfeitos e metas cumpridas
- **Decidido:** `Dias perfeitos` são os dias com todos os hábitos na meta **ideal**. O número do cabeçalho do heatmap (`N dias com metas cumpridas`) conta os dias com todas as metas **mínimas** atingidas (`goals_met`) no ano, e inclui hoje se já cumpriu. São dois conceitos com dois números (a pendência do `214` repetido).
- **Onde:** `docs/telas/analytics.md` (Decisões PROVISÓRIAS: 5).
- **Pergunta:** manter dois números (ideal e mínima) ou usar o mesmo critério nos dois?

### <a id="analytics-niveis-heatmap"></a>Analytics: níveis do heatmap
- **Decidido:** nível 4 é dia perfeito; 3, metas cumpridas (mínimas); 2, metade ou mais dos hábitos na mínima; 1, algum hábito na mínima; 0, nenhum. Dia neutro e dias fora do ano ou depois de hoje ficam tracejados (D8, D10). O Dashboard usa outra regra, por % (ver [`dashboard-heatmap`](#dashboard-heatmap)).
- **Onde:** `docs/telas/analytics.md` (Decisões PROVISÓRIAS: 6), `docs/dominio/dia-e-sequencia.md` (Em aberto: 2), `crates/ritmo-domain/src/analytics.rs:486`.
- **Pergunta:** confirmar os níveis? O Dashboard e o Analytics devem usar a mesma regra?

### <a id="analytics-heatmap-ano"></a>Analytics: heatmap fixo no ano corrente
- **Decidido:** 52 semanas a partir da semana do 1º de janeiro (começando em `week.first_day`). Nos últimos dias do ano, em que hoje cairia fora das 52 semanas, a janela avança uma semana.
- **Onde:** `docs/telas/analytics.md` (Decisões PROVISÓRIAS: 7), `crates/ritmo-domain/src/analytics.rs:508`.
- **Pergunta:** o heatmap deve ser o ano corrente, ou os últimos 12 meses móveis?

### <a id="analytics-kpis-ano"></a>Analytics: KPIs do `Ano`
- **Decidido:** como no `.dc.html`: `Maior streak` (maior corrida de dias com metas cumpridas dentro do ano, com o mês e o ano do último dia dela, ex.: `mar 2026`) e `Hábitos criados` (com `N arquivados`). Nos outros períodos: `Streak atual` com `Recorde` e `Hábitos ativos` com `+N novos`. A data de criação de um hábito é o `start_date` dele.
- **Onde:** `docs/telas/analytics.md` (Decisões PROVISÓRIAS: 8), `crates/ritmo-domain/src/analytics.rs:643`.
- **Pergunta:** a data de criação deve ser o `start_date` do hábito, ou a data real de criação do registro?

### <a id="analytics-evolucao"></a>Analytics: gráfico de evolução
- **Decidido:** taxa semanal. `Semana` e `Mês`: as 12 semanas que terminam na semana do fim do período (ou de hoje), contra as 12 anteriores; eixo `S1` a `S12`. `Ano` e `Período`: as semanas do próprio período, contra o mesmo número de semanas antes. O eixo mostra até 6 rótulos. Semana sem dados é lacuna (a linha quebra). O número do título é a variação do KPI `Taxa de conclusão`. A escala vertical é uma faixa de 30 pontos que contém os valores.
- **Onde:** `docs/telas/analytics.md` (Decisões PROVISÓRIAS: 9), `crates/ritmo-domain/src/analytics.rs:31`, `crates/ritmo-domain/src/analytics.rs:431`.
- **Pergunta:** confirmar as 12 semanas e a faixa de 30 pontos na escala?

### <a id="analytics-melhores-dias"></a>Analytics: melhores dias da semana
- **Decidido:** ordem fixa de `Seg` a `Dom`, sem seguir `week.first_day`. O melhor (maior taxa acima de zero, o primeiro em empate) fica em accent; dia da semana sem nenhum dia com hábito mostra `—`.
- **Onde:** `docs/telas/analytics.md` (Decisões PROVISÓRIAS: 10), `crates/ritmo-domain/src/analytics.rs:36`.
- **Pergunta:** a ordem deve seguir o primeiro dia da semana das configurações?

### <a id="analytics-variacao"></a>Analytics: sinal e cor da variação
- **Decidido:** positiva: sinal `+` e cor accent. Negativa: sinal `−` e cor `missed` (o sinal vale mesmo sem a cor). Zero: `Sem alteração` em muted.
- **Onde:** `docs/telas/analytics.md` (Decisões PROVISÓRIAS: 11).
- **Pergunta:** a variação negativa deve usar `missed`, ou um tom neutro?

### <a id="analytics-barras-granularidade"></a>Analytics: barras de alimentação e hidratação
- **Decidido:** `Semana` e `Mês`: uma barra por dia (até 31). `Período`: uma por semana (média dos dias informados, 13 barras). `Ano`: uma por mês. Dia sem refeição ou sem água é lacuna, sem barra, nunca barra zero. Eixo: primeiro, meio e último.
- **Onde:** `docs/telas/analytics.md` (Decisões PROVISÓRIAS: 12), `crates/ritmo-domain/src/analytics.rs:735`.
- **Pergunta:** confirmar a granularidade (dia, semana, mês) por período?

### <a id="analytics-medias-nutriente"></a>Analytics: médias e nota de nutriente
- **Decidido:** a média diária de um nutriente (e a de kcal e a de água) considera só os dias em que ele foi informado, dentro dos dias fechados do período a partir do início do hábito. Para qualquer nutriente informado em menos dias que os do período, a tela mostra `<Nutriente> foram registradas em X de Y dias.` e, uma vez, `As médias consideram apenas os dias em que cada nutriente foi informado.` O `%` aparece sempre ao lado de `v / meta g`, também em Fibras.
- **Onde:** `docs/telas/analytics.md` (Decisões PROVISÓRIAS: 13).
- **Pergunta:** a nota deve aparecer para todo nutriente com dias faltando, ou só para fibras (como o design)?

### <a id="analytics-hidratacao"></a>Analytics: Hidratação
- **Decidido:** `Meta cumprida` conta os dias fechados com total de água maior ou igual à meta ideal do hábito; `% do período` é esse número sobre os dias fechados do período desde o início do hábito (dia sem registro conta no denominador). A variação da média compara com o período anterior. Sem meta ou sem dias fechados: `—`.
- **Onde:** `docs/telas/analytics.md` (Decisões PROVISÓRIAS: 14).
- **Pergunta:** o dia sem registro deve contar no denominador de `% do período`, quando a média o ignora?

### <a id="analytics-chip-intervalo"></a>Analytics: chip do intervalo sem toque
- **Decidido:** o chip do intervalo não faz nada em nenhum período. O seletor de intervalo do `Período` não está desenhado e não existe.
- **Onde:** `docs/telas/analytics.md` (Estrutura: linha do intervalo; Decisões PROVISÓRIAS: 15).
- **Pergunta:** o chip deve abrir um seletor de intervalo? Qual o desenho?

### <a id="analytics-metas-quantitativas"></a>Analytics: cartões de metas quantitativas
- **Decidido:** até 3 hábitos ativos de duração, quantidade ou contador, na ordem de criação, sem água e alimentação (têm seção própria). A média considera só os dias com registro (ausente nunca é 0); as dez mini-barras são os últimos dez dias programados do período, com lacuna nos sem registro. A meta aparece como `Ideal 20 · mín. 10`, `Ideal 45 min` ou `Ideal 8h · mín. 7h`.
- **Onde:** `docs/telas/analytics.md` (Decisões PROVISÓRIAS: 16), `crates/ritmo-app/src/usecases/analytics.rs:42`, `crates/ritmo-domain/src/analytics.rs:609`.
- **Pergunta:** quais hábitos geram card e quantos (3)? Em que ordem?

### <a id="analytics-thread-da-ui"></a>Analytics na thread da UI
- **Decidido:** o cálculo roda na thread da UI, lendo os agregados (o `App` não é `Sync`). Medido em release com 50 hábitos × 3 anos: com o cache cheio, Ano 14,6 ms, Mês 2,3 ms e Semana 1,1 ms (abaixo de um quadro); com o cache vazio, Ano 419,8 ms. Por isso a composição aquece o cache numa thread própria ao abrir o app (`background::warm_analytics` → `analytics::warm_up`, outra conexão ao mesmo arquivo). Se o Analytics abrir antes de o aquecimento terminar, ou depois de uma escrita que invalide o cache inteiro com o app aberto (mudar programação, metas ou status), a própria tela recalcula na thread da UI, uma vez.
- **Onde:** `docs/arquitetura/performance.md` (Medição em release), `docs/telas/analytics.md` (Origem dos dados; Decisões PROVISÓRIAS: 17), `crates/ritmo-app/src/usecases/analytics.rs:14`, `crates/ritmo/src/lib.rs` (`run`), `crates/ritmo/src/background.rs` (`warm_analytics`), `crates/ritmo-storage/tests/analytics_perf.rs`.
- **Pergunta:** o recálculo de centenas de ms depois de uma invalidação total com o app aberto é aceitável, ou a tela deve mostrar um estado "calculando" e rodar o cálculo fora da thread da UI (exige uma segunda conexão por tela)? Os números precisam ser medidos em aparelho?

### <a id="analytics-taxa-por-habito"></a>Analytics: lista de desempenho individual
- **Decidido:** lista todo hábito com ao menos um dia programado e não pulado no período, inclusive pausados e arquivados (D1). Ordem: maior taxa, depois mais dias, depois o mais antigo.
- **Onde:** `docs/telas/analytics.md` (Decisões PROVISÓRIAS: 18).
- **Pergunta:** pausados e arquivados devem aparecer na lista?

### <a id="analytics-medidas-tokens"></a>Analytics: medidas dos gráficos e tokens `chart-*`
- **Decidido:** valores de 26 px (KPIs, média de kcal e de água) usam o token `type-stat` (24). Medidas dos gráficos (alturas 150, 120, 110; barras de 10 px; raios 3 e 2) viraram tokens `chart-*` no `Theme`, junto com `opacity-chart-muted` e `type-stat-compact`.
- **Onde:** `docs/telas/analytics.md` (Decisões PROVISÓRIAS: 19), `docs/design-system/tokens.md` (Divergências, item 6), `ui/theme.slint:119`, `ui/theme.slint:238`, `ui/theme.slint:271`.
- **Pergunta:** aceitar os tokens `chart-*` e o `type-stat` 24 no lugar de 26?

## <a id="area-configuracoes"></a>Configurações

### <a id="config-horarios-avisos"></a>Configurações: horários dos avisos não editáveis
- **Decidido:** os horários dos avisos (resumo do dia, sequência em risco, não perturbe) vêm das configurações salvas e aparecem nos subtítulos, mas não são editáveis (não há seletor de horário desenhado).
- **Onde:** `docs/telas/configuracoes.md` (Estrutura; Em aberto), `ui/screens/configuracoes.slint:34`.
- **Pergunta:** os horários devem ser editáveis? Qual o seletor?

### <a id="config-versao-rodape"></a>Configurações: versão do rodapé
- **Decidido:** o rodapé mostra `Ritmo 1.0.0 · 100% offline`, a versão do design. Falta ligar à versão do app quando houver release.
- **Onde:** `docs/telas/configuracoes.md` (Estrutura: rodapé), `ui/screens/configuracoes.slint:779`.
- **Pergunta:** ligar o rodapé à versão do `Cargo.toml` já, ou manter o texto fixo?

### <a id="config-permissao-notificacoes"></a>Configurações: aviso de permissão de notificações
- **Decidido:** ligar `Lembretes de hábitos`, `Resumo do dia` ou `Sequência em risco` pede a permissão de notificações ao Android. Se ela não está dada, aparece o aviso `Notificações bloqueadas nas configurações do Android` abaixo do card, enquanto algum aviso estiver ligado. O aviso é curto e só informativo; não há atalho para as configurações do Android. `Não perturbe` só suprime, então ligar não pede permissão.
- **Onde:** `docs/telas/configuracoes.md` (Interações; Estados; Em aberto), `crates/ritmo-app/src/usecases/settings.rs:339`, `crates/ritmo-app/src/usecases/settings.rs:355`, `crates/ritmo-ui/src/screens/configuracoes.rs:94`, `ui/screens/configuracoes.slint:38`.
- **Pergunta:** o aviso deve ter um atalho para as configurações do Android? A permissão deve ser pedida ao ligar o aviso (ver [`android-post-notifications`](#android-post-notifications))?

### <a id="config-seletores"></a>Configurações: seletores de primeiro dia e tela inicial
- **Decidido:** `Primeiro dia da semana` oferece `Domingo` e `Segunda` (outro valor cai em Domingo). `Tela inicial` oferece as quatro abas e grava `dashboard`, `calendar`, `habits` ou `analytics` em `home.screen`. Ambos são um sheet simples local, não desenhado. O formato de hora grava os valores que a tela oferece (`time.format`).
- **Onde:** `docs/telas/configuracoes.md` (Interações; Em aberto), `ui/screens/configuracoes.slint:18`, `ui/screens/configuracoes.slint:855`, `crates/ritmo-ui/src/screens/configuracoes.rs:169`, `crates/ritmo-ui/src/screens/configuracoes.rs:361`, `crates/ritmo-app/src/usecases/settings.rs:35`, `crates/ritmo-app/src/usecases/settings.rs:41`.
- **Pergunta:** confirmar os seletores simples (sheet com as opções)? O primeiro dia da semana precisa de outras opções (sábado)?

### <a id="primeiro-dia-semana"></a>Primeiro dia da semana (`week.first_day`)
- **Decidido:** a setting define a primeira coluna da grade do Mês do Calendário, o cabeçalho `D S T Q Q S S`, a semana da visão Semana (sem a setting, domingo) e a semana corrente do Analytics. O heatmap do Dashboard segue de domingo a sábado (§5.1), qualquer que seja o valor, e a última coluna é a semana atual. Em Melhores dias da semana do Analytics a ordem é fixa de `Seg` a `Dom`.
- **Onde:** `docs/telas/calendario.md` (Em aberto: P29), `docs/telas/dashboard.md` (Em aberto: "Primeiro dia da semana"), `docs/telas/analytics.md` (Decisões PROVISÓRIAS: 1, 7, 10), `crates/ritmo-domain/src/dashboard.rs:91`.
- **Pergunta:** o heatmap do Dashboard deve seguir `week.first_day`?

### <a id="config-textos"></a>Configurações: textos de diálogos e de resultado
- **Decidido:** os textos dos diálogos de importar e apagar tudo e as mensagens de resultado não estão no handoff. Resultado: uma linha curta com ícone abaixo dos botões de backup (check em accent, × em missed, `i` em muted para cancelado), que some ao sair e voltar à tela. Textos: `Backup exportado.`, `Exportação cancelada.`, `Não foi possível exportar o backup.`, `Backup importado.`, `Importação cancelada.`, `Não foi possível importar o backup. Seus dados não foram alterados.`, `Todos os dados foram apagados.`, `Não foi possível apagar os dados.`, `Não foi possível salvar a configuração.`
- **Onde:** `docs/telas/configuracoes.md` (Interações; Estados; Em aberto), `ui/screens/configuracoes.slint:818`, `crates/ritmo-ui/src/screens/configuracoes.rs:238`.
- **Pergunta:** confirmar os textos dos diálogos e das mensagens?

### <a id="config-dados-locais"></a>Configurações: bloco Dados locais
- **Decidido:** Tamanho: páginas × tamanho da página do banco, em MB decimais (1 MB = 1.000.000 bytes) com vírgula e uma casa (`4,2 MB`); abaixo de 0,1 MB, `< 0,1 MB`. Registros: `habit_log` + `subtask_log` + `water_entry` + `meal` (o handoff não define quais tabelas entram). Último backup: `último backup em 21 nov`; sem backup, `nenhum backup ainda`.
- **Onde:** `docs/telas/configuracoes.md` (Estrutura: Dados locais; Em aberto), `docs/dominio/backup.md` (Divergências com o schema), `crates/ritmo-app/src/ports/backup.rs:16`, `crates/ritmo-ui/src/screens/configuracoes.rs:108`, `crates/ritmo-ui/src/screens/configuracoes.rs:128`.
- **Pergunta:** a contagem de registros deve incluir outras tabelas (por exemplo, refeições salvas)? O tamanho em MB decimal serve?

## <a id="area-backup"></a>Backup

### <a id="backup-formato"></a>Backup: cópia do arquivo SQLite
- **Decidido:** o export é uma cópia do arquivo SQLite (não um dump JSON), gerada com `VACUUM INTO`. Ela lê pela conexão do app, então inclui o que ainda está no WAL, e sai como um arquivo que abre sozinho (sem `-wal`/`-shm`). O §6.10 diz "cópia do arquivo SQLite (ou dump JSON)".
- **Onde:** `docs/dominio/backup.md` (Exportar; Em aberto: 1), `docs/arquitetura/stack.md` (decisões de stack), `crates/ritmo-storage/src/repo/backup.rs`.
- **Pergunta:** o formato do backup é o arquivo SQLite, ou um dump JSON?

### <a id="backup-nome-sugerido"></a>Backup: nome sugerido do arquivo
- **Decidido:** `ritmo-backup-AAAA-MM-DD.sqlite`, sugerido ao seletor de arquivos.
- **Onde:** `docs/dominio/backup.md` (Exportar), `crates/ritmo-app/src/usecases/backup.rs:50`.
- **Pergunta:** confirmar o nome sugerido?

### <a id="backup-apagar-dupla"></a>Apagar tudo: confirmação dupla
- **Decidido:** pede confirmação dupla, em dois diálogos seguidos (`WipeFlow`: `Idle → FirstConfirm → SecondConfirm → Confirmed`). Cancelar em qualquer passo volta ao início, sem efeito. O §6.10 diz "confirmação digitada ou dupla".
- **Onde:** `docs/dominio/backup.md` (Apagar todos os dados; Em aberto: 2), `docs/telas/configuracoes.md` (Interações), `crates/ritmo-domain/src/backup.rs:68`, `ui/screens/configuracoes.slint:15`.
- **Pergunta:** a confirmação deve ser dupla (como hoje) ou digitada (qual texto)?

### <a id="backup-apagar-escopo"></a>Apagar tudo: o que apaga e o que mantém
- **Decidido:** numa transação, apaga hábitos (com subtarefas, períodos de status, dependências, lembretes e registros, pelo cascade), registros de água, refeições e seus nutrientes, refeições salvas, metas de nutrição, templates do usuário, `backup.last_at` e `ui.day_complete_shown_on`. Mantém o esquema e a versão, o catálogo `nutrient_def`, os templates embutidos e as demais configurações de `setting` (tema, unidades, avisos).
- **Onde:** `docs/dominio/backup.md` (Apagar todos os dados; Em aberto: 3), `docs/telas/configuracoes.md` (Em aberto), `crates/ritmo-storage/src/repo/backup.rs:35`, `crates/ritmo-app/src/memory/backup.rs:25`, `crates/ritmo-app/src/ports/backup.rs:34`, `crates/ritmo-app/src/usecases/backup.rs:221`, `crates/ritmo-ui/tests/settings_and_states.rs:223`.
- **Pergunta:** apagar tudo deve também voltar as configurações aos padrões e apagar as metas de nutrição?

### <a id="backup-validacao-importar"></a>Importar backup: validação do arquivo
- **Decidido:** o import valida o arquivo antes de tocar no banco, migra em memória e só então troca o banco. `user_version` 0 conta como "não é do Ritmo"; versão mais nova que a do app é recusada. O banco atual é preservado quando a importação falha em qualquer etapa. Depois de importar, limpa o cache de agregados e refaz os alarmes.
- **Onde:** `docs/dominio/backup.md` (Importar; Em aberto: 4), `crates/ritmo-domain/src/backup.rs:176`.
- **Pergunta:** confirmar a validação e a recusa de arquivo de versão mais nova?

### <a id="backup-android-picker"></a>Backup no Android: seletor de arquivos em thread própria
- **Decidido:** o seletor de arquivos (SAF) roda numa thread própria (`ritmo-seletor`), por `Platform::background_picker`, porque bloqueá-lo na thread da UI travaria o app (impasse com o `android-activity` 0.6.1). Exportar e importar têm três etapas: preparar na UI, seletor na thread própria, concluir na UI por `invoke_from_event_loop`. O `AndroidPlatform` da UI ainda recusa o seletor se chamado na thread da UI. O Android devolve a pasta de cache do app como pasta temporária (`scratch_dir`). Testado no desktop; nunca testado em aparelho.
- **Onde:** `docs/arquitetura/android.md` (O seletor roda fora da thread da UI; O que não foi verificado), `docs/dominio/backup.md` (Exportar), `crates/ritmo-app/src/ports/platform.rs:27`, `crates/ritmo-app/src/ports/platform.rs:59`, `crates/ritmo-android/src/android.rs:42`, `crates/ritmo-android/src/android.rs:293`, `crates/ritmo-ui/src/screens/configuracoes.rs:393`, `crates/ritmo-app/src/usecases/backup.rs:78`, `android/app/src/main/kotlin/app/ritmo/Picker.kt:16`.
- **Pergunta:** validar exportar e importar em aparelho antes de liberar o backup no Android?

## <a id="area-android"></a>Lembretes e Android

### <a id="lembretes-dias-programados"></a>Lembretes: só em dia programado e não pulado
- **Decidido:** o lembrete só dispara em dia programado e não pulado. Hábito pausado, arquivado, fora do período ou sem recorrência no dia (`NotScheduled`), ou pulado (`Skipped`), não lembra.
- **Onde:** `docs/dominio/lembretes.md` (Em aberto: itens 1 e 2), `docs/dominio/ciclo-de-vida.md` (Em aberto: item 1), `crates/ritmo-domain/src/reminders.rs:157`.
- **Pergunta:** hábito semanal deve lembrar só nos dias dele? Pausado e arquivado param de lembrar?

### <a id="lembretes-pendente-parcial"></a>Lembretes: "pendente" inclui parcial
- **Decidido:** "pendente" em `only_if_pending` e na sequência em risco significa não concluído: pendente ou parcial. Com a leitura estrita, a hidratação (`only_if_pending = 1` no seed) pararia de lembrar no primeiro gole.
- **Onde:** `docs/dominio/lembretes.md` (Em aberto: item 3), `crates/ritmo-domain/src/reminders.rs:147`.
- **Pergunta:** o lembrete `Só se pendente` deve continuar com hábito parcial?

### <a id="lembretes-sequencia-risco"></a>Lembretes: sequência em risco sem sequência mínima
- **Decidido:** a sequência em risco não exige sequência atual maior que zero.
- **Onde:** `docs/dominio/lembretes.md` (Em aberto: item 4), `crates/ritmo-domain/src/reminders.rs:262`.
- **Pergunta:** o aviso só deve disparar se houver uma sequência a perder?

### <a id="lembretes-nao-perturbe"></a>Lembretes: janela do não perturbe
- **Decidido:** a notificação suprimida pelo não perturbe é descartada, não adiada. A janela inclui o início e exclui o fim (`[22:00, 07:00)`). Com início igual ao fim, nada é suprimido.
- **Onde:** `docs/dominio/lembretes.md` (Em aberto: itens 5 e 6), `crates/ritmo-domain/src/reminders.rs:173`.
- **Pergunta:** a notificação suprimida deve ser adiada para o fim da janela?

### <a id="lembretes-concluir-bloqueado"></a>Lembretes: ação `Concluir` em hábito bloqueado
- **Decidido:** a ação `Concluir` não aparece na notificação de hábito bloqueado por dependência (`show_complete_action`).
- **Onde:** `docs/dominio/lembretes.md` (Em aberto: item 7), `crates/ritmo-domain/src/reminders.rs:274`.
- **Pergunta:** confirmar que o hábito bloqueado não tem ação `Concluir`?

### <a id="lembretes-intervalo"></a>Lembretes por intervalo
- **Decidido:** o primeiro disparo é `window_start`, os seguintes somam `interval_minutes`, e `window_end` é inclusivo (09:00 a 21:00 com 120 min dispara às 09, 11, 13, 15, 17, 19 e 21 h). `time` é ignorado numa linha por intervalo e gravado como `window_start` (a coluna segue `NOT NULL`). Intervalo zero ou janela invertida não dispara e é rejeitado na validação.
- **Onde:** `docs/dominio/lembretes.md` (Em aberto: item 9), `docs/dados/banco.md` (lacuna 10), `crates/ritmo-domain/src/reminders.rs:51`, `crates/ritmo-app/src/ports/habits.rs:13`, `crates/ritmo-storage/src/repo/habits.rs:284`, `crates/ritmo-storage/tests/repos.rs:1642`.
- **Pergunta:** o fim da janela é inclusivo? `reminder.time` deve virar anulável em vez de repetir `window_start`?

### <a id="lembretes-titulos"></a>Lembretes: títulos das notificações
- **Decidido:** título do lembrete de hábito é o nome do hábito. Resumo do dia: `Resumo do dia`. Sequência em risco: `Sequência em risco`. Nenhuma notificação tem corpo. O handoff só define o título do lembrete de hábito.
- **Onde:** `docs/dominio/lembretes.md` (Em aberto: item 8), `docs/arquitetura/android.md` (Como funciona), `crates/ritmo-app/src/usecases/reminders.rs:88`, `crates/ritmo-app/src/usecases/reminders.rs:92`.
- **Pergunta:** confirmar os títulos? As notificações devem ter corpo (por exemplo, quantos hábitos faltam)?

### <a id="android-receptor-so-exibe"></a>Receptor Android só exibe; o Rust reagenda
- **Decidido:** o Rust decide o que agendar (`schedule_alarms`, janela de 24 h) e reconstrói a lista a cada mudança de estado e ao abrir o app. O receptor só exibe o que foi agendado. Ele chama a biblioteca Rust por JNI para reagendar e para `Concluir`. Um alarme de rolagem, 23 h à frente, reagenda. Os alarmes são reconstruídos depois de cada escrita que muda lembretes ou o estado do dia, sem falhar o caso de uso se a plataforma recusar. A alternativa (o receptor consultar o SQLite) foi descartada por duplicar a regra do domínio.
- **Onde:** `docs/dominio/lembretes.md` (Em aberto: Agendamento), `docs/arquitetura/android.md` (Como funciona; Decisão resolvida), `docs/arquitetura/stack.md` (decisões de stack), `docs/arquitetura/estrutura-do-projeto.md` (Decisões PROVISÓRIAS da Aplicação), `android/app/src/main/kotlin/app/ritmo/AlarmReceiver.kt:10`.
- **Pergunta:** confirmar que o receptor não decide e o Rust reagenda a cada mudança?

### <a id="android-pacote"></a>Pacote `app.ritmo`
- **Decidido:** `namespace` e `applicationId` são `app.ritmo`. A sessão D usava `xyz.ritmo.app`. Mudar depois de instalar o app em aparelho trata o APK como outro app, e exige renomear os símbolos JNI `Java_app_ritmo_RitmoNative_*` e a classe `app.ritmo.RitmoBridge`.
- **Onde:** `docs/arquitetura/android.md` (Escolhas do projeto Gradle), `android/app/build.gradle.kts:10`, `android/app/build.gradle.kts:16`, `crates/ritmo/src/native.rs`, `crates/ritmo-android/src/android.rs`.
- **Pergunta:** o pacote definitivo é `app.ritmo`? (Decidir antes do primeiro APK distribuído.)

### <a id="android-canais"></a>Dois canais de notificação
- **Decidido:** `reminders` (lembretes de hábito) e `alerts` (resumo do dia e sequência em risco), ambos com importância padrão. Os nomes dos canais não estão definidos no handoff. Mudar a importância de um canal já criado não funciona, porque o usuário passa a controlá-la.
- **Onde:** `docs/arquitetura/android.md` (Escolhas do projeto Gradle; Permissões e componentes), `android/app/src/main/kotlin/app/ritmo/Notifications.kt:17`, `android/app/src/main/res/values/strings.xml:4`.
- **Pergunta:** dois canais, ou um só? Qual importância e quais nomes?

### <a id="android-alarme-exato"></a>Alarme exato com queda para inexato
- **Decidido:** `SCHEDULE_EXACT_ALARM` com `canScheduleExactAlarms()`: com permissão, `setExactAndAllowWhileIdle`; sem ela, `setAndAllowWhileIdle` (inexato, pode atrasar minutos no Doze). A sessão D usava só inexato. `USE_EXACT_ALARM` foi descartada: a política do Google Play a limita a apps de alarme e agenda. No Android 14+ a permissão vem negada em instalação nova, então a pontualidade depende de o usuário ligar "Alarmes e lembretes".
- **Onde:** `docs/arquitetura/android.md` (Escolhas do projeto Gradle; Permissões e componentes), `android/app/src/main/AndroidManifest.xml:12`, `android/app/src/main/kotlin/app/ritmo/AlarmScheduler.kt:14`.
- **Pergunta:** usar alarme exato com queda para inexato, ou só inexato? Oferecer na tela de Configurações o atalho para a permissão de alarmes?

### <a id="android-post-notifications"></a>`POST_NOTIFICATIONS` pedida ao ligar um aviso
- **Decidido:** o Rust pede a permissão ao ligar um aviso em Configurações (`Platform::request_notification_permission`), não ao abrir o app. O pedido não espera a resposta, que aparece em `notifications_allowed`. Negada, o app continua funcionando e Configurações mostra o aviso de bloqueio.
- **Onde:** `docs/arquitetura/android.md` (Escolhas do projeto Gradle; Permissões e componentes), `docs/telas/configuracoes.md` (Estrutura), `crates/ritmo-app/src/usecases/settings.rs:355`.
- **Pergunta:** pedir a permissão ao ligar o primeiro aviso (como hoje) ou ao abrir o app?

### <a id="android-activity-subclasse"></a>`MainActivity` como subclasse de `NativeActivity`
- **Decidido:** `MainActivity` é subclasse de `NativeActivity` (a D9 aceita as duas). Existe para guardar a instância atual, receber `onActivityResult` (seletor de arquivos) e servir de base ao pedido de `POST_NOTIFICATIONS`. Nenhuma regra mora nela.
- **Onde:** `docs/arquitetura/android.md` (Projeto Android; Escolhas do projeto Gradle), `docs/arquitetura/stack.md` (decisões de stack), `android/app/src/main/AndroidManifest.xml:35`.
- **Pergunta:** confirmar a subclasse?

### <a id="android-sdk-abis"></a>`compileSdk`, `targetSdk` e ABIs
- **Decidido:** `compileSdk` e `targetSdk` 35 (com 35 o Android 15 impõe borda a borda). ABIs `arm64-v8a` e `x86_64`; sem `armeabi-v7a` nem `x86`.
- **Onde:** `docs/arquitetura/android.md` (Escolhas do projeto Gradle), `docs/arquitetura/stack.md` (tabela de decisões), `android/app/build.gradle.kts:20`, `android/app/build.gradle.kts:26`, `android/build-apk.sh:39`.
- **Pergunta:** `targetSdk` 35 e só ABIs de 64 bits? (Confirmar antes do primeiro APK distribuído.)

### <a id="android-allowbackup"></a>`allowBackup=false`
- **Decidido:** o backup automático do Android envia o banco à nuvem do Google, o que contraria "100% offline". O backup do app é exportar e importar arquivo.
- **Onde:** `docs/arquitetura/android.md` (Escolhas do projeto Gradle; Permissões e componentes), `android/app/src/main/AndroidManifest.xml:31`.
- **Pergunta:** manter `allowBackup=false`?

### <a id="android-manifest-outros"></a>Manifest: `launchMode`, `configChanges`, boot, vibração e ícone
- **Decidido:**
  - `launchMode` `singleTask`: tocar na notificação não cria outra Activity (e outra thread `android_main`).
  - `configChanges` cobre orientação, tamanho de tela, teclado, `uiMode`, densidade, fonte, idioma, direção de layout e cor, para não recriar a Activity (reiniciaria o Rust).
  - Receptor de boot em `BOOT_COMPLETED`, `TIME_SET`, `TIMEZONE_CHANGED`, `MY_PACKAGE_REPLACED` e na mudança da permissão de alarme exato (atualizar o APK descarta os alarmes).
  - `VIBRATE`, 30 ms em "Vibração ao concluir" (o handoff só diz "vibração curta").
  - Ícone pequeno das notificações e da ação `Concluir`: `ic_stat_ritmo` (não há ícone próprio no handoff).
- **Onde:** `docs/arquitetura/android.md` (Escolhas do projeto Gradle; Permissões e componentes; Ícone adaptativo), `android/app/src/main/kotlin/app/ritmo/BootReceiver.kt:10`, `android/app/src/main/kotlin/app/ritmo/RitmoBridge.kt:22`.
- **Pergunta:** confirmar os cinco itens?

### <a id="android-ferramentas-versoes"></a>Versões de AGP, Gradle e Kotlin
- **Decidido:** AGP 9.5.1, Gradle 9.9.3, JDK 17 ou superior, Kotlin 2.2.10 (embutido no AGP; o projeto não aplica o plugin `org.jetbrains.kotlin.android`). Versões estáveis conferidas em 2026-11-30. O projeto ainda não foi compilado.
- **Onde:** `docs/arquitetura/android.md` (Escolhas do projeto Gradle), `android/app/build.gradle.kts`.
- **Pergunta:** manter essas versões? (O CI do APK valida; ver [`android-nao-compilado`](#android-nao-compilado).)

### <a id="desktop-platform"></a>`DesktopPlatform` só para desenvolvimento
- **Decidido:** fora do Android vale a `DesktopPlatform`, só para iterar telas no desktop. Alarmes ficam só em memória (nada dispara), o tema do sistema é claro e as notificações são sempre permitidas. "Exportar" copia o backup para `$RITMO_BACKUP_DIR` (ou `$HOME`) e "Importar" lê o `ritmo-backup-*.sqlite` mais recente de lá.
- **Onde:** `docs/arquitetura/android.md` (Ponte), `crates/ritmo-android/src/desktop.rs:1`, `crates/ritmo-android/src/lib.rs:6`, `crates/ritmo-android/src/lib.rs:35`, `crates/ritmo/src/lib.rs:46`.
- **Pergunta:** o app deve ter versão de desktop de verdade, ou a `DesktopPlatform` fica só como ferramenta de desenvolvimento?

## <a id="area-dominio"></a>Domínio e dados

### <a id="programacao-mensal-dia-31"></a>Mensal no dia 29, 30 ou 31 em mês mais curto
- **Decidido:** o hábito não ocorre (leitura literal do §6.1). Nunca cria dia "não cumprido" que o usuário não pediu. O 31 não existe em novembro e o 29 só existe em fevereiro de ano bissexto.
- **Onde:** `docs/dominio/programacao.md` (Em aberto), `crates/ritmo-domain/src/schedule.rs`.
- **Pergunta:** o hábito mensal no dia 31 deve cair no último dia do mês curto?

### <a id="programacao-config-invalida"></a>Programação sem dia aceito ou com valores inválidos
- **Decidido:** o domínio não valida nem devolve erro. Configuração sem nenhum dia aceito nunca é programada, valores fora de 1 a 31 nunca casam e repetidos não mudam o resultado. A validação fica no Formulário (ver [`form-validacoes`](#form-validacoes)).
- **Onde:** `docs/dominio/programacao.md` (Em aberto), `crates/ritmo-domain/src/schedule.rs`.
- **Pergunta:** o domínio deve rejeitar essas configurações, além do Formulário?

### <a id="start-date-retroativo"></a>Início retroativo e primeiro período
- **Decidido:** `is_scheduled` exige as duas condições (`start_date <= d` e um período que cubra `d`); dia sem período nunca é programado. O primeiro período `active` de um hábito novo abre em `start_date` (`initial_period`), como o seed. Início retroativo cria dias programados sem registro, que viram "não cumprido" e quebram a sequência.
- **Onde:** `docs/dominio/programacao.md` (Em aberto), `docs/dominio/ciclo-de-vida.md` (Em aberto: primeiro período), `docs/dados/banco.md` (lacuna 11), `crates/ritmo-domain/src/lifecycle.rs:96`, `crates/ritmo-app/src/usecases/habits.rs:171`, `crates/ritmo-app/src/ports/habits.rs:220`.
- **Pergunta:** o primeiro período deve abrir em `start_date` (como hoje) ou na data de criação? Início retroativo deve gerar dias "não cumprido"?

### <a id="status-mesmo-dia"></a>Mudar o status no mesmo dia descarta o período vazio
- **Decidido:** mudar o status no mesmo dia em que o período abriu (ou antes dele) descarta esse período, que não cobriu nenhum dia. Se o período anterior termina em `hoje − 1` com o novo status, ele é reaberto. Pausar e retomar no mesmo dia devolve exatamente os períodos de antes (P1).
- **Onde:** `docs/dominio/ciclo-de-vida.md` (Em aberto: item 6), `crates/ritmo-domain/src/lifecycle.rs:113`.
- **Pergunta:** confirmar o descarte do período vazio?

### <a id="estado-manual-done-zero"></a>`manual_done = 0` ignora só a conclusão automática
- **Decidido:** leitura literal: `manual_done = 0` desliga só a regra 4 (conclusão automática). O progresso continua valendo para parcial, para "meta mínima atingida" e para a sequência.
- **Onde:** `docs/dominio/estado-do-habito.md` (Em aberto: 1; casos 14, 23 e 37).
- **Pergunta:** `manual_done = 0` deve ignorar todo o progresso automático (o hábito vira pendente ou não cumprido)?

### <a id="estado-sem-meta-ideal"></a>Hábito sem meta ideal
- **Decidido:** sem meta ideal o hábito nunca conclui por meta (só por conclusão manual). Sem meta mínima (e sem ideal para herdar), qualquer progresso maior que zero atinge a mínima: em dia passado fica parcial, e sem progresso fica não cumprido. Meta zero, negativa ou não finita vale como ausente, e a mínima nunca passa da ideal. Em subtarefas sem `goal_ideal`, a ideal é o total quando `auto_complete = 1` e não existe quando `auto_complete = 0`. A barra da UI usa a ideal como referência, depois a mínima, e sem nenhuma meta enche com qualquer progresso.
- **Onde:** `docs/dominio/estado-do-habito.md` (Em aberto: 2).
- **Pergunta:** hábito sem meta ideal deve poder concluir por qualquer progresso?

### <a id="estado-nao-programado-vence"></a>Não programado vence `manual_done = 1`
- **Decidido:** não programado vence, inclusive sobre `manual_done = 1` (por exemplo, hábito pausado hoje que já tinha `manual_done = 1`). O hábito fica fora do cálculo do dia, como a D1 pede para dias de pausa e arquivamento.
- **Onde:** `docs/dominio/estado-do-habito.md` (Em aberto: 3).
- **Pergunta:** confirmar que o não programado vence a conclusão manual?

### <a id="estado-pular-concluido"></a>Pular um hábito já concluído manualmente
- **Decidido:** o domínio aceita os dois e `manual_done = 1` vence (caso 13). Se a tela deve impedir a combinação segue em aberto.
- **Onde:** `docs/dominio/estado-do-habito.md` (Em aberto: 6).
- **Pergunta:** a tela deve impedir `Pular hoje` em hábito já concluído?

### <a id="subtarefas-lista-atual"></a>Subtarefas: progresso usa a lista atual
- **Decidido:** o progresso usa sempre as subtarefas atuais, sem histórico da lista. Uma meta mínima maior que o total atual é limitada ao total. Adicionar ou remover subtarefas muda o "total" de dias passados; remover uma apaga os `subtask_log` dela.
- **Onde:** `docs/dominio/subtarefas-e-dependencias.md` (Em aberto: item 2), `docs/dados/banco.md` (lacuna 1), `crates/ritmo-domain/src/subtasks.rs`.
- **Pergunta:** o histórico da lista de subtarefas deve ser preservado (versionar por data)?

### <a id="dependencia-bloqueio"></a>Dependência: o que bloqueia e o que o subtítulo cita
- **Decidido:** leitura literal do §6.5: dependência que não está concluída no dia bloqueia, mesmo se estiver pulada, não programada, pausada ou arquivada (`is_blocked` não distingue o motivo). O subtítulo cita a primeira dependência pendente, na ordem em que as arestas chegam (`first_blocking`).
- **Onde:** `docs/dominio/subtarefas-e-dependencias.md` (Em aberto: itens 3 e 7), `crates/ritmo-domain/src/subtasks.rs:303`, `crates/ritmo-domain/src/subtasks.rs:326`.
- **Pergunta:** dependência pulada, pausada ou arquivada deve bloquear?

### <a id="template-payload-formato"></a>Formato do `payload` de template
- **Decidido:** o `payload` é o `TemplateSnapshot` (versão 1) em JSON compacto, com a configuração e as subtarefas de cada hábito, sem lembretes, dependências, datas de vigência, status nem ordem. Escrito e lido por um JSON mínimo em `ritmo_storage::repo::templates` (o domínio não tem serde). Payload ilegível devolve `AppError::Storage`. Template `builtin` não é editado nem excluído.
- **Onde:** `docs/dominio/ciclo-de-vida.md` (Em aberto: item 4), `docs/dados/banco.md` (lacuna 8), `crates/ritmo-domain/src/lifecycle.rs:294`, `crates/ritmo-domain/src/lifecycle.rs:343`, `crates/ritmo-domain/src/lifecycle.rs:346`, `crates/ritmo-domain/src/lifecycle.rs:362`, `crates/ritmo-app/src/ports/templates.rs:4`, `crates/ritmo-storage/src/repo/templates.rs:3`.
- **Pergunta:** o snapshot deve guardar lembretes e dependências? O formato JSON e a versão 1 servem?

### <a id="template-tudo-ou-nada"></a>Usar template é tudo ou nada
- **Decidido:** duplicar o hábito de hidratação ou de alimentação, ou usar um template que o contém quando o tipo já existe, é rejeitado (`LifecycleError::KindAlreadyExists`). O uso de template é tudo ou nada.
- **Onde:** `docs/dominio/ciclo-de-vida.md` (Em aberto: item 5), `crates/ritmo-domain/src/lifecycle.rs:380`.
- **Pergunta:** ao usar um template com hidratação quando ela já existe, criar os outros hábitos e pular o repetido?

### <a id="serie-resumos"></a>Sequência: série de resumos com lacunas
- **Decidido:** dia sem resumo dentro da série vale como neutro (não soma, não quebra). Resumos depois de hoje são ignorados. Com data repetida, o último resumo da lista vence. A ordem da lista não importa.
- **Onde:** `docs/dominio/dia-e-sequencia.md` (Em aberto: 3).
- **Pergunta:** confirmar o tratamento de lacunas e repetições?

### <a id="recorde-hoje"></a>Recorde com hoje em andamento
- **Decidido:** o recorde usa as mesmas regras da sequência atual. Hoje cumprido soma à corrida. Hoje em andamento não soma e, por ser o último dia, não altera o maior valor. O recorde nunca fica abaixo da sequência atual.
- **Onde:** `docs/dominio/dia-e-sequencia.md` (Em aberto: 4).
- **Pergunta:** confirmar a regra do recorde?

### <a id="duracao-unidade-por-habito"></a>Unidade de duração por hábito
- **Decidido:** a duração é gravada na unidade de cada hábito, como no seed (Sono em horas, Estudos em minutos). `value` é `REAL`; 7h05 vira 7,0833 em horas.
- **Onde:** `docs/dados/banco.md` (lacuna 3).
- **Pergunta:** padronizar em minutos, ou manter a unidade por hábito?

### <a id="nutrition-goal-sem-padrao"></a>`nutrition_goal` nasce vazia
- **Decidido:** a migration `0001` não cria metas (`nutrition_goal` vazia); só o seed as insere. Sem meta de kcal, o anel não tem total e a mínima de 80% não tem base (ver [`alimentacao-kcal-ausente`](#alimentacao-kcal-ausente)).
- **Onde:** `docs/dados/banco.md` (lacuna 9), `docs/dados/seed.md`.
- **Pergunta:** o app deve nascer com metas iniciais de nutrição? Quais?

### <a id="migration-0400-nome"></a>Migration `0400` e a versão do esquema
- **Decidido:** o nome do arquivo `0400_daily_aggregates.sql` foi pedido pelo orquestrador; a versão do esquema é a posição na lista (`db.rs`), não o número do arquivo.
- **Onde:** `docs/dados/banco.md` (lacuna 2), `crates/ritmo-storage/src/db.rs`.
- **Pergunta:** manter o nome `0400`, ou renumerar para a sequência das migrations?

### <a id="seed-modo-relativo"></a>Seed em modo relativo
- **Decidido:** `seed(conn, today)` aceita `today` igual à referência ou diferente dela por um múltiplo de 7 dias; as datas se deslocam juntas e os dias da semana se mantêm. Outro `today` falha com `StorageError::SeedDateNotAligned`.
- **Onde:** `docs/dados/seed.md` (Regras de uso, item 6).
- **Pergunta:** confirmar o deslocamento em múltiplos de 7 dias?

### <a id="aplicacao-decisoes-onda-1"></a>Decisões da camada Aplicação (onda 1)
- **Decidido:**
  - Mudar o tipo de um hábito de água ou alimentação, ou torná-lo um deles, é rejeitado (os registros pertencem ao hábito). Editar `start_date` não mexe nos períodos de status.
  - O bloqueio por dependência não é imposto nos casos de uso de registro: a UI desabilita o check (`TodayHabit::blocked_by`).
  - Checkbox desmarcado apaga a linha de `habit_log`, exceto se ela ainda guardar nota, pulo ou `manual_done`.
  - Hábito de água exige `goal_ideal`. O nome da refeição é obrigatório (ver [`nova-refeicao-validacao`](#nova-refeicao-validacao)).
- **Onde:** `docs/arquitetura/estrutura-do-projeto.md` (Decisões PROVISÓRIAS da Aplicação), `crates/ritmo-app/src/usecases/habits.rs:9`, `crates/ritmo-app/src/usecases/nutrition.rs:7`.
- **Pergunta:** confirmar os quatro itens?

### <a id="zero-explicito-contador"></a>Zero digitado em contador ou duração
- **Decidido:** `checkin::set_value` apaga o registro quando o valor é 0 (`log.value = (value > 0.0).then_some(value)`), e o Analytics trata progresso 0 como "sem registro" (`progress: (… > 0.0).then_some(…)`). Zero digitado e ausência viram a mesma coisa. A regra 2 do `CLAUDE.md` diz que, em nutriente, zero digitado é válido.
- **Onde:** `crates/ritmo-app/src/usecases/checkin.rs:129`, `crates/ritmo-app/src/usecases/analytics.rs:311`, `CLAUDE.md` (regra 2), `docs/dominio/estado-do-habito.md`.
- **Pergunta:** zero digitado num contador ou duração deve ser registro (dia com 0) ou ausência, como hoje?

## <a id="area-design-system"></a>Design system

### <a id="sheet-altura-fixa"></a>Altura dos sheets
- **Decidido:** `BottomSheet.sheet-height` é uma propriedade de altura fixa, com padrão de 600 px (do esqueleto do handoff), sem altura pelo conteúdo no componente. Os sheets das telas passam a própria altura: pelo conteúdo no menu de ações, no Novo hábito, no filtro Tipo e no seletor de Configurações; a da janela menos a folga na Nova refeição.
- **Onde:** `docs/design-system/componentes.md` (Decisões provisórias, item 13), `ui/components/feedback.slint:70`, `ui/components/feedback.slint:73`, `ui/screens/sheet-nova-refeicao.slint:372`, `ui/screens/menu-do-habito.slint:172`, `ui/screens/sheet-novo-habito.slint:161`.
- **Pergunta:** fixar as alturas dos sheets em valores de design, ou deixar o sheet crescer pelo conteúdo no próprio componente?

### <a id="heatmap-hoje-borda"></a>Heatmap: borda de hoje com 2 px
- **Decidido:** no heatmap não compacto, a célula de hoje passou a ter borda de 2 px (`Theme.border-strong`; antes 1 px). No compacto continua 1 px (`Theme.border-thin`).
- **Onde:** `ui/components/progress.slint:125`, `docs/design-system/componentes.md` (Decisões provisórias, item 17).
- **Pergunta:** aceitar 2 px no heatmap não compacto, ou voltar a 1 px?

### <a id="medidas-sem-token"></a>Medidas de componente sem token (Detalhe e Calendário)
- **Decidido:**
  - Detalhe: altura do gráfico 150, altura do rótulo da linha de meta 16, célula do mapa 28, largura do selo 76, linha do histórico 52, linha da Configuração 46 e botão de ação 64 ficam como medidas locais do `.slint`, tiradas do `.dc.html`. O nome usa `type-screen-title` (28) no lugar dos 26 do design. Cada tile mostra o valor numa única string em `type-stat`, e um valor muito longo é cortado com reticências.
  - Calendário: caixa do horário (40) como constante local; ícone da categoria da lista com 34 (40 menos 6); coluna do nome da Semana do design (104) não usada (ver [`calendario-semana-alvo`](#calendario-semana-alvo)); marcador da legenda de 26 (`Theme.status-marker`) em vez de 16; linha de marcadores da matriz com 44 (46 no design).
- **Onde:** `docs/telas/detalhe-do-habito.md` (Em aberto: medidas e tipos sem token), `docs/telas/calendario.md` (Em aberto: medidas sem token), `ui/screens/detalhe-do-habito.slint:197`, `ui/screens/detalhe-do-habito.slint:204`, `ui/screens/detalhe-do-habito.slint:355`, `ui/screens/detalhe-do-habito.slint:420`, `ui/screens/detalhe-do-habito.slint:447`, `ui/screens/detalhe-do-habito.slint:542`, `ui/screens/detalhe-do-habito.slint:584`, `ui/screens/calendario.slint:163`, `ui/screens/calendario.slint:164`, `ui/screens/calendario.slint:357`.
- **Pergunta:** tokenizar essas medidas? Com quais nomes (por exemplo `detail-chart-height`, `detail-map-cell`, `detail-badge-width`)?

### <a id="theme-telas-ilustracoes"></a>Medidas das telas e ilustrações em `Theme`
- **Decidido:** medidas dos `.dc.html` que estavam soltas nas telas viraram tokens constantes em `ui/theme.slint`, nomeados pelo que a medida é: miniatura de tema de Configurações (`theme-preview-*`), linha e segmentado de Configurações (`settings-row-min-height`, `unit-segment-item-*`) e ilustração do estado vazio. Também os quadrados de ícone do Sheet Novo hábito e do Formulário (`icon-box-*`) e o ícone do diálogo de confirmação (`dialog-icon`, 48).
- **Onde:** `ui/theme.slint:195`, `ui/theme.slint:203`, `ui/theme.slint:359`, `docs/design-system/tokens.md` (Todos existem em `Theme`).
- **Pergunta:** aceitar os nomes e os valores dos tokens novos?

### <a id="radius-item"></a>Raio 12 (`radius-item`)
- **Decidido:** o raio 12 do quadrado de ícone de categoria e do item do segmentado virou o token `radius-item`, fora da escala de raios do DESIGN.md (10, 14, 16, 18, 22, 24, 28). `radius-subtask` é 9.
- **Onde:** `docs/design-system/tokens.md` (Raios; Divergências, item 3), `docs/design-system/componentes.md` (Decisões provisórias, item 8), `ui/theme.slint:154`.
- **Pergunta:** formalizar o raio 12 na escala do DESIGN.md, ou usar 14?

### <a id="partial-half"></a>`partial-half` no `DayCell` com número
- **Decidido:** a metade cheia do `DayCell` com número usa `partial-half` (`partial` a 50%), para o número continuar legível; o número usa `text` (`on-accent` no concluído, `text-muted` no não programado). Sem número (legenda, Semana) a metade é `partial` cheio, como no design. O número em `text` no não cumprido evita o contraste baixo de `missed` sobre `missed-soft`.
- **Onde:** `docs/design-system/estados-visuais.md` (Célula com número), `docs/design-system/tokens.md` (Cores de estado), `docs/design-system/componentes.md` (Decisões provisórias, item 5), `ui/theme.slint:47`, `ui/components/habits.slint:19`.
- **Pergunta:** confirmar o `partial-half`, ou o número deve ficar sobre `partial` cheio com outro contraste?

### <a id="type-control-action"></a>Tokens `type-control` (13/600) e `type-action` (14/700)
- **Decidido:** `type-control` (13/600) em Chip, Segmented, DayCell e no botão `+250 ml`; `type-action` (14/700) na ação do Snackbar, nos blocos de água e no `TextButton`. O DESIGN.md não tem essas combinações na escala. Também `type-stat-compact` e o estilo do valor das metas quantitativas (18/600).
- **Onde:** `docs/design-system/tipografia-e-icones.md` (Divergências, item 2), `docs/design-system/componentes.md` (Decisões provisórias, item 6), `ui/theme.slint:119`, `ui/theme.slint:129`, `ui/theme.slint:131`.
- **Pergunta:** formalizar os tokens na escala, ou normalizar esses textos para a escala do DESIGN.md?

### <a id="nav-label-peso"></a>Rótulo da barra de navegação: 11 px com peso 700 e 500
- **Decidido:** 11 px com peso 700 no ativo e 500 no inativo (o DESIGN.md define `micro` 11/600). O peso reforça o estado, que não depende só de cor.
- **Onde:** `docs/design-system/tipografia-e-icones.md` (Divergências, item 3), `ui/components/navigation.slint:12`, `ui/theme.slint:106`.
- **Pergunta:** manter 700/500, ou usar `micro` 11/600 nos dois estados?

### <a id="motion-control"></a>Movimento: `motion-control` e fade do scrim
- **Decidido:** `motion-control` de 160 ms para check, toggle e demais controles (o DESIGN.md diz 150–180 ms, sem token). O fade do scrim do sheet usa a mesma duração do sheet (`motion-sheet`, 280 ms). Tudo vira 0 com `Theme.reduce-motion`.
- **Onde:** `docs/design-system/movimento.md` (Tokens; Em aberto: itens 2 e 3), `ui/theme.slint:428`.
- **Pergunta:** confirmar 160 ms nos controles e 280 ms no fade do scrim?

### <a id="opacity-pressed"></a>Feedback de toque `opacity-pressed` (0,7)
- **Decidido:** botões sem fundo próprio (`+250 ml`, blocos de água) escurecem com `opacity-pressed` 0,7 no toque.
- **Onde:** `docs/design-system/tokens.md` (Todos existem em `Theme`), `docs/design-system/componentes.md` (Decisões provisórias, item 7), `ui/theme.slint:269`.
- **Pergunta:** confirmar 0,7?

### <a id="check-cadeado-sem-callback"></a>Cadeado do check não emite toque
- **Decidido:** o toque no cadeado de hábito bloqueado não emite nada. Se a tela quiser explicar o bloqueio, falta um callback.
- **Onde:** `docs/design-system/componentes.md` (Check de hábito).
- **Pergunta:** o toque no cadeado deve explicar o bloqueio (por exemplo, um snackbar `Depois de <hábito>`)?

### <a id="componentes-onda-1"></a>Componentes: escolhas da onda 1
- **Decidido:**
  - `HeroCard` é um componente à parte (a sombra não liga por flag). `Card` empilha os filhos com `content-padding` 16 e `content-spacing` 12.
  - `TextButton` (fora do catálogo) para `+ Adicionar` e `Cancelar`; o tom `muted` usa `text-muted`.
  - `Badge` com texto em `text` nos tons coloridos (contraste) e fundo `*-soft`. `StatusMarker` é um componente extra.
  - Grade de 4: padding do chip 16 (design 14), espaço da linha de hábito 12 (design 10), margem da barra 4 (design 6), alça do sheet a 8 px do topo (design 10).
  - `Icons.by-name(nome)` mapeia o nome do arquivo para a imagem; nome desconhecido devolve `cat-generic`.
  - `TextField`: `text` in-out; borda de foco ou erro de 2 px (design 1,5). `ConfirmDialog` sem animação.
  - `WaterQuickAdd` com gota (76 de altura, raio 18). `MetricTile` com valor em `stat` 24 (não os 20 do `Main.dc.html`). `Heatmap` com células tipadas.
- **Onde:** `docs/design-system/componentes.md` (Decisões provisórias, itens 1 a 4 e 9 a 17), `ui/components/buttons.slint:89`, `ui/components/forms.slint:8`, `ui/components/surfaces.slint:25`, `ui/components/surfaces.slint:35`, `ui/icons.slint:69`.
- **Pergunta:** confirmar essas escolhas, ou revisar alguma uma a uma?

## <a id="area-processo"></a>Processo

### <a id="android-nao-compilado"></a>Kotlin, Gradle e manifest nunca compilados
- **Decidido:** o projeto Gradle (`android/`), o Kotlin e o `AndroidManifest.xml` foram escritos sem compilador (sem Android SDK nem NDK na máquina de desenvolvimento). O código `cfg(target_os = "android")` do Rust também não foi compilado; o JNI foi checado no host com a feature `host-check`. Alarmes, notificações, `Concluir`, canais, boot, o seletor de arquivos e `chrono::Local` no Android nunca foram testados em aparelho. O CI do APK valida a compilação.
- **Onde:** `docs/arquitetura/android.md` (O que não foi verificado; Como buildar o APK), `android/build-apk.sh`.
- **Pergunta:** liberar o APK só depois de o CI compilar e de um teste em aparelho dos alarmes, das notificações e do backup?

## <a id="area-outras"></a>Outras pendências

Pontos sem marca PROVISÓRIO, herdados da versão anterior deste arquivo. Resolver ao chegar na tela ou na regra.

- Divergências `.dc.html` × DESIGN.md por tela (ordem do Dashboard, Sono 7h05, célula do mês no calendário, KPIs do Ano, chip de refeição salva). Regra: vale o DESIGN.md, ajustado por [decisoes.md](decisoes.md). Ver [telas/README.md](telas/README.md).
- Comportamentos não desenhados: pulado, bloqueado com várias dependências, confirmação ao desmarcar (ver [`dashboard-confirmar-desmarcar`](#dashboard-confirmar-desmarcar)), seletor de período no Analytics (ver [`analytics-chip-intervalo`](#analytics-chip-intervalo)), diálogos de importar e apagar tudo (ver [`config-textos`](#config-textos)), mensagens de erro do Formulário (ver [`form-erros`](#form-erros)). Ver "Em aberto" em cada arquivo de [telas/](telas/README.md).
- Ambiguidades menores de domínio: mensal no dia 31 (ver [`programacao-mensal-dia-31`](#programacao-mensal-dia-31)), lembretes de hábito pausado (ver [`lembretes-dias-programados`](#lembretes-dias-programados)), arredondamento de oz e kJ, formato do backup (ver [`backup-formato`](#backup-formato)). Ver "Em aberto" em cada arquivo de [dominio/](dominio/README.md).
- Decisões de stack não cobertas por D9 (modelo de threads, formato do backup). Ver [arquitetura/stack.md](arquitetura/stack.md).
- `screens/png/` não existe no handoff: exportar do canvas se quiser comparação visual.
- Reagir à troca de tema do sistema com o app aberto, cor dos ícones da barra de status, insets e botão voltar no Android: pendentes e não implementados ([arquitetura/android.md](arquitetura/android.md)).
- Virada do dia com o app em primeiro plano (meia-noite): o handoff não define o que acontece. Ao voltar ao primeiro plano, o Dashboard recalcula ([arquitetura/android.md](arquitetura/android.md), Datas e virada do dia).
