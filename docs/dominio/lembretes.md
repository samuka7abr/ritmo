# Lembretes locais

Define quais lembretes existem, quando cada um deve ou não ser exibido e o que a notificação contém. Não define como agendar no Android.

Fonte: [DESIGN.md §6.9](../ritmo-design-handoff/DESIGN.md), com apoio de §5.6, §5.8 e §8. A decisão D7 ([decisoes.md](../decisoes.md)) acrescenta o lembrete por intervalo e as chaves que ligam e desligam as notificações globais. A implementação no Android (`AlarmManager`, permissões, reagendar no boot) fica em [../arquitetura/android.md](../arquitetura/android.md).

## Modelo

- Por hábito: `reminder(id, habit_id, time, only_if_pending, enabled, interval_minutes, window_start, window_end)`. `interval_minutes` nulo é lembrete de horário único. Os três últimos campos são da decisão D7 (ver ../decisoes.md).
- Globais, em `setting`: `notify.reminders` (padrão `'1'`), `notify.daily_summary` (padrão `'21:00'`), `notify.streak_risk` (padrão `'20:00'`), `notify.dnd` (padrão `'22:00-07:00'`).
- Liga e desliga de cada global (decisão D7): `notify.daily_summary.enabled`, `notify.streak_risk.enabled` e `notify.dnd.enabled`, no mesmo formato de `notify.reminders` (`'1'` ligado, `'0'` desligado). Os horários e a janela continuam nas chaves acima.

## Lembretes por hábito

- Horário fixo: `reminder.time` (`'HH:MM'`, hora local). Cada linha é um lembrete.
- `only_if_pending = 1`: o lembrete dispara só se, na hora do disparo, o hábito ainda estiver pendente no dia. Com `only_if_pending = 0`, dispara no horário mesmo com o hábito concluído.
- `enabled = 0`: nunca dispara. É o toggle da lista de lembretes do formulário (§5.8).
- `notify.reminders = 0` (Configurações, §5.6): nenhum lembrete de hábito dispara.

### Lembrete por intervalo

Decisão D7 (ver ../decisoes.md). O "lembrete a cada 2h" da hidratação (§7) é um lembrete com `interval_minutes` preenchido:

- Dispara a cada `interval_minutes` minutos dentro da janela `window_start` a `window_end` (`'HH:MM'`, hora local). Fora da janela, não dispara.
- Seed de hidratação: `interval_minutes = 120`, janela 09:00 a 21:00.
- `enabled`, `only_if_pending`, `notify.reminders` e o não perturbe valem para cada disparo, como no lembrete de horário único.

## Notificações globais

| Notificação | Configuração | Condição |
|---|---|---|
| Resumo do dia | `notify.daily_summary` (21:00) | no horário configurado, com `notify.daily_summary.enabled` ligado |
| Sequência em risco | `notify.streak_risk` (20:00) | só se houver hábitos pendentes hoje, com `notify.streak_risk.enabled` ligado |
| Não perturbe | `notify.dnd` (`'22:00-07:00'`) | **suprime tudo** na janela, hábitos e globais, com `notify.dnd.enabled` ligado |

Com o `enabled` de uma global desligado, ela nunca dispara. Com `notify.dnd.enabled` desligado, a janela não suprime nada.

A janela do não perturbe cruza a meia-noite quando o início é maior que o fim (22:00 a 07:00). Um horário pertence à janela se está entre o início e o fim, passando pela meia-noite quando necessário. Uma janela com início menor que o fim (13:00 a 14:00) não cruza a meia-noite.

## Conteúdo da notificação de hábito

- Título = nome do hábito.
- Ação **"Concluir"** só quando o hábito é checkbox (`tracking = 'checkbox'`). Tocar na ação faz a mesma conclusão do check do app, no dia local atual: grava `habit_log.value = 1` (decisão D6, ver [estado-do-habito.md](estado-do-habito.md)). Hábitos de outros mecanismos não têm a ação.

## Fronteira com o Android

Os lembretes precisam funcionar com o app fechado (§6.9, §8). A divisão:

