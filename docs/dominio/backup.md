# Backup

Define exportar, importar e apagar todos os dados. Tudo é local: o app nunca usa rede (princípio 5 do §1).

Fonte: [DESIGN.md §6.10](../ritmo-design-handoff/DESIGN.md), com apoio de §5.6 e §8.

## Exportar

- O resultado é uma cópia do arquivo SQLite, ou um dump JSON (ver Em aberto 1).
- O destino é escolhido pelo usuário no seletor de arquivos do Android. O app não grava num local que o usuário não escolheu.
- O arquivo exportado leva tudo o que está no banco: hábitos, registros, refeições, água, templates e configurações.
- O schema usa `PRAGMA journal_mode = WAL`. Copiar só o arquivo principal pode perder transações que ainda estão no arquivo `-wal`. O arquivo exportado deve conter todos os dados já confirmados. Como garantir isso é decisão de `../dados/`.
- Depois de exportar com sucesso, registrar a data para o campo "último backup" de Configurações (§5.6). Ver "Divergências com o schema".
- Se o usuário cancela o seletor ou a gravação falha, nada muda no banco e o "último backup" não é atualizado.

## Importar

- Importar **substitui** o banco atual pelo arquivo escolhido. Não faz mesclagem.
- Exige confirmação explícita antes de substituir. O diálogo deve dizer que os dados atuais serão perdidos.
- Depois de importar: o app recarrega todo o estado a partir do novo banco, recalcula qualquer agregado em cache (§8) e reconstrói os alarmes de lembrete ([lembretes.md](lembretes.md)).
- Sem a confirmação, o banco atual não é tocado.

## Apagar todos os dados

- Pede confirmação digitada ou dupla (ver Em aberto 2).
- Sem a confirmação completa, nada é apagado.
- Depois de apagar, os alarmes de lembrete devem ser cancelados ([lembretes.md](lembretes.md)).
- É a ação em vermelho de "Dados locais" (§5.6).

## Casos de teste

| # | Cenário | Resultado esperado |
|---|---|---|
| 1 | Exportar e importar o arquivo num banco vazio | Hábitos, registros, refeições, água, templates e configurações idênticos. Dashboard e sequência iguais aos de origem. |
| 2 | Exportar com transações recentes ainda no WAL | O arquivo exportado as contém. |
| 3 | Cancelar o seletor de arquivos na exportação | Banco intacto. "Último backup" não muda. |
| 4 | Importar e recusar na confirmação | Banco atual intacto. |
| 5 | Importar e confirmar | O banco atual é substituído pelo do arquivo. |
| 6 | Apagar tudo sem completar a confirmação | Nada é apagado. |
| 7 | Apagar tudo com a confirmação completa | Dados do usuário apagados. Alarmes cancelados. |
| 8 | Fluxos de exportar e importar em modo avião | Funcionam. |

Os casos 1, 2 e 8 são de integração (exigem banco e arquivo reais). Os casos 3 a 7 testam a máquina de confirmação, que deve ficar no domínio.

## Divergências com o schema

- **"Último backup".** O §5.6 mostra "último backup" em Dados locais. Não há chave de `setting` para ele nos valores iniciais de `schema.sql`. A tabela aceita novas chaves. O nome da chave fica para `../dados/`.
- **"Tamanho" e "nº de registros".** O §5.6 mostra os dois em Dados locais. O handoff não define quais tabelas entram na contagem de registros.

## Em aberto

1. **Formato do export.** O §6.10 diz "cópia do arquivo SQLite (ou dump JSON)". O handoff não escolhe um. Um dump JSON também exige definir o que ele contém e como importá-lo.
2. **Confirmação de apagar tudo.** O §6.10 diz "confirmação digitada ou dupla". Falta escolher uma e, se for digitada, qual texto o usuário digita.
3. **O que "todos os dados" inclui.** Não está dito se apagar também restaura as configurações (`setting`) para os valores iniciais e se recria os templates `builtin`. O schema (tabelas, `schema_version`, `nutrient_def` embutidos) deve continuar íntegro para o app funcionar.
4. **Validação do arquivo importado.** O handoff não diz o que fazer com um arquivo que não é um banco do Ritmo, que tem `schema_version` diferente ou que está corrompido. Também não diz se o banco atual é preservado quando a importação falha no meio.
