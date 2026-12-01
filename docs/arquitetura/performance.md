# Desempenho

Regras para manter Dashboard, Calendário e Analytics rápidos conforme o histórico cresce: agregados pré-calculados, consultas por intervalo e atualização incremental da UI.

Fonte: [DESIGN.md §8](../ritmo-design-handoff/DESIGN.md) (item Performance) e §9 (critérios de aceite). Esquema em [sql/schema.sql](../ritmo-design-handoff/sql/schema.sql).

## Regra central

Nunca varrer todos os registros (`habit_log`, `subtask_log`, `water_entry`, `meal`, `meal_nutrient`) a cada renderização. Telas que mostram muitos dias leem agregados diários pré-calculados.

O DESIGN.md pede "view ou tabela de cache" para o heatmap anual e Analytics. O handoff só traz views de soma (`v_daily_nutrient`, `v_daily_water`). Elas não bastam: o estado de um hábito num dia ([estado-do-habito](../dominio/estado-do-habito.md)) é regra de domínio em Rust, não SQL, e uma view é recalculada a cada leitura. Portanto, o que depende de estado, sequência ou meta precisa de tabela de agregados, criada por migration ([banco](../dados/banco.md)).

## Agregados diários

Proposta de dois níveis. O desenho exato (colunas, nomes) é decidido ao escrever a migration e registrado em [banco](../dados/banco.md).

| Agregado | Uma linha por | Alimenta |
|---|---|---|
| Resumo do dia | Data | Heatmap (dashboard e anual), faixa de 7 dias, taxa semanal, estado agregado do mês no Calendário, dias perfeitos, sequência e recorde, evolução e melhores dias da semana em Analytics |
| Resumo do hábito no dia | Hábito e data | Mini-barras dos últimos 14 dias, gráfico do Detalhe, matriz hábito × dia da semana, taxa de 30 dias, desempenho individual em Analytics |

Conteúdo mínimo do resumo do dia: data, quantidade de hábitos programados, concluídos, com meta mínima atingida, indicador de dia perfeito, indicador de metas cumpridas, indicador de dia neutro e percentual. Conteúdo mínimo do resumo do hábito: estado, progresso e metas aplicadas no dia.

Consequências:

- Sequência atual: andar para trás pelo resumo do dia até o primeiro dia sem metas cumpridas. Custo proporcional ao tamanho da sequência, não ao histórico.
- Recorde: **calculado, nunca armazenado** (decisão D7, ver [decisoes](../decisoes.md)). É a maior sequência de dias com metas cumpridas no resumo do dia, achada por uma varredura do resumo (uma linha por dia, nunca dos logs). Não há coluna nem atualização ao fechar o dia: escrita em dia passado e reconstrução dos agregados já se refletem nele ([dia-e-sequencia](../dominio/dia-e-sequencia.md)).
- Dia neutro (decisão D8): dia sem nenhum hábito programado. O resumo o marca como neutro, com percentual ausente ("—", nunca 0). Fica fora da sequência e de todos os denominadores: taxa semanal, dias perfeitos e heatmap. Consultas que calculam taxa ou contam dias perfeitos filtram os dias com programados maior que zero.
- Hoje sem progresso entra no resumo como pendente e não quebra a sequência (decisão D8).
- Água e nutrientes do dia podem ser lidos pelas views (`v_daily_water`, `v_daily_nutrient`) quando a consulta for de um dia ou de uma janela curta. Séries longas (barras diárias de Analytics) leem o agregado.

## Manutenção dos agregados

1. Toda escrita que altera o resultado de um dia atualiza o agregado desse dia na mesma transação da escrita. Assim Dashboard, anel, barra e sequência refletem o desfazer de água ou o desmarcar de hábito imediatamente (critério de aceite do §9).
2. Escrever num dia passado (seletor de data de Alimentação, edição pelo Calendário) recalcula esse dia e a sequência a partir dele.
3. Mudar a configuração de um hábito (programação, metas, datas, status, subtarefas) recalcula a faixa de dias afetada, não o histórico inteiro por padrão. Quais dias passados são afetados depende da regra de [ciclo de vida](../dominio/ciclo-de-vida.md). Pausar, arquivar, retomar e restaurar (períodos de `habit_status_period`, decisão D1) começam em `hoje` e não alteram dias passados, então recalculam só de hoje em diante.
4. Deve existir uma operação de reconstrução total dos agregados, usada após importar backup, após migration que mude a regra e como ferramenta de manutenção.
5. Os agregados são derivados: podem ser apagados e reconstruídos a partir dos registros sem perda. Nunca guardam informação que não possa ser recalculada.
6. O cálculo usa o domínio. Nenhum SQL reimplementa a regra de estado ([estrutura](estrutura-do-projeto.md), regra 3).

**Implementação (migration `0400`, tela Analytics).** Os itens 1 a 3 foram cumpridos por **invalidação e recálculo preguiçoso**, não por atualização na escrita: triggers do SQLite, na mesma transação da escrita, apagam as linhas da data do registro (ou o cache inteiro, quando muda programação, metas, subtarefas ou período de status), e o caso de uso `ensure_aggregates` recalcula, com o domínio, só os dias fechados que faltam na próxima leitura. Assim nenhum caso de uso de escrita precisa conhecer o cache, e escrever num dia passado já o invalida. Só dias fechados são gravados; hoje é calculado ao vivo (o item 1 vale para Dashboard, anel e barra). A reconstrução total do item 4 é `clear_aggregates`. As tabelas e os triggers estão em [banco](../dados/banco.md), "Agregados diários". O Dashboard e o Calendário ainda calculam por varredura (`today::day_summaries`, `today::streaks`) e podem passar a ler o cache.

