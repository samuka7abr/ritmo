# Banco de dados

Descreve o esquema SQLite do Ritmo (papel de cada tabela), as invariantes que o código deve respeitar, as regras de migration e as configurações padrão.

Fonte: [sql/schema.sql](../ritmo-design-handoff/sql/schema.sql) e [DESIGN.md §6, §8](../ritmo-design-handoff/DESIGN.md). O schema.sql carrega sem erro no SQLite e é a **base** da migration `0001`, que aplica sobre ele as mudanças de "Mudanças da migration 0001 sobre o schema.sql" (decisões D1, D4, D5, D7 e D9, ver [decisoes](../decisoes.md)). O arquivo do handoff é somente leitura: não é editado.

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

- `PRAGMA foreign_keys = ON` vale por conexão e não fica gravado no arquivo. Deve ser executado em **toda** conexão aberta, sem exceção: a da aplicação, a de importação e backup, as dos testes (inclusive em memória). Executar logo depois de abrir, antes das migrations: o SQLite ignora a troca desse pragma dentro de uma transação. Sem isso o cascade e as chaves estrangeiras não funcionam.
- `PRAGMA journal_mode = WAL` fica gravado no arquivo. Ver "Backup e WAL" abaixo.
- `PRAGMA user_version` guarda a versão do esquema, gerida pelo `rusqlite_migration` (decisão D9, ver [decisoes](../decisoes.md)). Ver "Migrations".

Implementação: `ritmo_storage::db` (`open`, `open_in_memory`, `migrate`, `enable_foreign_keys`). A ordem de abertura é `foreign_keys = ON`, conferência da versão, `journal_mode = WAL` (só em arquivo; em memória não existe) e migrations. A conferência vem antes do WAL porque trocar o modo de journal altera o arquivo, e um banco recusado não pode ser alterado.

Os timestamps têm `DEFAULT` com `strftime(..., 'localtime')`. O código deve sempre informar o valor a partir do relógio injetado ([estrutura](../arquitetura/estrutura-do-projeto.md)); o `DEFAULT` é só rede de segurança.

Portas de dados: `ritmo_storage::SqliteStore` implementa `HabitRepo`, `LogRepo`, `WaterRepo`, `NutritionRepo`, `SettingsRepo` e `TemplateRepo` de `ritmo-app` (um arquivo por área em `src/repo/`). Cada método que escreve é uma transação; os timestamps saem do `now` recebido. Erro de índice único ou de chave primária vira `AppError::Conflict`; qualquer outro erro do SQLite vira `AppError::Storage`. Os testes de contrato (`tests/repos.rs`) rodam os mesmos cenários contra o `SqliteStore` e o `MemoryStore`. Diferenças conhecidas em relação ao `MemoryStore`: o SQLite já nasce com as configurações padrão de "Configurações padrão"; e, como as chaves são `INTEGER PRIMARY KEY` sem `AUTOINCREMENT`, o SQLite reaproveita o id mais alto depois de apagá-lo (por exemplo, o id de um toque de água desfeito), o que o `MemoryStore` nunca faz. Mudar isso exige uma migration nova.

## Mudanças da migration 0001 sobre o schema.sql

O [schema.sql](../ritmo-design-handoff/sql/schema.sql) do handoff é a base. A migration `0001` é uma cópia dele com as mudanças abaixo, sem os `PRAGMA` do cabeçalho (são configuração de conexão; ver regra 6 de "Migrations"). O "Mapa das tabelas" a seguir já descreve o esquema com elas aplicadas. Não editar o arquivo do handoff.

| Decisão | Mudança |
|---|---|
| D9 | Remover a tabela `schema_version` e o `INSERT` dela. A versão fica em `PRAGMA user_version`, gerida pelo `rusqlite_migration` |
| D1 | Criar `habit_status_period` e o índice único parcial do período aberto |
| D4 | Índice único parcial por `kind` para `water` e para `food`. `habit_id INTEGER NOT NULL REFERENCES habit(id) ON DELETE CASCADE` em `water_entry` e em `meal` |
| D7 | `reminder` ganha `interval_minutes`, `window_start` e `window_end` (anuláveis). Novas chaves em `setting` |
| Pendência 7 | `saved_meal_nutrient.amount` ganha `CHECK (amount >= 0)`, como `meal_nutrient` (a `0001` ainda não foi commitada) |
| D5, D6, D3 | Sem DDL: mudam só o significado dos dados. Meta de kcal só em `nutrition_goal`; `manual_done` tri-estado; `goal_min` nulo significa `goal_ideal` |

