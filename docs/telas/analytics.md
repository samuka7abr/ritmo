# Analytics

Painel analítico por período: consistência, desempenho por hábito, alimentação e hidratação.

Fonte: [DESIGN.md §5.5](../ritmo-design-handoff/DESIGN.md) · [screens/Analytics.dc.html](../ritmo-design-handoff/screens/Analytics.dc.html) · [decisoes.md](../decisoes.md) (D1, D2, D5, D7, D8) · [performance.md](../arquitetura/performance.md) (agregados)

Código: `ui/screens/analytics.slint` (só exibe), `crates/ritmo-ui/src/screens/analytics.rs` (formata e monta o estado), `crates/ritmo-app/src/usecases/analytics.rs` (agregados e números da tela), `crates/ritmo-domain/src/analytics.rs` (regras puras).

## Referência visual

[Analytics.dc.html](../ritmo-design-handoff/screens/Analytics.dc.html). O estado interno `period` (`semana`, `mes`, `ano`, `custom`) troca os KPIs. O padrão é `mes`. Aba `Analytics` ativa na barra ([navegacao.md](navegacao.md)). A tela é longa e rola por trás da barra.

No app, o período vive em `AnalyticsState.period` (0 Semana, 1 Mês, 2 Ano, 3 Período). Trocar o segmentado chama `select-period`, que o Rust grava e recalcula tudo.

## Estrutura (de cima para baixo)

