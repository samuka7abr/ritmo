# Hidratação

Registra água com poucos toques, mostra o progresso da meta do dia e a evolução.

Fonte: [DESIGN.md §5.12, §6.7](../ritmo-design-handoff/DESIGN.md) · [screens/Hydration.dc.html](../ritmo-design-handoff/screens/Hydration.dc.html) · [decisoes.md](../decisoes.md) (D4, D7, D12)

## Referência visual

[Hydration.dc.html](../ritmo-design-handoff/screens/Hydration.dc.html). Tela empilhada, sem barra inferior ([navegacao.md](navegacao.md)). Entradas: Dashboard (linha Hidratação ou card Água) e o Registro rápido do [sheet (+)](sheet-novo-habito.md).

## Estrutura (de cima para baixo)

1. **Cabeçalho.** Seta de voltar, título `Hidratação` (Space Grotesk 22) e botão `Meta 3 L` com ícone de lápis (editar a meta).
2. **Card de progresso** (raio 24, sombra só no claro):
   - **Copo** de 120×220 (raio 28 no topo e 36 embaixo, borda de 3 px). O preenchimento sobe com a % da meta e para em 100%. Marcas tracejadas a 25%, 50% e 75%. Uma elipse marca o nível. Rótulo de acessibilidade `Copo com N% da meta diária de água`.
   - `Consumido` com o total em Space Grotesk 32 (`1.750 ml`), `de 3.000 ml · 58%` (a % na cor de hidratação).
   - `Restante` com o valor (`1.250 ml`) ou `Meta atingida`.
   - Caixa `Próximo lembrete 17:00` com ícone de sino.
3. **Adição rápida.** Quatro blocos de **76 px de altura**, lado a lado: `+100 ml`, `+250 ml`, `+500 ml`, `+1 L`. Cada um com um ícone de gota (tamanho cresce com o volume: 16, 18, 21, 24) e o texto 14/700. Fundo: a cor da categoria hidratação com alpha (10% no Light, 15% no Dark, igual a `category-soft(water)`). Texto e ícone: a cor cheia `category-color(water)`. Sem hex próprio: o azul do `.dc.html` não é copiado (decisão D12, ver [../decisoes.md](../decisoes.md)).
4. **Quantidade personalizada.** Campo numérico `Outra quantidade` com a unidade `ml` dentro (48 de altura, decisão D12; o `.dc.html` desenha 50) e botão `Adicionar` (accent).
5. **Snackbar** (no `.dc.html` ele fica no fluxo da tela, logo abaixo da adição, com 52 de altura, raio 16 e cores invertidas): `+250 ml adicionado` e o botão `Desfazer`.
6. **Registros de hoje.** Card com título, `N registros` e uma linha por registro: ícone de gota, valor (`500 ml`), horário e botão de desfazer por item. Mais recente no topo.
7. **Evolução.** Card com título e segmentado pequeno `Semana | Mês`. Blocos `Média diária` e `Meta cumprida`. Barras com linha de meta tracejada na cor de hidratação.

### Evolução

| Visão | `Média diária` | `Meta cumprida` | Barras | Eixo |
|---|---|---|---|---|
| Semana | `2,6 L` | `3 de 7 dias` | 7, hoje tracejada e em tom mais claro | `T Q Q S S D S` |
| Mês | `2,6 L` | `19 de 30 dias` | 30, finas | `1`, `15`, `30` |

Barra que atinge a meta fica em cor cheia. Abaixo da meta, em tom mais claro. A linha de meta fica em 3 L.

## Interações