Recorde de sequência e duração da sessão de treino não ganham coluna: o primeiro é calculado dos agregados diários ([performance](../arquitetura/performance.md)) e a segunda é derivada de `subtask_log` (decisão D7, ver [decisoes](../decisoes.md)).

Trechos novos (os índices são de integridade, não de desempenho):

```sql
CREATE TABLE habit_status_period (
    id        INTEGER PRIMARY KEY,
    habit_id  INTEGER NOT NULL REFERENCES habit(id) ON DELETE CASCADE,
    status    TEXT    NOT NULL CHECK (status IN ('active','paused','archived')),
    from_date TEXT    NOT NULL,
    to_date   TEXT                      -- NULL = período aberto
);
CREATE UNIQUE INDEX habit_status_period_open ON habit_status_period(habit_id) WHERE to_date IS NULL;

CREATE UNIQUE INDEX habit_one_water ON habit(kind) WHERE kind = 'water';
CREATE UNIQUE INDEX habit_one_food  ON habit(kind) WHERE kind = 'food';
```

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
| `goal_min` | Meta mínima: mantém a sequência. `NULL` significa `goal_min = goal_ideal` (decisão D3, ver [decisoes](../decisoes.md)). Sempre `NULL` em `kind = 'food'`: a mínima é 80% da meta de kcal de `nutrition_goal`, derivada e sem coluna (decisões D3 e D5) |
| `goal_ideal` | Meta ideal: conta como concluído e como dia perfeito. Sempre `NULL` em `kind = 'food'`: a meta vem de `nutrition_goal` (decisão D5) |
| `frequency` | `daily`, `weekly`, `monthly` |
| `weekdays_mask` | Dias da semana, usado em `daily` e `weekly`. Padrão 127 |
| `month_days` | Texto como `'1,15'`, usado em `monthly` |
| `time_of_day` | `HH:MM` ou `NULL` (sem horário; vai para o fim da lista do Dashboard) |
| `start_date` | Obrigatório |
| `end_date` | Opcional |
| `auto_complete` | Subtarefas: concluir ao marcar todas. Padrão 1 |
| `status` | `active`, `paused`, `archived`. Padrão `active`. É cache do período aberto de `habit_status_period`: nunca diverge dele (decisão D1) |
| `status_changed_at` | Quando o status mudou ("Pausado desde 12 nov") |
| `sort_order` | Ordem manual na lista de Hábitos |
| `created_at`, `updated_at` | Mantidos pelo código (sem trigger) |

Restrição: `goal_min <= goal_ideal` quando ambos existem. Índice `habit_status(status, sort_order)`. Índices únicos parciais `habit_one_water` e `habit_one_food`: no máximo um hábito `water` e um `food` (decisão D4). Pausado e arquivado contam; só excluir o hábito libera o tipo.

**`habit_status_period`** (decisão D1, ver [decisoes](../decisoes.md)): histórico de status do hábito.

| Coluna | Significado e regra |
|---|---|
| `habit_id` | Hábito. Apagada em cascade com ele |
| `status` | `active`, `paused` ou `archived` |
| `from_date` | Primeiro dia do período (inclusivo) |
| `to_date` | Último dia do período (inclusivo). `NULL` = período aberto |

- No máximo um período aberto por hábito (índice único parcial `habit_status_period_open`).
- Um hábito está programado no dia `d` só se o período que cobre `d` for `active`, além das regras de recorrência ([programacao](../dominio/programacao.md)).
- Pausar, arquivar, retomar e restaurar fecham o período atual em `hoje − 1` (`to_date`) e abrem outro com `from_date = hoje`, na mesma transação que atualiza `habit.status` e `status_changed_at`.
- Efeito: dias pausados não viram "não cumprido" ao retomar, e o hábito arquivado continua nas análises dos períodos em que esteve ativo.

**`subtask`**: item de um hábito com mecanismo `subtasks` (exercício). `position` define a ordem; `detail` é texto livre (`4 séries × 10 · 60 kg`). Apagada em cascade com o hábito.