1. **Cabeçalho.** Título `Analytics` e botão ⚙.
2. **Segmentado de período** (4 itens): `Semana`, `Mês`, `Ano`, `Período`.
3. **Linha do intervalo.** Chip com ícone de calendário e o intervalo até hoje (`1 – 30 nov 2026`) e, à direita, `comparado a <período anterior>` (12 muted). O chip é só informativo (sem toque, [PROVISÓRIO](../pendencias.md#analytics-chip-intervalo) 15).
4. **KPIs 2×2** (card de raio 18: rótulo, valor em Space Grotesk, variação). Valores do exemplo do design por período:

   | KPI | Semana | Mês | Ano | Período |
   |---|---|---|---|---|
   | Taxa de conclusão | `88%` `+4 p.p.` | `84%` `+6 p.p.` | `79%` `+11 p.p.` | `82%` `+7 p.p.` |
   | Dias perfeitos | `4 de 7` `+1 dia` | `22 de 29` `+5 dias` | `214` `+63 dias` | `66 de 90` `+12 dias` |
   | Streak | `Streak atual` `12 dias`, `Recorde: 34` | idem | `Maior streak` `34 dias`, `mar 2026` | `Streak atual` `12 dias`, `Recorde: 34` |
   | Quarto KPI | `Hábitos ativos` `10`, `Sem alteração` | `Hábitos ativos` `10`, `+2 novos` | `Hábitos criados` `15`, `3 arquivados` | `Hábitos ativos` `10`, `+3 novos` |
   | Comparado a | `17 – 23 nov` | `outubro` | `2025` | `jun – ago` |

5. **Seção `CONSISTÊNCIA`** (rótulo em caixa alta 12/700):
   - **Heatmap anual** (card `2026` e `214 dias com metas cumpridas`). Dois blocos de 26 semanas, `Jan` a `Jun` e `Jul` a `Dez`, com rótulos de mês. Células de 10 px, gap 2, raio 3, cinco níveis. Futuro tracejado. Hoje com contorno. Legenda `Menos` a `Mais` à direita.
   - **Evolução da consistência.** Variação (`+6 p.p.`) no título, com sinal e cor. Legenda `Período atual` (linha cheia accent) e `Período anterior` (linha tracejada muted). Gráfico de linha da taxa de conclusão semanal, com área sob a linha atual e ponto no último valor. Eixo `S1`, `S3`, `S5`, `S7`, `S9`, `S12`.
   - **Melhores dias da semana.** Barras horizontais de 10 px, de `Seg` a `Dom`, com a % à direita. O melhor dia fica em accent.
6. **Seção `DESEMPENHO INDIVIDUAL`:**
   - **Taxa por hábito.** Uma linha por hábito: quadrado da cor da categoria, nome, frequência (`26/30`), taxa (`87%`) e barra de 6 px. Ordenada pela taxa, da maior para a menor. Cada linha leva ao [Detalhe](detalhe-do-habito.md).
   - **Metas quantitativas.** Até três cards lado a lado: nome, média (`21,4 págs`), dez mini-barras e meta (`Ideal 20 · mín. 10`).
7. **Seção `ALIMENTAÇÃO`** (um card, só com o hábito de alimentação cadastrado):
   - `Média diária` (`2.214 kcal`) e `Meta 2.400 · 92%`.
   - Barras (uma por dia, em `Semana` e `Mês`), linha tracejada de meta. Barra acima da meta na cor de gorduras. Barra do dia em andamento mais clara. Eixo `1 nov`, `15 nov`, `30 nov`.
   - `Macronutrientes · média vs meta`: Proteínas, Carboidratos, Gorduras e Fibras, cada um com `142 / 160 g · 89%` e barra de 8 px na cor do macro.
   - Nota: `Fibras foram registradas em 18 de 30 dias. As médias consideram apenas os dias em que cada nutriente foi informado.`
8. **Seção `HIDRATAÇÃO`** (um card, só com o hábito de hidratação cadastrado):
   - Dois blocos: `Média diária` (`2,6 L`, `+0,3 L vs outubro`) e `Meta cumprida` (`19 dias`, `63% do período`).
   - Barras com linha de meta. Barra que atinge a meta em cor cheia, demais em tom claro. Eixo `1 nov`, `15 nov`, `30 nov`.

## Interações

| Toque | Resultado |
|---|---|
| Item do segmentado | troca o período. KPIs e seções recalculam. |
| Chip do intervalo | nada (informativo). O seletor de intervalo do `Período` não está desenhado |
| Linha de hábito em `Taxa por hábito` | [Detalhe do hábito](detalhe-do-habito.md) |
| ⚙ | [Configurações](configuracoes.md) |

Os gráficos do `.dc.html` não têm interação (sem tooltip nem seleção).

## Dados exibidos e origem

Todo cálculo é do domínio puro (`ritmo_domain::analytics`) sobre os **agregados diários** (migration `0400`, [banco.md](../dados/banco.md)): resumo do dia e resultado de cada hábito no dia, só de dias fechados. Hoje é calculado ao vivo. A UI formata; nenhuma regra mora no `.slint`.

| Item | Origem |
|---|---|
| Taxa de conclusão, dias perfeitos, streak, recorde | resumo do dia ([dia-e-sequencia.md](../dominio/dia-e-sequencia.md), [estado-do-habito.md](../dominio/estado-do-habito.md)). Dias neutros (sem hábito programado) ficam fora da taxa, dos dias perfeitos e do heatmap (decisão D8). O recorde não é armazenado: sai dos resumos diários (decisão D7). |
| Hábitos ativos, criados | `habit.status`, `habit.start_date` ([ciclo-de-vida.md](../dominio/ciclo-de-vida.md)) |
| Heatmap, evolução, melhores dias da semana | resumo do dia |
| Taxa por hábito, metas quantitativas | resumo do hábito no dia (estado, progresso, metas efetivas) |
| Média de kcal, macros e dias informados | `v_daily_nutrient`. A média usa só os dias em que o nutriente foi informado ([alimentacao.md](../dominio/alimentacao.md)). |
| Metas de macros e a meta de kcal | `nutrition_goal` (decisão D5) |
| Hidratação | `v_daily_water` e meta ideal do hábito de hidratação ([hidratacao.md](../dominio/hidratacao.md)) |
| Hábito arquivado | segue contando nos períodos passados (decisão D1) |
| Hábito pausado | o período pausado não conta como não cumprido (decisão D1) |
| Estado de cada dia | decisão D2: dia passado abaixo da mínima é não cumprido, parcial em dia passado é mínima atingida |
| Dia em que o cálculo roda | a thread de UI, lendo os agregados ([PROVISÓRIO](../pendencias.md#analytics-thread-da-ui) 17) |

Unidades: kJ e oz só na exibição ([configuracoes.md](configuracoes.md)). Barras e escalas não dependem da unidade; só os textos (`2.214 kcal` ou `9.263 kJ`, `2,6 L` ou `88 oz`).

## Estados

- **Sem dados no período** (nenhum dia fechado com hábito programado). Os quatro KPIs mostram `—` e o card mostra `Registre alguns dias para ver tendências` ([estados-especiais.md](estados-especiais.md)). Evolução, dias da semana, desempenho, alimentação e hidratação somem. O heatmap do ano continua desenhado.
- **Dia ou nutriente sem dado.** Nunca vira zero (princípio 4 do DESIGN.md): lacuna nas barras, `—` na média.
- **Sem período anterior com dados.** Os KPIs ficam sem texto de variação.
- **Carregando.** Não há desenho. O cálculo lê dos agregados pré-calculados.
- **Erro.** Se o cálculo falhar, aparece `Não foi possível carregar as estatísticas.` e o estado vazio.

## Textos exatos

`Analytics`, `Semana`, `Mês`, `Ano`, `Período`, `comparado a <período anterior>`, `Taxa de conclusão`, `Dias perfeitos`, `Streak atual`, `Maior streak`, `Hábitos ativos`, `Hábitos criados`, `Consistência`, `Evolução da consistência`, `Período atual`, `Período anterior`, `Melhores dias da semana`, `Desempenho individual`, `Alimentação`, `Hidratação`, `Média diária`, `Meta cumprida`, `Macronutrientes · média vs meta`, `Menos`, `Mais`, `Sem alteração`, e as duas frases de estado vazio e de nota de nutriente acima.

## Decisões [PROVISÓRIAS](../pendencias.md#area-analytics) (onda 2)

O handoff deixa em aberto como cada seção reage a `Semana`, `Ano` e `Período`, e outros pontos. As decisões abaixo foram aplicadas pelo orquestrador e **aguardam confirmação do usuário**. Estão marcadas `PROVISÓRIO` no código. Cada item tem uma entrada em [pendencias.md](../pendencias.md#area-analytics), ligada pelo título do item.

1. **[Períodos.](../pendencias.md#analytics-periodos)** `Semana` é a semana corrente, começando em `week.first_day` ([configuracoes.md](configuracoes.md)); `Mês`, o mês corrente; `Ano`, o ano corrente; `Período`, os últimos 90 dias até hoje, **sem seletor** (não está desenhado). O período anterior é a semana, o mês, o ano ou os 90 dias imediatamente antes. Padrão: `Mês`.
2. **[Só dias fechados.](../pendencias.md#analytics-dias-fechados)** Taxa, dias perfeitos, médias e contagens usam os dias antes de hoje; hoje em andamento nunca é denominador. Isso explica o `22 de 29` do exemplo (novembro, hoje dia 30). Dias neutros ficam fora (decisão D8). Hoje só entra na sequência, no contorno do heatmap e na barra em andamento.
3. **[Comparação do mesmo tamanho.](../pendencias.md#analytics-dias-fechados)** O período anterior é comparado pelos primeiros dias dele, tantos quantos os dias fechados do atual (29 de novembro contra os 29 primeiros dias de outubro). Assim `+5 dias` compara períodos iguais.
4. **[Taxa de conclusão.](../pendencias.md#analytics-taxa-conclusao)** Hábitos concluídos sobre hábitos programados, somados nos dias fechados do período (a mesma conta da taxa por hábito e da taxa de cada semana). A variação é em pontos percentuais entre os percentuais já arredondados.
5. **[Dias perfeitos e heatmap.](../pendencias.md#analytics-dias-perfeitos)** `Dias perfeitos` são os dias com todos os hábitos na meta **ideal**. O número do cabeçalho do heatmap (`N dias com metas cumpridas`) conta os dias com todas as metas **mínimas** atingidas (`goals_met`) no ano, e inclui hoje se já cumpriu. São dois conceitos com dois números (a pendência do `214` repetido).
6. **[Níveis do heatmap.](../pendencias.md#analytics-niveis-heatmap)** Nível 4 = dia perfeito; 3 = metas cumpridas (mínimas); 2 = metade ou mais dos hábitos na mínima; 1 = algum hábito na mínima; 0 = nenhum. Dia neutro e dias fora do ano ou depois de hoje ficam tracejados (D8, D10).
7. **[Heatmap fixo no ano corrente](../pendencias.md#analytics-heatmap-ano)**, 52 semanas a partir da semana do 1º de janeiro (começando em `week.first_day`). Nos últimos dias do ano, em que hoje cairia fora das 52 semanas, a janela avança uma semana.
8. **[KPIs do `Ano`](../pendencias.md#analytics-kpis-ano)** como no `.dc.html`: `Maior streak` (maior corrida de dias com metas cumpridas dentro do ano, com o mês e o ano do último dia dela, ex.: `mar 2026`) e `Hábitos criados` (com `N arquivados`). Nos outros períodos: `Streak atual` com `Recorde` e `Hábitos ativos` com `+N novos`. A data de criação de um hábito é o `start_date` dele.
9. **[Evolução.](../pendencias.md#analytics-evolucao)** Taxa semanal. `Semana` e `Mês`: as 12 semanas que terminam na semana do fim do período (ou de hoje), contra as 12 anteriores; eixo `S1` a `S12`. `Ano` e `Período`: as semanas do próprio período, contra o mesmo número de semanas antes. O eixo mostra até 6 rótulos (`S1`, `S3`, `S5`, `S7`, `S9`, `S12` para 12 pontos). Semana sem dados é lacuna (a linha quebra, nunca liga por cima). O número do título é a variação do KPI `Taxa de conclusão`. A escala vertical é uma faixa de 30 pontos que contém os valores (60–90 no exemplo).
10. **[Melhores dias da semana.](../pendencias.md#analytics-melhores-dias)** Ordem fixa de `Seg` a `Dom`, sem seguir `week.first_day`. A taxa de cada dia da semana segue a conta da taxa geral. O melhor (maior taxa acima de zero, o primeiro em empate) fica em accent; dia da semana sem nenhum dia com hábito mostra `—`.
11. **[Variação.](../pendencias.md#analytics-variacao)** Positiva: sinal `+` e cor accent. Negativa: sinal `−` e cor `missed` (o sinal vale mesmo sem a cor). Zero: `Sem alteração` em muted.
12. **[Barras de alimentação e hidratação.](../pendencias.md#analytics-barras-granularidade)** `Semana` e `Mês`: uma barra por dia (até 31). `Período`: uma por semana (média dos dias informados, 13 barras). `Ano`: uma por mês. **Dia sem refeição ou sem água é lacuna, sem barra, nunca barra zero.** Eixo: primeiro, meio e último (`1 nov`, `15 nov`, `30 nov`, ou `jan`, `jun`, `nov` por mês).
13. **[Médias e nota de nutriente.](../pendencias.md#analytics-medias-nutriente)** A média diária de um nutriente (e a de kcal e a de água) considera só os dias em que ele foi informado, dentro dos dias fechados do período a partir do início do hábito. Para qualquer nutriente informado em menos dias que os do período, a tela mostra `<Nutriente> foram registradas em X de Y dias.` (no masculino, `Carboidratos foram registrados`) e, uma vez, `As médias consideram apenas os dias em que cada nutriente foi informado.` O `%` aparece sempre ao lado de `v / meta g`, também em Fibras.
14. **[Hidratação.](../pendencias.md#analytics-hidratacao)** `Meta cumprida` conta os dias fechados com total de água maior ou igual à meta ideal do hábito de hidratação; `% do período` é esse número sobre os dias fechados do período desde o início do hábito (dia sem registro conta no denominador). A variação da média compara com o período anterior (`+0,3 L vs outubro`). Sem meta ou sem dias fechados: `—`.
15. **[Chip do intervalo.](../pendencias.md#analytics-chip-intervalo)** Não faz nada em nenhum período. O seletor de intervalo do `Período` não está desenhado e não existe.
16. **[Metas quantitativas.](../pendencias.md#analytics-metas-quantitativas)** Até 3 hábitos **ativos** de duração, quantidade ou contador, na ordem de criação, **sem** água e alimentação (têm seção própria). A média considera só os dias com registro (ausente nunca é 0); as dez mini-barras são os últimos dez dias programados do período, com lacuna nos sem registro. A meta aparece como `Ideal 20 · mín. 10`, `Ideal 45 min` ou `Ideal 8h · mín. 7h`.
17. **[Onde roda.](../pendencias.md#analytics-thread-da-ui)** O cálculo roda na thread de UI, lendo os agregados (o `App` não é `Sync`). Medido com o seed: ver "Desempenho" em [performance.md](../arquitetura/performance.md). Se passar de um quadro com muitos anos de histórico, mover para outra thread e devolver por `invoke_from_event_loop`.
18. **[Taxa por hábito.](../pendencias.md#analytics-taxa-por-habito)** Lista todo hábito com ao menos um dia programado e não pulado no período, inclusive pausados e arquivados (D1). Ordem: maior taxa, depois mais dias, depois o mais antigo.
19. **Valores do `.dc.html` sem token.** Valores de 26 px (KPIs, média de kcal e de água) usam o token `type-stat` (24). Medidas dos gráficos (alturas 150, 120, 110; barras de 10 px; raios 3 e 2) viraram tokens `chart-*` no `Theme` ([PROVISÓRIO](../pendencias.md#analytics-medidas-tokens)).

## Em aberto

Nada além do que as decisões [PROVISÓRIAS](../pendencias.md#area-analytics) acima já assumem. Confirmar com o usuário: 1 (semana corrente e os 90 dias do `Período`), 4 (conta da taxa), 5 e 6 (dias perfeitos, metas cumpridas e níveis do heatmap), 12 (granularidade das barras) e 16 (que hábitos geram card).
