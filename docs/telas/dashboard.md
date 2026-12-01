# Dashboard (Início)

Visão rápida do dia e do desempenho, com registro direto: concluir hábito, somar água, abrir treino.

Fonte: [DESIGN.md §5.1](../ritmo-design-handoff/DESIGN.md) · [screens/Main.dc.html](../ritmo-design-handoff/screens/Main.dc.html)

## Referência visual

[Main.dc.html](../ritmo-design-handoff/screens/Main.dc.html). Aba `Início` ativa na barra ([navegacao.md](navegacao.md)). O conteúdo rola e passa por trás da barra inferior; deixe espaço no fim da rolagem.

## Estrutura (de cima para baixo)

1. **Cabeçalho.** Data por extenso (ex.: `Segunda, 30 de novembro`, 12/500 muted no DESIGN.md) e saudação por período em Space Grotesk 28: `Bom dia`, `Boa tarde` ou `Boa noite`. Botão ⚙ à direita.
2. **Faixa dos últimos 7 dias.** Sete itens, hoje por último, à direita. Cada um tem a inicial do dia da semana (`T Q Q S S D S` no exemplo) e um anel de 40 px. O arco do anel mostra a % do dia. O número no centro é o dia do mês. Hoje é um círculo accent cheio, com a letra em accent. Dia sem nenhum hábito programado (neutro) usa o visual de não programado: anel tracejado, sem arco de % (decisão D8, ver [../decisoes.md](../decisoes.md)).
3. **Card resumo** (card hero, raio 24, sombra só no tema claro):
   - Anel de 120 px com `N%` e `concluído` embaixo. Traço 11, começa no topo, sentido horário.
   - Rótulo `HOJE` em caixa alta e `X de Y hábitos`.
   - Legenda: `Concluídos` (ponto accent cheio) e `Pendentes` (ponto com anel muted), cada um com a contagem.
   - Três tiles: `Sequência atual` (ícone de chama, valor em dias), `Recorde` (troféu, dias) e `Últimos 7 dias` (gráfico, %).
4. **Hábitos de hoje.** Título 17/600 e link `Gerenciar` (accent) para [Hábitos](habitos.md). Lista de linhas de hábito (ver abaixo).
5. **Dois cards lado a lado.** `Água` e `Nutrição` (ver abaixo).
6. **Consistência.** Heatmap das últimas 16 semanas.
7. **Taxa semanal.** Sete barras dos últimos 7 dias.

### Linha de hábito

Componente `HabitRow` ([../design-system/componentes.md](../design-system/componentes.md)). Da esquerda para a direita:

- Ícone da categoria em quadrado de 40 (cor da categoria com alpha de 10% no claro, 15% no escuro).
- Nome 15/600, subtítulo 12 muted e, quando há progresso parcial, barra de 4 px na cor da categoria.
- Só na hidratação não concluída: botão inline `+250 ml`.
- Check circular de 44 à direita.

Lista: hábitos programados para hoje ([programacao.md](../dominio/programacao.md)), ordenados por horário, sem horário no fim. Pausados e arquivados não aparecem. Pulados ficam fora do cálculo do dia.

Subtítulo por tipo (DESIGN.md §5.1):

| Tipo | Subtítulo | Barra |
|---|---|---|
| Checkbox | horário ou nota, ex.: `07:00`, `Após o almoço` | não |
| Subtarefas | `3/5 exercícios · 18:30` | sim |
| Quantidade, duração, contador | `12 / 20 páginas`, `45 / 45 min` | sim, se não concluído |
| Alimentação | `1.480 / 2.400 kcal · 3 refeições` (a meta vem de `nutrition_goal`, decisão D5) | sim |
| Hidratação | `1.750 / 3.000 ml` | sim, mais o botão `+250 ml` |
| Concluído | nome em text-muted | não |
| Bloqueado por dependência | `Depois de <hábito>`, com cadeado no lugar do check | n/d |

O estado bloqueado não está desenhado no `.dc.html`. Siga o texto do §5.1: ícone de cadeado (`assets/icons/lock.svg`, decisão D11) no lugar do check e subtítulo `Depois de <hábito>`. Regra em [subtarefas-e-dependencias.md](../dominio/subtarefas-e-dependencias.md) (check desabilitado, cadeado, "Depois de X").

### Card Água

Cabeçalho tocável (gota + `Água` + seta) que abre [Hidratação](hidratacao.md). Valor em litros com duas casas (`1,75 L`), linha `de 3 L · restam 1,25 L`, barra de 8 px na cor de hidratação e dois botões `+250` e `+500`.

### Card Nutrição

Cabeçalho tocável (talheres + `Nutrição` + seta) que abre [Alimentação](alimentacao.md). Valor em kcal (`1.480`), linha `de 2.400 kcal` e uma barra de 5 px por macronutriente (`P`, `C`, `G`) com `98/160g`. Fibras não aparecem neste card.

### Consistência