**`habit_dependency`**: "`habit_id` só fica disponível depois que `depends_on_id` for concluído no dia". Chave `(habit_id, depends_on_id)`, sem autorreferência (`CHECK`). O banco não impede ciclos; o domínio deve rejeitá-los ao salvar ([subtarefas-e-dependencias](../dominio/subtarefas-e-dependencias.md)).

**`reminder`**: lembrete local de um hábito: `time`, `only_if_pending` (dispara só se o hábito ainda estiver pendente), `enabled`. Ver [lembretes](../dominio/lembretes.md). Lembrete por intervalo (decisão D7, ver [decisoes](../decisoes.md)):

| Coluna | Significado |
|---|---|
| `interval_minutes` | Intervalo entre disparos, em minutos. `NULL` = horário único (`time`) |
| `window_start`, `window_end` | `HH:MM`. Janela em que o lembrete por intervalo dispara |

### Registros

**`habit_log`**: no máximo uma linha por hábito por dia (`(habit_id, date)`), criada só quando houve interação. Sem linha significa nada registrado: pendente se hoje ou futuro, não cumprido se passado e programado. Checkbox marcado é uma linha com `value = 1`; desmarcar apaga a linha (decisão D6, ver [decisoes](../decisoes.md)).

| Coluna | Significado |
|---|---|
| `value` | Valor acumulado no dia (contador, duração, quantidade) |
| `manual_done` | Tri-estado: `NULL` sem override, `1` concluído manualmente, `0` desmarcado manualmente (ignora o automático). "Desfazer conclusão manual" volta para `NULL` (decisão D6) |
| `skipped` | "Pular hoje": fora do cálculo do dia, não conta como não cumprido nem quebra a sequência |
| `note` | Observação |
| `updated_at` | Última alteração |

Para hábitos dos tipos `water` e `food`, o progresso não vem de `value`: vem de `water_entry` e de `meal_nutrient` (kcal). `manual_done`, `skipped` e `note` continuam em `habit_log`. Índice `habit_log_date(date)`.

**`subtask_log`**: subtarefa marcada num dia, chave `(subtask_id, date)`, com `done_at`. O progresso "3/5" é a contagem de linhas do dia sobre o total de subtarefas. Apagada em cascade com a subtarefa.

**`water_entry`**: um toque de água é uma linha (`date`, `time`, `ml`, `created_at`). `ml` é inteiro e maior que zero (`CHECK`). Desfazer é `DELETE` da linha. `habit_id` é `NOT NULL` com `ON DELETE CASCADE` e aponta o hábito `water`: excluir o hábito apaga as entradas (decisão D4). Índice por `date`.

### Alimentação

**`nutrient_def`**: catálogo de nutrientes: `key`, `label`, `unit`, `sort_order`, `builtin`. Vêm de fábrica: `kcal`, `protein`, `carbs`, `fat`, `fiber` (`builtin = 1`) e `sodium`, `sugar` (`builtin = 0`, aparecem como "Outro nutriente").

**`meal`**: uma refeição (`date`, `time`, `name`, `description`). `saved_meal_id` aponta a refeição salva usada como origem (vira `NULL` se a refeição salva for apagada). `habit_id` é `NOT NULL` com `ON DELETE CASCADE` e aponta o hábito `food`: excluir o hábito apaga as refeições e, em cascata, seus nutrientes (decisão D4). Índice por `date`.

**`meal_nutrient`**: nutrientes informados de uma refeição, chave `(meal_id, nutrient)`, `amount >= 0` (`CHECK`). Só existe linha para nutriente informado.

**`saved_meal`** e **`saved_meal_nutrient`**: refeição reutilizável e seus nutrientes. Mesma regra de ausência de linha. Ao usar, nome e nutrientes são copiados para a nova refeição, que continua editável (§6.6).

**`nutrition_goal`**: meta diária por nutriente (`nutrient`, `daily_target`). É a fonte única da meta de kcal e de macros (decisão D5, ver [decisoes](../decisoes.md)): o hábito de alimentação lê a meta daqui.

**`v_daily_nutrient`** (view): para cada data e nutriente, `total` (soma só das refeições que o informaram), `meals_with_value` e `meals_in_day` (todas as refeições do dia, inclusive as que não informaram o nutriente). Base da nota "Informadas em X de Y refeições". A média de período considera só os dias com linha: `SELECT nutrient, AVG(total), COUNT(*) AS days_with_value FROM v_daily_nutrient WHERE date BETWEEN ? AND ? GROUP BY nutrient`.