- O **domínio** decide o que deve existir e o que deve ser exibido: quais lembretes ficam agendados, e, no momento do disparo, se a notificação aparece (habilitado, estado do hábito no dia, não perturbe, chave geral). Essa decisão deve ser uma função pura, testável sem Android.
- O **Android** agenda, dispara e reagenda no boot ([../arquitetura/android.md](../arquitetura/android.md)). Ele não reimplementa a decisão. No disparo com o app fechado, o receptor só exibe o que o Rust agendou (que já passou pela função de domínio) e chama o Rust por JNI para o texto, para a ação "Concluir" e para reagendar.
- Toda mudança que altere os lembretes exige reconstruir os alarmes a partir do banco: criar, editar ou excluir hábito ou lembrete, pausar, arquivar, mudar os toggles e horários de Configurações, importar backup e apagar todos os dados ([backup.md](backup.md)). Sem isso, um alarme antigo dispararia para um hábito que já não existe.

## Casos de teste

Função de decisão "exibir a notificação de hábito agora". Entradas: o lembrete, o estado do hábito no dia, as configurações e a hora.

| # | `enabled` | `only_if_pending` | Estado do hábito | `notify.reminders` | Hora | Exibe? |
|---|---|---|---|---|---|---|
| 1 | 1 | 0 | concluído | 1 | 18:00 | sim |
| 2 | 1 | 1 | concluído | 1 | 18:00 | não |
| 3 | 1 | 1 | pendente | 1 | 18:00 | sim |
| 4 | 1 | 1 | parcial | 1 | 18:00 | em aberto (ver Em aberto 3) |
| 5 | 0 | 0 | pendente | 1 | 18:00 | não |
| 6 | 1 | 0 | pendente | 0 | 18:00 | não |
| 7 | 1 | 0 | pendente | 1 | 22:30 (dnd `22:00-07:00`) | não |
| 8 | 1 | 0 | pendente | 1 | 03:00 (dnd `22:00-07:00`) | não |
| 9 | 1 | 0 | pendente | 1 | 07:30 (dnd `22:00-07:00`) | sim |
| 10 | 1 | 0 | pendente | 1 | 13:30 (dnd `13:00-14:00`) | não |
| 11 | 1 | 0 | pendente | 1 | 21:00 (dnd `22:00-07:00`) | sim |

Os testes do não perturbe não devem usar exatamente 22:00 nem 07:00 antes da decisão do Em aberto 6.

Notificações globais:

| # | Situação | Resultado |
|---|---|---|
| 12 | Sequência em risco às 20:00, 2 hábitos pendentes hoje | exibe |
| 13 | Sequência em risco às 20:00, nenhum hábito pendente | não exibe |
| 14 | Sequência em risco configurada para 22:30, dnd `22:00-07:00` | suprimida |
| 15 | Resumo do dia às 21:00, dnd `22:00-07:00` | exibe |
| 16 | Resumo do dia às 21:00, `notify.daily_summary.enabled = 0` | não exibe |
| 17 | Sequência em risco às 20:00, 2 hábitos pendentes, `notify.streak_risk.enabled = 0` | não exibe |
| 18 | Sequência em risco configurada para 22:30, 2 hábitos pendentes, dnd `22:00-07:00` com `notify.dnd.enabled = 0` | exibe |

Lembrete por intervalo (hidratação: 120 min, janela 09:00 a 21:00), com `enabled = 1`, `notify.reminders = 1` e sem não perturbe:

| # | Hora do disparo candidato | Exibe? |
|---|---|---|
| 19 | 08:00 (antes da janela) | não |
| 20 | 15:00 (dentro da janela, no intervalo) | sim |
| 21 | 22:00 (depois da janela) | não |
| 22 | 15:00 com `enabled = 0` | não |
| 23 | 15:00 com `only_if_pending = 1` e meta de água concluída | não |

Conteúdo:

| # | Hábito | Ação "Concluir" |
|---|---|---|
| 24 | `tracking = 'checkbox'` | presente |
| 25 | `tracking = 'subtasks'`, `'counter'`, `'duration'` ou `'quantity'` | ausente |

## Em aberto

Escolhas provisórias implementadas em `reminders.rs` (numeração dos itens abaixo). Valem até o usuário decidir; ao decidir, remova a marca e o item.

