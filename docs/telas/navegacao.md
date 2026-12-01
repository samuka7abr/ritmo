# Navegação

Como o usuário se move entre telas: barra inferior, botão ⚙, transições, pilha de voltar e a regra da tela "Dia completo".

Fonte: [DESIGN.md §3, §4, §8](../ritmo-design-handoff/DESIGN.md) · [screens/NavBar.dc.html](../ritmo-design-handoff/screens/NavBar.dc.html)

## Referência visual

[NavBar.dc.html](../ritmo-design-handoff/screens/NavBar.dc.html) tem a prop `active` (`dashboard`, `calendar`, `habits`, `analytics`, `none`). Cada tela de aba importa a barra com o `active` certo.

## Barra inferior

Cinco slots, nesta ordem: Início, Calendário, (+), Hábitos, Analytics.

| Slot | Rótulo | Destino |
|---|---|---|
| 1 | `Início` | [Dashboard](dashboard.md) |
| 2 | `Calendário` | [Calendário](calendario.md) |
| 3 | (+) | [Sheet Novo hábito](sheet-novo-habito.md), por cima da aba atual |
| 4 | `Hábitos` | [Hábitos](habitos.md) |
| 5 | `Analytics` | [Analytics](analytics.md) |

- Altura 88, acima da área de gestos do Android (insets, ver [../arquitetura/android.md](../arquitetura/android.md)).
- Item ativo: pílula accent-soft 56×32 atrás do ícone, rótulo em peso 700 e traço mais grosso. Demais itens em text-muted.
- FAB (+): 64×64, raio 22, accent, borda de 4 px na cor `bg` (efeito de recorte), sobe 30 px acima da barra. Rótulo de acessibilidade: `Criar hábito ou registrar atividade`.
- A barra aparece só nas quatro abas e no estado vazio (que é o Dashboard). Não aparece em tela empilhada, sheet nem em "Dia completo".

## Botão ⚙ no cabeçalho

- Presente no cabeçalho das 4 abas (e no estado vazio). Botão 44×44, raio 14, fundo surface com borda `line`, ícone 20. Rótulo de acessibilidade `Configurações`.
- Abre [Configurações](configuracoes.md), que é tela empilhada com seta de voltar.

## Transições (DESIGN.md §4)

| De | Ação | Para |
|---|---|---|
| Qualquer aba | (+) | Sheet "Novo hábito" (tipos + registro rápido) |
| Sheet Novo hábito | toca um tipo | Formulário de hábito, pré-preenchido com o tipo |
| Sheet Novo hábito | Registro rápido, Refeição | Sheet Nova refeição. Sem hábito de Alimentação cadastrado: Formulário de hábito pré-preenchido com o tipo (decisão D4, ver [../decisoes.md](../decisoes.md)) |
| Sheet Novo hábito | Registro rápido, Água | Tela Hidratação. Sem hábito de Hidratação cadastrado: Formulário de hábito pré-preenchido com o tipo e meta de 3.000 ml (decisão D4) |
| Sheet Novo hábito | Usar template | Hábitos (seção Templates) |
| Dashboard | toca linha de treino | Treino (subtarefas) |
| Dashboard | toca Alimentação ou card Nutrição | Alimentação |
| Dashboard | toca Hidratação ou card Água | Hidratação |
| Dashboard | toca outro hábito | Detalhe do hábito |
| Dashboard | faixa de 7 dias | Calendário |
| Hábitos | toca item | Detalhe do hábito |
| Hábitos, Detalhe | ⋮ | Sheet Ações do hábito |
| Ações, Detalhe | Excluir | Diálogo de exclusão |
| Detalhe | ✎ | Formulário (modo edição) |
| Alimentação | Adicionar refeição, ou toca refeição | Sheet Nova refeição (criar ou editar) |
| Dashboard, ao concluir o último hábito do dia | automático | Tela "Dia completo" (uma vez por dia) |

### Transições que só aparecem no `.dc.html`

O design desenha estes links e o §4 não os lista. Trate como parte do desenho, e confirme os marcados com "?" na seção de Em aberto.