**`v_daily_water`** (view): `total_ml` e `entries` por data. As duas views continuam por data, sem `habit_id`: há no máximo um hábito `water` e um `food` (decisão D4).

### Agregados diários (migration `0400`)

Cache **derivado** de dias **fechados** (antes de hoje) para Analytics, heatmap, taxa e sequência ([performance](../arquitetura/performance.md)). Nunca guarda o que não possa ser recalculado dos registros, e hoje nunca é gravado (é calculado ao vivo). Quem calcula e grava é o caso de uso `ensure_aggregates` (`ritmo-app`), com o domínio; nenhum SQL reimplementa a regra de estado.

**`day_aggregate`**: uma linha por data (`date` é a chave).

| Coluna | Significado |
|---|---|
| `scheduled` | Hábitos programados no dia, sem os pulados (`P(d)`) |
| `done` | Concluídos (meta ideal ou conclusão manual) |
| `min_reached` | Com meta mínima atingida, inclusive os concluídos |
| `perfect` | `1` se todos concluídos (`P(d)` não vazio) |
| `goals_met` | `1` se todos na meta mínima (conta para a sequência) |
| `neutral` | `1` se `P(d)` vazio (decisão D8) |
| `percent` | `done / scheduled × 100`; `NULL` no dia neutro (nunca 0) |

`CHECK (done <= min_reached AND min_reached <= scheduled)`. Num dia fechado não há pendente, e o parcial sempre atingiu a mínima (D2), então o não cumprido é `scheduled − min_reached`: o resumo do domínio (`DaySummary`) é reconstruído só com estas colunas.

**`habit_day_aggregate`**: uma linha por hábito programado no dia, chave `(habit_id, date)`, `habit_id` com `ON DELETE CASCADE`. Colunas: `state` (`done`, `partial`, `missed` ou `skipped`; pendente e não programado não entram), `min_reached`, `progress` (na unidade das metas; `NULL` quando nenhum registro alimentou o dia) e `goal_min`, `goal_ideal` (as metas efetivas do dia; em alimentação vêm de `nutrition_goal`, D5). Índice `habit_day_aggregate_date(date)`.

**Invalidação por triggers** (só apagam; nunca recalculam). Sem linha significa "ainda não calculado", e o próximo acesso recalcula só o que falta:

| Mudou | Apaga |
|---|---|
| `habit_log`, `subtask_log`, `water_entry`, `meal` (insert, update, delete) | as linhas da data (nas duas datas, se a data mudou) |
| `meal_nutrient` (insert, update, delete) | as linhas da data da refeição |
| `habit` (insert, delete, ou update de `kind`, `tracking`, `goal_min`, `goal_ideal`, `frequency`, `weekdays_mask`, `month_days`, `start_date`, `end_date`, `auto_complete`, `status`), `habit_status_period`, `subtask`, `nutrition_goal` | o cache inteiro |

Nome, ícone, cor, horário, passo, ordem, dependências, lembretes e `setting` não invalidam nada. Importar um backup chama `clear_aggregates`. O `MemoryStore` (testes e prévia) não guarda cache: lê sempre vazio e recalcula.

### Outros

**`template`**: snapshot de um ou mais hábitos (configuração e subtarefas) em JSON no campo `payload`. `builtin` marca os que vêm com o app. "Usar" cria hábitos a partir do payload.

**`setting`**: chave e valor em texto. Padrões abaixo.

A versão do esquema não é tabela: fica em `PRAGMA user_version` (decisão D9). Ver "Migrations".

## Invariantes

Valem para todo o código. Qualquer violação é bug.

