# Banco de dados

Descreve o esquema SQLite do Ritmo (papel de cada tabela), as invariantes que o código deve respeitar, as regras de migration e as configurações padrão.

Fonte: [sql/schema.sql](../ritmo-design-handoff/sql/schema.sql) e [DESIGN.md §6, §8](../ritmo-design-handoff/DESIGN.md). O schema.sql carrega sem erro no SQLite e é o ponto de partida das migrations.

## Convenções do esquema

| Item | Regra |
|---|---|
| Data | Texto `YYYY-MM-DD`, dia local do aparelho. Nunca convertida por fuso |
| Hora | Texto `HH:MM` |
| Timestamp | ISO-8601 local sem fuso (`YYYY-MM-DDTHH:MM:SS`) |
| Booleano | `INTEGER` 0 ou 1 |
| Dias da semana | Bitmask: dom=1, seg=2, ter=4, qua=8, qui=16, sex=32, sáb=64. Todos = 127 |
| Chaves | `INTEGER PRIMARY KEY`, exceto chaves naturais (`nutrient_def.key`, `setting.key`) |
| Ordem das datas | Texto ISO ordena como a data, então `BETWEEN` e índices funcionam |

Pragmas:

- `PRAGMA foreign_keys = ON` vale por conexão e não fica gravado no arquivo. Deve ser executado em toda conexão aberta, sem exceção. Sem isso o cascade não funciona.
- `PRAGMA journal_mode = WAL` fica gravado no arquivo. Ver "Backup e WAL" abaixo.

Os timestamps têm `DEFAULT` com `strftime(..., 'localtime')`. O código deve sempre informar o valor a partir do relógio injetado ([estrutura](../arquitetura/estrutura-do-projeto.md)); o `DEFAULT` é só rede de segurança.

## Mapa das tabelas

### Hábitos

**`habit`**: um hábito, de qualquer tipo.

| Coluna | Significado e regra |
|---|---|
| `name` | Obrigatório |
| `description` | Opcional |
| `kind` | Tipo: `generic`, `workout`, `food`, `water`, `reading`, `study`, `sleep` |
| `category` | Mesmo conjunto de valores de `kind`. Define cor e ícone de categoria. Independente de `kind` |
| `icon` | Nome do arquivo em `assets/icons`, sem `.svg` |
| `color_index` | Índice em `color.habit-color-picker` de [tokens.json](../ritmo-design-handoff/tokens/tokens.json) (8 opções) |
| `tracking` | Mecanismo: `checkbox`, `subtasks`, `counter`, `duration`, `quantity` |
| `unit` | `min`, `páginas`, `ml`, `kcal`, `vezes`. `NULL` para checkbox e subtarefas |
| `step_value` | Incremento padrão de um toque (contador, quantidade) |
| `goal_min` | Meta mínima: mantém a sequência |
| `goal_ideal` | Meta ideal: conta como concluído e como dia perfeito |
| `frequency` | `daily`, `weekly`, `monthly` |
| `weekdays_mask` | Dias da semana, usado em `daily` e `weekly`. Padrão 127 |
| `month_days` | Texto como `'1,15'`, usado em `monthly` |
| `time_of_day` | `HH:MM` ou `NULL` (sem horário; vai para o fim da lista do Dashboard) |
| `start_date` | Obrigatório |
| `end_date` | Opcional |
| `auto_complete` | Subtarefas: concluir ao marcar todas. Padrão 1 |
| `status` | `active`, `paused`, `archived`. Padrão `active` |
| `status_changed_at` | Quando o status mudou ("Pausado desde 12 nov") |
| `sort_order` | Ordem manual na lista de Hábitos |
| `created_at`, `updated_at` | Mantidos pelo código (sem trigger) |

Restrição: `goal_min <= goal_ideal` quando ambos existem. Índice `habit_status(status, sort_order)`.

**`subtask`**: item de um hábito com mecanismo `subtasks` (exercício). `position` define a ordem; `detail` é texto livre (`4 séries × 10 · 60 kg`). Apagada em cascade com o hábito.

**`habit_dependency`**: "`habit_id` só fica disponível depois que `depends_on_id` for concluído no dia". Chave `(habit_id, depends_on_id)`, sem autorreferência (`CHECK`). O banco não impede ciclos; o domínio deve rejeitá-los ao salvar ([subtarefas-e-dependencias](../dominio/subtarefas-e-dependencias.md)).

**`reminder`**: lembrete local de um hábito: `time`, `only_if_pending` (dispara só se o hábito ainda estiver pendente), `enabled`. Ver [lembretes](../dominio/lembretes.md).

### Registros

