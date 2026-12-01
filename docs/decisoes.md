# Decisões

Decisões que fecham lacunas e contradições do handoff. Aprovadas pelo usuário em 2026-11-30. Elas têm precedência sobre o `DESIGN.md` nos pontos que tocam (são "pedido explícito do usuário" na ordem de precedência do [`CLAUDE.md`](../CLAUDE.md)).

Para mudar uma decisão: pergunte ao usuário, edite aqui e nos docs afetados no mesmo commit.

## Domínio e dados

### D1. Histórico de status por período
Nova tabela `habit_status_period(habit_id, status, from_date, to_date NULL)`, com no máximo um período aberto (`to_date` nulo) por hábito. Um hábito está programado no dia `d` só se o período que cobre `d` for `active` (além das regras de recorrência). Pausar, arquivar, retomar e restaurar fecham o período atual em `hoje − 1` e abrem outro a partir de hoje. `habit.status` continua como cache do período aberto.

Efeito: dias pausados não viram "não cumprido" ao retomar; hábito arquivado continua nas análises de períodos passados.

### D2. Estado de dia passado segue a meta mínima
Substitui as regras 5 e 6 do §6.2:

| Dia | Progresso | Estado |
|---|---|---|
| passado | ≥ ideal | concluído |
| passado | ≥ mínima e < ideal | parcial (mínima atingida) |
| passado | < mínima (inclui 0) | não cumprido |
| hoje | ≥ ideal | concluído |
| hoje | > 0 e < ideal | parcial |
| hoje ou futuro | 0 | pendente |

Override manual (`manual_done`) e pulado continuam antes dessas regras. O critério do hábito passa a ser o mesmo da sequência.

### D3. Meta mínima ausente
`goal_min` nulo significa `goal_min = goal_ideal`. Seed: hidratação mínima 2.400 ml (ideal 3.000); alimentação mínima 80% da meta de kcal (1.920 de 2.400).

### D4. Um hábito por tipo para água e alimentação
No máximo um hábito com `kind = 'water'` e um com `kind = 'food'` (índice único parcial, contando hábitos não excluídos). `water_entry` e `meal` ganham `habit_id NOT NULL REFERENCES habit(id) ON DELETE CASCADE`. Excluir o hábito apaga os registros, como o §6.8 manda. "Registro rápido › Água/Refeição" sem o hábito cadastrado abre a criação dele pré-preenchida (água: 3.000 ml).

### D5. Meta de kcal tem fonte única
`nutrition_goal` guarda kcal e macros. O hábito de alimentação lê a meta de lá; `habit.goal_ideal` e `habit.goal_min` ficam nulos para `kind = 'food'` e a mínima vem de D3 (80% de `nutrition_goal` kcal).

### D6. Checkbox e override manual
- Checkbox marcado = linha em `habit_log` com `value = 1`. Desmarcar apaga a linha.
- `manual_done` é tri-estado: `NULL` (sem override), `1` (concluído manualmente), `0` (desmarcado manualmente). "Desfazer conclusão manual" volta para `NULL`.

### D7. Campos que faltavam
- **Recorde**: não é armazenado; calculado a partir dos agregados diários ([`arquitetura/performance.md`](arquitetura/performance.md)).
- **Último backup, "Dia completo" exibido em, avisos globais ligados/desligados**: chaves em `setting` (`backup.last_at`, `ui.day_complete_shown_on`, `notify.daily_summary.enabled`, `notify.streak_risk.enabled`, `notify.dnd.enabled`).
- **Lembrete por intervalo**: `reminder.interval_minutes` (nulo = horário único) com janela `window_start`/`window_end`. Seed de hidratação: a cada 120 min, 09:00–21:00.
- **Duração da sessão de treino**: derivada (último `done_at` − primeiro `done_at` das subtarefas do dia). Sem coluna.