1. **Nutriente ausente é ausência de linha.** Nunca gravar 0 para "vazio", em `meal_nutrient` ou `saved_meal_nutrient`. Zero digitado pelo usuário é valor válido e deve ser gravado. Limpar um campo de nutriente numa refeição existente apaga a linha, nunca grava 0.
2. **Total e média só sobre o informado.** O total do dia de um nutriente soma só as refeições que o informaram. A média de período só considera dias com linha e informa em quantos dias.
3. **Energia sempre em kcal.** `kcal` é o valor armazenado. kJ existe só na exibição (1 kcal = 4,184 kJ) e entrada em kJ é convertida para kcal na borda.
4. **Água sempre em ml inteiros.** oz existe só na exibição (1 oz = 29,5735 ml) e entrada em oz é convertida e arredondada para ml inteiro na borda.
5. **Cascade na exclusão.** Excluir um hábito apaga, pelas chaves estrangeiras, suas subtarefas, os registros de subtarefa, as dependências (nos dois sentidos), os lembretes, o `habit_log` e os períodos de `habit_status_period`. Excluir o hábito `water` apaga suas `water_entry`; excluir o hábito `food` apaga suas `meal` e, em cascata, os nutrientes delas (decisão D4, ver [decisoes](../decisoes.md)). Excluir uma refeição apaga seus nutrientes. Excluir uma refeição salva apaga seus nutrientes e zera `meal.saved_meal_id` das refeições já registradas, que permanecem. Depende de `foreign_keys = ON` em toda conexão.
6. **Nada é gravado para dia sem interação.** Nenhuma linha de `habit_log` com zeros ou padrões para dias futuros ou sem registro.
7. **Datas são o dia local em texto.** Nunca UTC e nunca reconvertidas por fuso.
8. **Ciclos de dependência não entram no banco.** O domínio valida antes de salvar.
9. **Nutriente em uso não é apagado.** `meal_nutrient`, `saved_meal_nutrient` e `nutrition_goal` referenciam `nutrient_def` sem cascade.
10. **Agregados são derivados.** Podem ser apagados e reconstruídos a partir dos registros ([performance](../arquitetura/performance.md)). O recorde de sequência não é armazenado: sai dos agregados diários (decisão D7).
11. **Um hábito por tipo para água e alimentação.** No máximo um hábito `water` e um `food` (índices únicos parciais). `water_entry.habit_id` aponta o hábito `water` e `meal.habit_id` o `food`; o SQLite não verifica o `kind` da referência, então a Aplicação garante (decisão D4).
12. **Status e períodos andam juntos.** `habit.status` é igual ao status do período aberto de `habit_status_period` e muda na mesma transação que fecha e abre períodos. Todo hábito tem no máximo um período aberto (decisão D1).
13. **Meta de kcal tem fonte única.** Em `kind = 'food'`, `goal_min` e `goal_ideal` são `NULL`; a meta de kcal vem de `nutrition_goal` e a mínima é 80% dela (decisões D3 e D5).

## Migrations

1. O [schema.sql](../ritmo-design-handoff/sql/schema.sql) do handoff é a base: a migration `0001` é uma cópia dele com as mudanças de "Mudanças da migration 0001 sobre o schema.sql" e sem os `PRAGMA` do cabeçalho. O arquivo do handoff não é editado nem mantido em paralelo. O esquema vigente é o resultado de aplicar todas as migrations em ordem.
2. Toda mudança de esquema (tabela, coluna, índice, view, constraint) e toda mudança de dados padrão é uma nova migration versionada e numerada em sequência.
3. Nunca editar uma migration já aplicada. Corrigir erro é escrever outra migration. Considere "aplicada" toda migration que já está na branch principal ou que já rodou em qualquer banco que não seja descartável de desenvolvimento. A `0001` só pode ser ajustada antes do primeiro commit que a contém.
4. Cada migration roda em uma transação. Se falhar, desfaz tudo, o app não abre com esquema pela metade e os dados ficam intactos.
5. O `ALTER TABLE` do SQLite é limitado. Mudanças que ele não cobre seguem o procedimento do próprio SQLite (criar tabela nova, copiar, remover a antiga, renomear), conferindo `PRAGMA foreign_key_check` e preservando índices, views e cascades.
6. Pragmas de conexão (`foreign_keys`, `journal_mode`) são configuração de abertura de conexão, não parte de migration.
7. Ao abrir o banco, aplicar as migrations pendentes antes de qualquer consulta.
8. Banco com versão maior que a do app (por exemplo, backup importado de versão mais nova) deve ser recusado sem alteração: comparar o `PRAGMA user_version` do arquivo com o número de migrations do app antes de migrar. Banco com versão menor é migrado depois de importado.
9. Dados padrão (configurações, `nutrient_def`, templates embutidos) entram pela `0001` e por migrations seguintes com `INSERT OR IGNORE`, sem sobrescrever escolha do usuário. O código usa o mesmo padrão como valor quando uma chave de `setting` não existir.
10. Migration que mude a regra de um agregado reconstrói esse agregado.
11. O runner é o `rusqlite_migration` 2.x e a versão fica em `PRAGMA user_version` (decisão D9, ver [decisoes](../decisoes.md)). A tabela `schema_version` do schema.sql não existe no esquema do app. Não criar outra fonte de versão.
12. Testes: aplicar todas as migrations em banco vazio e verificar o esquema; migrar a partir de cada versão anterior com os dados do [seed](seed.md).