| De | Ação | Para | Onde está |
|---|---|---|---|
| Dashboard | "Gerenciar" | Hábitos | [Main](../ritmo-design-handoff/screens/Main.dc.html) |
| Treino | ⋮ | Sheet Ações do hábito | [Workout](../ritmo-design-handoff/screens/Workout.dc.html) |
| Analytics | toca hábito em "Taxa por hábito" | Detalhe do hábito | [Analytics](../ritmo-design-handoff/screens/Analytics.dc.html) |
| Hábitos | toca card de template ou "Novo template" | Formulário (?) | [Habits](../ritmo-design-handoff/screens/Habits.dc.html) |
| Detalhe | Duplicar | fica no Detalhe (cópia direta, [D14](../decisoes.md#d14-duplicar-é-cópia-direta-provisório); o `.dc.html` abre o Formulário) | [HabitDetail](../ritmo-design-handoff/screens/HabitDetail.dc.html) |
| Detalhe | Pausar, Arquivar | Hábitos | [HabitDetail](../ritmo-design-handoff/screens/HabitDetail.dc.html) |
| Sheet Ações | Duplicar | o sheet fecha (cópia direta, [D14](../decisoes.md#d14-duplicar-é-cópia-direta-provisório); o `.dc.html` abre o Formulário) | [HabitMenu](../ritmo-design-handoff/screens/HabitMenu.dc.html) |
| Sheet Ações | Ver histórico | Detalhe do hábito | [HabitMenu](../ritmo-design-handoff/screens/HabitMenu.dc.html) |
| Sheet Ações | Salvar como template, Pausar, Arquivar | Hábitos | [HabitMenu](../ritmo-design-handoff/screens/HabitMenu.dc.html) |
| Alimentação | "Editar metas" | Formulário (?) | [Nutrition](../ritmo-design-handoff/screens/Nutrition.dc.html) |
| Estado vazio | "Criar primeiro hábito" | Sheet Novo hábito | [EmptyState](../ritmo-design-handoff/screens/EmptyState.dc.html) |
| Estado vazio | "Usar" em template | Formulário (?) | [EmptyState](../ritmo-design-handoff/screens/EmptyState.dc.html) |
| Dia completo | "Ver resumo do dia" | Calendário, visão Dia | [DayComplete](../ritmo-design-handoff/screens/DayComplete.dc.html) |
| Dia completo | "Voltar ao início", ✕ | Dashboard | [DayComplete](../ritmo-design-handoff/screens/DayComplete.dc.html) |

## Telas empilhadas e abas

| Tipo | Telas | Barra inferior | Voltar |
|---|---|---|---|
| Aba | Dashboard, Calendário, Hábitos, Analytics | sim | não tem seta |
| Empilhada | Treino, Alimentação, Hidratação, Detalhe, Configurações, Formulário | não | seta no cabeçalho |
| Sheet | Novo hábito, Nova refeição, Ações do hábito | não (scrim por cima) | ✕ no sheet (Ações não tem ✕) |
| Diálogo | Excluir hábito | não (scrim por cima) | botão Cancelar |
| Tela cheia | Dia completo | não | ✕ no canto superior direito |

O Formulário usa ✕ (`Fechar sem salvar`) em vez de seta. Mesmo assim é tela empilhada.

## Pilha de voltar

O botão ou gesto voltar do Android fecha, nesta ordem: sheet, diálogo, tela empilhada. Se há um sheet aberto, ele fecha primeiro. Se há um diálogo sobre uma tela, o diálogo fecha antes da tela.

Exemplos:

- Detalhe com diálogo de exclusão aberto: voltar fecha o diálogo e fica no Detalhe. Voltar de novo sai do Detalhe.
- Hábitos com sheet de ações aberto: voltar fecha o sheet e fica em Hábitos.
- Alimentação com sheet Nova refeição: voltar fecha o sheet e fica em Alimentação.

Implementação em Rust/Slint: [DESIGN.md §8](../ritmo-design-handoff/DESIGN.md) ("Voltar") e [../arquitetura/android.md](../arquitetura/android.md). A pilha vive no `Navigator` (`crates/ritmo-ui/src/nav.rs`, com testes dos exemplos acima) e é espelhada no global `Nav` de `ui/nav.slint`. As escolhas para os pontos em aberto estão em [Decisões provisórias de navegação](#decisões-provisórias-de-navegação).

Voltar de uma tela empilhada devolve o usuário à tela de onde ele veio (aba ou outra empilhada). O `.dc.html` usa destinos fixos em vários voltares (por exemplo, Configurações, Treino e Hidratação voltam sempre ao Dashboard). Isso é simplificação do protótipo: siga a pilha.

## "Dia completo" uma vez por dia

- Gatilho: o usuário conclui o último hábito pendente do dia, no Dashboard. A tela abre sozinha, sem toque extra.
- Condição de "último": todos os hábitos programados para hoje estão concluídos, sem contar os pulados. Estado do hábito em [estado-do-habito.md](../dominio/estado-do-habito.md), conjunto do dia em [dia-e-sequencia.md](../dominio/dia-e-sequencia.md).
- Uma vez por dia: depois de exibida, não reaparece no mesmo dia, mesmo que o usuário desmarque um hábito e conclua de novo. No dia seguinte volta a valer.
- Controle: a data do último dia em que a tela foi exibida fica na chave `ui.day_complete_shown_on` da tabela `setting` (decisão D7, ver [../decisoes.md](../decisoes.md)). Gravar ao exibir.
- Só vale para hoje. Concluir hábitos de outro dia não dispara a tela.
- Conteúdo e botões em [estados-especiais.md](estados-especiais.md).

## Divergências / Em aberto

- Voltar com o gesto na raiz de uma aba (Dashboard, por exemplo): sair do app, ir para o Dashboard, outra regra? Não definido. A setting "Tela inicial" ([configuracoes.md](configuracoes.md)) escolhe a aba em que o app abre; com ela em outra aba, voltar na raiz dessa aba ainda vai ao Dashboard antes de sair.
- Toque no scrim de sheet ou diálogo fecha? Não definido. O `.dc.html` não tem handler no scrim.
- Sheet que leva a outra tela (Novo hábito, Refeição ou Água): o sheet fecha e, ao voltar, o usuário cai onde? O `.dc.html` volta para Alimentação (Nova refeição) e Dashboard (Hidratação). Pela regra de pilha seria a aba de origem do (+). Confirmar.
- Nova refeição aberta a partir do sheet (+): depois de Adicionar, o usuário fica na aba de origem ou vai para Alimentação? Não definido.
- Dia completo disparado fora do Dashboard: se o último hábito é concluído em Treino, Hidratação (+250 ml), Detalhe ou sheet de ações, a tela abre na hora ou ao voltar ao Dashboard? O §4 só cita o Dashboard.
- Fechar o Formulário (✕ ou voltar) com alterações não salvas: descartar direto ou confirmar? Não definido.
- Cards de template e "Novo template" levam ao Formulário no `.dc.html`. O §6.8 diz que "Usar" cria hábitos a partir do template. Confirmar o que acontece com template de vários hábitos.
- "Editar metas" na Alimentação leva ao Formulário, mas o Formulário não tem campos de metas de macronutrientes. Confirmar o destino real.
- Treino tem ⋮ no cabeçalho no `.dc.html`, e o §4 só lista Hábitos e Detalhe. Seguir o `.dc.html`, salvo decisão em contrário.
- Dia completo: o fundo usa o token `accent-soft` (decisão D12). Os cartões usam um tom esverdeado próprio no `.dc.html` que não é token. Qual token usar neles não está definido. Ver [../design-system/tokens.md](../design-system/tokens.md).
- Trocar de aba preserva rolagem e filtros da aba que saiu? O design não diz.

## Decisões provisórias de navegação

**[PROVISÓRIO](../pendencias.md#area-navegacao):** a navegação (`ui/nav.slint`, `ui/app.slint`, `crates/ritmo-ui/src/nav.rs`) precisou escolher um comportamento conservador para cada ponto em aberto acima, sem decisão do usuário. Todas as telas da tabela "Telas empilhadas e abas" estão ligadas a ela. Cada item continua "Em aberto" e deve ser confirmado; mudar a escolha é editar o `Navigator` (e seus testes) e esta lista.

| Ponto em aberto | Escolha implementada |
|---|---|
| [Voltar na raiz do Dashboard](../pendencias.md#voltar-raiz-dashboard) | O `Navigator` devolve `BackOutcome::Exit` ("sair"): `Nav.back()` devolve `false` e a tecla é rejeitada. O backend Android do Slint encerra a Activity quando nenhum handler aceita o `Key.Back`; no desktop não acontece nada |
| [Aba em que o app abre](../pendencias.md#voltar-raiz-tela-inicial) | A da setting `home.screen` (Tela inicial): `dashboard`, `calendar`, `habits` ou `analytics`; valor desconhecido abre o Dashboard (`settings::HomeScreen`, lido em `Ui::new`). Voltar na raiz dela segue a linha abaixo |
| [Voltar na raiz de outra aba](../pendencias.md#voltar-raiz-tela-inicial) | Vai ao Dashboard |
| [Toque no scrim](../pendencias.md#scrim-fecha) | Fecha o sheet (`Nav.close-sheet`) e cancela o diálogo (`Nav.close-dialog`) |
| [Sheet que leva a outra tela](../pendencias.md#sheet-destino-pilha) | O sheet fecha, a tela entra na pilha **sobre a aba de origem**, e voltar cai nessa aba (regra de pilha, não os destinos fixos do `.dc.html`) |
| [Registro rápido › Refeição](../pendencias.md#registro-rapido-cartao-existente) | Substitui o sheet Novo hábito pelo sheet Nova refeição. Ao Adicionar, o sheet só fecha e o usuário fica onde estava. A regra D4 (sem hábito de Alimentação abre o Formulário) é da tela, não do `Navigator` |
| [Registro rápido › Água](../pendencias.md#registro-rapido-cartao-existente) | Fecha o sheet e abre Hidratação sobre a aba de origem |
| [`Usar template` no sheet Novo hábito](../pendencias.md#sheet-usar-template) | Fecha o sheet e vai à aba Hábitos (limpa a pilha) |
| [Dia completo fora do Dashboard](../pendencias.md#dia-completo-fora-dashboard) | `show-day-complete` empilha em qualquer origem; quem decide o gatilho e "uma vez por dia" é o Rust (S1). Voltar volta à tela de baixo. `Voltar ao início` e ✕ vão ao Dashboard (limpam a pilha); `Ver resumo do dia` abre o Calendário em foco no dia de hoje (visão Dia) |
| [Duplicar (Detalhe, sheet de ações)](../pendencias.md#duplicar-copia-direta) | Cópia direta do §6.8 nos dois, sem Formulário: o sheet fecha e o Detalhe fica onde está ([D14](../decisoes.md#d14-duplicar-é-cópia-direta-provisório)) |
| [Card de template, `Novo template`, `Usar`](../pendencias.md#template-usar-formulario) | Abre o Formulário em modo template (`open-form-template(id)`, 0 = novo template), como no `.dc.html` |
| [`Editar metas` na Alimentação](../pendencias.md#alimentacao-editar-metas) | Abre o Formulário em edição do hábito de Alimentação |
| [Excluir, Arquivar, Pausar, Salvar como template, Salvar o Formulário](../pendencias.md#exclusao-destino) | Vão à aba Hábitos e limpam a pilha (destinos do `.dc.html`), mesmo quando a origem é o Dashboard ou Analytics |
| [Fechar o Formulário com alterações](../pendencias.md#form-descartar-sem-confirmar) | Descarta direto (sem confirmação) |
| [Trocar de aba](../pendencias.md#trocar-aba-limpa-estado) | Limpa pilha, sheet, diálogo e o foco do Calendário. Não preserva rolagem nem filtros |
| [`Ver histórico` no sheet de ações aberto sobre o Detalhe do mesmo hábito](../pendencias.md#navegacao-detalhes) | Não empilha um Detalhe igual (a tela de baixo já é ele) |
| [Linha de hábito no Dashboard](../pendencias.md#navegacao-detalhes) | Abre a tela pelo tipo do hábito (`kind`): treino abre Treino, alimentação abre Alimentação, hidratação abre Hidratação, o resto abre o Detalhe. No Analytics a linha sempre abre o Detalhe |

Tecla voltar: o `app.slint` trata `Escape` (desktop) e `Key.Back` (botão voltar do Android) chamando `Nav.back()`. Pelo código do backend `backend-android-activity-06` do Slint 1.19.1 (`javahelper.rs`), o botão voltar chega como `Key.Back` (`KeyPressed` e `KeyReleased`) e, se nenhum dos dois for aceito, o backend chama `Activity.finish()`: é isso que implementa o "sair" provisório. Confirmado só na leitura do código e no teste headless (`crates/ritmo-ui/tests/navigation.rs`); falta conferir em aparelho ([../arquitetura/android.md](../arquitetura/android.md)).