**`habit_log`**: no máximo uma linha por hábito por dia (`(habit_id, date)`), criada só quando houve interação. Sem linha significa nada registrado: pendente se hoje ou futuro, não cumprido se passado e programado.

| Coluna | Significado |
|---|---|
| `value` | Valor acumulado no dia (contador, duração, quantidade) |
| `manual_done` | Tri-estado: `NULL` sem override, `1` concluído manualmente, `0` desmarcado manualmente (ignora o automático) |
| `skipped` | "Pular hoje": fora do cálculo do dia, não conta como não cumprido nem quebra a sequência |
| `note` | Observação |
| `updated_at` | Última alteração |

Para hábitos dos tipos `water` e `food`, o progresso não vem de `value`: vem de `water_entry` e de `meal_nutrient` (kcal). `manual_done`, `skipped` e `note` continuam em `habit_log`. Índice `habit_log_date(date)`.

**`subtask_log`**: subtarefa marcada num dia, chave `(subtask_id, date)`, com `done_at`. O progresso "3/5" é a contagem de linhas do dia sobre o total de subtarefas. Apagada em cascade com a subtarefa.

**`water_entry`**: um toque de água é uma linha (`date`, `time`, `ml`, `created_at`). `ml` é inteiro e maior que zero (`CHECK`). Desfazer é `DELETE` da linha. Não tem `habit_id`. Índice por `date`.

### Alimentação

**`nutrient_def`**: catálogo de nutrientes: `key`, `label`, `unit`, `sort_order`, `builtin`. Vêm de fábrica: `kcal`, `protein`, `carbs`, `fat`, `fiber` (`builtin = 1`) e `sodium`, `sugar` (`builtin = 0`, aparecem como "Outro nutriente").

**`meal`**: uma refeição (`date`, `time`, `name`, `description`). `saved_meal_id` aponta a refeição salva usada como origem (vira `NULL` se a refeição salva for apagada). Índice por `date`.

**`meal_nutrient`**: nutrientes informados de uma refeição, chave `(meal_id, nutrient)`, `amount >= 0` (`CHECK`). Só existe linha para nutriente informado.

**`saved_meal`** e **`saved_meal_nutrient`**: refeição reutilizável e seus nutrientes. Mesma regra de ausência de linha. Ao usar, nome e nutrientes são copiados para a nova refeição, que continua editável (§6.6).

**`nutrition_goal`**: meta diária por nutriente (`nutrient`, `daily_target`).

**`v_daily_nutrient`** (view): para cada data e nutriente, `total` (soma só das refeições que o informaram), `meals_with_value` e `meals_in_day` (todas as refeições do dia, inclusive as que não informaram o nutriente). Base da nota "Informadas em X de Y refeições". A média de período considera só os dias com linha: `SELECT nutrient, AVG(total), COUNT(*) AS days_with_value FROM v_daily_nutrient WHERE date BETWEEN ? AND ? GROUP BY nutrient`.

**`v_daily_water`** (view): `total_ml` e `entries` por data.

### Outros

**`template`**: snapshot de um ou mais hábitos (configuração e subtarefas) em JSON no campo `payload`. `builtin` marca os que vêm com o app. "Usar" cria hábitos a partir do payload.

**`setting`**: chave e valor em texto. Padrões abaixo.

**`schema_version`**: versão do esquema. Ver "Migrations".

## Invariantes

Valem para todo o código. Qualquer violação é bug.

1. **Nutriente ausente é ausência de linha.** Nunca gravar 0 para "vazio", em `meal_nutrient` ou `saved_meal_nutrient`. Zero digitado pelo usuário é valor válido e deve ser gravado. Limpar um campo de nutriente numa refeição existente apaga a linha, nunca grava 0.
2. **Total e média só sobre o informado.** O total do dia de um nutriente soma só as refeições que o informaram. A média de período só considera dias com linha e informa em quantos dias.
3. **Energia sempre em kcal.** `kcal` é o valor armazenado. kJ existe só na exibição (1 kcal = 4,184 kJ) e entrada em kJ é convertida para kcal na borda.
4. **Água sempre em ml inteiros.** oz existe só na exibição (1 oz = 29,5735 ml) e entrada em oz é convertida e arredondada para ml inteiro na borda.
5. **Cascade na exclusão.** Excluir um hábito apaga, pelas chaves estrangeiras, suas subtarefas, os registros de subtarefa, as dependências (nos dois sentidos), os lembretes e o `habit_log`. Excluir uma refeição apaga seus nutrientes. Excluir uma refeição salva apaga seus nutrientes e zera `meal.saved_meal_id` das refeições já registradas, que permanecem. Depende de `foreign_keys = ON` em toda conexão.
6. **Nada é gravado para dia sem interação.** Nenhuma linha de `habit_log` com zeros ou padrões para dias futuros ou sem registro.
7. **Datas são o dia local em texto.** Nunca UTC e nunca reconvertidas por fuso.
8. **Ciclos de dependência não entram no banco.** O domínio valida antes de salvar.
9. **Nutriente em uso não é apagado.** `meal_nutrient`, `saved_meal_nutrient` e `nutrition_goal` referenciam `nutrient_def` sem cascade.
10. **Agregados são derivados.** Podem ser apagados e reconstruídos a partir dos registros ([performance](../arquitetura/performance.md)).

