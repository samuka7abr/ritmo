# Formulário de hábito

Cria ou edita um hábito: identidade, acompanhamento, metas, recorrência, lembretes, período e dependências.

Fonte: [DESIGN.md §5.8, §6.1, §6.5, §6.8](../ritmo-design-handoff/DESIGN.md) · [screens/HabitForm.dc.html](../ritmo-design-handoff/screens/HabitForm.dc.html) · [decisoes.md](../decisoes.md) (D3, D4, D5, D7, D12)

## Referência visual

[HabitForm.dc.html](../ritmo-design-handoff/screens/HabitForm.dc.html). O exemplo abre como criação do tipo Treino, com Upper Body preenchido. Tela empilhada, sem barra inferior, com rodapé fixo ([navegacao.md](navegacao.md)).

## Modos

| Modo | Como se chega | Estado inicial |
|---|---|---|
| Criar | cartão de tipo do [Sheet Novo hábito](sheet-novo-habito.md) | pré-preenchido pelo tipo (tabela abaixo) |
| Editar | ✎ do [Detalhe](detalhe-do-habito.md), `Editar` do sheet de ações | valores do hábito |
| Duplicar | `Duplicar` (ver Em aberto) | valores do hábito, nome `<nome> (cópia)`, sem registros ([ciclo-de-vida.md](../dominio/ciclo-de-vida.md)) |

O `.dc.html` só desenha o modo criar. Título, subtítulo e texto do botão no modo editar não estão desenhados.

## Estrutura (de cima para baixo)

1. **Barra.** ✕ à esquerda (`Fechar sem salvar`), título `Novo hábito` com a linha `Tipo: <categoria>` embaixo, e `Salvar` (accent, 14/700) à direita.
2. **Identidade.** Ícone grande de 64 (raio 20) na cor escolhida. Campo `Nome` (48 de altura, decisão D12, ver [../decisoes.md](../decisoes.md); o `.dc.html` desenha 46. 16/600, borda accent quando em foco). Campo `Descrição (opcional)` (textarea de duas linhas).
3. **Ícone e cor.** Seis ícones (`Halter`, `Chama`, `Coração`, `Alvo`, `Raio`, `Cronômetro`), cada um um botão de 44 de altura. Oito cores em círculos de 36: `Laranja`, `Âmbar`, `Verde`, `Azul`, `Índigo`, `Roxo`, `Rosa`, `Ardósia` (`habit-color-picker` em [tokens.json](../ritmo-design-handoff/tokens/tokens.json); o índice vai para `habit.color_index`). O ícone e o cartão de mecanismo selecionados usam a cor escolhida.
4. **Categoria.** Chips: `Genérico`, `Treino`, `Alimentação`, `Hidratação`, `Leitura`, `Estudos`, `Sono`.
5. **Acompanhamento.** Cinco cartões selecionáveis (mecanismo): `Checkbox` (`Feito ou não feito`), `Subtarefas` (`Lista de etapas`), `Contador` (`Toques: +1, +1…`), `Duração` (`Minutos ou horas`), `Quantidade` (`Valor com unidade`, ocupa a linha inteira). Conteúdo condicional logo abaixo:
   - **Subtarefas.** Cartão com título `Subtarefas · N exercícios` e `Arraste para ordenar`. Cada linha tem alça (grip), número, nome, detalhe (`4 × 10 · 60 kg`) e ✕ para remover (`Remover <nome>`). Botão tracejado `Adicionar exercício`. Toggle `Concluir automaticamente` com o texto `Ao marcar todas as subtarefas. A conclusão manual continua disponível.`, ligado por padrão (`habit.auto_complete = 1`).
   - **Contador, Duração, Quantidade.** Dois campos: `Valor por registro` e `Unidade` (`habit.step_value`, `habit.unit`).