- **[PROVISÓRIO](../pendencias.md#lembretes-dias-programados) — itens 1 e 2:** o lembrete só dispara em dia programado e não pulado. Hábito pausado, arquivado, fora do período ou sem recorrência no dia (`HabitDayStatus::NotScheduled`), ou pulado (`Skipped`), não lembra.
- **[PROVISÓRIO](../pendencias.md#lembretes-pendente-parcial) — item 3:** "pendente" em `only_if_pending` e na sequência em risco significa não concluído: pendente ou parcial. O caso 4 da tabela exibe. Com a leitura estrita, a hidratação (`only_if_pending = 1` no seed) pararia de lembrar no primeiro gole.
- **[PROVISÓRIO](../pendencias.md#lembretes-sequencia-risco) — item 4:** a sequência em risco não exige sequência atual maior que zero.
- **[PROVISÓRIO](../pendencias.md#lembretes-nao-perturbe) — item 5:** a notificação suprimida pelo não perturbe é descartada, não adiada.
- **[PROVISÓRIO](../pendencias.md#lembretes-nao-perturbe) — item 6:** a janela do não perturbe inclui o início e exclui o fim (`[22:00, 07:00)`). Com início igual ao fim, nada é suprimido.
- **[PROVISÓRIO](../pendencias.md#lembretes-concluir-bloqueado) — item 7:** a ação "Concluir" não aparece em hábito bloqueado por dependência (`show_complete_action`).
- **[PROVISÓRIO](../pendencias.md#lembretes-intervalo) — item 9:** o primeiro disparo do intervalo é `window_start`, os seguintes somam `interval_minutes`, e `window_end` é inclusivo (09:00 a 21:00 com 120 min dispara às 09, 11, 13, 15, 17, 19 e 21 h). `time` é ignorado numa linha por intervalo. Intervalo zero ou janela invertida não dispara e é rejeitado na validação.
- **[PROVISÓRIO](../pendencias.md#lembretes-titulos) — item 8:** título do resumo do dia = `Resumo do dia`; da sequência em risco = `Sequência em risco`; nenhuma notificação tem corpo (`reminders::DAILY_SUMMARY_TITLE`, `STREAK_RISK_TITLE`).
- Agendamento: `schedule_alarms` devolve os disparos de "agora" até 24 h depois, aplicando as mesmas decisões do disparo. No Android o receptor **não decide de novo**: o Rust reconstrói a lista a cada mudança de estado e o receptor só exibe o que foi agendado ([PROVISÓRIO](../pendencias.md#android-receptor-so-exibe), ver [android.md](../arquitetura/android.md)). As funções `should_display_*` continuam sendo a decisão, aplicada ao agendar. Quem agenda deve reconstruir a lista quando o progresso do dia mudar, porque o `only_if_pending` de hoje é avaliado no agendamento.

1. **Dias do lembrete.** O handoff não diz se o lembrete dispara só em dias programados do hábito ou todo dia no horário. Um hábito semanal de segunda com lembrete às 18:30 pode, lido literalmente, notificar todos os dias.
2. **Lembretes de hábito pausado, arquivado ou fora do período.** Não está dito se param.
3. **"Pendente" em `only_if_pending`.** Pode significar o estado pendente (sem progresso) ou "ainda não concluído", o que incluiria parcial. O mesmo vale para "pendentes" da sequência em risco.
4. **Condição da sequência em risco.** Está dito "só se houver pendentes". Não está dito se também exige sequência atual maior que zero.
5. **Suprimir.** O §6.9 diz "suprime tudo na janela". Não diz se a notificação é descartada ou adiada para o fim da janela.
6. **Bordas da janela.** Não está dito se 22:00 e 07:00 pertencem à janela.
7. **Ação "Concluir" em hábito bloqueado** por dependência ([subtarefas-e-dependencias.md](subtarefas-e-dependencias.md)).
8. **Conteúdo do resumo do dia** e texto do corpo das notificações. Só o título do lembrete de hábito está definido.
9. **Disparos do lembrete por intervalo.** A D7 dá `interval_minutes` e a janela. Não diz se o primeiro disparo é `window_start`, se `window_end` é inclusivo (09:00 a 21:00 com 120 min dispara às 21:00?) nem qual o papel de `time` numa linha com intervalo.
