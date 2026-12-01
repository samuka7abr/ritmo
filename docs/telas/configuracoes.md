# Configurações

Tema, notificações locais, unidades, preferências gerais e gerenciamento dos dados locais.

Fonte: [DESIGN.md §5.6, §6.9, §6.10](../ritmo-design-handoff/DESIGN.md) · [screens/Settings.dc.html](../ritmo-design-handoff/screens/Settings.dc.html) · [decisoes.md](../decisoes.md) (D7)

Implementação: `ui/screens/configuracoes.slint`, `crates/ritmo-ui/src/screens/configuracoes.rs`, casos de uso em `crates/ritmo-app/src/usecases/settings.rs` e `backup.rs`. Regras do backup: [backup.md](../dominio/backup.md).

## Referência visual

[Settings.dc.html](../ritmo-design-handoff/screens/Settings.dc.html). Tela empilhada, aberta pelo ⚙ das quatro abas. Sem barra inferior ([navegacao.md](navegacao.md)).

## Estrutura (de cima para baixo)

1. **Cabeçalho.** Seta de voltar (`Voltar`) e título `Configurações` (Space Grotesk 22).
2. **Aparência.** Três cartões lado a lado, com miniatura da tela: `Claro`, `Escuro`, `Sistema`. O selecionado tem borda de 2 px em accent. A miniatura de `Sistema` é dividida ao meio (metade clara, metade escura). As miniaturas usam tokens `preview-*` do `Theme` (a paleta de cada tema, qualquer que seja o tema atual). Forma + cor: o selecionado também ganha um check antes do nome e o nome em negrito.
3. **Notificações locais** (card com linhas e toggles 52×32):
   - `Lembretes de hábitos`, subtítulo `Usa o horário definido em cada hábito`.
   - `Resumo do dia`, subtítulo `Todos os dias às 21:00`.
   - `Sequência em risco`, subtítulo `Avisa às 20:00 se houver pendências`.
   - `Não perturbe`, subtítulo `22:00 – 07:00`.

   Os horários dos subtítulos vêm das configurações salvas. **[PROVISÓRIO](../pendencias.md#config-horarios-avisos):** não são editáveis (não há seletor de horário desenhado).
4. **Unidades de medida** (segmentados curtos à direita de cada linha):
   - `Água`: `ml` | `oz`.
   - `Energia`: `kcal` | `kJ`.
   - `Peso`: `kg` | `lb`.
   - `Formato de hora`: `24h` | `12h`.
5. **Preferências gerais:**
   - `Primeiro dia da semana`, valor `Domingo` e seta.
   - `Tela inicial`, valor `Dashboard` e seta.
   - `Vibração ao concluir` (toggle).
   - `Sons de conclusão` (toggle).
   - `Confirmar ao desmarcar` (toggle), subtítulo `Evita desfazer registros por engano`.
6. **Dados locais.** Card com ícone de banco, `4,2 MB neste dispositivo` e `1.284 registros · último backup em 21 nov`. Dois botões de 44 de altura, `Exportar backup` e `Importar backup`. Abaixo, `Apagar todos os dados` em missed, com borda missed-soft. Uma linha de resultado (ícone + texto curto) aparece abaixo dos botões depois de exportar, importar ou apagar.
7. **Rodapé** centralizado (12 muted): `Ritmo 1.0.0 · 100% offline` e `Seus dados ficam apenas neste aparelho.` **[PROVISÓRIO](../pendencias.md#config-versao-rodape):** a versão é a do design; ligar à versão do app quando houver release.

## Interações

| Toque | Resultado |
|---|---|
| Cartão de tema | grava `theme` e aplica o tema na hora. `Sistema` segue o modo do Android e reage a mudanças ([DESIGN.md §8](../ritmo-design-handoff/DESIGN.md), "Tema"). Ao abrir o app, o tema salvo já vale. |
| Toggle | liga ou desliga e grava na hora. Não há botão Salvar. Ligar `Lembretes de hábitos`, `Resumo do dia` ou `Sequência em risco` pede a permissão de notificações ao Android; se ela não está dada, aparece o aviso `Notificações bloqueadas nas configurações do Android` abaixo do card ([PROVISÓRIO](../pendencias.md#config-permissao-notificacoes)). `Não perturbe` só suprime, então não pede permissão. |
| Segmento de unidade | grava e troca a unidade na hora, em todas as telas. Só afeta a exibição. |
| `Primeiro dia da semana` | abre um seletor simples local (sheet com `Domingo` e `Segunda`), [PROVISÓRIO](../pendencias.md#config-seletores): não desenhado. |
| `Tela inicial` | abre um seletor simples local (sheet com `Dashboard`, `Calendário`, `Hábitos`, `Analytics`), [PROVISÓRIO](../pendencias.md#config-seletores): não desenhado. Grava `dashboard`, `calendar`, `habits` ou `analytics` em `home.screen`. |
| `Exportar backup` | seletor de arquivos do Android, grava a cópia do banco ([backup.md](../dominio/backup.md)). Mostra `Backup exportado.`, `Exportação cancelada.` ou `Não foi possível exportar o backup.` |
| `Importar backup` | diálogo de confirmação, depois seletor de arquivos ([backup.md](../dominio/backup.md)). Mostra `Backup importado.`, `Importação cancelada.` ou o motivo da recusa (arquivo que não é banco, corrompido, que não é do Ritmo, de versão mais nova); nas recusas os dados atuais ficam intactos. |
| `Apagar todos os dados` | confirmação dupla ([backup.md](../dominio/backup.md)), [PROVISÓRIO](../pendencias.md#backup-apagar-dupla). Sem a segunda confirmação nada é apagado. |
| Voltar | volta à tela de onde veio, pela pilha ([navegacao.md](navegacao.md)). Com um diálogo ou seletor aberto, a tecla voltar (Escape no desktop) fecha só ele. |

### Diálogos

Padrão visual do [diálogo de exclusão](estados-especiais.md#diálogo-de-exclusão) (`ConfirmDialog`). **[PROVISÓRIO](../pendencias.md#config-textos):** os textos não estão no handoff.

| Diálogo | Título | Texto | Botões |
|---|---|---|---|
| Importar | `Importar backup?` | `Os dados atuais deste aparelho serão substituídos pelos do arquivo. Não é possível desfazer.` | `Escolher arquivo e importar`, `Cancelar` |
| Apagar, 1º passo | `Apagar todos os dados?` | `Hábitos, registros, refeições, água e templates criados por você serão apagados deste aparelho. Não é possível desfazer.` e a dica `Quer guardar uma cópia? Cancele e use Exportar backup antes.` | `Continuar`, `Cancelar` |
| Apagar, 2º passo | `Tem certeza? Esta é a última confirmação.` | `Todos os dados serão apagados agora. Não é possível desfazer.` | `Apagar tudo`, `Cancelar` |

## Dados exibidos e origem

Tudo vem da tabela `setting` ([../dados/banco.md](../dados/banco.md)), exceto os dados locais.

| Controle | Chave em `setting` | Padrão |
|---|---|---|
| Tema | `theme` (`light`, `dark`, `system`) | `system` |
| Lembretes de hábitos | `notify.reminders` | ligado |
| Resumo do dia | liga/desliga em `notify.daily_summary.enabled`, horário em `notify.daily_summary` | `21:00` |
| Sequência em risco | liga/desliga em `notify.streak_risk.enabled`, horário em `notify.streak_risk` | `20:00` |
| Não perturbe | liga/desliga em `notify.dnd.enabled`, janela em `notify.dnd` | `22:00-07:00` |
| Água, Energia, Peso | `unit.water`, `unit.energy`, `unit.weight` | `ml`, `kcal`, `kg` |
| Formato de hora | `time.format` (`24h`, `12h`) | `24h` |
| Primeiro dia da semana | `week.first_day` (a tela grava `0` domingo ou `1` segunda) | `0` (domingo) |
| Tela inicial | `home.screen` (`dashboard`, `calendar`, `habits`, `analytics`) | `dashboard` |
| Vibração ao concluir | `feedback.haptics` | ligado |
| Sons de conclusão | `feedback.sounds` | desligado |
| Confirmar ao desmarcar | `confirm.uncheck` | desligado |

O `.dc.html` abre com os padrões acima, exceto o tema, que ele mostra conforme a prop `dark`.

Os três avisos globais (resumo do dia, sequência em risco, não perturbe) guardam o liga/desliga em chaves `.enabled` próprias, separadas do horário (decisão D7, ver [../decisoes.md](../decisoes.md)).

Chaves internas de `setting`, sem controle nesta tela: `backup.last_at` (data do último backup, decisão D7) e `ui.day_complete_shown_on` (último dia em que o "Dia completo" foi exibido, ver [navegacao.md](navegacao.md)).

Dados locais ([PROVISÓRIO](../pendencias.md#config-dados-locais), [backup.md](../dominio/backup.md) "Divergências com o schema"):

- **Tamanho:** páginas × tamanho da página do banco, em MB decimais (1 MB = 1.000.000 bytes) com vírgula e uma casa (`4,2 MB`). Abaixo de 0,1 MB mostra `< 0,1 MB`.
- **Registros:** `habit_log` + `subtask_log` + `water_entry` + `meal`. `1 registro`, `0 registros`, `1.284 registros`.
- **Último backup:** `último backup em 21 nov` (data de `backup.last_at`); sem backup, `nenhum backup ainda`.

Regras de cada grupo:

- Lembretes e janelas globais: [lembretes.md](../dominio/lembretes.md). Não perturbe suprime tudo na janela. Sequência em risco só dispara se houver pendentes.
- Unidades: oz e kJ só na exibição (1 oz = 29,5735 ml; 1 kcal = 4,184 kJ). O banco guarda ml e kcal.
- Confirmar ao desmarcar: afeta o check do [Dashboard](dashboard.md) e demais telas que desmarcam hábito.
- Notificações e alarmes locais são do Android (permissão `POST_NOTIFICATIONS` no Android 13+). Ver [../arquitetura/android.md](../arquitetura/android.md). A tela chama `Platform::request_notification_permission` e lê `Platform::notifications_allowed`.

## Estados

- **Toggle desligado.** Trilho `off`, knob à esquerda. Ligado: trilho accent, knob à direita.
- **Carregando.** Não há. Dados locais.
- **Erro e resultado.** Uma linha curta com ícone abaixo dos botões de backup (forma + cor: check em accent, × em missed, `i` em muted para cancelado). Some ao sair e voltar à tela. Textos [PROVISÓRIO](../pendencias.md#config-textos)S: `Backup exportado.`, `Exportação cancelada.`, `Não foi possível exportar o backup.`, `Backup importado.`, `Importação cancelada.`, `Não foi possível importar o backup. Seus dados não foram alterados.` (e as variantes por motivo), `Todos os dados foram apagados.`, `Não foi possível apagar os dados.`, `Não foi possível salvar a configuração.`
- **Permissão de notificações bloqueada.** Linha com ícone `i` e o texto `Notificações bloqueadas nas configurações do Android` abaixo do card de notificações, enquanto algum aviso que gera notificação estiver ligado e o Android não permitir ([PROVISÓRIO](../pendencias.md#config-permissao-notificacoes)).

## Textos exatos

Os rótulos e subtítulos listados na estrutura. Também `Aparência`, `Notificações locais`, `Unidades de medida`, `Preferências gerais`, `Dados locais`, `Exportar backup`, `Importar backup`, `Apagar todos os dados`.

## Divergências / Em aberto

Escolhas provisórias implementadas (valem até o usuário decidir; ao decidir, remova a marca e o item):

- **[PROVISÓRIO](../pendencias.md#config-seletores) — seletores.** `Primeiro dia da semana` oferece `Domingo` e `Segunda`; `Tela inicial` oferece as quatro abas. Seletor simples local (sheet), não desenhado.
- **[PROVISÓRIO](../pendencias.md#config-horarios-avisos) — horários.** Os horários dos avisos aparecem nos subtítulos, não são editáveis.
- **[PROVISÓRIO](../pendencias.md#config-permissao-notificacoes) — permissão.** Aviso curto e só informativo; não há atalho para as configurações do Android.
- **[PROVISÓRIO](../pendencias.md#config-textos) — diálogos e textos de resultado.** Os da tabela acima e da seção Estados.
- **[PROVISÓRIO](../pendencias.md#backup-apagar-escopo) — apagar tudo.** Confirmação dupla; mantém as demais configurações, os templates embutidos e o catálogo de nutrientes ([backup.md](../dominio/backup.md)).
- **[PROVISÓRIO](../pendencias.md#config-dados-locais) — dados locais.** Contagem e formato do tamanho como descritos acima; `nenhum backup ainda` sem backup.
- **[PROVISÓRIO](../pendencias.md#config-permissao-notificacoes) — não perturbe e permissão.** Ligar `Não perturbe` não pede a permissão de notificações (ele só suprime).

Ainda em aberto:

- **Efeito do primeiro dia da semana e da tela inicial.** `week.first_day` define a primeira coluna do Calendário (Mês e Semana, [calendario.md](calendario.md)) e a semana do Analytics; os heatmaps do Dashboard e do Analytics seguem de domingo a sábado (§5.1). `home.screen` define a aba em que o app abre (`settings::HomeScreen`, [navegacao.md](navegacao.md)); valor desconhecido abre o Dashboard. Voltar na raiz dessa aba ainda vai ao Dashboard antes de sair (em aberto em navegacao.md).
- **Peso.** A unidade `kg` / `lb` não tem uso no design: não existe campo de peso no app. A carga dos exercícios é texto livre (`60 kg`). A setting fica na tela (como no `.dc.html`) ou sai?
- **Tema `Sistema` no `.dc.html`.** O cartão não tem destino próprio (link `#`) e os outros dois apontam para a versão Light e Dark da própria tela. Isso é do protótipo, não do app.
