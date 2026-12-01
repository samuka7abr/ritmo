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

`Duplicar` não abre o Formulário: é cópia direta ([D14](../decisoes.md#d14-duplicar-é-cópia-direta-provisório)). O `.dc.html` só desenha o modo criar. Título, subtítulo e texto do botão no modo editar não estão desenhados.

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

## Implementação

- Tela: `ui/screens/formulario-de-habito.slint` e `crates/ritmo-ui/src/screens/formulario_de_habito.rs`. O Rust guarda o rascunho (uma sessão por thread de UI) e reescreve o `FormularioDeHabitoState` a cada intenção; os campos de texto têm ligação de mão dupla com o estado e são lidos ao agir.
- Regras puras (pré-preenchimento por tipo, troca de mecanismo e de recorrência, leitura de `HH:MM`, `dd/mm/aaaa` e números, validação): `crates/ritmo-domain/src/habit_form.rs`, com teste unitário.
- Casos de uso (rascunho, carregar, template, candidatos de dependência, salvar, salvar template, destino dos cartões do sheet): `crates/ritmo-app/src/usecases/habit_form.rs`. Gravar passa por `habits::create_habit` / `update_habit`, que ainda validam ciclo de dependência, um hábito por tipo (D4) e metas de hidratação.
- Teste de ponta a ponta pelos callbacks: `crates/ritmo-ui/tests/habit_form.rs`.

## Divergências / Em aberto

Os pontos abaixo seguem o plano da onda 2 (P-F1 a P-F16). Todos estão **[PROVISÓRIO](../pendencias.md#area-formulario)S** até o usuário confirmar.

- **Dois botões de salvar.** **[PROVISÓRIO](../pendencias.md#form-salvar-botoes) (P-F1):** `Salvar` (barra) e `Criar hábito` (rodapé) são equivalentes. No modo editar o título é `Editar hábito` e o rodapé mostra `Salvar` (ao lado de `Salvar template`). Depois de criar, vai a Hábitos; depois de editar, volta à tela de origem.
- **Diária com dias desmarcados.** **[PROVISÓRIO](../pendencias.md#form-diaria-dias) (P-F2):** Diária mostra os sete dias marcados. Tocar um dia troca para Semanal, com o dia tocado desmarcado e os outros mantidos (o `.dc.html` troca para Semanal mas mostra os dias guardados antes). Voltar a Diária marca os sete de novo. Um hábito `daily` carregado com dias desmarcados aparece como Semanal (a conta de `programacao.md` é a mesma).
- **Nome inicial.** **[PROVISÓRIO](../pendencias.md#form-campos-iniciais) (P-F3):** nome e descrição começam vazios na criação, sem placeholder. O início começa hoje (**P-F11**).
- **Editor de exercício.** **[PROVISÓRIO](../pendencias.md#form-editor-exercicio) (P-F4):** cada subtarefa é uma linha editável no lugar, com nome e detalhe em texto livre (`subtask.detail`), placeholders `Novo exercício` e `Toque para definir séries`. Sem arrastar: a ordem é a de inclusão, e `Arraste para ordenar` e a alça não aparecem. Linha sem nome é descartada ao salvar. O título conta só os exercícios com nome (`Subtarefas · 2 exercícios`, `1 exercício` no singular). O campo de detalhe tem 24 de altura, a medida do `.dc.html`, abaixo do alvo de 44 ([PROVISÓRIO](../pendencias.md#form-subtarefa-detalhe-alvo)).
- **Seletores.** **[PROVISÓRIO](../pendencias.md#form-seletores-texto) (P-F5):** Horário é um campo `HH:MM`; datas são campos `dd/mm/aaaa`; `+ dia` abre um campo numérico de 1 a 31 (chips em quatro colunas; tocar num chip remove o dia); `Adicionar lembrete` abre um editor embutido com horário `HH:MM` e o toggle `Se ainda estiver pendente`. Lembretes por intervalo já gravados aparecem como `A cada N min · HH:MM–HH:MM` e são preservados ao salvar, sem editor de intervalo novo. Não há botão de remover lembrete (só desligar), por não estar no plano. Os números aceitam vírgula ou ponto decimal; ponto em grupos de três dígitos (`3.000`) vale como milhar.
- **Dependência.** **[PROVISÓRIO](../pendencias.md#form-dependencia) (P-F6):** `Adicionar dependência` lista os hábitos ativos e não excluídos, exceto o próprio e os já escolhidos. A lista de dependências mostra qualquer status. Ciclo é recusado ao salvar (`Essa dependência cria um ciclo.`).
- **Metas por mecanismo.** **[PROVISÓRIO](../pendencias.md#form-metas-por-mecanismo):** só a hidratação traz meta inicial (3.000 ml) e passo (250 ml). Os demais valores do `.dc.html` são exemplos: as metas dos outros tipos começam vazias (mínima vazia vale a ideal, D3). Ao trocar o mecanismo, `Unidade` e `Valor por registro` vazios (ou ainda os sugeridos) recebem a sugestão do novo (contador: `vez` e 1; duração: `min`); as metas digitadas ficam. Em subtarefas a mínima é opcional (`N de M`) e a ideal é só leitura (`M de M`). Valor por registro vazio é ausência (o passo padrão vale).
- **Alimentação.** **[PROVISÓRIO](../pendencias.md#form-alimentacao-leitura) (P-F7):** `Valor por registro` e `Unidade` somem; os cartões `Meta mínima` e `Meta ideal` mostram, só para leitura, a meta de kcal de `nutrition_goal` e a mínima (80%), ou `—` sem meta. `habit.goal_min` e `goal_ideal` ficam nulos (D5).
- **Hidratação.** **[PROVISÓRIO](../pendencias.md#form-hidratacao-fixa) (P-F8):** `Valor por registro` abre com 250 ml, a meta ideal com 3000 e a mínima vazia (= ideal, D3). Água e alimentação têm o mecanismo e a unidade fixos (o cartão de mecanismo mostra só o escolhido, com cadeado), porque os registros de água e refeição dependem deles.
- **Validações que o design não cita.** **[PROVISÓRIO](../pendencias.md#form-validacoes) (P-F9):** Mensal sem dia do mês `Escolha ao menos um dia do mês.`; término antes do início `O término não pode ser antes do início.`; valor por registro preenchido e menor ou igual a zero `Informe um valor maior que zero.`; unidade vazia `Informe a unidade.`; meta ideal vazia ou zero `Informe a meta ideal.` (exceto checkbox, subtarefas e alimentação); horário inválido `Use o formato HH:MM.`; data inválida `Use o formato dd/mm/aaaa.`. Também: meta mínima preenchida e menor ou igual a zero `Informe um valor maior que zero.`; dia do mês fora de 1 a 31 `Informe um dia de 1 a 31.`; mínima de subtarefas acima do número de exercícios `A meta mínima não pode passar da ideal.`.
- **Erro.** **[PROVISÓRIO](../pendencias.md#form-erros) (P-F10):** borda `missed` no campo e o texto em `missed` embaixo; todos os erros aparecem de uma vez, a tela rola até a seção do primeiro e uma linha `Corrija os campos destacados.` fica sempre à vista acima dos botões do rodapé (texto não desenhado). Um hábito por tipo (`Já existe um hábito de hidratação.` / `de alimentação.`) e erro de armazenamento aparecem nessa linha. Nada grava com erro.
- **Mudar o mecanismo de um hábito com histórico.** **[PROVISÓRIO](../pendencias.md#form-mudar-mecanismo) (P-F12):** permitido; os registros ficam como estão. Fora do mecanismo de subtarefas, as subtarefas que já existem continuam gravadas (com os registros delas); as digitadas e abandonadas não viram configuração.
- **Descartar alterações.** **[PROVISÓRIO](../pendencias.md#form-descartar-sem-confirmar) (P-F13):** ✕ e voltar do Android saem sem confirmar.
- **Template.** **[PROVISÓRIO](../pendencias.md#template-usar-formulario):** template (`Usar` na tela Hábitos) abre a criação a partir do primeiro hábito do snapshot, e `Novo template` abre um formulário em branco; a tela Hábitos pode decidir outro caminho.
- **`Salvar template`.** **[PROVISÓRIO](../pendencias.md#form-salvar-template) (P-F14):** exige formulário válido, grava só o template (nome = nome do hábito, descrição = a do hábito; snapshot da configuração e das subtarefas) e volta para Hábitos. Não cria o hábito e não olha D4 (o tipo só é checado ao usar o template).
- **Mapeamento dos 6 ícones.** **[PROVISÓRIO](../pendencias.md#form-icones-cores) (P-F16):** `habit.icon` guarda o nome do arquivo sem `.svg`. Halter = `cat-workout`, Chama = `flame`, Coração = `heart`, Alvo = `cat-generic`, Raio = `zap`, Cronômetro = `timer`. `heart`, `zap` e `timer` são arquivos novos em `assets/icons` (traços do `HabitForm.dc.html`) e entram no `Icons` do Slint. Ícone e cor iniciais de um tipo seguem o seed (`cat-<tipo>` e a cor da categoria); se o ícone do hábito não é um dos seis (ex.: `cat-sleep`), nenhum fica selecionado e o ícone grande mostra o do hábito.
- **Cores.** **[PROVISÓRIO](../pendencias.md#form-icones-cores):** os índices seguem `habit-color-picker` (`Rosa` = 6), gravados em `habit.color_index`. O círculo selecionado ganha anel e check, para não depender só da cor.
- **Categoria e tipo.** **[PROVISÓRIO](../pendencias.md#form-categoria-tipo) (P-F15):** o `kind` fica fixo pelo cartão do sheet (ou pelo hábito, na edição); o chip de categoria muda só `category` e não mexe em ícone nem cor. O cabeçalho mostra `Tipo: <categoria>`.
