# Analytics

Painel analítico por período: consistência, desempenho por hábito, alimentação e hidratação.

Fonte: [DESIGN.md §5.5](../ritmo-design-handoff/DESIGN.md) · [screens/Analytics.dc.html](../ritmo-design-handoff/screens/Analytics.dc.html) · [decisoes.md](../decisoes.md) (D1, D2, D5, D7, D8)

## Referência visual

[Analytics.dc.html](../ritmo-design-handoff/screens/Analytics.dc.html). O estado interno `period` (`semana`, `mes`, `ano`, `custom`) troca os KPIs. O padrão é `mes`. Aba `Analytics` ativa na barra ([navegacao.md](navegacao.md)). A tela é longa e rola por trás da barra.

## Estrutura (de cima para baixo)

1. **Cabeçalho.** Título `Analytics` e botão ⚙.
2. **Segmentado de período** (4 itens, texto 12/600): `Semana`, `Mês`, `Ano`, `Período`.
3. **Linha do intervalo.** Botão com ícone de calendário e o intervalo (`1 – 30 nov 2026`) e, à direita, `comparado a <período anterior>` (12 muted). `Período` (personalizado) abre um seletor de intervalo.
4. **KPIs 2×2** (card de raio 18: rótulo, valor em Space Grotesk 26, variação). Valores do exemplo por período:

   | KPI | Semana | Mês | Ano | Período |
   |---|---|---|---|---|
   | Taxa de conclusão | `88%` `+4 p.p.` | `84%` `+6 p.p.` | `79%` `+11 p.p.` | `82%` `+7 p.p.` |
   | Dias perfeitos | `4 de 7` `+1 dia` | `22 de 29` `+5 dias` | `214` `+63 dias` | `66 de 90` `+12 dias` |
   | Streak | `Streak atual` `12 dias`, `Recorde: 34` | idem | `Maior streak` `34 dias`, `mar 2026` | `Streak atual` `12 dias`, `Recorde: 34` |
   | Quarto KPI | `Hábitos ativos` `10`, `Sem alteração` | `Hábitos ativos` `10`, `+2 novos` | `Hábitos criados` `15`, `3 arquivados` | `Hábitos ativos` `10`, `+3 novos` |
   | Comparado a | `17 – 23 nov` | `outubro` | `2025` | `jun – ago` |

5. **Seção `CONSISTÊNCIA`** (rótulo em caixa alta 12/700):
   - **Heatmap anual** (card `2026` e `214 dias com metas cumpridas`). Dois blocos de 26 semanas, `Jan` a `Jun` e `Jul` a `Dez`, com rótulos de mês. Células de 10 px, gap 2, raio 3, cinco níveis. Futuro tracejado. Hoje com contorno de 1,5 px. Legenda `Menos` a `Mais` à direita.
   - **Evolução da consistência.** Variação em accent (`+6 p.p.`) no título. Legenda `Período atual` (linha cheia accent) e `Período anterior` (linha tracejada muted). Gráfico de linha da taxa de conclusão semanal, com área sob a linha atual e ponto no último valor. Eixo `S1`, `S3`, `S5`, `S7`, `S9`, `S12`.
   - **Melhores dias da semana.** Barras horizontais de 10 px, de `Seg` a `Dom`, com a % à direita. O melhor dia fica em accent.
6. **Seção `DESEMPENHO INDIVIDUAL`:**
   - **Taxa por hábito.** Uma linha por hábito: quadrado da cor da categoria, nome, frequência (`26/30`), taxa (`87%`) e barra de 6 px. Ordenada pela taxa, da maior para a menor. Cada linha leva ao [Detalhe](detalhe-do-habito.md).
   - **Metas quantitativas.** Três cards lado a lado: nome, média (`21,4 págs`), dez mini-barras e meta (`Ideal 20 · mín. 10`).
7. **Seção `ALIMENTAÇÃO`** (um card):
   - `Média diária` (`2.214 kcal`) e `Meta 2.400 · 92%`.
   - Barras diárias (30 no exemplo), linha tracejada de meta. Barra acima da meta na cor de gorduras. Barra do dia em andamento mais clara. Eixo `1 nov`, `15 nov`, `30 nov`.
   - `Macronutrientes · média vs meta`: Proteínas, Carboidratos, Gorduras e Fibras, cada um com `142 / 160 g · 89%` e barra de 8 px na cor do macro.
   - Nota: `Fibras foram registradas em 18 de 30 dias. As médias consideram apenas os dias em que cada nutriente foi informado.`
8. **Seção `HIDRATAÇÃO`** (um card):
   - Dois blocos: `Média diária` (`2,6 L`, `+0,3 L vs outubro`) e `Meta cumprida` (`19 dias`, `63% do período`).
   - Barras diárias com linha de meta em 3 L. Barra que atinge a meta em cor cheia, demais em tom claro. Eixo `1 nov`, `15 nov`, `30 nov`.

## Interações

| Toque | Resultado |
|---|---|
| Item do segmentado | troca o período. KPIs e seções recalculam. |
| Botão do intervalo em `Período` | abre o seletor de intervalo personalizado (não desenhado) |
| Linha de hábito em `Taxa por hábito` | [Detalhe do hábito](detalhe-do-habito.md) |
| ⚙ | [Configurações](configuracoes.md) |

Os gráficos do `.dc.html` não têm interação (sem tooltip nem seleção).

## Dados exibidos e origem