6. **Metas.** Dois cartões: `Meta mínima` (`Mantém a sequência`) e `Meta ideal` (`Conta como dia perfeito`). Em checkbox os dois mostram `Concluído` (mínima e ideal são o próprio "feito", [estado-do-habito.md](../dominio/estado-do-habito.md)). Em subtarefas, o valor é `N de M`. Nos demais, valor e unidade. Meta mínima vazia vale mínima = ideal (decisão D3). Em Alimentação a meta de kcal vem de `nutrition_goal` (decisão D5, ver Em aberto).
7. **Recorrência.**
   - Segmentado `Diária | Semanal | Mensal`.
   - Diária e Semanal: `Dias da semana` com sete círculos de 42 (`D S T Q Q S S`, rótulo de acessibilidade com o nome completo). Em Diária os sete aparecem marcados.
   - Mensal: `Dias do mês`, com chips `Dia 1`, `Dia 15` e `+ dia`.
   - Linha `Horário` com o valor em chip (`18:30`).
8. **Lembretes locais.** Lista com ícone de sino, horário (14/600), descrição (`30 min antes · segunda`, `Se ainda estiver pendente`) e toggle. Botão `Adicionar lembrete`. O lembrete também pode ser por intervalo: a cada N minutos dentro de uma janela de início e fim (`reminder.interval_minutes`, `window_start`, `window_end`; decisão D7). O desenho só mostra lembrete de horário único, e o editor do intervalo não está desenhado.
9. **Período.** `Início` (obrigatório, no exemplo `30/11/2026`) e `Término (opcional)` (placeholder `Sem data`).
10. **Dependências.** Texto `Este hábito só fica disponível depois que os hábitos abaixo forem concluídos no dia.`, lista (ícone de elo, nome, `Genérico · diário · 13:00`, ✕ `Remover dependência <nome>`) e botão `Adicionar dependência`.
11. **Rodapé fixo** (borda superior `line`): `Salvar template` (secundário, ícone de camadas, 52 de altura) e `Criar hábito` (primário, 52, mais largo).

## Pré-preenchimento por tipo

Vale o §5.8. As colunas "no exemplo" só ajudam a ver a forma do dado.

| Tipo escolhido | Categoria | Acompanhamento | Unidade | Metas | No exemplo do design ou seed (§7) |
|---|---|---|---|---|---|
| Genérico | Genérico | Checkbox | n/d | mínima = ideal = feito | `Meditação`, `Creatina` |
| Treino | Treino | Subtarefas | n/d | `N de M` | cinco exercícios, mínima `4 de 5` (no exemplo do form a mínima é `M−1`) |
| Alimentação | Alimentação | Quantidade | `kcal` | vêm de `nutrition_goal` (decisão D5): ideal = meta de kcal, mínima = 80% dela (decisão D3). `habit.goal_ideal` e `goal_min` ficam nulos | meta `2.400 kcal` |
| Hidratação | Hidratação | Contador | `ml` | ideal `3000` (também quando o Registro rápido abre a criação, decisão D4) | meta `3.000 ml`, mínima `2.400 ml` no seed |
| Leitura | Leitura | Quantidade | `páginas` | | mínima 10, ideal 20 |
| Estudos | Estudos | Duração | `min` | | ideal 45 |
| Sono | Sono | Duração | `h` | | mínima 7h, ideal 8h |

O §5.8 fixa as colunas Acompanhamento e Unidade, e a meta `3000` da hidratação. Categoria igual ao tipo é o que o exemplo mostra (`Tipo: Treino`, chip `Treino` marcado, ícone Halter e cor Laranja). Para os outros tipos o ícone e a cor iniciais não estão desenhados. Valores de meta além do 3000 são exemplos.

O usuário pode trocar mecanismo, categoria, ícone e cor depois do pré-preenchimento.

## Interações

| Toque | Resultado |
|---|---|
| ✕, voltar do Android | sai sem salvar (confirmação não definida) |
| `Salvar` (barra) e `Criar hábito` (rodapé) | valida e grava o hábito. O `.dc.html` leva a Hábitos. |
| `Salvar template` | grava um snapshot JSON do hábito (configuração e subtarefas) em `template` ([ciclo-de-vida.md](../dominio/ciclo-de-vida.md)) |
| Cartão de mecanismo | troca o mecanismo e o conteúdo condicional |
| Círculo de dia da semana | marca ou desmarca o dia |
| Segmentado de recorrência | troca a frequência e mostra Dias da semana ou Dias do mês |
| Toggle de lembrete ou de `Concluir automaticamente` | liga ou desliga |
| ✕ de subtarefa ou de dependência | remove da lista |
| `Adicionar exercício` | acrescenta linha (no exemplo, `Novo exercício` com `Toque para definir séries`) |
| `Adicionar lembrete`, `Adicionar dependência`, `+ dia`, valor do Horário, campos de data | abrem seletor ou editor (não desenhados) |