| Toque | Resultado |
|---|---|
| `+100 ml`, `+250 ml`, `+500 ml`, `+1 L` | grava uma linha em `water_entry` com a hora atual e mostra o snackbar |
| `Adicionar` (personalizada) | grava a quantidade digitada, limpa o campo e mostra o snackbar. Só aceita dígitos. Valor vazio ou zero não grava. |
| `Desfazer` no snackbar | apaga a linha criada por aquela adição (pelo `id`, não "a última por horário") e esconde o snackbar |
| Botão de desfazer de um registro | apaga aquele registro (qualquer um da lista) e esconde o snackbar |
| `Semana`, `Mês` | troca a visão da evolução |
| `Meta 3 L` | abre o Formulário de edição do hábito de hidratação ([PROVISÓRIO](../pendencias.md#hidratacao-editar-meta) H3) |
| Seta de voltar | volta à tela de origem |

Regras ([hidratacao.md](../dominio/hidratacao.md)):

- Cada toque é uma linha em `water_entry`, ligada ao hábito de hidratação por `habit_id` (decisão D4). Desfazer é apagar a linha.
- Esta tela só existe com o hábito de hidratação cadastrado (no máximo um). Sem ele, o Registro rápido abre a criação dele, pré-preenchida com meta de 3.000 ml ([sheet-novo-habito.md](sheet-novo-habito.md), decisão D4).
- Meta cumprida quando a soma chega à meta: o hábito de hidratação conclui automaticamente ([estado-do-habito.md](../dominio/estado-do-habito.md)). Desfazer abaixo da meta tira a conclusão automática, a menos que haja conclusão manual.
- Anel, barra, Dashboard e sequência atualizam na hora, a cada adição e a cada desfazer.
- Unidade oz só na exibição (1 oz = 29,5735 ml). O banco guarda ml.
- Se concluir o último hábito pendente do dia por aqui, a abertura de "Dia completo" está em [navegacao.md](navegacao.md).

## Dados exibidos e origem

| Item | Origem |
|---|---|
| Total, restante, %, copo | soma de `water_entry.ml` do dia contra a meta do hábito de hidratação (`goal_ideal`, padrão 3000) |
| Registros de hoje | `water_entry` do dia (`time`, `ml`), do mais novo para o mais antigo |
| Próximo lembrete | `reminder` do hábito de hidratação: o próximo horário a partir de agora. O lembrete pode ser por intervalo (`reminder.interval_minutes`) dentro da janela `window_start`–`window_end`; o seed da hidratação é a cada 120 min, 09:00–21:00 (decisão D7) ([lembretes.md](../dominio/lembretes.md)). Caso de uso `usecases::water::next_water_reminder`, com `ritmo_domain::reminders::next_habit_reminder_after` (mesmas regras do agendamento) |
| Evolução | `v_daily_water` por dia e meta do hábito. Caso de uso `usecases::water::water_evolution`, com `ritmo_domain::water::evolution` (média, dias na meta e escala do gráfico) |

## Estados

- **Em andamento.** Copo parcial, `Restante` com valor.
- **Meta atingida.** Copo cheio, `Restante` mostra `Meta atingida`.
- **Sem registros hoje.** Não desenhado (ver Em aberto).
- **Snackbar visível ou não.** Aparece após cada adição. Some ao desfazer.
- **Erro de validação.** Campo personalizado aceita só dígitos. Valor inválido não grava, sem mensagem desenhada.
- **Carregando.** Não há. Dados locais.

## Textos exatos

`Hidratação`, `Meta 3 L`, `Consumido`, `de 3.000 ml · N%`, `Restante`, `Meta atingida`, `Próximo lembrete HH:MM`, `+100 ml`, `+250 ml`, `+500 ml`, `+1 L`, `Outra quantidade`, `Adicionar`, `+250 ml adicionado`, `Desfazer`, `Registros de hoje`, `N registros`, `Evolução`, `Semana`, `Mês`, `Média diária`, `Meta cumprida`, `Desfazer registro de <valor> às <hora>` (acessibilidade).

## Divergências / Em aberto

Itens marcados **[PROVISÓRIO](../pendencias.md#area-hidratacao)** foram implementados sem decisão do usuário (a tela só existe para hoje, a data do relógio do app). Valem até ele decidir; ao decidir, remova a marca e o item. O mesmo texto está em comentário no código (`crates/ritmo-ui/src/screens/hidratacao.rs` e `ui/screens/hidratacao.slint`).

- **Snackbar no `.dc.html`.** Aparece já no estado inicial (como se houvesse uma adição recente). Só deve aparecer depois de uma adição. **[PROVISÓRIO](../pendencias.md#hidratacao-snackbar) H1:** só aparece depois de uma adição (botão rápido ou `Adicionar`).
- **Posição do snackbar.** O componente Snackbar (§3) não diz se é flutuante. No `.dc.html` ele fica no fluxo da tela, entre a adição e os registros, e empurra o conteúdo quando aparece. **[PROVISÓRIO](../pendencias.md#hidratacao-snackbar) H1:** fica no fluxo (empurra o conteúdo), como no `.dc.html`.
- **Duração do snackbar.** O `.dc.html` não some sozinho. Tempo de exibição, e se ele some ao sair da tela, não estão definidos. **[PROVISÓRIO](../pendencias.md#hidratacao-snackbar) H1:** sem timer; some ao desfazer (pelo snackbar), ao apagar um item da lista e ao sair da tela. `Desfazer` apaga exatamente a linha criada (`entry_id`), não "a última por horário".
- **Botão de desfazer por item.** O `.dc.html` desenha 40×40. **[PROVISÓRIO](../pendencias.md#hidratacao-medidas) H2:** área tocável de 44×44 (o `IconButton` do design system).
- **Editar a meta.** O botão `Meta 3 L` não tem destino. **[PROVISÓRIO](../pendencias.md#hidratacao-editar-meta) H3:** abre o [Formulário](formulario-de-habito.md) em edição do hábito de hidratação (`Nav.open-form-edit`); a meta mostrada é `goal_ideal` (`Meta 3 L`, `Meta 2,4 L`). Não há editor próprio aqui. Sem o hábito cadastrado, o botão some.
- **`Próximo lembrete`.** **[PROVISÓRIO](../pendencias.md#hidratacao-proximo-lembrete) H4:** é o próximo horário de hoje depois de agora, entre os que o app de fato dispararia (lembrete ligado, chave geral, `only_if_pending`, não perturbe, janela do intervalo da decisão D7). Sem lembrete, ou sem disparo que sobre hoje (após 21:00 no seed, ou meta concluída com `only_if_pending`), a caixa some. Nunca mostra o de amanhã nem `Sem lembretes`.
- **Unidade oz.** **[PROVISÓRIO](../pendencias.md#hidratacao-unidade-oz) H5:** só a exibição de totais e da meta (`Consumido`, `de ... ·`, `Restante`, `Meta ...`, `Média diária`) segue `unit.water`. Os blocos (`+100 ml`...), o campo (`ml`), os registros da lista e o snackbar continuam em ml; o valor digitado é gravado como ml.
- **Meta superada.** **[PROVISÓRIO](../pendencias.md#hidratacao-meta-superada) H6:** o texto mostra a % real (`117%`) e o rótulo de acessibilidade também; o copo para em 100% e `Restante` vira `Meta atingida`.
- **Horário do registro.** Vem da hora atual do aparelho. Editar o horário de um registro não está desenhado.
- **Evolução na visão Mês.** `Meta cumprida` mostra `19 de 30 dias`. No Analytics aparece `19 dias` e `63% do período` ([analytics.md](analytics.md)). Mesmo dado, formatos diferentes.
- **Dias sem registro na evolução e média diária.** **[PROVISÓRIO](../pendencias.md#hidratacao-dias-sem-registro) H7** (também em "Em aberto 2" de [../dominio/hidratacao.md](../dominio/hidratacao.md)): dia sem nenhum registro não tem barra (lacuna) e fica fora da média; nunca vira zero. `Média diária` é a média dos totais dos dias com registro, em litros com uma casa (`2,6 L`); sem nenhum dia com registro, `—`. `Semana` = 7 dias terminando hoje, eixo com a inicial do dia (hoje tracejada e mais clara). `Mês` = 30 dias terminando hoje, eixo com o dia do mês no 1º, 15º e 30º ponto da janela (`1`, `15`, `30` quando a janela começa no dia 1), barras finas. `Meta cumprida` = `X de 7 dias` / `X de 30 dias` (dias com total na meta ideal ou acima). Escala do gráfico: 120% da meta ideal, ou o dia mais alto se passar disso.
- **Dia completo.** Concluir o último hábito do dia por aqui não abre "Dia completo": o gatilho fora do Dashboard está em aberto em [navegacao.md](navegacao.md).
- **Sem o hábito de hidratação.** A tela mostra o dia zerado com a meta padrão (3.000 ml) e sem o botão `Meta`; o primeiro toque de adição abre a criação do hábito (decisão D4).
- **Erro de armazenamento.** A mensagem aparece no snackbar, sem o botão `Desfazer`. Valor inválido no campo (vazio, zero, número que não cabe) continua sem mensagem, como desenhado.

### Diferenças de medida e de token em relação ao `.dc.html`

Tudo isto usa tokens do `Theme`, sem hex nem px soltos (CLAUDE.md, regra 4). O que não tem token equivalente virou token novo em `ui/theme.slint` (todos **[PROVISÓRIO](../pendencias.md#hidratacao-medidas)**, grupo "Hidratação").

- **Botão `Meta`**: 44 de altura (alvo mínimo), o `.dc.html` desenha 40. Campo `Outra quantidade` 48 e `Adicionar` 52 (decisão D12).
- **Total** (`1.750 ml`): token novo `type-display-m` (Space Grotesk 32/600). `de 3.000 ml · N%` usa a legenda de 12 (o `.dc.html` usa 13). `Restante`, `Média diária` e `Meta cumprida` usam `type-section` (17/600); o `.dc.html` usa 18/700 e 20/700.
- **Caixa `Próximo lembrete`**: rótulo e horário em duas linhas. Em 390 px de largura a linha única do `.dc.html` não cabe.
- **Cores do copo e do gráfico**: `water-light` (borda do copo e elipse do nível), `water-bar-below`, `water-bar-today` e `water-mark` são derivadas de `category-color(water)` e do texto, só com alpha. A cor do `.dc.html` (`#2A72CF`) não é copiada (decisão D12); os tons claros ficam um pouco diferentes dos do `.dc.html`.
- **Medidas do copo e do gráfico** (120×220, borda 3, raios 28/36, marcas a 10 de cada lado, gráfico de 120, vão de 10 e 3, raios 8/4 e 3, linha de meta de 1,5) viraram tokens `vessel-*` e `water-chart-*`. A gota dos blocos cresce com o volume por `Theme.water-drop-size` (16, 18, 21, 24).
- **Segmentado** `Semana | Mês`: usa o componente `Segmented` (48 de altura, item de 13/600) em vez do pequeno de 34 do `.dc.html`.
- **Registros**: o ícone de gota usa o `CategoryIcon` padrão (40); o `.dc.html` desenha 30. `1 registros` no `.dc.html` vira `1 registro`.
- **Barra de hoje (Semana)**: o tracejado usa `DashedBorder` com raio 8 nos quatro cantos; as demais barras têm raio 8 em cima e 4 embaixo.