Card com título `Consistência` (15/600) e `Últimas 16 semanas`. Colunas são semanas, linhas são dias (dom a sáb), com rótulos de linha só em seg, qua e sex (`S`, `Q`, `S`). Células de 15 px, gap 3, raio 4, cinco níveis (de `Menos` a `Mais`). Dias futuros em borda tracejada. Hoje com contorno de 2 px na cor do texto. Embaixo, `N% dos dias com metas cumpridas` e a legenda. A última coluna é a semana atual, incompleta.

### Taxa semanal

Card com `Taxa semanal` e a variação em accent (`+4 p.p. vs semana anterior`). Sete barras com a % acima (10/600) e a letra do dia embaixo. A barra de hoje é tracejada, sem preenchimento (dia em andamento).

## Interações

| Toque | Resultado |
|---|---|
| ⚙ | [Configurações](configuracoes.md) |
| Dia da faixa de 7 dias | [Calendário](calendario.md) |
| Ícone, nome ou subtítulo de linha de treino | [Treino](treino.md) |
| Linha de alimentação | [Alimentação](alimentacao.md) |
| Linha de hidratação | [Hidratação](hidratacao.md) |
| Linha de outro hábito (checkbox, duração, quantidade, contador) | [Detalhe do hábito](detalhe-do-habito.md) |
| Check da linha | alterna conclusão (abaixo) |
| `+250 ml` na linha, `+250` e `+500` no card Água | grava uma linha em `water_entry` com a hora atual ([hidratacao.md](../dominio/hidratacao.md)) |
| Cabeçalho do card Água ou Nutrição | tela de Hidratação ou de Alimentação |
| `Gerenciar` | [Hábitos](habitos.md) |
| Concluir o último hábito pendente | abre "Dia completo" ([navegacao.md](navegacao.md)) |

### Check da linha

- Hábito de mecanismo checkbox: tocar marca (grava uma linha em `habit_log` com `value = 1`) e tocar de novo desmarca (apaga a linha). Decisão D6, ver [../decisoes.md](../decisoes.md).
- Demais mecanismos: tocar num hábito não concluído marca como concluído manualmente (`manual_done = 1`). Conclusão manual sempre vence o cálculo automático ([estado-do-habito.md](../dominio/estado-do-habito.md)). `manual_done` é tri-estado: `NULL` (sem override), `1` (concluído manualmente) e `0` (desmarcado manualmente), decisão D6.
- Tocar num concluído desmarca. Se "Confirmar ao desmarcar" estiver ligado em [Configurações](configuracoes.md), pedir confirmação antes.
- Desmarcar vale também para hábito concluído automaticamente (por meta ideal). O usuário "desmarcou" (`manual_done = 0`), e o automático é ignorado.
- Em hábito bloqueado o check fica desabilitado.
- Ao concluir, vibração curta se "Vibração ao concluir" estiver ligado. Check aparece com fade (150 a 180 ms).
- Marcar, desmarcar e somar água atualizam na hora anel, barras, contagens, tiles e sequência. É critério de aceite ([../qualidade/criterios-de-aceite.md](../qualidade/criterios-de-aceite.md)).
- A área de toque do ícone e texto leva à tela do hábito. O check e o `+250 ml` são alvos separados.

## Dados exibidos e origem

| Item | Origem |
|---|---|
| Hábitos de hoje, ordem | [programacao.md](../dominio/programacao.md), `habit.time_of_day` |
| Estado e progresso de cada linha | [estado-do-habito.md](../dominio/estado-do-habito.md) |
| `X de Y hábitos`, % do dia, anel | [dia-e-sequencia.md](../dominio/dia-e-sequencia.md). Y exclui pulados. Dia sem hábito programado: % `—` (decisão D8). |
| Pendentes | Y menos concluídos. No `.dc.html` os parciais contam como pendentes. |
| Sequência atual, recorde | [dia-e-sequencia.md](../dominio/dia-e-sequencia.md). A atual inclui hoje se hoje já cumpriu. O recorde não é armazenado: é calculado a partir dos agregados diários (decisão D7). Dia neutro não soma nem quebra. |
| `% últimos 7 dias`, faixa de 7 dias, Taxa semanal | % diário dos últimos 7 dias ([dia-e-sequencia.md](../dominio/dia-e-sequencia.md)). O `.dc.html` usa a média simples dos 7 valores. |
| Card Água | soma de `water_entry.ml` do dia e meta do hábito de hidratação ([hidratacao.md](../dominio/hidratacao.md)) |
| Card Nutrição | kcal e macros do dia, só de nutrientes informados ([alimentacao.md](../dominio/alimentacao.md)). A meta de kcal vem de `nutrition_goal` (decisão D5). |
| Heatmap | agregado diário pré-calculado ([DESIGN.md §8](../ritmo-design-handoff/DESIGN.md), "Performance"). Dia neutro tem o visual de não programado e fica fora do percentual (decisão D8). |

Datas e horas usam o dia local do aparelho. Ao voltar ao primeiro plano, recalcular tudo (virada do dia).

## Estados