Regras que o formulário respeita ao salvar:

- Programação resultante ([programacao.md](../dominio/programacao.md)): `weekdays_mask` para Diária e Semanal, `month_days` para Mensal, `time_of_day` opcional.
- Subtarefas, auto-conclusão e conclusão manual: [subtarefas-e-dependencias.md](../dominio/subtarefas-e-dependencias.md).
- Dependências: impedir ciclos ao salvar ([subtarefas-e-dependencias.md](../dominio/subtarefas-e-dependencias.md)).
- Lembretes: horário fixo ou intervalo com janela, e opção "só se ainda estiver pendente" ([lembretes.md](../dominio/lembretes.md)). Precisam funcionar com o app fechado.
- Alimentação e Hidratação: no máximo um hábito de cada tipo, entre os não excluídos (decisão D4).

## Validação

Definida no §5.8 e no schema:

| Regra | Origem |
|---|---|
| `Nome` obrigatório | §5.8 |
| Subtarefas: ao menos 1 quando o mecanismo é `Subtarefas` | §5.8 |
| Meta mínima menor ou igual à ideal | §5.8 e `CHECK` em `habit` |
| Semanal: ao menos 1 dia da semana marcado | §5.8 |
| `Início` obrigatório | §5.8 (item 8) |
| Sem ciclo de dependência | §6.5 |
| No máximo um hábito `water` e um `food` não excluídos | decisão D4 (índice único parcial) |

Quando validar: ao tocar em `Salvar` ou `Criar hábito`. Nada grava se houver erro.

Apresentação do erro: o design não define. Proposta, a confirmar: borda missed no campo, uma linha de texto em missed embaixo e rolar até o primeiro erro. Mensagens sugeridas (não vêm do design):

| Caso | Mensagem sugerida |
|---|---|
| Nome vazio | `Dê um nome ao hábito.` |
| Sem subtarefas | `Adicione ao menos um exercício.` |
| Mínima maior que a ideal | `A meta mínima não pode passar da ideal.` |
| Semanal sem dia | `Escolha ao menos um dia da semana.` |
| Início vazio | `Informe a data de início.` |
| Ciclo de dependência | `Essa dependência cria um ciclo.` |
| Segundo hábito de água ou alimentação | `Já existe um hábito de hidratação.` / `Já existe um hábito de alimentação.` |

## Dados exibidos e origem

Todos os campos mapeiam para `habit`, `subtask`, `habit_dependency` e `reminder` ([../dados/banco.md](../dados/banco.md)).

| Campo | Coluna |
|---|---|
| Nome, Descrição | `habit.name`, `habit.description` |
| Ícone, Cor | `habit.icon`, `habit.color_index` |
| Tipo (cabeçalho) e Categoria | `habit.kind`, `habit.category` |
| Acompanhamento | `habit.tracking` |
| Valor por registro, Unidade | `habit.step_value`, `habit.unit` |
| Meta mínima, ideal | `habit.goal_min` (nulo = ideal, decisão D3), `habit.goal_ideal`. Alimentação: `nutrition_goal` (decisão D5) |
| Recorrência, dias, Horário | `habit.frequency`, `weekdays_mask`, `month_days`, `time_of_day` |
| Período | `habit.start_date`, `habit.end_date` |
| Subtarefas e `Concluir automaticamente` | `subtask`, `habit.auto_complete` |
| Lembretes | `reminder.time`, `only_if_pending`, `enabled`, `interval_minutes`, `window_start`, `window_end` |
| Dependências | `habit_dependency` |

## Estados

- **Criação.** Pré-preenchida pelo tipo.
- **Edição.** Pré-carregada. Hábito com histórico: ver Em aberto.
- **Erro de validação.** Ver a seção Validação.
- **Carregando.** Não há. Dados locais.

## Textos exatos

