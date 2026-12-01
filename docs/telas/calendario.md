# Calendário

Histórico e programação por dia, em três visões (Dia, Semana, Mês), com o resumo do dia selecionado.

Fonte: [DESIGN.md §5.2, §3 "Estados do calendário"](../ritmo-design-handoff/DESIGN.md) · [screens/Calendar.dc.html](../ritmo-design-handoff/screens/Calendar.dc.html) · [decisoes.md](../decisoes.md) (D2, D8)

## Referência visual

[Calendar.dc.html](../ritmo-design-handoff/screens/Calendar.dc.html). A prop `view` (`month`, `week`, `day`) escolhe a visão inicial. A visão padrão é `month`. Aba `Calendário` ativa na barra ([navegacao.md](navegacao.md)).

## Estrutura (de cima para baixo)

1. **Cabeçalho.** Título `Calendário` (Space Grotesk 28) e botão ⚙.
2. **Segmentado `Dia | Semana | Mês`** (trilho surface-2, componente `Segmented` com altura 48, decisão D12; o `.dc.html` tem itens de 40).
3. **Navegação de período.** Botões ‹ e › de 44×44 (`Período anterior`, `Próximo período`) com título e subtítulo no meio:

   | Visão | Título | Subtítulo |
   |---|---|---|
   | Mês | `Novembro 2026` | `22 de 29 dias com metas cumpridas` |
   | Semana | intervalo, ex.: `8 nov – 14 nov` | `N de M hábitos no dia selecionado` |
   | Dia | data por extenso, ex.: `Segunda, 30 de novembro` | `Hoje` ou `Histórico do dia` |

