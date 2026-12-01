# Calendário

Histórico e programação por dia, em três visões (Dia, Semana, Mês), com o resumo do dia selecionado.

Fonte: [DESIGN.md §5.2, §3 "Estados do calendário"](../ritmo-design-handoff/DESIGN.md) · [screens/Calendar.dc.html](../ritmo-design-handoff/screens/Calendar.dc.html) · [decisoes.md](../decisoes.md) (D2, D8)

## Referência visual

[Calendar.dc.html](../ritmo-design-handoff/screens/Calendar.dc.html). A prop `view` (`month`, `week`, `day`) escolhe a visão inicial. A visão padrão é `month`. Aba `Calendário` ativa na barra ([navegacao.md](navegacao.md)).

## Estrutura (de cima para baixo)

1. **Cabeçalho.** Título `Calendário` (Space Grotesk 28) e botão ⚙.
2. **Segmentado `Dia | Semana | Mês`** (trilho surface-2, itens de 40 de altura).
3. **Navegação de período.** Botões ‹ e › de 44×44 (`Período anterior`, `Próximo período`) com título e subtítulo no meio:

   | Visão | Título | Subtítulo |
   |---|---|---|
   | Mês | `Novembro 2026` | `22 de 29 dias com metas cumpridas` |
   | Semana | intervalo, ex.: `8 nov – 14 nov` | `N de M hábitos no dia selecionado` |
   | Dia | data por extenso, ex.: `Segunda, 30 de novembro` | `Hoje` ou `Histórico do dia` |

4. **Grade da visão** (some na visão Dia):
   - **Mês.** Cabeçalho `D S T Q Q S S`. Cada célula tem 48 de altura, com círculo de 38 (`DayCell`), mais um ponto de 4 px embaixo que marca hoje. O dia selecionado ganha anel de 2 px na cor do texto. Dias do mês seguinte aparecem com 55% de opacidade.
   - **Semana.** Matriz hábito × dia. Coluna de 104 px com ponto da cor da categoria e nome (corta com reticências). Sete colunas de dias. O cabeçalho do dia tem letra e número, altura mínima de 44, e o dia selecionado fica em fundo `text` com texto `bg`. Hoje tem o número em accent. Cada célula tem um marcador de 24 px com o estado do hábito naquele dia.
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
| ‹ e › | período anterior ou próximo da visão atual |
| Célula do mês | seleciona o dia (não navega) |
| Cabeçalho de dia na Semana | seleciona o dia |
| ⚙ | [Configurações](configuracoes.md) |

Ao abrir a aba, o dia selecionado é hoje (padrão do `.dc.html`). "Ver resumo do dia" no Dia completo abre a visão Dia com hoje.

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
- **Dia neutro.** Célula tracejada (não programado) e % `—` (decisão D8). O selo, os tiles e a lista estão em Em aberto.
- **Hoje.** Rótulo `Hoje`, ponto accent na célula do mês.
- **Vazio.** Não há estado desenhado (ver Em aberto).
- **Carregando e erro.** Não se aplicam. Os dados são locais.

## Textos exatos

`Dia`, `Semana`, `Mês`, `Período anterior`, `Próximo período`, `Hábitos`, `Calorias`, `Água`, `Metas cumpridas`, `Parcial`, `Não cumprido`, `Programado`, `Concluído`, `Pendente`, `Não programado`, `Linha do tempo`, `Dia selecionado`, `Histórico do dia`, `Hoje`, `Legenda`.

## Divergências / Em aberto

- **Parcial e pendente no mês.** O DESIGN.md §3 define parcial como borda partial com preenchimento pela metade e pendente como borda text-muted. A grade do Mês no `.dc.html` pinta o parcial com fundo suave (sem metade preenchida) e o pendente com borda `line`. A matriz da Semana e a legenda seguem o §3. Vale o §3 nos dois lugares.
- **"Metas cumpridas" no selo.** O selo de dia concluído (todos na meta ideal) diz `Metas cumpridas`. No §6.3 "dia com metas cumpridas" significa meta mínima, e "dia perfeito" significa meta ideal. O mesmo vale para o subtítulo do mês `22 de 29 dias com metas cumpridas`, que no Analytics aparece como "dias perfeitos". Confirmar qual definição cada texto usa ([dia-e-sequencia.md](../dominio/dia-e-sequencia.md)).
- **Denominador do mês.** O exemplo usa 29 dias para novembro com hoje no dia 30. Parece contar só dias fechados. O design não diz. Dias neutros ficam fora do denominador (decisão D8).
- **Linha "Treino" na Semana.** O `.dc.html` junta Upper, Lower e Full Body numa linha `Treino`. Pelo modelo (§7) cada treino é um hábito, com um dia por semana. Uma linha por hábito, ou uma linha agrupada?
- **Ordem sem horário.** O Dashboard manda hábito sem horário no fim. O card do Calendário no `.dc.html` deixa Alimentação e Hidratação (horário `—`) no meio. Qual vale?
- **Dias de outros meses.** Só o mês seguinte está desenhado (55% de opacidade). Se o mês começa no meio da semana, como ficam os dias do mês anterior?
- **Limite de navegação.** Até onde ‹ e › avançam (futuro e passado)? Os botões não têm handler no `.dc.html`.
- **Dia sem hábitos programados.** A célula é tracejada e o % é `—` (decisão D8). O selo, os tiles (`Hábitos`, `Calorias`, `Água`) e a lista não estão desenhados.
- **Pulado.** Como aparece um hábito pulado no dia na matriz e na lista? O §6.2 só diz que sai do cálculo.
- **Toque na linha da lista do dia.** Leva ao Detalhe? Não há handler no `.dc.html`.
- **Semana começa onde?** O `.dc.html` começa no domingo. Há a setting "Primeiro dia da semana" em [Configurações](configuracoes.md).
- **Semana sem seleção.** O subtítulo `N de M hábitos no dia selecionado` depende de um dia selecionado. Qual é o padrão ao entrar na Semana (hoje, ou o dia que já estava selecionado)?