### D8. Hoje sem progresso e dia sem hábitos
- Hoje sem progresso: **pendente** (o §3 vale sobre o §6.3).
- Dia sem nenhum hábito programado: estado **neutro** (visual de não programado, tracejado), % do dia "—", fora da sequência e de todos os denominadores (taxa, dias perfeitos, heatmap).

### D14. Duplicar é cópia direta (PROVISÓRIO)
**[PROVISÓRIO](pendencias.md#duplicar-copia-direta), tomada na integração final sem confirmação do usuário.** `Duplicar`, no sheet Ações do hábito e no Detalhe, faz a cópia direta do §6.8 do DESIGN.md (configuração + subtarefas, nome `<nome> (cópia)`, sem registros) pelo mesmo caso de uso (`habits::duplicate_habit`). Não abre o Formulário. Depois da cópia, o sheet fecha e o Detalhe fica no original, já atualizado; nenhum dos dois mostra snackbar.

Motivo: os `.dc.html` (HabitDetail, HabitMenu) abrem o Formulário, mas o DESIGN.md vem antes deles na precedência do [`CLAUDE.md`](../CLAUDE.md), e os dois pontos de entrada faziam coisas diferentes. Revisão: [pendencias.md](pendencias.md#duplicar-copia-direta).

## Stack

### D9. Ferramentas e versões
| Item | Decisão |
|---|---|
| Slint | `=1.19.1`, feature `backend-android-activity-06`; crate `cdylib` com `android_main` |
| Rust | toolchain ≥ 1.95, edition 2024 (exigência do Slint 1.19) |
| SQLite | `rusqlite` com feature `bundled` |
| Migrations | `rusqlite_migration` (2.x), versão em `PRAGMA user_version`. A tabela `schema_version` do `schema.sql` é removida |
| Build do APK | `cargo-ndk` para a biblioteca + projeto Gradle para empacotar, porque precisamos de código Kotlin (receiver de alarme/boot). Activity = `NativeActivity` ou subclasse |
| minSdk | 26 (Android 8). Ícone adaptativo nativo; sem PNGs legados |
| Alarmes e notificações | módulo Kotlin no projeto Gradle (`AlarmManager`, `BroadcastReceiver`, `BOOT_COMPLETED`), chamado do Rust via crate `jni` |

Fonte: documentação do Slint 1.19.1 para Android e crates.io, consultados em 2026-11-30.

### D10. Esqueleto Slint e recursos visuais
- Antes de qualquer tela, *spike*: compilar `components.slint` em Slint 1.19.1 e corrigir o que quebrar (passo 2.0 do [fluxo](convencoes/fluxo-de-trabalho.md)).
- Tracejado (não programado, dias futuros do heatmap): `Path` com `stroke-dash-array`. Se a propriedade não existir na 1.19.1 (a doc pode ser da versão seguinte), usar SVG de anel tracejado com `colorize`.
- Tracking: `letter-spacing` do `Text`.
- Números tabulares: o Slint não expõe `font-features`; usar caixas de largura fixa para números que mudam (contadores, horários em lista).

## Design system

### D11. Ícone de cadeado
`assets/icons/lock.svg`, no padrão dos demais (24×24, traço 2, `#000`, pontas arredondadas).

### D12. Valores fora dos tokens
- `#2A2F2C` vira o token `segmented-active` (light: `surface`; dark: `#2A2F2C`).
- Bloco de água: fundo e texto derivados da cor da categoria hidratação com alpha (10% light / 15% dark no fundo, cor cheia no texto). Sem hex próprio.
- Fundo do "Dia completo": token `accent-soft`.
- Alturas: vale o DESIGN.md. Botão 52, input 48. Diferenças nos `.dc.html` são ignoradas.

### D13. Fontes e assets do projeto
- Fontes em `assets/fonts/`: `Inter-Variable.ttf` e `SpaceGrotesk-Variable.ttf` (Google Fonts, OFL, licenças ao lado). Se o Slint não distinguir pesos na fonte variável, trocar por estáticas.
- Assets do app vivem em `assets/` na raiz. Os do handoff são copiados para lá quando forem usados; o handoff continua somente leitura.
