# Configurações

Tema, notificações locais, unidades, preferências gerais e gerenciamento dos dados locais.

Fonte: [DESIGN.md §5.6, §6.9, §6.10](../ritmo-design-handoff/DESIGN.md) · [screens/Settings.dc.html](../ritmo-design-handoff/screens/Settings.dc.html) · [decisoes.md](../decisoes.md) (D7)

## Referência visual

[Settings.dc.html](../ritmo-design-handoff/screens/Settings.dc.html). Tela empilhada, aberta pelo ⚙ das quatro abas. Sem barra inferior ([navegacao.md](navegacao.md)).

## Estrutura (de cima para baixo)

1. **Cabeçalho.** Seta de voltar (`Voltar`) e título `Configurações` (Space Grotesk 22).
2. **Aparência.** Três cartões lado a lado, com miniatura da tela: `Claro`, `Escuro`, `Sistema`. O selecionado tem borda de 2 px em accent. A miniatura de `Sistema` é dividida ao meio (metade clara, metade escura).
3. **Notificações locais** (card com linhas e toggles 52×32):
   - `Lembretes de hábitos`, subtítulo `Usa o horário definido em cada hábito`.
   - `Resumo do dia`, subtítulo `Todos os dias às 21:00`.
   - `Sequência em risco`, subtítulo `Avisa às 20:00 se houver pendências`.
   - `Não perturbe`, subtítulo `22:00 – 07:00`.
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
6. **Dados locais.** Card com ícone de banco, `4,2 MB neste dispositivo` e `1.284 registros · último backup em 21 nov`. Dois botões de 44 de altura, `Exportar backup` e `Importar backup`. Abaixo, `Apagar todos os dados` em missed, com borda missed-soft.
7. **Rodapé** centralizado (12 muted): `Ritmo 1.0.0 · 100% offline` e `Seus dados ficam apenas neste aparelho.`

## Interações

| Toque | Resultado |
|---|---|
| Cartão de tema | aplica o tema na hora. `Sistema` segue o modo do Android e reage a mudanças ([DESIGN.md §8](../ritmo-design-handoff/DESIGN.md), "Tema"). |
| Toggle | liga ou desliga e grava na hora. Não há botão Salvar. |
| Segmento de unidade | troca a unidade na hora, em todas as telas. Só afeta a exibição. |
| `Primeiro dia da semana`, `Tela inicial` | abre um seletor (não desenhado) |
| `Exportar backup` | seletor de arquivos do Android, grava a cópia do banco ([backup.md](../dominio/backup.md)) |
| `Importar backup` | seletor de arquivos e confirmação antes de substituir ([backup.md](../dominio/backup.md)) |
| `Apagar todos os dados` | confirmação digitada ou dupla ([backup.md](../dominio/backup.md)) |
| Voltar | volta à aba de origem |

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
| Formato de hora | `time.format` | `24h` |
| Primeiro dia da semana | `week.first_day` | `0` (domingo) |
| Tela inicial | `home.screen` | `dashboard` |
| Vibração ao concluir | `feedback.haptics` | ligado |
| Sons de conclusão | `feedback.sounds` | desligado |
| Confirmar ao desmarcar | `confirm.uncheck` | desligado |

O `.dc.html` abre com os padrões acima, exceto o tema, que ele mostra conforme a prop `dark`.

Os três avisos globais (resumo do dia, sequência em risco, não perturbe) guardam o liga/desliga em chaves `.enabled` próprias, separadas do horário (decisão D7, ver [../decisoes.md](../decisoes.md)).

Chaves internas de `setting`, sem controle nesta tela: `backup.last_at` (data do último backup, decisão D7) e `ui.day_complete_shown_on` (último dia em que o "Dia completo" foi exibido, ver [navegacao.md](navegacao.md)).

Dados locais: tamanho do arquivo do banco, número de registros e data do último backup (`backup.last_at`, [backup.md](../dominio/backup.md)).

Regras de cada grupo:

- Lembretes e janelas globais: [lembretes.md](../dominio/lembretes.md). Não perturbe suprime tudo na janela. Sequência em risco só dispara se houver pendentes.
- Unidades: oz e kJ só na exibição (1 oz = 29,5735 ml; 1 kcal = 4,184 kJ). O banco guarda ml e kcal.
- Confirmar ao desmarcar: afeta o check do [Dashboard](dashboard.md) e demais telas que desmarcam hábito.
- Notificações e alarmes locais são do Android (permissão `POST_NOTIFICATIONS` no Android 13+). Ver [../arquitetura/android.md](../arquitetura/android.md).

## Estados

- **Toggle desligado.** Trilho `off`, knob à esquerda. Ligado: trilho accent, knob à direita.
- **Carregando.** Não há. Dados locais.
- **Erro.** Falha ao exportar ou importar (arquivo inválido, sem espaço, cancelado) não está desenhada. Ver Em aberto.

## Textos exatos

Os rótulos e subtítulos listados na estrutura. Também `Aparência`, `Notificações locais`, `Unidades de medida`, `Preferências gerais`, `Dados locais`, `Exportar backup`, `Importar backup`, `Apagar todos os dados`.

## Divergências / Em aberto

- **Seletores de `Primeiro dia da semana` e `Tela inicial`.** Aparecem como linha com seta, sem tela de opções. Quais opções? A `Tela inicial` aceita só as quatro abas? O schema só tem `dashboard` como exemplo. Efeito do primeiro dia da semana no Calendário e nos heatmaps, que no §5.1 têm linhas de dom a sáb, também não está definido.
- **Horários editáveis.** `21:00`, `20:00` e `22:00 – 07:00` aparecem como texto fixo nos subtítulos. O usuário pode alterá-los? O liga/desliga já tem chave própria (`.enabled`, decisão D7), mas não há seletor de horário desenhado.
- **Permissão de notificações.** O que acontece ao ligar um toggle sem a permissão `POST_NOTIFICATIONS`? Não desenhado.
- **Peso.** A unidade `kg` / `lb` não tem uso no design: não existe campo de peso no app. A carga dos exercícios é texto livre (`60 kg`). A setting fica na tela ou sai?
- **Diálogos de backup.** Os diálogos de importar e de apagar tudo não têm desenho nem texto. O diálogo de exclusão de hábito ([estados-especiais.md](estados-especiais.md)) serve de padrão visual?
- **Contagem de registros e backup nunca feito.** `registros` conta o quê (linhas de todas as tabelas, só `habit_log`)? Sem `backup.last_at` (nunca houve backup), o texto do último backup não está definido.
- **Falhas de exportar e importar.** Sem estados desenhados.
- **Voltar.** O `.dc.html` volta sempre ao Dashboard. Siga a pilha de voltar ([navegacao.md](navegacao.md)).
- **Tema `Sistema` no `.dc.html`.** O cartão não tem destino próprio (link `#`) e os outros dois apontam para a versão Light e Dark da própria tela. Isso é do protótipo, não do app.