Arquivos em `crates/ritmo-storage/migrations/` (`0001_initial.sql`, `0400_daily_aggregates.sql`), embutidos no binário com `include_str!` ([estrutura](../arquitetura/estrutura-do-projeto.md)). Versões: `rusqlite` 0.43 (features `bundled` e `backup`) e `rusqlite_migration` 2.9, que exige `rusqlite ^0.43`. A recusa de banco mais novo é o erro tipado `StorageError::SchemaTooNew`.

## Backup e WAL

O modo WAL mantém escritas recentes no arquivo `-wal`. Copiar só o arquivo principal do banco, com ele em uso, pode produzir uma cópia sem dados recentes. O arquivo exportado ([backup](../dominio/backup.md)) deve conter todos os dados confirmados e abrir sozinho, sem arquivo auxiliar. Garantir isso com a API de backup do SQLite (no `rusqlite`, o módulo `backup`, que exige a feature `backup` do crate) ou com checkpoint do WAL antes da cópia (ou `VACUUM INTO`). Copiar o arquivo do banco aberto, sem checkpoint, não é backup válido. Registrar a escolha no primeiro commit que implementar o backup.

**Escolha (implementada em `ritmo_storage::repo::backup`):** exportar com `VACUUM INTO` pela conexão do app (inclui o WAL e produz um arquivo que abre sozinho); importar validando o arquivo, carregando-o num banco em memória (migrado ali) e copiando-o para a conexão viva com o módulo `backup` do `rusqlite`, numa transação só. Detalhes em [../dominio/backup.md](../dominio/backup.md).

Importar substitui o banco: fechar todas as conexões, validar o arquivo (é SQLite do Ritmo, versão aceita), substituir, migrar se for mais antigo e reconstruir os agregados.

## Configurações padrão (`setting`)

Inseridas pela migration `0001`, exceto `backup.last_at` e `ui.day_complete_shown_on`, que só passam a existir quando o app grava pela primeira vez (sem linha = nunca). Todos os valores são texto.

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
| `notify.daily_summary.enabled` | `1` | `0`, `1` | Liga e desliga o resumo do dia |
| `notify.streak_risk.enabled` | `1` | `0`, `1` | Liga e desliga o aviso de sequência em risco |
| `notify.dnd.enabled` | `1` | `0`, `1` | Liga e desliga o não perturbe |
| `feedback.haptics` | `1` | `0`, `1` | Vibração ao concluir |
| `feedback.sounds` | `0` | `0`, `1` | Sons |
| `confirm.uncheck` | `0` | `0`, `1` | Pedir confirmação ao desmarcar um hábito |
| `backup.last_at` | sem linha | timestamp ISO-8601 local | Último backup exportado, exibido em Configurações |
| `ui.day_complete_shown_on` | sem linha | `YYYY-MM-DD` | Dia em que a tela "Dia completo" já foi exibida (aparece uma vez por dia) |

As cinco chaves novas (`notify.*.enabled`, `backup.last_at`, `ui.day_complete_shown_on`) vêm da decisão D7 (ver [decisoes](../decisoes.md)). O padrão `1` dos `.enabled` mantém o comportamento do handoff, em que os três avisos existem sempre.

Não há padrão para `nutrition_goal`, nem hábitos ou templates padrão no schema.sql (ver pendências). Metas de exemplo existem só no [seed](seed.md).

## Pendências do esquema

O handoff e as [decisões](../decisoes.md) não resolvem os pontos abaixo. Decidir e registrar aqui, em migration quando for esquema.

