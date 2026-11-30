# Telas

Índice das specs de tela do Ritmo e as regras que valem para todas.

Fonte: [DESIGN.md §4, §5](../ritmo-design-handoff/DESIGN.md) · [screens/README.md](../ritmo-design-handoff/screens/README.md) · [decisoes.md](../decisoes.md)

## Índice

| Tela | Spec | Referência visual (`.dc.html`) | DESIGN.md |
|---|---|---|---|
| Navegação (barra, ⚙, voltar, transições) | [navegacao.md](navegacao.md) | [NavBar](../ritmo-design-handoff/screens/NavBar.dc.html) | §3, §4 |
| Dashboard (Início) | [dashboard.md](dashboard.md) | [Main](../ritmo-design-handoff/screens/Main.dc.html) | §5.1 |
| Calendário (Dia, Semana, Mês) | [calendario.md](calendario.md) | [Calendar](../ritmo-design-handoff/screens/Calendar.dc.html) | §5.2 |
| Hábitos (gerenciamento) | [habitos.md](habitos.md) | [Habits](../ritmo-design-handoff/screens/Habits.dc.html) | §5.3 |
| Detalhe do hábito | [detalhe-do-habito.md](detalhe-do-habito.md) | [HabitDetail](../ritmo-design-handoff/screens/HabitDetail.dc.html) | §5.4 |
| Analytics | [analytics.md](analytics.md) | [Analytics](../ritmo-design-handoff/screens/Analytics.dc.html) | §5.5 |
| Configurações | [configuracoes.md](configuracoes.md) | [Settings](../ritmo-design-handoff/screens/Settings.dc.html) | §5.6 |
| Sheet Novo hábito (+) | [sheet-novo-habito.md](sheet-novo-habito.md) | [CreateSheet](../ritmo-design-handoff/screens/CreateSheet.dc.html) | §5.7 |
| Formulário de hábito | [formulario-de-habito.md](formulario-de-habito.md) | [HabitForm](../ritmo-design-handoff/screens/HabitForm.dc.html) | §5.8 |
| Treino (subtarefas) | [treino.md](treino.md) | [Workout](../ritmo-design-handoff/screens/Workout.dc.html) | §5.9 |
| Alimentação | [alimentacao.md](alimentacao.md) | [Nutrition](../ritmo-design-handoff/screens/Nutrition.dc.html) | §5.10 |
| Sheet Nova refeição | [sheet-nova-refeicao.md](sheet-nova-refeicao.md) | [MealSheet](../ritmo-design-handoff/screens/MealSheet.dc.html) | §5.11 |
| Hidratação | [hidratacao.md](hidratacao.md) | [Hydration](../ritmo-design-handoff/screens/Hydration.dc.html) | §5.12 |
| Estados especiais (vazio, Dia completo, sheet de ações, diálogo de exclusão, listas vazias) | [estados-especiais.md](estados-especiais.md) | [EmptyState](../ritmo-design-handoff/screens/EmptyState.dc.html), [DayComplete](../ritmo-design-handoff/screens/DayComplete.dc.html), [HabitMenu](../ritmo-design-handoff/screens/HabitMenu.dc.html), [ConfirmDelete](../ritmo-design-handoff/screens/ConfirmDelete.dc.html) | §5.13 |

Os arquivos `LogoMark`, `LogoVersoes`, `LogoIcone` e `Components` do handoff não são telas. `Components` é coberto em [../design-system/](../design-system/README.md).

## Regras gerais

- Quatro abas principais (Início, Calendário, Hábitos, Analytics) mostram a barra inferior e o botão ⚙ no cabeçalho. Toda outra tela é empilhada: sem barra inferior, com seta de voltar. Detalhes em [navegacao.md](navegacao.md).
- Implemente uma tela por vez, na ordem de [DESIGN.md §9](../ritmo-design-handoff/DESIGN.md). Termine e verifique antes de passar para a próxima.
- Ao implementar uma tela, abra o `.dc.html` correspondente para medidas, espaçamentos, textos e ordem dos elementos. As specs deste diretório dizem o que a tela faz; o `.dc.html` diz como ela se parece.
- Se existir `screens/png/`, compare a tela pronta com a imagem de mesmo nome. Hoje a pasta não existe no handoff.
- O `.slint` só exibe e emite callbacks. Percentuais, estados, sequência e totais chegam calculados do domínio ([../convencoes/slint.md](../convencoes/slint.md)). As specs apontam a regra em [../dominio/](../dominio/README.md) em vez de repeti-la.
- Light e Dark têm o mesmo layout e trocam só tokens. Todo `.dc.html` tem a prop `dark`.
- [`decisoes.md`](../decisoes.md) (D1–D13) vale sobre o DESIGN.md nos pontos que toca. Onde uma spec depende de uma decisão, ela cita "(decisão Dn, ver ../decisoes.md)". Leia o arquivo antes de implementar uma tela.
- Quando o `.dc.html` e o DESIGN.md divergem, vale o DESIGN.md. Cada spec registra o que encontrou na seção "Divergências / Em aberto", quando houver item. Alturas: botão 52 e campo de texto 48, e as diferenças nos `.dc.html` são ignoradas (decisão D12).
- Estados de hábito e de dia seguem a decisão D2 (dia passado abaixo da mínima é não cumprido; parcial em dia passado é mínima atingida; hoje sem progresso é pendente) e a D8 (dia sem hábito programado é neutro, com o visual de não programado). Ver [../design-system/estados-visuais.md](../design-system/estados-visuais.md).
- Item em "Em aberto" é comportamento que o design não define. Não decida sozinho: pergunte ao usuário ([../convencoes/fluxo-de-trabalho.md](../convencoes/fluxo-de-trabalho.md)).
- O `.dc.html` mostra dados de exemplo fixos (sequência 12, recorde 34, "81%", mapas de calor aleatórios). Nada disso é regra. O valor real vem do domínio.
- Alvo de toque mínimo 44×44 ([critérios de aceite](../qualidade/criterios-de-aceite.md)). Alguns controles do desenho ficam abaixo disso: chips (36 de altura), botão "+250 ml" (36), botões "+ Adicionar" de refeição salva (36), ⋮ da lista de Hábitos (36 de largura), botões de desfazer da lista de água (40×40), remover subtarefa e dependência no formulário (40×40). Mantenha o visual do `.dc.html` e estenda a área tocável a 44×44.

## Pontos em aberto que atravessam várias telas

Cada item aparece de novo na spec da tela onde pesa mais.

- Sono 7h05 aparece como concluído no Dashboard e no Calendário do design. Pela regra do estado do hábito (meta ideal 8h), seria parcial. As telas derivam o estado, não copiam o exemplo.
- O design usa "dias perfeitos" e "dias com metas cumpridas" como se fossem a mesma coisa (Calendário, Analytics). No domínio são dois conceitos diferentes ([dia-e-sequencia.md](../dominio/dia-e-sequencia.md)).
- Dia sem nenhum hábito programado tem estado neutro (decisão D8), mas o conteúdo das telas não está desenhado (Dashboard, Calendário, Dia completo).
- Sem hábito de Alimentação ou Hidratação, o Registro rápido abre a criação dele (decisão D4). O que os cards do Dashboard mostram nesse caso não está definido.
- Toque no scrim de sheet e diálogo, e voltar na raiz de uma aba, não estão definidos.
- Confirmação ao desmarcar (setting "Confirmar ao desmarcar") não tem diálogo desenhado.
- Estado "bloqueado por dependência" e "pulado" não estão desenhados em nenhuma tela. O texto do bloqueio está em [dashboard.md](dashboard.md).
