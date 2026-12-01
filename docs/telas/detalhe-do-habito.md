# Detalhe do hábito

Histórico individual de um hábito: números, gráfico dos últimos 14 dias, mapa do mês, histórico de registros, configuração e ações.

Fonte: [DESIGN.md §5.4](../ritmo-design-handoff/DESIGN.md) · [screens/HabitDetail.dc.html](../ritmo-design-handoff/screens/HabitDetail.dc.html)

## Referência visual

[HabitDetail.dc.html](../ritmo-design-handoff/screens/HabitDetail.dc.html). O exemplo é o hábito Leitura (mecanismo quantidade, em páginas). Tela empilhada, sem barra inferior ([navegacao.md](navegacao.md)).

## Estrutura (de cima para baixo)

1. **Cabeçalho.** Seta de voltar (`Voltar`), título `Detalhes do hábito` (16/600), ✎ (`Editar hábito`) e ⋮ (`Mais ações`).
2. **Identidade.** Ícone de 60 (raio 18, cor da categoria com alpha), nome em Space Grotesk 26 e descrição (13 muted).
3. **Selos** (12/600, raio 10): mecanismo (`Quantidade · páginas`), recorrência (`Diário · 21:30`) e categoria (`Leitura`, na cor da categoria).
4. **Tiles 2×2:**

   | Tile | Valor | Legenda |
   |---|---|---|
   | `Taxa de conclusão` | `87%` | `+5 p.p. vs outubro` (accent) |
   | `Sequência atual` | `9 dias` | `Recorde: 41 dias` (muted) |
   | `Total lido` (total acumulado) | `1.240 págs` | `Desde 12 mar 2026` |
   | `Média diária` | `21,4 págs` | `Acima da meta ideal` (accent) |

5. **Gráfico de barras** `Páginas por dia`, com `Últimos 14 dias`:
   - Uma barra por dia, com o número do dia embaixo.
   - Barra cheia na cor do hábito quando atinge a meta ideal. Barra clara (alpha menor) entre mínima e ideal. Barra em missed abaixo da mínima.
   - Duas linhas tracejadas de meta: ideal (cor do hábito, rótulo `ideal 20`) e mínima (muted, rótulo `mín. 10`).
6. **Mapa do mês.** Card com o nome do mês (`Novembro`) e `27 de 30 dias na meta`. Grade de 10 colunas, uma célula de 28 de altura por dia com o número. Três estados: meta ideal (cor cheia, texto sobre a cor), meta mínima (cor clara) e não cumprido (surface-2, texto muted).
7. **Histórico.** Linhas com data (`Hoje, 30 nov`), `Registrado às 21:48`, valor (`20 págs`) e selo de 76 px: `Ideal`, `Mínima` ou `Não cumprido`.
8. **Configuração.** Resumo em linhas chave e valor:

   | Chave | Exemplo |
   |---|---|
   | `Frequência` | `Diária · todos os dias` |
   | `Horário` | `21:30` |
   | `Lembrete local` | `21:00 · 30 min antes` |
   | `Meta mínima / ideal` | `10 / 20 páginas` |
   | `Dependência` | `Após Estudos · Inglês` |
   | `Período` | `12 mar 2026 · sem término` |

9. **Ações.** Grade de quatro botões (64 de altura): `Editar`, `Duplicar`, `Pausar`, `Arquivar`. Abaixo, `Excluir hábito` (texto e ícone em missed, borda missed-soft; altura 52, decisão D12: botão 52, e não os 48 do `.dc.html`).

## Interações

