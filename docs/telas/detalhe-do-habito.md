# Detalhe do hábito

Histórico individual de um hábito: números, gráfico dos últimos 14 dias, mapa do mês, histórico de registros, configuração e ações.

Fonte: [DESIGN.md §5.4](../ritmo-design-handoff/DESIGN.md) · [screens/HabitDetail.dc.html](../ritmo-design-handoff/screens/HabitDetail.dc.html)

## Referência visual

[HabitDetail.dc.html](../ritmo-design-handoff/screens/HabitDetail.dc.html). O exemplo é o hábito Leitura (mecanismo quantidade, em páginas). Tela empilhada, sem barra inferior ([navegacao.md](navegacao.md)).

## Estrutura (de cima para baixo)

1. **Cabeçalho.** Seta de voltar (`Voltar`), título `Detalhes do hábito` (16/600), ✎ (`Editar hábito`) e ⋮ (`Mais ações`).
2. **Identidade.** Ícone de 60 (raio 18, cor da categoria com alpha), nome em Space Grotesk 26 e descrição (13 muted).
3. **Selos** (12/600, raio 10): mecanismo (`Quantidade · páginas`), recorrência (`Diário · 21:30`) e categoria (`Leitura`, na cor da categoria).
4. **Tiles 2×2:**

   | Tile | Valor | Legenda |
   |---|---|---|
   | `Taxa de conclusão` | `87%` | `+5 p.p. vs outubro` (accent) |
   | `Sequência atual` | `9 dias` | `Recorde: 41 dias` (muted) |
   | `Total lido` (total acumulado) | `1.240 págs` | `Desde 12 mar 2026` |
   | `Média diária` | `21,4 págs` | `Acima da meta ideal` (accent) |

5. **Gráfico de barras** `Páginas por dia`, com `Últimos 14 dias`:
   - Uma barra por dia, com o número do dia embaixo.
   - Barra cheia na cor do hábito quando atinge a meta ideal. Barra clara (alpha menor) entre mínima e ideal. Barra em missed abaixo da mínima.
   - Duas linhas tracejadas de meta: ideal (cor do hábito, rótulo `ideal 20`) e mínima (muted, rótulo `mín. 10`).
6. **Mapa do mês.** Card com o nome do mês (`Novembro`) e `27 de 30 dias na meta`. Grade de 10 colunas, uma célula de 28 de altura por dia com o número. Três estados: meta ideal (cor cheia, texto sobre a cor), meta mínima (cor clara) e não cumprido (surface-2, texto muted).
7. **Histórico.** Linhas com data (`Hoje, 30 nov`), `Registrado às 21:48`, valor (`20 págs`) e selo de 76 px: `Ideal`, `Mínima` ou `Não cumprido`.
8. **Configuração.** Resumo em linhas chave e valor:

   | Chave | Exemplo |
   |---|---|
   | `Frequência` | `Diária · todos os dias` |
   | `Horário` | `21:30` |
   | `Lembrete local` | `21:00 · 30 min antes` |
   | `Meta mínima / ideal` | `10 / 20 páginas` |
   | `Dependência` | `Após Estudos · Inglês` |
   | `Período` | `12 mar 2026 · sem término` |

9. **Ações.** Grade de quatro botões (64 de altura): `Editar`, `Duplicar`, `Pausar`, `Arquivar`. Abaixo, `Excluir hábito` (48 de altura, texto e ícone em missed, borda missed-soft).

## Interações

| Toque | Resultado |
|---|---|
| Seta de voltar | volta à tela de origem (Hábitos, Dashboard, Analytics) |
| ✎ | [Formulário](formulario-de-habito.md) em modo edição |
| ⋮ | Sheet Ações do hábito ([estados-especiais.md](estados-especiais.md)) |
| `Editar` | Formulário em modo edição |
| `Duplicar` | cópia do hábito (ver Em aberto sobre o Formulário) |
| `Pausar` | pausa o hábito ([ciclo-de-vida.md](../dominio/ciclo-de-vida.md)) |
| `Arquivar` | arquiva o hábito |
| `Excluir hábito` | diálogo de exclusão ([estados-especiais.md](estados-especiais.md)) |

Pausar e arquivar levam a Hábitos no `.dc.html` e não têm confirmação desenhada.

Quem chega aqui: Dashboard (hábito que não é treino, alimentação nem hidratação), Hábitos, Analytics e o item "Ver histórico" do sheet de ações.

## Dados exibidos e origem