`Novo hábito`, `Tipo: <categoria>`, `Salvar`, `Fechar sem salvar`, `Nome`, `Descrição (opcional)`, `Ícone e cor`, `Categoria`, `Acompanhamento`, `Metas`, `Meta mínima`, `Mantém a sequência`, `Meta ideal`, `Conta como dia perfeito`, `Recorrência`, `Diária`, `Semanal`, `Mensal`, `Dias da semana`, `Dias do mês`, `Horário`, `Lembretes locais`, `Adicionar lembrete`, `Período`, `Início`, `Término (opcional)`, `Sem data`, `Dependências`, `Adicionar dependência`, `Salvar template`, `Criar hábito`, `Concluir automaticamente`, `Adicionar exercício`, `Arraste para ordenar`, `Valor por registro`, `Unidade`. Textos longos estão na estrutura.

## Divergências / Em aberto

- **Dois botões de salvar.** A barra tem `Salvar` e o rodapé tem `Criar hábito`, e no `.dc.html` os dois fazem o mesmo. Confirmar se são equivalentes. No modo editar, o rótulo do rodapé não está desenhado.
- **Diária com dias desmarcados.** No `.dc.html`, tocar um dia em Diária troca a frequência para Semanal. O §6.1 diz que Diária usa `weekdays_mask` (padrão: todos), ou seja, Diária pode ter dias desmarcados. Qual vale?
- **Nome inicial.** O `.dc.html` mostra `Upper Body` e uma descrição de exemplo já digitados. Na criação real o nome começa vazio? Placeholder não desenhado.
- **Editor de exercício.** `Adicionar exercício` cria `Novo exercício` / `Toque para definir séries`, mas o editor (nome, séries, repetições, carga, o texto de `subtask.detail`) não está desenhado. A reordenação por arrastar também só tem o aviso `Arraste para ordenar`.
- **Seletores.** Horário, dia do mês, datas, lembrete (hora e `só se ainda estiver pendente`) e dependência (escolha de hábito) não têm desenho. As datas aparecem como campos de texto no formato `dd/mm/aaaa`.
- **Metas por mecanismo.** Os valores de meta do `.dc.html` mudam com o mecanismo (contador 3 e 5 vezes, duração 30 e 45 min, quantidade 10 e 20 páginas, subtarefas `M−1 de M` e `M de M`). Só a meta 3000 da hidratação está no DESIGN.md. Os demais são exemplos, não padrões.
- **Alimentação.** O mecanismo é quantidade em kcal, alimentada pelas refeições (§5.8). `Valor por registro` não se aplica, porque o progresso vem de `meal_nutrient`. O campo some, fica desabilitado ou segue visível? Os cartões `Meta mínima` e `Meta ideal` mostram o valor derivado de `nutrition_goal` só para leitura, ou editam `nutrition_goal` (ver `Editar metas` em [alimentacao.md](alimentacao.md))?
- **Hidratação.** `Valor por registro` não está definido. O valor inicial da meta mínima ao criar pelo formulário também não (o seed usa 2.400 ml, e sem `goal_min` vale mínima = ideal, decisão D3). Os botões de adição da tela de Hidratação são fixos (100, 250, 500, 1000).
- **Validações que o design não cita.** Mensal sem nenhum dia do mês; término antes do início; valor por registro menor ou igual a zero; unidade vazia nos mecanismos com unidade; meta ideal zero. Definir.
- **Mudar o mecanismo de um hábito com histórico.** Os registros existentes continuam válidos? Ver [ciclo-de-vida.md](../dominio/ciclo-de-vida.md).
- **Descartar alterações.** ✕ e voltar saem direto ou pedem confirmação?
- **Duplicar.** O `.dc.html` leva o `Duplicar` (Detalhe e sheet de ações) ao Formulário. O §6.8 descreve cópia direta.
- **`Salvar template`.** Não há campo de nome do template nem confirmação. O `.dc.html` leva a Hábitos. O botão também cria o hábito, ou só o template? Exige formulário válido?
- **Mapeamento dos 6 ícones.** `habit.icon` guarda o nome de um arquivo de `assets/icons`. A correspondência entre os seis ícones do formulário e esses arquivos não está definida.
- **Cores.** As oito cores incluem `Rosa`, que não é cor de categoria nos tokens (§2.1). Os índices seguem `habit-color-picker`.
- **Categoria e tipo.** O schema tem `kind` e `category`. O cabeçalho mostra `Tipo: <categoria>`. Se o usuário muda o chip de categoria, o `kind` continua o do cartão escolhido no sheet?