| # | Lacuna | Por que importa | Decisão necessária |
|---|---|---|---|
| 1 | O histórico é recalculado com a configuração atual do hábito (programação, metas, subtarefas). O histórico de status já é versionado (decisão D1), o resto não | Editar meta ou apagar uma subtarefa reescreve estados e frações de dias passados | Aceitar, ou versionar a configuração por data |
| 2 | ~~Não há tabela de agregados diários~~ | Resolvida pela migration `0400` ("Agregados diários"): `day_aggregate` e `habit_day_aggregate`, com invalidação por triggers. O Dashboard e o Calendário ainda calculam por varredura (`today::streaks`, `day_summaries`) e podem passar a ler o cache | Nenhuma para Analytics. **[PROVISÓRIO](../pendencias.md#migration-0400-nome):** nome do arquivo `0400` pedido pelo orquestrador; a versão do esquema é a posição na lista (`db.rs`) |
| 3 | Unidade de armazenamento de duração: o formulário pede horas para Sono e minutos para Estudos | `value` é `REAL`; 7h05 vira 7,0833 se for em horas | Padronizar em minutos ou manter por hábito. **[PROVISÓRIO](../pendencias.md#duracao-unidade-por-habito):** por hábito, como no [seed](seed.md) (Sono em horas, Estudos em minutos) |
| 4 | `setting` não tem chave de primeiro uso (a decisão D7 não cria) | O estado vazio do primeiro uso precisa de critério | Decidir se o estado vazio é derivado de não haver hábitos ou se ganha chave |
| 5 | Marcadores de séries por exercício não têm coluna (a duração da sessão é derivada, decisão D7) | A tela Treino mostra séries por exercício | Definir onde guardar, ou cortar do escopo |
| 6 | `unit.weight` existe, mas peso só aparece em texto livre (`subtask.detail`) | A configuração não teria efeito | Decidir se há dado estruturado de peso |
| 7 | ~~`saved_meal_nutrient.amount` não tem `CHECK (amount >= 0)`~~ | Resolvida: o `CHECK` está na migration `0001` | Nenhuma |
| 8 | Formato do `payload` de template indefinido, e o schema.sql não traz templates embutidos | Necessário para "Usar template" e para o estado vazio | Definir o JSON e os templates ([seed](seed.md) lista os das telas). **[PROVISÓRIO](../pendencias.md#template-payload-formato):** sem templates embutidos na `0001`; a tabela `template` existe vazia e o seed não carrega templates. O `payload` gravado pelo `SqliteStore` é o `TemplateSnapshot` do domínio em JSON compacto: `{"version":1,"habits":[{"name","description","kind","category","icon","color_index","tracking","unit","step_value","goal_min","goal_ideal","frequency","weekdays","month_days":[…],"time_of_day":"HH:MM"|null,"auto_complete","subtasks":[{"name","detail"}]}]}`. Sem lembretes, dependências, datas de vigência, status nem ordem. Escrito e lido por um JSON mínimo em `ritmo_storage::repo::templates` (o domínio não tem serde). Payload ilegível devolve `AppError::Storage` |
| 9 | Sem linha de kcal em `nutrition_goal`: a decisão D5 fixa a fonte da meta, não o caso sem meta. Também não há metas iniciais fora do [seed](seed.md) | Sem meta, o anel de kcal não tem total e a mínima de 80% não tem base | Definir comportamento sem meta ou metas iniciais. **[PROVISÓRIO](../pendencias.md#nutrition-goal-sem-padrao):** a `0001` não cria metas (`nutrition_goal` vazia); só o seed as insere. O comportamento sem meta segue pendente no domínio |
| 10 | `reminder.time` é `NOT NULL` e a decisão D7 não diz o valor de um lembrete por intervalo | Toda linha por intervalo precisa de um `time` | Definir o valor (o [seed](seed.md) usa `window_start`, como sugestão) ou tornar a coluna anulável. **[PROVISÓRIO](../pendencias.md#lembretes-intervalo):** `time = window_start` nos lembretes por intervalo; a coluna continua `NOT NULL` |
| 11 | A decisão D1 não diz qual é o `from_date` do primeiro período de um hábito novo | Define desde quando ele pode estar programado | `start_date` ou data de criação (o [seed](seed.md) usa `start_date`, como sugestão). **[PROVISÓRIO](../pendencias.md#start-date-retroativo):** `from_date` do primeiro período = `start_date` |