## Consultas

- Datas são texto ISO (`YYYY-MM-DD`), então a ordem alfabética é a ordem cronológica. Consultas por intervalo (`date BETWEEN ? AND ?`) usam os índices existentes: `habit_log_date`, `water_entry_date`, `meal_date`, `subtask_habit`, `habit_status`.
- Índice novo entra por migration, justificado por uma consulta medida.
- Reusar statements preparados e agrupar escritas relacionadas em uma transação.
- Dashboard lê: lista dos hábitos do dia, resumo do dia de hoje, 7 dias e 16 semanas do resumo do dia, água e nutrição de hoje. Nada além disso.

## Thread e interface

- Consultas de histórico longo (Analytics, heatmap anual, reconstrução de agregados) não rodam na thread de UI. O resultado volta à UI por `slint::invoke_from_event_loop`.
- Consultas curtas de um dia podem rodar na thread de UI se medidas e abaixo de um quadro. O modelo de threads é decisão pendente em [stack](stack.md).
- Ao alterar um dado, atualizar só as linhas afetadas dos modelos do Slint (`VecModel`, `set_row_data`), em vez de trocar o modelo inteiro.
- Listas de comprimento ilimitado (histórico por dia, registros, refeições anteriores) usam `ListView`, que só instancia os itens visíveis. Listas curtas e limitadas (hábitos do dia, exercícios) podem usar `ScrollView`.
- Heatmaps têm tamanho fixo (16 semanas no Dashboard; 2 blocos de 26 semanas em Analytics), então são renderizados a partir do resumo do dia sem consulta por célula.
- Animações de 250 ms em barras e anéis ocorrem só quando o valor muda. Respeitar "remover animações" do sistema se o Slint expuser ([DESIGN.md §2.4](../ritmo-design-handoff/DESIGN.md)).

## Abertura do app

- Mostrar o Dashboard a partir dos agregados e de consultas de um dia. Nunca varrer logs na abertura.
- Migrations rodam antes de qualquer consulta. Migration que reconstrói agregados deve ser rápida o bastante para não bloquear a abertura de forma perceptível; se não for, a reconstrução vira etapa com indicador de progresso. A decidir com medição.

## Medição

O handoff não define orçamentos de desempenho. A decidir antes da etapa de Analytics (§9, item 9): tempo de abertura, latência do toque até a UI atualizada, tempo de abertura de Analytics em um ano de histórico.

**Primeira medição (tela Analytics, seed, build de debug, máquina carregada).** `load_analytics` sobre o seed (182 dias de histórico, 15 hábitos), pelo teste `measure_the_screen_with_the_seed` (`cargo test -p ritmo-storage --test aggregates measure -- --nocapture`): o primeiro acesso, que calcula e grava o cache (`Semana`), levou cerca de 42 ms; os acessos seguintes, lendo o cache, de 6 a 44 ms conforme o período (`Mês` 11 ms, `Ano` 21 ms, `Período` 44 ms, tudo com ruído de carga). Debug é bem mais lento que release e o seed é pequeno: serve só para pegar regressão grosseira (o teste falha acima de 5 s).

**Medição em release, 50 hábitos × 3 anos** (2026-12-01, `cargo test --release -p ritmo-storage --test analytics_perf -- --ignored --nocapture`; SQLite em memória, metade checkbox e metade quantidade, cerca de 70% dos dias com registro, máquina de desenvolvimento com outros builds rodando):

| `load_analytics` | Cache vazio | Cache cheio |
|---|---|---|
| Ano | 419,8 ms | 14,6 ms |
| Mês | 2,4 ms | 2,3 ms |
| Semana | 1,2 ms | 1,1 ms |

Com o cache cheio, todo período fica abaixo de um quadro (~16 ms), e o cálculo continua na thread de UI. Com o cache vazio, o Ano passa muito disso, porque calcula e grava um ano e meio de dias. Isso acontece na primeira abertura, depois de importar backup e depois de uma escrita que invalida o cache inteiro (mudar programação, metas ou status). Por isso a composição (`crates/ritmo/src/lib.rs`, `run`) **aquece o cache numa thread própria ao abrir o app**, com outra conexão ao mesmo arquivo (`background::warm_analytics` → `analytics::warm_up`: dias fechados desde 1º de janeiro do ano anterior). A UI não espera: se o Analytics abrir antes de o aquecimento terminar, a própria tela calcula o que faltar, como antes. As duas conexões se entendem pelo WAL e pela espera de 5 s do `rusqlite` em banco ocupado. Uma escrita da UI entre a leitura e a gravação do aquecimento faria ele gravar uma linha velha por cima da invalidação do trigger; por isso `warm_up` lê `PRAGMA data_version` da própria conexão antes e depois (`AggregateRepo::foreign_write_marker`) e, se mudou, apaga o cache todo. Fica em aberto o caso de invalidação total com o app já aberto ([PROVISÓRIO](../pendencias.md#analytics-thread-da-ui)). O aparelho é mais lento que a máquina de desenvolvimento; os números servem de ordem de grandeza.

O seed padrão ([seed](../dados/seed.md)) tem cerca de 15 semanas de histórico e é pequeno demais para validar desempenho. Medir com uma base sintética de vários anos, gerada pelas mesmas regras. O perfil e o tamanho dessa base são pendentes e pertencem a `docs/qualidade/`.
