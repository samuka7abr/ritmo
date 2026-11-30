# Dados de seed

Dados fictícios completos para popular o app em desenvolvimento, com as verificações que devem passar depois de carregados.

Fonte: [DESIGN.md §7](../ritmo-design-handoff/DESIGN.md), completado com dados das telas em [screens/](../ritmo-design-handoff/screens/README.md). Esquema em [banco](banco.md).

Legenda de origem usada nas tabelas:

- **§7**: valor literal do DESIGN.md.
- **tela**: vem de um arquivo de `screens/` (o DESIGN.md vence em caso de conflito).
- **sugestão**: o handoff não define; valor escolhido para o seed. Pode ser trocado sem impacto nas verificações.

## Regras de uso

1. O seed é só para desenvolvimento. Nunca entra em build de release. O mecanismo (feature, `cfg` ou subcomando) está pendente.
2. O seed assume banco recém-migrado, com as [configurações padrão](banco.md). Para recarregar, recrie o banco; o seed não apaga nem mescla dados existentes.
3. Data de referência fixa: **segunda-feira, 2026-11-30, 16:40**. Entra pelo relógio injetado ([estrutura](../arquitetura/estrutura-do-projeto.md)). Todas as datas abaixo são absolutas.
4. Os IDs são fixos e explícitos, para os testes poderem referenciar os hábitos.
5. Dados do dia de hoje são literais do §7. O histórico é sintético, gerado por regras determinísticas (gerador com semente fixa) que reproduzem a sequência atual e o recorde do §7.
6. Opcional e pendente: modo relativo, que desloca todas as datas por um múltiplo de 7 dias para o "hoje" real, mantendo os dias da semana (Upper Body continua na segunda-feira).

## 1. Hábitos

Valores comuns a todos: `description` nulo, `month_days` nulo, `end_date` nulo, `auto_complete` 1, `icon` = `cat-<category>` (arquivos em `assets/icons`), `sort_order` = id − 1.

`color_index` segue a ordem de `color.habit-color-picker` em [tokens.json](../ritmo-design-handoff/tokens/tokens.json): workout 0, food 1, generic 2, water 3, study 4, reading 5, sleep 7. O índice 6 não tem categoria correspondente.

### Ativos

`start_date` = 2026-08-16 em todos. `status` = `active`.

| id | Nome | kind e category | tracking | unit | goal_min | goal_ideal | frequency | weekdays_mask | time_of_day | Origem |
|---|---|---|---|---|---|---|---|---|---|---|
| 1 | Meditação | generic | checkbox | NULL | NULL | NULL | daily | 127 | 07:00 | §7 |
| 2 | Sono | sleep | duration | h | 7 | 8 | daily | 127 | 06:30 | §7 |
| 3 | Estudos · Inglês | study | duration | min | NULL | 45 | weekly | 62 (seg a sex) | 08:00 | §7 |
| 4 | Creatina | generic | checkbox | NULL | NULL | NULL | daily | 127 | 13:00 | §7 |
| 5 | Upper Body | workout | subtasks | NULL | 4 | NULL | weekly | 2 (seg) | 18:30 | §7 |
| 6 | Lower Body | workout | subtasks | NULL | NULL | NULL | weekly | 8 (qua) | 18:30 | §7 |
| 7 | Full Body | workout | subtasks | NULL | NULL | NULL | weekly | 32 (sex) | 18:30 | §7 |
| 8 | Alimentação | food | quantity | kcal | NULL | 2400 | daily | 127 | NULL | §7 |
| 9 | Hidratação | water | counter | ml | NULL | 3000 | daily | 127 | NULL | §7 |
| 10 | Leitura | reading | quantity | páginas | 10 | 20 | daily | 127 | 21:30 | §7 |

Notas:

- Estudos · Inglês: o handoff mostra "Seg a Sex" sem dizer se é diário ou semanal. O seed usa `weekly` com máscara 62 (sugestão).
- Upper Body: `goal_ideal` fica nulo; a ideal é concluir todas as subtarefas. Lower Body e Full Body não têm meta no §7.
- Hidratação: `step_value` = 250 (sugestão). Alimentação e Hidratação não têm meta mínima no §7 (ver pendência 8 em [banco](banco.md)).
- Sono: `unit` = `h`, como pede o formulário. Ver pendência 6 em [banco](banco.md).

### Pausados

| id | Nome | kind | category | tracking | unit | goal_ideal | frequency | status_changed_at | Origem |
|---|---|---|---|---|---|---|---|---|---|
| 11 | Corrida 5 km | workout | workout | duration | min | 30 | weekly, máscara 20 (ter e qui), sem horário | 2026-11-12T08:00:00 | nome §7; resto tela e sugestão |
| 12 | Diário de gratidão | generic | generic | checkbox | NULL | NULL | daily, 127, sem horário | 2026-11-03T08:00:00 | nome §7; resto tela e sugestão |

`status` = `paused`. `start_date` = 2026-08-16.

### Arquivados

| id | Nome | kind | category | tracking | unit | goal_ideal | start_date | status_changed_at | Origem |
|---|---|---|---|---|---|---|---|---|---|
| 13 | Duolingo | study | study | counter | lição | 1 | 2026-08-16 | 2026-09-14T08:00:00 | nome §7; resto tela e sugestão |
| 14 | Jejum 16h | generic | food | duration | h | 16 | 2026-06-01 | 2026-08-02T08:00:00 | nome §7; resto tela e sugestão |
| 15 | Sem telas após 22h | generic | generic | checkbox | NULL | NULL | 2026-06-01 | 2026-07-20T08:00:00 | nome §7; resto tela e sugestão |

`status` = `archived`, `frequency` = `daily`, máscara 127, sem horário.

Jejum 16h usa `kind` = `generic` e `category` = `food` de propósito: com `kind` = `food` o progresso viria das refeições, e aqui é uma duração registrada em `habit_log.value`.

## 2. Subtarefas

Hábito 5, Upper Body. Origem §7 (nomes e cargas):

| id | position | name | detail |
|---|---|---|---|
| 1 | 1 | Supino reto | 4 séries × 10 · 60 kg |
| 2 | 2 | Supino inclinado | 3 séries × 12 · 22 kg |
| 3 | 3 | Remada curvada | 4 séries × 10 · 50 kg |
| 4 | 4 | Desenvolvimento | 3 séries × 12 · 18 kg |
| 5 | 5 | Rosca direta | 3 séries × 12 · 14 kg |

O §7 só informa que Lower Body tem 6 subtarefas e Full Body tem 7. Os nomes abaixo são **sugestão** (sem cargas):

| Hábito | ids | Nomes (detalhe) |
|---|---|---|
| 6, Lower Body | 6 a 11 | Agachamento livre (4 séries × 8), Leg press 45° (4 séries × 12), Cadeira extensora (3 séries × 12), Mesa flexora (3 séries × 12), Stiff (3 séries × 10), Panturrilha em pé (4 séries × 15) |
| 7, Full Body | 12 a 18 | Agachamento livre (3 séries × 8), Supino reto (3 séries × 8), Remada curvada (3 séries × 10), Desenvolvimento (3 séries × 10), Levantamento terra romeno (3 séries × 8), Barra fixa (3 séries × 6), Prancha (3 × 45 s) |

Os totais 5 + 6 + 7 = 18 batem com o template "3 treinos · 18 exercícios" da tela de Hábitos.

## 3. Dependências e lembretes

- Dependências: nenhuma no seed base. O §7 não define nenhuma. Há casos no perfil opcional (seção 11).
- Lembretes: só a Hidratação ("lembrete a cada 2h", §7). Sete linhas em `reminder` para o hábito 9, nos horários 09:00, 11:00, 13:00, 15:00, 17:00, 19:00 e 21:00, com `enabled` 1 e `only_if_pending` 1 (sugestão). O próximo lembrete às 16:40 é 17:00, como na tela de Hidratação. O formato de "a cada 2h" no esquema é a pendência 9 em [banco](banco.md).