- **Vazio (primeiro uso).** Troca o conteúdo pela tela de boas-vindas. Ver [estados-especiais.md](estados-especiais.md).
- **Dia completo.** Ver [navegacao.md](navegacao.md) e [estados-especiais.md](estados-especiais.md).
- **Hábito concluído.** Nome em text-muted, check accent, sem barra, sem botão `+250 ml`.
- **Hábito bloqueado.** Cadeado, subtítulo `Depois de <hábito>`, check desabilitado.
- **Dia neutro (hoje sem hábito programado).** Estado neutro (decisão D8): % do dia `—`, visual de não programado na faixa de 7 dias, fora da sequência e dos denominadores. O restante do conteúdo está em Em aberto.
- **Carregando.** Não há estado desenhado. Os dados são locais.
- **Erro de validação.** Não se aplica. Não há formulário nesta tela.

## Textos exatos

- Saudações: `Bom dia`, `Boa tarde`, `Boa noite`.
- Cabeçalhos e rótulos: `Hoje`, `concluído`, `Concluídos`, `Pendentes`, `Sequência atual`, `Recorde`, `Últimos 7 dias`, `Hábitos de hoje`, `Gerenciar`, `Água`, `Nutrição`, `Consistência`, `Últimas 16 semanas`, `dos dias com metas cumpridas`, `Menos`, `Mais`, `Taxa semanal`, `vs semana anterior`.
- Botões: `+250 ml` (linha), `+250` e `+500` (card), rótulo de acessibilidade `Adicionar 250 ml de água`, `Concluir <hábito>` e `Desmarcar <hábito>`.
- Bloqueado: `Depois de <hábito>`.
- Água: `de 3 L · restam X L`. Nutrição: `de 2.400 kcal`.

## Divergências / Em aberto

- **Ordem da lista.** O DESIGN.md manda ordenar por horário, sem horário no fim. A lista do `.dc.html` não segue isso (Meditação antes de Sono, Alimentação e Hidratação no meio). Vale o DESIGN.md.
- **Sono 7h05 concluído.** O exemplo marca Sono como concluído, com subtítulo `7h05 · meta mínima 7h`. Pela regra de estado do hábito (decisão D2), atingir só a mínima (ideal 8h) é parcial. A tela deriva o estado; não copie o exemplo.
- **Data.** DESIGN.md diz 12/500. O `.dc.html` usa 13/500.
- **Faixa de 7 dias.** Todos os dias levam ao Calendário no `.dc.html`, sem dizer qual dia selecionar. O DESIGN.md só diz que a faixa leva ao Calendário. Selecionar o dia tocado?
- **Saudação.** Os horários de corte entre `Bom dia`, `Boa tarde` e `Boa noite` não estão definidos.
- **Fórmula de `% últimos 7 dias` e de `+4 p.p.`.** Média dos % diários ou concluídos sobre programados somados? Hoje entra? A variação compara com os 7 dias anteriores?
- **Variação negativa na Taxa semanal.** Só existe o caso positivo (accent). Cor e sinal do negativo não estão definidos.
- **Nível do heatmap.** Como a % do dia vira um dos cinco níveis não está definido. O `.dc.html` usa dados aleatórios.
- **Hoje sem hábitos programados.** O estado é neutro e o % é `—` (decisão D8), mas não há tela desenhada. O que mostram o anel, `X de Y` e a lista?
- **Quando mostrar o estado vazio.** "Primeiro uso" significa nenhum hábito cadastrado? E se todos estiverem pausados ou arquivados?
- **Cards Água e Nutrição sem hábito.** Existe no máximo um hábito de cada tipo (decisão D4). Se ele não existe ou não está ativo, os cards somem ou ficam vazios? A meta de água (`de 3 L`) vem do hábito e a de kcal vem de `nutrition_goal` (decisão D5).
- **Água na meta ou acima.** O card mostra `restam 0,00 L`? Hidratação mostra `Meta atingida`.
- **Nutrição sem refeições.** Mostrar `0` kcal ou `—`? Macronutriente sem valor no dia não aparece no card (§6.6), mas a regra para o card vazio não está desenhada.
- **Feedback do `+250 ml` do Dashboard.** O snackbar `+250 ml adicionado · Desfazer` só está desenhado na tela de Hidratação. O Dashboard mostra snackbar também?
- **Estado "pulado" na lista.** "Pular hoje" tira o hábito do cálculo, mas a linha na lista não está desenhada (some? riscada?).
- **Bloqueado.** Com várias dependências pendentes, qual nome aparece em `Depois de X`? O `+250 ml` aparece em hidratação bloqueada? A linha continua navegável?
- **Subtítulo de Meditação.** O `.dc.html` mostra `10 min · 07:00` num hábito checkbox. O §5.1 diz horário ou nota. Seguir o §5.1.
- **Primeiro dia da semana.** Se o usuário escolher segunda, o heatmap (linhas dom a sáb no §5.1) muda? Ver [configuracoes.md](configuracoes.md).