## Migrations

1. O [schema.sql](../ritmo-design-handoff/sql/schema.sql) do handoff é o ponto de partida: vira a migration `0001`. O arquivo do handoff não é editado nem mantido em paralelo. O esquema vigente é o resultado de aplicar todas as migrations em ordem.
2. Toda mudança de esquema (tabela, coluna, índice, view, constraint) e toda mudança de dados padrão é uma nova migration versionada e numerada em sequência.
3. Nunca editar uma migration já aplicada. Corrigir erro é escrever outra migration. Considere "aplicada" toda migration que já está na branch principal ou que já rodou em qualquer banco que não seja descartável de desenvolvimento. A `0001` só pode ser ajustada antes do primeiro commit que a contém.
4. Cada migration roda em uma transação. Se falhar, desfaz tudo, o app não abre com esquema pela metade e os dados ficam intactos.
5. O `ALTER TABLE` do SQLite é limitado. Mudanças que ele não cobre seguem o procedimento do próprio SQLite (criar tabela nova, copiar, remover a antiga, renomear), conferindo `PRAGMA foreign_key_check` e preservando índices, views e cascades.
6. Pragmas de conexão (`foreign_keys`, `journal_mode`) são configuração de abertura de conexão, não parte de migration.
7. Ao abrir o banco, aplicar as migrations pendentes antes de qualquer consulta.
8. Banco com versão maior que a do app (por exemplo, backup importado de versão mais nova) deve ser recusado sem alteração. Banco com versão menor é migrado depois de importado.
9. Dados padrão (configurações, `nutrient_def`, templates embutidos) entram pela `0001` e por migrations seguintes com `INSERT OR IGNORE`, sem sobrescrever escolha do usuário. O código usa o mesmo padrão como valor quando uma chave de `setting` não existir.
10. Migration que mude a regra de um agregado reconstrói esse agregado.
11. A versão fica em `schema_version` (como no schema.sql) ou em `PRAGMA user_version`. A escolha acompanha o runner de migrations, ainda pendente em [stack](../arquitetura/stack.md). Usar uma só fonte.
12. Testes: aplicar todas as migrations em banco vazio e verificar o esquema; migrar a partir de cada versão anterior com os dados do [seed](seed.md).

Local proposto dos arquivos: `crates/ritmo-storage/migrations/` ([estrutura](../arquitetura/estrutura-do-projeto.md)).

## Backup e WAL

O modo WAL mantém escritas recentes no arquivo `-wal`. Copiar só o arquivo principal do banco, com ele em uso, pode produzir uma cópia sem dados recentes. O arquivo exportado ([backup](../dominio/backup.md)) deve conter todos os dados confirmados e abrir sozinho, sem arquivo auxiliar. Garantir isso com checkpoint antes da cópia ou com a API de backup do SQLite (ou `VACUUM INTO`); a escolha acompanha o crate de SQLite, pendente.

Importar substitui o banco: fechar todas as conexões, validar o arquivo (é SQLite do Ritmo, versão aceita), substituir, migrar se for mais antigo e reconstruir os agregados.

## Configurações padrão (`setting`)

Inseridas pela migration `0001`. Todos os valores são texto.

| Chave | Padrão | Valores | Efeito |
|---|---|---|---|
| `theme` | `system` | `light`, `dark`, `system` | Define `Theme.dark` |
| `unit.water` | `ml` | `ml`, `oz` | Só exibição |
| `unit.energy` | `kcal` | `kcal`, `kJ` | Só exibição |
| `unit.weight` | `kg` | `kg`, `lb` | Exibição. Ver pendência sobre peso |
| `time.format` | `24h` | `24h` (o outro valor, provavelmente `12h`, não está no schema.sql) | Formato de hora |
| `week.first_day` | `0` | `0` = domingo; os demais seguem a ordem dom a sáb | Primeiro dia da semana |
| `home.screen` | `dashboard` | `dashboard` (demais valores a confirmar; presumivelmente as outras abas) | Tela inicial |
| `notify.reminders` | `1` | `0`, `1` | Liga e desliga os lembretes por hábito |
| `notify.daily_summary` | `21:00` | `HH:MM` | Horário do resumo do dia |
| `notify.streak_risk` | `20:00` | `HH:MM` | Horário do aviso de sequência em risco |
| `notify.dnd` | `22:00-07:00` | `HH:MM-HH:MM`, janela que pode cruzar a meia-noite | Não perturbe |
| `feedback.haptics` | `1` | `0`, `1` | Vibração ao concluir |
| `feedback.sounds` | `0` | `0`, `1` | Sons |
| `confirm.uncheck` | `0` | `0`, `1` | Pedir confirmação ao desmarcar um hábito |