## 4. Metas de nutrição

Origem §7. Tabela `nutrition_goal`:

| nutrient | daily_target |
|---|---|
| kcal | 2400 |
| protein | 160 |
| carbs | 270 |
| fat | 75 |
| fiber | 30 |

## 5. Registros de hoje (2026-11-30)

### habit_log

`manual_done` nulo, `skipped` 0, `note` nulo em todas as linhas.

| habit_id | value | Observação |
|---|---|---|
| 1 | 1 | Meditação feita. Checkbox gravado como `value` 1 (pendência 7 em [banco](banco.md)) |
| 2 | 7.0833 | Sono 7h05, meta mínima atingida |
| 3 | 45 | Inglês, 45 min |
| 4 | 1 | Creatina feita |
| 10 | 20 | Leitura, 20 páginas |

Sem linha em `habit_log` hoje: hábito 5 (o progresso vem de `subtask_log`), hábitos 8 e 9 (progresso derivado de refeições e água) e todos os demais.

### subtask_log

Hábito 5, subtarefas 1, 2 e 3 em 2026-11-30, com `done_at` arbitrários antes de 16:40 (por exemplo 16:12, 16:21 e 16:33). As subtarefas 4 e 5 não têm linha. Resultado: 3/5.

### Refeições

Origem §7 para horário, nome, kcal e macros; as descrições são da tela de Alimentação.

| Horário | Nome | Descrição | kcal | protein | carbs | fat | fiber |
|---|---|---|---|---|---|---|---|
| 07:40 | Café da manhã | Ovos mexidos, pão integral e café | 420 | 26 | 38 | 18 | 5 |
| 12:30 | Almoço | Arroz, feijão, frango grelhado e salada | 720 | 52 | 88 | 16 | 13 |
| 16:00 | Lanche | Iogurte natural com banana | 340 | 20 | 39 | 10 | sem linha |

O Lanche não tem linha de `fiber` em `meal_nutrient`. Não gravar 0.

Totais do dia: 1.480 kcal, proteínas 98, carboidratos 165, gorduras 44, fibras 18 (informadas em 2 de 3 refeições).

### Água

Origem §7. Cinco linhas em `water_entry`:

| time | ml |
|---|---|
| 07:30 | 500 |
| 09:45 | 250 |
| 12:40 | 500 |
| 15:10 | 250 |
| 16:20 | 250 |

Total: 1.750 ml.

## 6. Histórico sintético

Janela: de **2026-08-16** (domingo, primeira coluna do heatmap de 16 semanas) a **2026-11-29**, ontem em relação à data de referência. O gerador é determinístico (semente fixa) e segue estas regras:

1. Só os hábitos 1 a 10 geram histórico nos dias em que estão programados.
2. **Dias sem metas cumpridas.** Nestas datas, exatamente um hábito programado termina abaixo da meta mínima (ou da ideal, quando não há mínima), escolhido de forma determinística; os demais atingem a mínima: 2026-08-24, 2026-09-09, 2026-09-12, 2026-10-17, 2026-10-24, 2026-11-03 e 2026-11-17.
3. **Todos os outros dias** têm todos os hábitos programados atingindo pelo menos a mínima. Em cerca de um a cada quatro deles, algum hábito com mínima fica entre a mínima e a ideal (Sono entre 7h e 8h, Leitura entre 10 e 19 páginas, Upper Body com 4 de 5), para exercitar "parcial com meta mínima atingida".
4. **Upper Body, segundas-feiras** (tela de Treino, "Sessões anteriores"): 2026-11-23 com 5 de 5, 2026-11-16 com 4 de 5 (Rosca direta não feita), 2026-11-09 com 5 de 5 e 2026-11-02 com 5 de 5. As durações (52, 47, 55 e 50 min) ficam fora do banco até a pendência 11 de [banco](banco.md) ser decidida.
5. **Água.** Cada dia tem de 4 a 8 entradas entre 07:00 e 21:00, quase sempre de 250 ou 500 ml (às vezes 100 ml ou 1 L). O total é de pelo menos 3.000 ml nos dias em que Hidratação atinge a meta e menor que 3.000 ml no dia sem metas cumpridas em que Hidratação é o hábito que falhou.
6. **Refeições.** De 3 a 4 por dia (Café da manhã, Almoço, Lanche e, às vezes, Jantar), kcal total diária entre 1.900 e 2.650, com dias acima de 2.400. Todas informam kcal, proteínas, carboidratos e gorduras.
7. **Fibras:** informadas em exatamente **18 dos 30 dias de novembro de 2026** (01 a 30, incluindo hoje), como no exemplo "Fibras foram registradas em 18 de 30 dias" do §6.6. Nos dias sem fibras, nenhuma refeição tem linha de `fiber`. Em pelo menos 3 refeições o zero é explícito (`fiber` = 0), para provar que zero digitado é valor válido.
8. **Outros nutrientes:** `sodium` e `sugar` informados em algumas refeições de poucos dias, para exercitar a exibição dinâmica de nutrientes.
9. Refeições do histórico usam `saved_meal_id` em algumas ocorrências (por exemplo, Café padrão).
10. **Pausados e arquivados** só geram histórico nos dias anteriores à mudança de status (Corrida até 2026-11-11, Diário de gratidão até 2026-11-02, Duolingo até 2026-09-13) e sempre atingem a meta, para o resultado da sequência não depender de como a pendência 1 de [banco](banco.md) for resolvida. Jejum 16h e Sem telas após 22h foram arquivados antes da janela e não geram linhas.

## 7. Sequência esperada

Mapa dos dias com metas cumpridas e dos dias de falha (F) na janela:

| Intervalo | Dias | Tipo |
|---|---|---|
| 2026-08-16 a 2026-08-23 | 8 | metas cumpridas |
| 2026-08-24 | 1 | F |
| 2026-08-25 a 2026-09-08 | 15 | metas cumpridas |
| 2026-09-09 | 1 | F |
| 2026-09-10 a 2026-09-11 | 2 | metas cumpridas |
| 2026-09-12 | 1 | F |
| 2026-09-13 a 2026-10-16 | 34 | metas cumpridas (**recorde**) |
| 2026-10-17 | 1 | F |
| 2026-10-18 a 2026-10-23 | 6 | metas cumpridas |
| 2026-10-24 | 1 | F |
| 2026-10-25 a 2026-11-02 | 9 | metas cumpridas |
| 2026-11-03 | 1 | F |
| 2026-11-04 a 2026-11-16 | 13 | metas cumpridas |
| 2026-11-17 | 1 | F |
| 2026-11-18 a 2026-11-29 | 12 | metas cumpridas (**sequência atual**) |
| 2026-11-30 (hoje) | | em andamento, ainda sem metas cumpridas; não quebra a sequência |

## 8. Refeições salvas e templates

### Refeições salvas

Nomes das telas de Alimentação e de Nova refeição. Valores de nutrientes marcados como sugestão não vêm do handoff.

| Nome | Nutrientes | Origem |
|---|---|---|
| Café padrão | kcal 420, protein 26, carbs 38, fat 18 (4 nutrientes) | tela e sugestão |
| Pós-treino | kcal 380, protein 35 | tela |
| Marmita frango | kcal 640 (tela, "5 nutrientes"); sugestão: protein 48, carbs 70, fat 14, fiber 9 | tela e sugestão |
| Sopa de legumes | sugestão: kcal 180, carbs 24, fiber 6 | só o nome vem da tela |

### Templates embutidos (`template.builtin` = 1)

As telas de Hábitos e de Estado vazio mostram conjuntos diferentes de nomes. O seed carrega a união, depois que o formato do `payload` for definido (pendência 14 em [banco](banco.md)):

