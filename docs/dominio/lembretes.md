# Lembretes locais

Define quais lembretes existem, quando cada um deve ou não ser exibido e o que a notificação contém. Não define como agendar no Android.

Fonte: [DESIGN.md §6.9](../ritmo-design-handoff/DESIGN.md), com apoio de §5.6, §5.8 e §8. A implementação no Android (`AlarmManager`, permissões, reagendar no boot) fica em [../arquitetura/android.md](../arquitetura/android.md).

## Modelo

- Por hábito: `reminder(id, habit_id, time, only_if_pending, enabled)`.
- Globais, em `setting`: `notify.reminders` (padrão `'1'`), `notify.daily_summary` (padrão `'21:00'`), `notify.streak_risk` (padrão `'20:00'`), `notify.dnd` (padrão `'22:00-07:00'`).

## Lembretes por hábito

- Horário fixo: `reminder.time` (`'HH:MM'`, hora local). Cada linha é um lembrete.
- `only_if_pending = 1`: o lembrete dispara só se, na hora do disparo, o hábito ainda estiver pendente no dia. Com `only_if_pending = 0`, dispara no horário mesmo com o hábito concluído.
- `enabled = 0`: nunca dispara. É o toggle da lista de lembretes do formulário (§5.8).
- `notify.reminders = 0` (Configurações, §5.6): nenhum lembrete de hábito dispara.

## Notificações globais

| Notificação | Configuração | Condição |
|---|---|---|
| Resumo do dia | `notify.daily_summary` (21:00) | no horário configurado |
| Sequência em risco | `notify.streak_risk` (20:00) | só se houver hábitos pendentes hoje |
| Não perturbe | `notify.dnd` (`'22:00-07:00'`) | **suprime tudo** na janela, hábitos e globais |

A janela do não perturbe cruza a meia-noite quando o início é maior que o fim (22:00 a 07:00). Um horário pertence à janela se está entre o início e o fim, passando pela meia-noite quando necessário. Uma janela com início menor que o fim (13:00 a 14:00) não cruza a meia-noite.

## Conteúdo da notificação de hábito

- Título = nome do hábito.
- Ação **"Concluir"** só quando o hábito é checkbox (`tracking = 'checkbox'`). Tocar na ação faz a mesma conclusão do check do app, no dia local atual (ver [estado-do-habito.md](estado-do-habito.md)). Hábitos de outros mecanismos não têm a ação.

## Fronteira com o Android

Os lembretes precisam funcionar com o app fechado (§6.9, §8). A divisão:

- O **domínio** decide o que deve existir e o que deve ser exibido: quais lembretes ficam agendados, e, no momento do disparo, se a notificação aparece (habilitado, estado do hábito no dia, não perturbe, chave geral). Essa decisão deve ser uma função pura, testável sem Android.
- O **Android** agenda, dispara e reagenda no boot ([../arquitetura/android.md](../arquitetura/android.md)). Ele não reimplementa a decisão. No disparo com o app fechado, lê o necessário do banco e chama a mesma função de domínio.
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

Os testes do não perturbe não devem usar exatamente 22:00 nem 07:00 antes da decisão do Em aberto 7.

Notificações globais:

| # | Situação | Resultado |
|---|---|---|
| 12 | Sequência em risco às 20:00, 2 hábitos pendentes hoje | exibe |
| 13 | Sequência em risco às 20:00, nenhum hábito pendente | não exibe |
| 14 | Sequência em risco configurada para 22:30, dnd `22:00-07:00` | suprimida |
| 15 | Resumo do dia às 21:00, dnd `22:00-07:00` | exibe |

Conteúdo:

| # | Hábito | Ação "Concluir" |
|---|---|---|
| 16 | `tracking = 'checkbox'` | presente |
| 17 | `tracking = 'subtasks'`, `'counter'`, `'duration'` ou `'quantity'` | ausente |

## Divergências com o schema

- **"Lembrete a cada 2h".** O §7 descreve a hidratação com "lembrete a cada 2h". `reminder` só tem um horário fixo (`time`) por linha. O schema não tem campo de intervalo. O §5.12 também mostra "próximo lembrete". O handoff não diz se "a cada 2h" vira várias linhas de `reminder` ou precisa de um campo novo.
- **Resumo e sequência em risco sem estado "desligado".** `notify.daily_summary` e `notify.streak_risk` guardam só um horário. Não há valor definido para desligar cada uma. Ver Em aberto 5.

## Em aberto

1. **Dias do lembrete.** O handoff não diz se o lembrete dispara só em dias programados do hábito ou todo dia no horário. Um hábito semanal de segunda com lembrete às 18:30 pode, lido literalmente, notificar todos os dias.
2. **Lembretes de hábito pausado, arquivado ou fora do período.** Não está dito se param.
3. **"Pendente" em `only_if_pending`.** Pode significar o estado pendente (sem progresso) ou "ainda não concluído", o que incluiria parcial. O mesmo vale para "pendentes" da sequência em risco.
4. **Condição da sequência em risco.** Está dito "só se houver pendentes". Não está dito se também exige sequência atual maior que zero.
5. **Como desligar** resumo do dia, sequência em risco e não perturbe. As chaves guardam só horário ou janela.
6. **Suprimir.** O §6.9 diz "suprime tudo na janela". Não diz se a notificação é descartada ou adiada para o fim da janela.
7. **Bordas da janela.** Não está dito se 22:00 e 07:00 pertencem à janela.
8. **Ação "Concluir" em hábito bloqueado** por dependência ([subtarefas-e-dependencias.md](subtarefas-e-dependencias.md)).
9. **Conteúdo do resumo do dia** e texto do corpo das notificações. Só o título do lembrete de hábito está definido.
