# Backup

Define exportar, importar e apagar todos os dados. Tudo é local: o app nunca usa rede (princípio 5 do §1).

Fonte: [DESIGN.md §6.10](../ritmo-design-handoff/DESIGN.md), com apoio de §5.6 e §8. A decisão D7 ([decisoes.md](../decisoes.md)) define onde fica a data do último backup.

Onde está no código: máquinas de confirmação e regra de `backup.last_at` em `ritmo-domain/src/backup.rs`; porta `BackupRepo` (`ritmo-app/src/ports/backup.rs`, SQLite em `ritmo-storage/src/repo/backup.rs`, memória em `ritmo-app/src/memory/backup.rs`); casos de uso em `ritmo-app/src/usecases/backup.rs`; tela em [configuracoes.md](../telas/configuracoes.md).

## Exportar

- **[PROVISÓRIO](../pendencias.md#backup-formato) — formato:** o resultado é uma cópia do arquivo SQLite (não um dump JSON), gerada com `VACUUM INTO`. Ela lê pela conexão do app, então inclui o que ainda está no WAL, e sai como um arquivo que abre sozinho (sem `-wal`/`-shm`).
- O destino é escolhido pelo usuário no seletor de arquivos do Android. O app não grava num local que o usuário não escolheu. Como o seletor é assíncrono e passa por content URI, o app exporta para um arquivo temporário na pasta de temporários da plataforma (`Platform::scratch_dir`) e o entrega a `Platform::save_backup_file` (`true` = salvo, `false` = o usuário cancelou). O temporário é apagado em todos os caminhos. Nome sugerido ([PROVISÓRIO](../pendencias.md#backup-nome-sugerido)): `ritmo-backup-AAAA-MM-DD.sqlite`.
- O arquivo exportado leva tudo o que está no banco: hábitos, períodos de status, registros, refeições, água, templates e configurações.
- Depois de exportar com sucesso, gravar a data e a hora da exportação (timestamp ISO-8601) na chave `backup.last_at` de `setting` (decisão D7, ver ../decisoes.md). É o que o campo "último backup" de Configurações (§5.6) mostra. A regra é do domínio (`last_backup_after`).
- Se o usuário cancela o seletor ou a gravação falha, nada muda no banco e `backup.last_at` não é atualizado.

## Importar

- Importar **substitui** o banco atual pelo arquivo escolhido. Não faz mesclagem.
- Exige confirmação explícita antes de substituir. O diálogo deve dizer que os dados atuais serão perdidos. A confirmação vem **antes** do seletor de arquivos (`ImportFlow`: `Idle → AwaitingConfirm → Confirmed | Cancelled`); o seletor entrega o arquivo a `Platform::open_backup_file`, que o copia para um temporário.
- **Validação (antes de tocar no banco atual).** O arquivo é recusado, e o banco atual fica intacto, se: não tem o cabeçalho de um arquivo SQLite (`NotADatabase`); `PRAGMA integrity_check` falha (`Corrupt`); não é um banco do Ritmo, isto é, `PRAGMA user_version` é 0 ou falta a tabela `habit` (`NotRitmo`); ou o `user_version` é maior que o do app (`NewerVersion`). Um arquivo mais antigo é aceito e migrado. O arquivo escolhido é aberto só para leitura e nunca é alterado.
- **Troca segura.** O arquivo validado é carregado num banco em memória e migrado ali (também confere `PRAGMA foreign_key_check`); só então é copiado para a conexão viva com a API de backup do SQLite, numa transação única. Se qualquer etapa falhar, o banco atual fica como estava. A conexão continua com `foreign_keys` e WAL ligados.
- Depois de importar: o app recarrega todo o estado a partir do novo banco, recalcula qualquer agregado em cache (§8) e reconstrói os alarmes de lembrete ([lembretes.md](lembretes.md)). Os alarmes são reconstruídos (`reminders::refresh`) e o cache de agregados é limpo (`analytics::clear_aggregates`; a cópia pela API de backup não dispara os triggers de invalidação), sendo recalculado no próximo acesso.
- Sem a confirmação, o banco atual não é tocado.

## Apagar todos os dados

- **[PROVISÓRIO](../pendencias.md#backup-apagar-dupla):** pede confirmação **dupla**, em dois diálogos seguidos (`WipeFlow`: `Idle → FirstConfirm → SecondConfirm → Confirmed`). Cancelar em qualquer passo volta ao início sem efeito.
- Sem a confirmação completa, nada é apagado.
- **[PROVISÓRIO](../pendencias.md#backup-apagar-escopo) — o que apaga**, numa transação: hábitos (com subtarefas, períodos de status, dependências, lembretes e registros, pelo cascade), registros de água, refeições e seus nutrientes, refeições salvas, metas de nutrição, templates do usuário, `backup.last_at` e `ui.day_complete_shown_on`. **Mantém:** o esquema e a versão (`PRAGMA user_version`), o catálogo `nutrient_def`, os templates embutidos e as demais configurações de `setting` (tema, unidades, avisos...).
- Depois de apagar, os alarmes de lembrete devem ser cancelados ([lembretes.md](lembretes.md)) (`reminders::cancel_all`). O cache de agregados também é limpo (`analytics::clear_aggregates`).
- É a ação em vermelho de "Dados locais" (§5.6).

## Casos de teste

| # | Cenário | Resultado esperado | Onde |
|---|---|---|---|
| 1 | Exportar e importar o arquivo num banco vazio | Hábitos, registros, refeições, água, templates e configurações idênticos. Dashboard e sequência iguais aos de origem. | `ritmo-storage/tests/backup.rs` (`export_then_import_into_an_empty_database_gives_identical_data`, `dashboard_and_streak_are_the_same_after_import`) |
| 2 | Exportar com transações recentes ainda no WAL | O arquivo exportado as contém. | `export_contains_writes_that_are_still_in_the_wal` |
| 3 | Cancelar o seletor de arquivos na exportação | Banco intacto. `backup.last_at` não muda. | `ritmo-domain` (`last_backup_is_recorded_only_after_a_successful_export` e vizinhos), `usecases/backup.rs` |
| 4 | Importar e recusar na confirmação | Banco atual intacto. | `ritmo-domain` (`ImportFlow`), `ritmo-ui/tests/settings_and_states.rs` |
| 5 | Importar e confirmar | O banco atual é substituído pelo do arquivo. | `ImportFlow`, `import_replaces_the_current_data_instead_of_merging` |
| 6 | Apagar tudo sem completar a confirmação | Nada é apagado. | `ritmo-domain` (`WipeFlow`), `settings_and_states.rs` |
| 7 | Apagar tudo com a confirmação completa | Dados do usuário apagados. Alarmes cancelados. | `wipe_removes_the_user_data_and_keeps_schema_catalog_builtin_templates_and_settings`, `wipe_use_case_cancels_the_alarms` |
| 8 | Fluxos de exportar e importar em modo avião | Funcionam. | Sem rede em qualquer ponto; não há teste automatizado. |
| 9 | Exportar com sucesso | `setting` `backup.last_at` passa a ter a data e a hora da exportação. Configurações mostra esse valor em "último backup". | `export_use_case_records_the_last_backup_only_after_saving` |
| 10 | Exportar e falhar na gravação do arquivo | `backup.last_at` mantém o valor anterior. | `usecases/backup.rs`, `export_use_case_records_the_last_backup_only_after_saving` |

Os casos 1, 2 e 8 são de integração (exigem banco e arquivo reais). Os casos 3 a 7 testam a máquina de confirmação, que deve ficar no domínio. Os casos 9 e 10 testam a regra de quando `backup.last_at` é gravado.

Validação do arquivo importado (`ritmo-storage/tests/backup.rs`): arquivo de texto, vazio, curto, com o cabeçalho certo e lixo depois, SQLite de outro app, SQLite com versão 1 sem `habit`, versão mais nova, arquivo corrompido e arquivo inexistente são recusados com o banco atual intacto; o arquivo escolhido nunca é alterado.

## Divergências com o schema

- **"Tamanho" e "nº de registros".** O §5.6 mostra os dois em Dados locais. O handoff não define quais tabelas entram na contagem de registros. **[PROVISÓRIO](../pendencias.md#config-dados-locais):** tamanho = páginas × tamanho da página; registros = `habit_log` + `subtask_log` + `water_entry` + `meal`.

## Em aberto

Escolhas provisórias implementadas (valem até o usuário decidir; ao decidir, remova a marca e o item):

1. **Formato do export.** O §6.10 diz "cópia do arquivo SQLite (ou dump JSON)". **[PROVISÓRIO](../pendencias.md#backup-formato):** cópia do arquivo SQLite. Um dump JSON também exigiria definir o que ele contém e como importá-lo.
2. **Confirmação de apagar tudo.** O §6.10 diz "confirmação digitada ou dupla". **[PROVISÓRIO](../pendencias.md#backup-apagar-dupla):** dupla. Se for digitada, falta o texto que o usuário digita.
3. **O que "todos os dados" inclui.** **[PROVISÓRIO](../pendencias.md#backup-apagar-escopo):** como descrito em "Apagar todos os dados": as configurações (`setting`) não voltam aos valores iniciais e os templates embutidos ficam; refeições salvas e metas de nutrição são apagadas.
4. **Validação do arquivo importado.** **[PROVISÓRIO](../pendencias.md#backup-validacao-importar):** como descrito em "Importar". `user_version` 0 conta como "não é do Ritmo". O banco atual é preservado quando a importação falha em qualquer etapa.
5. **Textos.** Os diálogos e as mensagens de resultado de [configuracoes.md](../telas/configuracoes.md) não estão no handoff.
