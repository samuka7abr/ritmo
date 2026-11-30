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
| `Desfazer` no snackbar | apaga o último registro e esconde o snackbar |
| Botão de desfazer de um registro | apaga aquele registro (qualquer um da lista) e esconde o snackbar |
| `Semana`, `Mês` | troca a visão da evolução |
| `Meta 3 L` | editar a meta (não desenhado) |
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
| Próximo lembrete | `reminder` do hábito de hidratação: o próximo horário a partir de agora. O lembrete pode ser por intervalo (`reminder.interval_minutes`) dentro da janela `window_start`–`window_end`; o seed da hidratação é a cada 120 min, 09:00–21:00 (decisão D7) ([lembretes.md](../dominio/lembretes.md)) |
| Evolução | `v_daily_water` por dia e meta do hábito |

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

- **Snackbar no `.dc.html`.** Aparece já no estado inicial (como se houvesse uma adição recente). Só deve aparecer depois de uma adição.
- **Posição do snackbar.** O componente Snackbar (§3) não diz se é flutuante. No `.dc.html` ele fica no fluxo da tela, entre a adição e os registros, e empurra o conteúdo quando aparece.
- **Duração do snackbar.** O `.dc.html` não some sozinho. Tempo de exibição, e se ele some ao sair da tela, não estão definidos.
- **Botão de desfazer por item.** O `.dc.html` desenha 40×40. Estender a área tocável a 44×44.
- **Editar a meta.** O botão `Meta 3 L` não tem destino. A meta é a do hábito (`goal_ideal`), editada pelo [Formulário](formulario-de-habito.md)? Ou há um editor próprio aqui?
- **`Próximo lembrete`.** Sem lembrete, ou depois do fim da janela (após 21:00 no seed), a caixa some, mostra `Sem lembretes`, ou o primeiro de amanhã? Não desenhado.
- **Unidade oz.** Os rótulos dos blocos (`+100 ml`, `+250 ml`...) e do campo `ml` viram oz? Com qual valor gravado: os mesmos ml convertidos ou valores redondos em oz? Não desenhado.
- **Meta superada.** A % passa de 100% (no `.dc.html` o texto mostra o valor real, enquanto o copo para em 100%). Mostrar `117%` é o desejado?
- **Horário do registro.** Vem da hora atual do aparelho. Editar o horário de um registro não está desenhado.
- **Evolução na visão Mês.** `Meta cumprida` mostra `19 de 30 dias`. No Analytics aparece `19 dias` e `63% do período` ([analytics.md](analytics.md)). Mesmo dado, formatos diferentes.
- **Dias sem registro na evolução.** Barra zerada ou lacuna? Ver o princípio de não inventar zero (DESIGN.md §1).