Não há padrão para `nutrition_goal`, nem hábitos ou templates padrão no schema.sql (ver pendências). Metas de exemplo existem só no [seed](seed.md).

## Pendências do esquema

O handoff não resolve os pontos abaixo. Decidir e registrar aqui, em migration quando for esquema.

| # | Lacuna | Por que importa | Decisão necessária |
|---|---|---|---|
| 1 | `habit` guarda só o status atual e `status_changed_at`. Não há histórico de intervalos pausados e arquivados | §6.1 exige que o período pausado não conte como não cumprido e §6.8 que o arquivado continue nas análises passadas, mas a regra de programação exige `status = active`. Retomar um hábito faria os dias pausados parecerem não cumpridos | Tabela de intervalos de status ou outra forma de saber se o hábito estava ativo em cada dia |
| 2 | O histórico é recalculado com a configuração atual do hábito (programação, metas, subtarefas) | Editar meta ou apagar uma subtarefa reescreve estados e frações de dias passados | Aceitar, ou versionar a configuração por data |
| 3 | Não há tabela de agregados diários | Ver [performance](../arquitetura/performance.md) | Desenho e migration dos agregados |
| 4 | A meta calórica existe em `habit.goal_ideal` (hábito de alimentação) e em `nutrition_goal` (kcal). A meta de água só em `habit.goal_ideal` e não existe sem o hábito | Duas fontes para a mesma meta; "Registro rápido · Água" não exige hábito de hidratação | Definir a fonte única de cada meta |
| 5 | `water_entry` e `meal` não têm `habit_id` | Excluir o hábito de hidratação ou alimentação não apaga esses registros. O diálogo de exclusão promete informar quantos registros serão apagados | Definir o que acontece com água e refeições ao excluir o hábito |
| 6 | Unidade de armazenamento de duração: o formulário pede horas para Sono e minutos para Estudos | `value` é `REAL`; 7h05 vira 7,0833 se for em horas | Padronizar em minutos ou manter por hábito |
| 7 | Como o checkbox marcado é gravado: `value = 1` ou `manual_done = 1` | O §6.2 trata o checkbox como progresso 0 ou 1, e `manual_done` como override | Ver [estado-do-habito](../dominio/estado-do-habito.md) |
| 8 | `goal_min` nulo: o schema permite, mas o handoff não diz o que significa para contador, duração e quantidade | Define se o hábito sem mínima exige a ideal para manter a sequência | Ver [estado-do-habito](../dominio/estado-do-habito.md) |
| 9 | `reminder` guarda só `time` | "Lembretes a cada 2h" (Hidratação) não cabe em uma linha | Linhas por horário ou coluna de intervalo |
| 10 | `setting` não tem forma de "desligado" para resumo do dia, sequência em risco e não perturbe, nem chaves para último backup, "Dia completo" já mostrado hoje e primeiro uso | As Configurações mostram "último backup"; o "Dia completo" aparece uma vez por dia | Novas chaves ou colunas, por migration |
| 11 | Duração da sessão de treino e marcadores de séries não têm coluna | A tela Treino mostra duração das sessões anteriores e séries por exercício | Definir onde guardar, ou cortar do escopo |
| 12 | `unit.weight` existe, mas peso só aparece em texto livre (`subtask.detail`) | A configuração não teria efeito | Decidir se há dado estruturado de peso |
| 13 | `saved_meal_nutrient.amount` não tem `CHECK (amount >= 0)`, ao contrário de `meal_nutrient` | Inconsistência de validação | Adicionar na migration `0001` (antes do primeiro commit) ou em migration seguinte |
| 14 | Formato do `payload` de template indefinido, e o schema.sql não traz templates embutidos | Necessário para "Usar template" e para o estado vazio | Definir o JSON e os templates ([seed](seed.md) lista os das telas) |
| 15 | Sem padrão para `nutrition_goal` | Sem meta, o anel de kcal não tem total | Definir comportamento sem meta ou metas iniciais |