| Toque | Resultado |
|---|---|
| Seta de voltar | volta à tela de origem (Hábitos, Dashboard, Analytics) |
| ✎ | [Formulário](formulario-de-habito.md) em modo edição |
| ⋮ | Sheet Ações do hábito ([estados-especiais.md](estados-especiais.md)) |
| `Editar` | Formulário em modo edição |
| `Duplicar` | cópia direta, a mesma do sheet de ações (`habits::duplicate_habit`); a tela fica no original, já atualizada, sem snackbar ([D14](../decisoes.md#d14-duplicar-é-cópia-direta-provisório)). Desabilitado em água e alimentação (D4) |
| `Pausar` | pausa o hábito ([ciclo-de-vida.md](../dominio/ciclo-de-vida.md)); a tela fica e já vem atualizada. Vira `Retomar` se pausado; desabilitado se arquivado |
| `Arquivar` | arquiva o hábito, e a tela fica atualizada. Vira `Restaurar` se arquivado |
| `Excluir hábito` | diálogo de exclusão ([estados-especiais.md](estados-especiais.md)) |

Pausar e arquivar levam a Hábitos no `.dc.html` e não têm confirmação desenhada. Aqui não há confirmação nem snackbar, e a tela continua aberta com o novo status (ver Em aberto).

Quem chega aqui: Dashboard (hábito que não é treino, alimentação nem hidratação), Hábitos, Analytics e o item "Ver histórico" do sheet de ações.

## Dados exibidos e origem

| Item | Origem |
|---|---|
| Nome, descrição, ícone, cor, categoria | `habit` |
| Selos e linhas de Configuração | `habit`: `tracking`, `unit`, `frequency`, `weekdays_mask`, `time_of_day`, `goal_min`, `goal_ideal`, `start_date`, `end_date`, `reminder`, `habit_dependency`. Alimentação: metas derivadas de `nutrition_goal` (decisão D5) |
| Estado do hábito em cada dia (barras, mapa, selos do histórico) | [estado-do-habito.md](../dominio/estado-do-habito.md). Ideal, mínima e não cumprido saem da comparação de `habit_log.value` com `goal_ideal` e `goal_min` (decisão D2: dia passado abaixo da mínima é não cumprido). Sem `goal_min`, vale mínima = ideal (decisão D3). |
| Valores do histórico | progresso do dia no mecanismo do hábito (`habit_log.value`, subtarefas feitas, água em ml, kcal) |
| `Registrado às` | `habit_log.updated_at` (checkbox e valor); última marcação (subtarefas); último toque de água ou última refeição (hidratação e alimentação) |
| Dependência | `habit_dependency` ([subtarefas-e-dependencias.md](../dominio/subtarefas-e-dependencias.md)) |
| Taxa de conclusão | `rate::completion_rate` ([dia-e-sequencia.md](../dominio/dia-e-sequencia.md)), a mesma da lista de Hábitos |
| Sequência, recorde, total, média, mapa do mês e histórico | `ritmo_domain::habit_stats`, a partir do estado do dia que o motor já calcula |

Dias não programados e pulados não entram na taxa nem no gráfico como não cumpridos.

Código: caso de uso `ritmo_app::usecases::habit_detail::load` (tudo numa leitura), regras puras em `ritmo_domain::habit_stats` e textos em `crates/ritmo-ui/src/screens/detalhe_do_habito/text.rs`. O `.slint` só exibe.

## Estados

- **Hábito pausado ou arquivado.** O histórico é mantido ([ciclo-de-vida.md](../dominio/ciclo-de-vida.md)). A identidade ganha um selo `Pausado` ou `Arquivado`, e os botões mudam (P17, ver Em aberto).
- **Sem registros.** A tela inteira funciona: sequência `0 dias`, total `0`, média `—` se não houver dia contado, barras vazias, mapa só com não cumpridos, e histórico com `Sem registro` (P15).
- **Carregando.** Não há. Dados locais.
- **Erro de validação.** Não se aplica. A edição acontece no Formulário.

## Textos exatos

`Detalhes do hábito`, `Taxa de conclusão`, `Sequência atual`, `Recorde: N dias`, `Média diária`, `Acima da meta ideal`, `ideal N`, `mín. N`, `Últimos 14 dias`, `Histórico`, `Registrado às HH:MM`, `Ideal`, `Mínima`, `Não cumprido`, `Configuração`, `Editar`, `Duplicar`, `Pausar`, `Arquivar`, `Excluir hábito`.

## Divergências / Em aberto

Itens marcados **[PROVISÓRIO](../pendencias.md#area-habitos)** estão implementados como descrito e valem até o usuário decidir; ao decidir, remova a marca e o item. A numeração Pn é a do plano da sessão C.

- **[PROVISÓRIO](../pendencias.md#detalhe-sequencia-recorde): P10, sequência e recorde por hábito.** As regras da sequência do dia (§6.3) aplicadas a um hábito só: dia programado, não pulado e com a mínima atingida cumpre; programado sem a mínima falha; não programado, pulado ou pausado é neutro (não soma nem quebra); hoje em andamento não quebra. O recorde é a maior corrida pela mesma regra. Implementação: `habit_stats::habit_streaks`, que reusa `day::streaks` com um dia de um hábito só.
- **[PROVISÓRIO](../pendencias.md#habito-taxa-30-dias): P11, taxa de conclusão.** Concluídos sobre programados não pulados dos últimos 30 dias até hoje (`rate::completion_rate`: hoje entra só se concluído; parcial não conta como concluído). A legenda `+N p.p. vs <mês anterior>` compara a taxa já arredondada com a do mês calendário anterior inteiro; sem dia contável no mês anterior, a legenda some. Delta negativo usa `-N`, em missed; zero usa `0 p.p.`, em muted.
- **[PROVISÓRIO](../pendencias.md#detalhe-total-media): P12, total, média e dias concluídos.** Total = soma do progresso diário desde `start_date` até hoje. Média = total ÷ dias programados e não pulados já passados, mais hoje (hoje entra mesmo sem registro, então a média sobe ao longo do dia). A legenda da média compara com as metas: `Acima da meta ideal`, `Na meta ideal`, `Abaixo da meta ideal` ou `Abaixo da meta mínima`. Rótulo do tile de total: `Total lido` quando a unidade começa com `pág`, senão `Total acumulado`; unidade `páginas` aparece como `págs` nos valores e por extenso na Configuração. Checkbox e subtarefas: o tile de total vira `Dias concluídos` (contagem de dias com a meta ideal) e o de média vira `Dias na meta` (% dos dias contados com a mínima atingida, legenda `dos dias programados`). Sem dia contado, `—`. Em alimentação, o dia sem refeição entra com 0 na média ([PROVISÓRIO](../pendencias.md#detalhe-media-alimentacao-zero)).
- **[PROVISÓRIO](../pendencias.md#detalhe-grafico-14-dias): P13, gráfico dos últimos 14 dias.** O valor é o progresso do dia no mecanismo (checkbox 0 ou 1, subtarefas feitas, água em L ou oz, kcal ou kJ). Título `<Unidade> por dia` (`Páginas por dia`, `Minutos por dia`, `Horas por dia`, `Subtarefas por dia`, `Água por dia`, `Calorias por dia`); checkbox é `Conclusão por dia` e não tem linhas de meta. Barra cheia na cor da categoria = meta ideal, clara = entre a mínima e a ideal, `missed` = abaixo da mínima (com um toco de 4 mesmo sem registro, para a falha aparecer pela forma), `text-muted` = hoje em andamento. Dia não programado ou pulado não tem barra, só o número. A escala vai até o maior valor ou meta mais 10% de folga; mínima igual à ideal (D3) vira uma linha só (`ideal N`).
- **[PROVISÓRIO](../pendencias.md#detalhe-mapa-do-mes): P14, mapa do mês.** Só o mês atual, sem navegação. Estados: ideal (cheia, número sobre a cor), mínima (fundo suave e borda na cor do hábito), não cumprido (chapada em `surface-2`), hoje pendente (só borda `text-muted`), e não programado, pulado ou futuro (tracejado). A legenda `Ideal`, `Mínima`, `Não cumprido` abaixo da grade não está no `.dc.html`: ela existe para o mapa não depender só de cor (regra 5 do CLAUDE.md), junto com o rótulo acessível de cada célula (`12 de novembro: meta ideal`). A grade tem 10 colunas, e a última linha é completada com vagas vazias. `N de M dias na meta` usa a contagem do calendário (P22) para este hábito: dias fechados com a mínima atingida sobre dias fechados programados, e hoje só se já cumprido; sem dia fechado, `Sem dias fechados`.
- **[PROVISÓRIO](../pendencias.md#detalhe-historico): P15, histórico.** Os últimos 10 dias programados (hoje incluído), do mais novo para o mais antigo, um por linha, inclusive sem registro (selo `Não cumprido`, hora `Sem registro`, valor `—`). Pulado: selo `Pulado`. Hoje com a mínima atingida: `Mínima`; hoje sem ela: `Pendente`. O selo de 76 de largura diz o estado em texto; a cor só reforça. Dias de pausa ficam de fora (não programados). Valor de checkbox: `Feito`; de subtarefas: `3/5`.
- **[PROVISÓRIO](../pendencias.md#detalhe-registrado-as): `Registrado às`.** Vem de `habit_log.updated_at`, que muda a cada atualização do dia (inclusive concluir manualmente e pular). Para checkbox vale como a hora da marcação. Subtarefas usam a última marcação do dia; hidratação, o último toque; alimentação, a última refeição. Exige o método de porta `LogRepo::habit_log_times`, acrescentado de forma aditiva (memória e SQLite).
- **[PROVISÓRIO](../pendencias.md#detalhe-configuracao): P16, Configuração.** `Lembrete local`: horário único `HH:MM · N min antes` (se anterior ao horário do hábito, com N em minutos) ou `HH:MM`; vários, separados por vírgula; por intervalo `A cada 2 h · 09:00–21:00` (ou `A cada 90 min`); só entram os lembretes ligados; sem nenhum, `Desligado`. `Dependência`: `Depois de <nome>` (vários separados por vírgula), sem: `Nenhuma`. `Período`: `12 mar 2026 · sem término` ou `12 mar 2026 – 30 nov 2026`. `Frequência`: `Diária · todos os dias`, `Semanal · Seg a Sex`, `Mensal · dias 1, 15`. `Horário` sem horário: `Sem horário`. `Meta mínima / ideal` mostra as metas efetivas (D3, D5) na unidade do mecanismo (`10 / 20 páginas`, `2,4 / 3 L`, `1.920 / 2.400 kcal`, `4 / 5 subtarefas`), uma só se forem iguais (`45 min`), `Sem meta` se nenhuma, e a linha some em checkbox (não há meta a configurar). A recorrência do selo é `Diário` quando todos os dias.
- **[PROVISÓRIO](../pendencias.md#detalhe-status-selo): P17 e selo de status.** Hábito pausado: `Pausar` vira `Retomar` e `Arquivar` continua (P2). Arquivado: `Arquivar` vira `Restaurar` e `Pausar` fica desabilitado. Duplicar fica desabilitado em água e alimentação (D4). O que cada toque faz é decidido pelo status no momento do toque. Hábito pausado ou arquivado ganha um selo `Pausado` ou `Arquivado` em linha própria, abaixo dos selos (o `.dc.html` não desenha esse caso).
- **[PROVISÓRIO](../pendencias.md#status-sem-confirmacao): Pausar, Arquivar, Retomar e Restaurar ficam na tela.** No `.dc.html` levam a Hábitos. Aqui a tela fica aberta e já atualizada, sem confirmação nem snackbar (P8, P18).
- **Duplicar é cópia direta**, como no sheet Ações do hábito (P3): o §6.8 do DESIGN.md vale sobre o `.dc.html`, que abre o Formulário. Depois da cópia a tela fica no original, sem snackbar (o sheet também não mostra). Ver [D14](../decisoes.md#d14-duplicar-é-cópia-direta-provisório) e [PROVISÓRIO](../pendencias.md#duplicar-copia-direta).
- **[PROVISÓRIO](../pendencias.md#medidas-sem-token): medidas e tipos sem token.** Altura do gráfico (150), da célula do mapa (28), da linha do histórico (52), da Configuração (46), do botão de ação (64) e largura do selo (76) ficam como medidas locais do `.slint`, tiradas do `.dc.html`. O nome usa `type-screen-title` (28) no lugar dos 26 do design, que não tem token. Cada tile mostra o valor numa única string em `type-stat`, e um valor muito longo (por exemplo o total de kcal depois de muitos meses) é cortado com reticências.
- **Exemplo com horário futuro.** O histórico do exemplo registra `Hoje, 30 nov` às 21:48, e o design fixa "hoje" em 16h40. É inconsistência do dado fictício, sem efeito na implementação.
- **Origem pelo Analytics.** O §4 não lista esse caminho. O `.dc.html` de [Analytics](analytics.md) o desenha.