4. **Grade da visão** (some na visão Dia):
   - **Mês.** Cabeçalho `D S T Q Q S S`. Cada célula tem 48 de altura, com círculo de 38 (`DayCell`), mais um ponto de 4 px embaixo que marca hoje. O dia selecionado ganha anel de 2 px na cor do texto. Dias do mês seguinte aparecem com 55% de opacidade.
   - **Semana.** Matriz hábito × dia. No design, coluna de 104 px com ponto da cor da categoria e nome (corta com reticências) e sete colunas de dias; implementado com os dias na largura toda e o nome acima da linha de marcadores, para o alvo de toque ([PROVISÓRIO](../pendencias.md#calendario-semana-alvo), ver Em aberto). O cabeçalho do dia tem letra e número, altura mínima de 44, e o dia selecionado fica em fundo `text` com texto `bg`. Hoje tem o número em accent. Cada célula tem um marcador de 24 px com o estado do hábito naquele dia.
5. **Legenda** dos cinco estados (some na visão Dia): `Concluído`, `Parcial`, `Pendente`, `Não cumprido`, `Não programado`.
6. **Card do dia selecionado** (todas as visões):
   - Linha de cima: rótulo em caixa alta (`Hoje`, `Dia selecionado`, e `Linha do tempo` na visão Dia), título com a data por extenso e selo de estado à direita.
   - Selos: `Metas cumpridas` (accent-soft), `Parcial` (partial), `Não cumprido` (missed), `Programado` (muted, dia futuro).
   - Três tiles: `Hábitos` (`X/Y`), `Calorias` (`1.480 kcal`), `Água` (`1,75 L`). Dia futuro mostra `—` em calorias e água.
   - Lista por horário. Cada linha tem horário (tabular), ícone da categoria em 34, nome, detalhe e status textual na cor do estado (`Concluído`, `Parcial`, `Pendente`, `Não cumprido`).

## Estados visuais

Os cinco estados valem em toda parte ([DESIGN.md §3](../ritmo-design-handoff/DESIGN.md), [../design-system/estados-visuais.md](../design-system/estados-visuais.md)). Estado nunca só por cor.

| Estado | Visual | Quando |
|---|---|---|
| Concluído | círculo accent cheio com check | todos os hábitos programados atingiram a meta ideal (ou conclusão manual) |
| Parcial | borda partial, preenchimento pela metade | hoje: progresso > 0 e abaixo da ideal. Dia passado: meta mínima atingida e abaixo da ideal |
| Pendente | só borda de 2 px text-muted | programado, hoje ou futuro, sem progresso |
| Não cumprido | fundo missed-soft, borda missed e × | dia passado, programado, abaixo da meta mínima (inclui progresso 0) |
| Não programado | borda tracejada `line`, vazio | o hábito não ocorre naquele dia. Também o dia neutro, sem nenhum hábito programado |

Os estados seguem as decisões D2 e D8 ([../decisoes.md](../decisoes.md)): dia passado abaixo da mínima é não cumprido, parcial em dia passado é mínima atingida, hoje sem progresso é pendente e o dia sem hábito programado é neutro, com o visual de não programado (tracejado). Regra completa em [../design-system/estados-visuais.md](../design-system/estados-visuais.md).

Na grade do Mês, cada célula usa o estado agregado do dia. Na matriz da Semana e na lista do card, cada célula usa o estado do hábito no dia.

## Interações

| Toque | Resultado |
|---|---|
| Aba do segmentado | troca a visão. A seleção do dia é mantida. |
| ‹ e › | período anterior ou próximo da visão atual (move o dia selecionado) |
| Célula do mês | seleciona o dia (não navega). Dia de outro mês não responde. |
| Cabeçalho de dia na Semana | seleciona o dia |
| Linha da lista do card | sem ação |
| ⚙ | [Configurações](configuracoes.md) |

Ao abrir a aba, o dia selecionado é hoje e a visão é Mês (padrão do `.dc.html`). "Ver resumo do dia" no Dia completo abre a visão Dia com hoje.

## Onde está cada coisa

| O quê | Onde |
|---|---|
| Semana, grade do mês, `N de M dias`, deslocamento de datas | `crates/ritmo-domain/src/calendar.rs` (puro, com testes) |
| Grade do mês, matriz da semana, card do dia (`month_view`, `week_view`, `day_card`) | `crates/ritmo-app/src/usecases/calendar.rs` |
| Textos, formatação e preenchimento do `CalendarioState` | `crates/ritmo-ui/src/screens/calendario.rs` |
| Visual (só exibe) | `ui/screens/calendario.slint` |

## Dados exibidos e origem

| Item | Origem |
|---|---|
| Hábitos programados no dia | [programacao.md](../dominio/programacao.md) |
| Estado de cada hábito no dia (concluído, parcial, pendente, não cumprido, não programado, pulado) | [estado-do-habito.md](../dominio/estado-do-habito.md) |
| Estado agregado do dia (perfeito vira concluído; todos não cumpridos vira não cumprido; futuro vira pendente; o resto vira parcial) | [dia-e-sequencia.md](../dominio/dia-e-sequencia.md) |
| `X/Y` do tile Hábitos | concluídos sobre programados, pulados fora |
| Calorias do dia | soma de kcal das refeições, só dos nutrientes informados ([alimentacao.md](../dominio/alimentacao.md)) |
| Água do dia | soma de `water_entry.ml` ([hidratacao.md](../dominio/hidratacao.md)) |
| `N de M dias com metas cumpridas` | [dia-e-sequencia.md](../dominio/dia-e-sequencia.md). Dias neutros ficam fora de N e de M (decisão D8). |

Regras que a tela deve respeitar:

- Dia futuro nunca aparece como não cumprido (pendente ou programado).
- Hoje sem progresso é pendente, não parcial (decisão D8).
- Dia sem nenhum hábito programado é neutro: célula com o visual de não programado (tracejado), % do dia `—`, fora da sequência e de todos os denominadores (decisão D8).
- Hábito pausado some do calendário a partir de hoje, e o histórico anterior fica ([ciclo-de-vida.md](../dominio/ciclo-de-vida.md)). Os dias em que ele esteve pausado não viram "não cumprido" ao retomar (decisão D1).
- Hábito arquivado sai do cálculo dali em diante, mas segue nos períodos passados.
- Hábito pulado no dia conta como não programado naquele dia.

## Estados

- **Visão Dia.** Sem grade nem legenda. Só o card do dia selecionado, com o rótulo `Linha do tempo`.
- **Dia futuro.** Selo `Programado`, `—` em calorias e água, status `Pendente` nas linhas.
- **Dia neutro.** Célula tracejada (não programado) e % `—` (decisão D8). Selo `Sem hábitos`, tile `Hábitos` com `—` e lista `Nenhum hábito programado` ([PROVISÓRIO](../pendencias.md#calendario-neutro-e-pulado), ver Em aberto).
- **Hoje.** Rótulo `Hoje`, ponto accent na célula do mês.
- **Vazio.** Sem hábito algum, todos os dias são neutros: a grade fica tracejada e o card mostra o estado de dia neutro. Não há estado desenhado além disso.
- **Carregando e erro.** Não se aplicam. Os dados são locais.

## Textos exatos

`Dia`, `Semana`, `Mês`, `Período anterior`, `Próximo período`, `Hábitos`, `Calorias`, `Água`, `Metas cumpridas`, `Parcial`, `Não cumprido`, `Programado`, `Concluído`, `Pendente`, `Não programado`, `Linha do tempo`, `Dia selecionado`, `Histórico do dia`, `Hoje`, `Legenda`.

## Divergências / Em aberto

Itens abaixo foram decididos pela sessão C da onda 2 sem confirmação do usuário. Cada um está marcado `PROVISÓRIO (sessão C)` no código (`ui/screens/calendario.slint`, `crates/ritmo-ui/src/screens/calendario.rs`, `crates/ritmo-app/src/usecases/calendar.rs`, `crates/ritmo-domain/src/calendar.rs`) e deve ser confirmado. Cada item tem uma entrada em [pendencias.md](../pendencias.md#area-calendario), ligada pela marca.

- **[PROVISÓRIO](../pendencias.md#calendario-parcial-pendente): parcial e pendente no mês (P21).** Vale o DESIGN.md §3 na grade do Mês, na matriz da Semana e na legenda: parcial com borda `partial` e meio preenchimento; pendente com borda `text-muted`. A grade do `.dc.html` (parcial com fundo suave, pendente com borda `line`) é ignorada.
- **[PROVISÓRIO](../pendencias.md#calendario-metas-cumpridas): "Metas cumpridas" e "N de M dias" (P22).** O selo `Metas cumpridas` é o estado agregado concluído (dia perfeito, meta ideal). No subtítulo do mês, N é o número de dias do mês até ontem com metas cumpridas (meta mínima, §6.3) e M é o número de dias do mês até ontem que não são neutros. Hoje entra em N e em M só se já cumpriu; dia futuro e dia neutro ficam fora. Sem nenhum dia fechado com hábito o texto é `Sem dias fechados`, e com M = 1 vai no singular (`1 de 1 dia com metas cumpridas`). A regra é `goals_met_count` em `ritmo-domain/src/calendar.rs`.
- **[PROVISÓRIO](../pendencias.md#calendario-linhas-semana): linhas da Semana (P23).** Uma linha por hábito, sem agrupar treinos. Só entram hábitos programados em algum dia da semana. Ordem: por horário, depois pela ordem manual, sem horário no fim. A lista do card segue a mesma ordem.
- **[PROVISÓRIO](../pendencias.md#calendario-outros-meses): dias de outros meses (P24).** A grade do Mês tem semanas inteiras (4 a 6 linhas), com os dias do mês anterior e do seguinte a 55% de opacidade, com o estado real do dia. Esses dias não são selecionáveis.
- **[PROVISÓRIO](../pendencias.md#calendario-navegacao): navegação ‹ › sem limite (P25).** Os botões movem o dia selecionado um período para trás ou para frente: um dia (Dia), sete dias (Semana) ou um mês (Mês, com o dia limitado ao fim do mês de destino). Assim a seleção sempre cai no período exibido. Não há limite no passado nem no futuro.
- **[PROVISÓRIO](../pendencias.md#calendario-neutro-e-pulado): dia neutro (P26).** Selo `Sem hábitos` (muted), tile `Hábitos` com `—` e lista com `Nenhum hábito programado`. Calorias e Água seguem P31. Um dia só com hábitos pulados também é neutro (selo e tile iguais), mas a lista mostra os pulados.
- **[PROVISÓRIO](../pendencias.md#calendario-neutro-e-pulado): hábito pulado (P27).** Na matriz da Semana tem o visual de não programado (tracejado); na lista, o status textual `Pulado` em `text-muted`. Fica fora do `X/Y` do tile.
- **[PROVISÓRIO](../pendencias.md#calendario-toque-linha): toque na linha da lista (P28).** Sem ação.
- **[PROVISÓRIO](../pendencias.md#primeiro-dia-semana): início da semana (P29).** A setting `week.first_day` (`usecases::settings`, só leitura) define a primeira coluna da grade do Mês, o cabeçalho `D S T Q Q S S` e a semana da visão Semana. Sem a setting, domingo.
- **[PROVISÓRIO](../pendencias.md#calendario-selecao-abertura): seleção entre visões (P30).** A seleção é uma só: trocar de visão mantém o dia, e a Semana abre na semana do dia que estava selecionado.
- **[PROVISÓRIO](../pendencias.md#calendario-calorias-agua): Calorias e Água (P31).** Calorias sem refeição com kcal no dia mostra `—` (ausência, nunca 0). Água sem entradas mostra `—` em dia futuro e `0 L` em hoje e no passado. As unidades seguem as configurações (kcal ou kJ, L ou oz).
- **[PROVISÓRIO](../pendencias.md#calendario-selecao-abertura): ao abrir a aba.** Chegando de outra aba, a tela abre em hoje, na visão Mês. Voltar de Configurações ou fechar um sheet mantém visão e dia. "Ver resumo do dia" e a faixa de 7 dias abrem a visão Dia no dia pedido.
- **[PROVISÓRIO](../pendencias.md#calendario-textos): textos fora do design.** Subtítulo da visão Dia em dia futuro: `Programação do dia`. Subtítulo da Semana em dia neutro: `Sem hábitos no dia selecionado` (e `1 de 1 hábito` no singular). Hoje sem progresso (agregado pendente) usa o selo `Programado`.
- **[PROVISÓRIO](../pendencias.md#calendario-textos): detalhe da linha da lista.** Por mecanismo: subtarefas `3/5 exercícios` (`subtarefas` fora de treino); contador, duração e quantidade `12 / 20 páginas`; água `1,75 / 3 L`; alimentação `1.480 / 2.400 kcal`; checkbox a nota do dia, se houver. Dia futuro mostra só a meta (`20 páginas`, `Meta 3 L`, `Meta 2.400 kcal`).
- **[PROVISÓRIO](../pendencias.md#medidas-sem-token): medidas sem token.** Legenda com o marcador de 26 px (`Theme.status-marker`, como em [estados-visuais.md](../design-system/estados-visuais.md)) em duas linhas, e não os 16 px do `.dc.html`. Ícone da categoria da lista com 34 (40 menos 6, sem token próprio). Caixa do horário (40) fica como constante local em `calendario.slint`. Linha de marcadores da matriz com 44 de altura (46 no design).
- **[PROVISÓRIO](../pendencias.md#calendario-semana-alvo): alvo de toque do cabeçalho de dia da Semana.** No design o nome do hábito ocupa uma coluna de 104 à esquerda, e os sete cabeçalhos de dia ficam com cerca de 32 de largura, abaixo do mínimo de 44 (não há como alargá-los sem invadir o alvo vizinho). Implementado: cabeçalho e marcadores na largura toda do card (cerca de 46 por dia, 44 de altura) e o nome do hábito numa linha própria, com o ponto da categoria, acima dos marcadores dele.
- **[PROVISÓRIO](../pendencias.md#calendario-textos): selo.** Usa o componente `Badge` (texto 11/600, raio 10) em vez do pílula de 12/700 do `.dc.html`.