| Item | Origem |
|---|---|
| Taxa de conclusão, dias perfeitos, streak, recorde | [dia-e-sequencia.md](../dominio/dia-e-sequencia.md) e [estado-do-habito.md](../dominio/estado-do-habito.md). Dias neutros (sem hábito programado) ficam fora da taxa, dos dias perfeitos e do heatmap (decisão D8). O recorde não é armazenado: é calculado a partir dos agregados diários (decisão D7). |
| Hábitos ativos, criados | `habit.status`, `habit.created_at` ([ciclo-de-vida.md](../dominio/ciclo-de-vida.md)) |
| Heatmap, evolução, melhores dias, taxa por hábito | agregados diários pré-calculados ([DESIGN.md §8](../ritmo-design-handoff/DESIGN.md), "Performance") |
| Média de kcal, macros e dias informados | `v_daily_nutrient`. A média usa só os dias em que o nutriente foi informado ([alimentacao.md](../dominio/alimentacao.md)). |
| Metas de macros e a meta de kcal | `nutrition_goal` (decisão D5) |
| Hidratação | `v_daily_water` e meta do hábito ([hidratacao.md](../dominio/hidratacao.md)) |
| Hábito arquivado | segue contando nos períodos passados (decisão D1, ver [../decisoes.md](../decisoes.md)) |
| Hábito pausado | o período pausado não conta como não cumprido (decisão D1) |
| Estado de cada dia | decisão D2: dia passado abaixo da mínima é não cumprido, parcial em dia passado é mínima atingida |

Unidades: kJ e oz só na exibição ([configuracoes.md](configuracoes.md)).

## Estados

- **Sem dados no período.** KPIs com `—` e o texto `Registre alguns dias para ver tendências` ([estados-especiais.md](estados-especiais.md)).
- **Dia ou nutriente sem dado.** Nunca vira zero (princípio 4 do DESIGN.md).
- **Carregando.** Não há desenho. Se o cálculo for pesado, ler dos agregados pré-calculados.
- **Erro de validação.** Só existe no seletor de intervalo do `Período` (não desenhado).

## Textos exatos

`Analytics`, `Semana`, `Mês`, `Ano`, `Período`, `comparado a <período anterior>`, `Taxa de conclusão`, `Dias perfeitos`, `Streak atual`, `Maior streak`, `Hábitos ativos`, `Hábitos criados`, `Consistência`, `Evolução da consistência`, `Período atual`, `Período anterior`, `Melhores dias da semana`, `Desempenho individual`, `Alimentação`, `Hidratação`, `Média diária`, `Meta cumprida`, `Macronutrientes · média vs meta`, `Menos`, `Mais`, e as duas frases de estado vazio e de nota de fibras acima.

## Divergências / Em aberto

- **Só os KPIs variam no `.dc.html`.** O heatmap, a evolução, os dias da semana, a taxa por hábito e os blocos de alimentação e hidratação mostram sempre o caso `Mês` (novembro). Como cada seção reage a `Semana`, `Ano` e `Período` não está definido, incluindo a granularidade da linha de evolução (o exemplo tem 12 pontos, `S1` a `S12`) e o rótulo do eixo.
- **Heatmap anual com `Semana` e `Mês`.** O §5.5 diz heatmap anual. Fica fixo no ano corrente, ou acompanha o período?
- **KPIs do `Ano`.** O §5.5 diz "streak atual/recorde, hábitos ativos (com variação)". O `.dc.html` troca o terceiro por `Maior streak` e o quarto por `Hábitos criados` no `Ano`. Qual vale?
- **"Dias perfeitos" e "dias com metas cumpridas".** O KPI `Dias perfeitos 214` (Ano) e o heatmap `214 dias com metas cumpridas` usam o mesmo número para dois conceitos. O mesmo ocorre com `22 de 29` no Mês e no Calendário. Pelo §6.3 são distintos (perfeito é todos na meta ideal, metas cumpridas é na mínima). Definir qual conta cada rótulo ([dia-e-sequencia.md](../dominio/dia-e-sequencia.md)).
- **Denominador `29`.** Em novembro com hoje no dia 30, o exemplo usa 29. Parece contar só dias fechados. Dias neutros ficam fora do denominador (decisão D8).
- **Botão do intervalo.** Em `Semana`, `Mês` e `Ano`, tocar nele faz o quê (escolher outro período)? Só `Período` está descrito como abrindo seletor. O seletor não está desenhado.
- **Variação negativa.** Só há variação positiva (accent) e neutra (muted). Cor e sinal do negativo não estão definidos.
- **Fibras no bloco de macros.** O `.dc.html` troca o `%` por `18 dias` só em Fibras. O §5.5 pede a nota de quantos dias cada nutriente foi informado. A nota vale para todo nutriente informado em menos dias que o período, junto com a %?
- **Dia sem refeição nem água.** Aparece como barra de altura zero ou como lacuna? O princípio de não inventar zero (DESIGN.md §1) pede lacuna. Confirmar.
- **Metas quantitativas.** Que hábitos geram card (todo hábito de duração, quantidade e contador, ou só alguns)? O exemplo tem Leitura, Estudos e Sono.
- **Ordem de `Melhores dias da semana`.** O `.dc.html` lista de `Seg` a `Dom`. O §5.5 só pede o melhor em destaque.
- **Energia em kJ.** Com a unidade kJ, a média diária e a meta da seção Alimentação mudam só na exibição. O design só desenha kcal.