| Item | Origem |
|---|---|
| Nome, descrição, ícone, cor, categoria | `habit` |
| Selos e linhas de Configuração | `habit`: `tracking`, `unit`, `frequency`, `weekdays_mask`, `time_of_day`, `goal_min`, `goal_ideal`, `start_date`, `end_date`, `reminder`, `habit_dependency`. Alimentação: metas derivadas de `nutrition_goal` (decisão D5) |
| Estado do hábito em cada dia (barras, mapa, selos do histórico) | [estado-do-habito.md](../dominio/estado-do-habito.md). Ideal, mínima e não cumprido saem da comparação de `habit_log.value` com `goal_ideal` e `goal_min` (decisão D2: dia passado abaixo da mínima é não cumprido). Sem `goal_min`, vale mínima = ideal (decisão D3). |
| Valores do histórico | `habit_log.value` por data |
| `Registrado às` | `habit_log.updated_at` (único horário do registro no schema) |
| Dependência | `habit_dependency` ([subtarefas-e-dependencias.md](../dominio/subtarefas-e-dependencias.md)) |
| Taxa de conclusão, sequência do hábito, total e média | [dia-e-sequencia.md](../dominio/dia-e-sequencia.md) e [estado-do-habito.md](../dominio/estado-do-habito.md) |

Dias não programados e pulados não entram na taxa nem no gráfico como não cumpridos.

## Estados

- **Hábito pausado ou arquivado.** Não há variação desenhada. O histórico é mantido ([ciclo-de-vida.md](../dominio/ciclo-de-vida.md)). Os botões `Pausar` e `Arquivar` nesses casos estão em Em aberto.
- **Sem registros.** Não desenhado (ver Em aberto).
- **Carregando.** Não há. Dados locais.
- **Erro de validação.** Não se aplica. A edição acontece no Formulário.

## Textos exatos

`Detalhes do hábito`, `Taxa de conclusão`, `Sequência atual`, `Recorde: N dias`, `Média diária`, `Acima da meta ideal`, `ideal N`, `mín. N`, `Últimos 14 dias`, `Histórico`, `Registrado às HH:MM`, `Ideal`, `Mínima`, `Não cumprido`, `Configuração`, `Editar`, `Duplicar`, `Pausar`, `Arquivar`, `Excluir hábito`.

## Divergências / Em aberto

- **Só o exemplo de Leitura está desenhado.** Rótulos como `Total lido` e `Páginas por dia` são específicos de quantidade em páginas. Para os outros mecanismos não há desenho: checkbox (sem valor nem metas), subtarefas (`x/N`), duração, contador, hidratação e alimentação. Quais tiles, que gráfico e que histórico mostrar? O rótulo genérico do tile é `Total acumulado` (§5.4).
- **Sequência e recorde por hábito.** O §6.3 define sequência só para o dia (todos os hábitos). A sequência individual (`9 dias`, `Recorde: 41 dias`) não tem regra. Como se calcula?
- **Média diária e total.** A média conta todos os dias desde o início, só os programados ou só os com registro? O total soma `habit_log.value` desde `start_date`.
- **Selo `Registrado às`.** Parece vir de `habit_log.updated_at`, que muda a cada atualização do dia. Confirmar. Para hábito checkbox o horário vale como horário da marcação?
- **Histórico incompleto.** O exemplo mostra 6 linhas que pulam dias (de sexta 27 direto para sábado 21). Mostra só os últimos N, só exceções, ou todos com paginação? Não definido.
- **Mapa do mês.** Só tem três estados (ideal, mínima, não cumprido). Dia não programado, futuro e pulado não estão desenhados. Navegar entre meses também não.
- **Lembrete.** O texto `21:00 · 30 min antes` parece derivado (horário do hábito menos horário do lembrete). O schema guarda `time` e `only_if_pending`. Confirmar em [lembretes.md](../dominio/lembretes.md). O Formulário mostra `Se ainda estiver pendente` para o caso `only_if_pending`. O texto de um lembrete por intervalo (`reminder.interval_minutes` com janela `window_start`–`window_end`, decisão D7, ver [../decisoes.md](../decisoes.md); o seed de hidratação é a cada 120 min, 09:00–21:00) também não está desenhado.
- **Dependência.** O Detalhe diz `Após Estudos · Inglês`. O Dashboard diz `Depois de <hábito>`. Unificar em `Depois de`, que é o texto do §5.1.
- **Duplicar abre o Formulário no `.dc.html`.** O §6.8 descreve cópia direta com nome `<nome> (cópia)`. Confirmar.
- **Pausar e Arquivar em hábito já pausado ou arquivado.** Os botões viram `Retomar` e `Restaurar` (como na lista de Hábitos)? Não desenhado.
- **Exemplo com horário futuro.** O histórico do exemplo registra `Hoje, 30 nov` às 21:48, e o design fixa "hoje" em 16h40. É inconsistência do dado fictício, sem efeito na implementação.
- **Origem pelo Analytics.** O §4 não lista esse caminho. O `.dc.html` de [Analytics](analytics.md) o desenha.