| Nome | Descrição | Tela |
|---|---|---|
| Push · Pull · Legs | 3 treinos · 18 exercícios | Hábitos |
| Treino ABC | 3 treinos com exercícios como subtarefas | Estado vazio |
| Rotina matinal | Água, meditação e leitura (Hábitos) ou "Água ao acordar, meditação e leitura" (Estado vazio) | Hábitos e Estado vazio |
| Higiene do sono | Sono 8h + sem telas | Hábitos |
| Beber 3 L de água | Lembretes a cada 2 horas | Estado vazio |

## 9. Configurações

Sem alteração: valem os [padrões](banco.md) do banco.

## 10. Verificações depois de carregar

Referência: 2026-11-30, 16:40, seed base (sem o perfil opcional).

**Dashboard**

- Hábitos programados hoje: 8 (ids 1, 2, 3, 4, 5, 8, 9, 10). Lower Body e Full Body não aparecem.
- Ordem na lista: Sono 06:30, Meditação 07:00, Estudos · Inglês 08:00, Creatina 13:00, Upper Body 18:30, Leitura 21:30, depois os sem horário (Alimentação, Hidratação).
- Estados: Meditação, Estudos · Inglês, Creatina e Leitura **concluídos**. Sono **parcial** com meta mínima atingida (7h05 de 7h mínima e 8h ideal). Upper Body **parcial**, 3/5 e mínima 4 não atingida. Alimentação **parcial**, "1.480 / 2.400 kcal · 3 refeições". Hidratação **parcial**, "1.750 / 3.000 ml".
- Percentual do dia: 4 de 8 (50%), 4 pendentes. A tela `Main.dc.html` marca Sono como concluído e mostra 5 de 8; vale o §6.2, que exige a meta ideal.
- Hoje ainda não é dia com metas cumpridas (Upper Body 3/5, Alimentação e Hidratação abaixo da meta).
- Sequência atual 12 e recorde 34.
- Água: 1,75 L, restam 1,25 L, próximo lembrete 17:00.
- Nutrição: 1.480 kcal; proteínas 98 de 160, carboidratos 165 de 270, gorduras 44 de 75, fibras 18 de 30.

**Alimentação**

- Fibras aparece em "Nutrientes registrados" com a nota "Informadas em 2 de 3 refeições. O lanche não entra neste total."
- Distribuição de macros por kcal (P×4, C×4, G×9): 392, 660 e 396 kcal, sobre 1.448, ou seja 27%, 46% e 27%.
- O Lanche mostra chips de proteínas, carboidratos e gorduras, sem fibras.

**Hábitos**

- Abas: Ativos (10), Pausados (2), Arquivados (3).

**Calendário e Analytics**

- 2026-12-01 e dias seguintes não têm linhas em nenhuma tabela: estado pendente ou não programado, "—" em calorias e água.
- Fibras em novembro: registradas em 18 de 30 dias.
- Heatmap do Dashboard: 16 colunas de 7 dias, de 2026-08-16 a 2026-12-05, com os dias após hoje tracejados.

## 11. Perfil opcional: casos de borda

Não vem do §7. Serve a testes de regra e **não pode ser combinado** com as verificações da seção 10, porque acrescenta hábitos programados hoje. Carregar só em banco de teste, por cima do seed base.

| Caso | Dados | Resultado esperado |
|---|---|---|
| Dependência | Hábito 16 "Alongamento" (generic, checkbox, diário 19:00) com `habit_dependency` (16 depende de 5) | Bloqueado hoje: cadeado e "Depois de Upper Body" |
| Pular hoje | Hábito 17 "Ômega 3" (generic, checkbox, diário) com `habit_log` de hoje com `skipped` 1 | Fora do cálculo do dia |
| Conclusão manual | Hábito 18 "Mobilidade" (workout, subtasks com 3 subtarefas, diário) com `habit_log` de hoje com `manual_done` 1 e sem `subtask_log` | Concluído, 0/3 subtarefas |
| Desmarcado manualmente | Hábito 19 "Caminhada" (generic, quantity, unit `min`, goal_ideal 30, diário) com `habit_log` de hoje com `value` 40 e `manual_done` 0 | Não concluído apesar de 40 ≥ 30 (o automático é ignorado) |
