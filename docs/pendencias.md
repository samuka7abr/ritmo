# Pendências

Decisões que o handoff não fecha ou contradiz. Nenhum agente deve decidir estes pontos sozinho: pergunte ao usuário, registre a resposta no doc temático e remova o item daqui no mesmo commit.

Detalhes de cada ponto estão nas seções "Em aberto" / "Divergências" dos docs linkados.

## Bloqueiam o passo 1 (banco e domínio)

1. **Histórico de pausa/arquivamento.** O schema guarda só o status atual; retomar um hábito faria os dias pausados virarem "não cumprido". Precisa de tabela de períodos de status. [dados/banco.md](dados/banco.md), [dominio/programacao.md](dominio/programacao.md)
2. **"Não cumprido" vs "parcial" em dia passado.** §6.2 diz que progresso > 0 é parcial; §3 e §5.4 dizem que abaixo da meta mínima é não cumprido. [dominio/estado-do-habito.md](dominio/estado-do-habito.md)
3. **Meta mínima de água e alimentação.** O §7 não define, mas a sequência de 12 dias do design só fecha se existir. Também falta definir o que `goal_min` nulo significa fora do checkbox. [dados/seed.md](dados/seed.md)
4. **Água e refeições sem vínculo com hábito.** `water_entry` e `meal` não têm `habit_id`: excluir o hábito não apaga os registros, e não está definido se pode haver mais de um hábito de cada tipo. [dominio/ciclo-de-vida.md](dominio/ciclo-de-vida.md)
5. **Meta de kcal em dois lugares** (`habit.goal_ideal` e `nutrition_goal`). Escolher uma fonte. [dominio/alimentacao.md](dominio/alimentacao.md)
6. **Como gravar checkbox feito** (`value = 1` ou `manual_done = 1`) e transições de `manual_done` ao desmarcar. [dominio/estado-do-habito.md](dominio/estado-do-habito.md)
7. **Campos ausentes no schema:** recorde de sequência, último backup, "Dia completo" já exibido hoje, lembrete por intervalo ("a cada 2h"), "desligado" para avisos globais, duração de sessão de treino. [dados/banco.md](dados/banco.md)
8. **Estado agregado de hoje sem progresso** (pendente ou parcial) e de dia sem nenhum hábito programado. [dominio/dia-e-sequencia.md](dominio/dia-e-sequencia.md)

## Bloqueiam o passo 2 (tema e componentes)

9. **Stack não fixada:** versão do Slint, crate de SQLite, runner de migrations, build do APK, `minSdk`. [arquitetura/stack.md](arquitetura/stack.md)
10. **Esqueleto Slint** com trechos que provavelmente não compilam e recursos sem suporte conhecido (borda tracejada, letter-spacing, tabular-nums). Decidir alternativas visuais se o Slint não suportar. [design-system/componentes.md](design-system/componentes.md)
11. **Ícone de cadeado** não existe em `assets/icons` (necessário para "bloqueado").
12. **Valores fora dos tokens** (`#2A2F2C`, cores do bloco de água, fundo do Dia completo, raio 12, pesos de fonte extras) e alturas divergentes entre DESIGN.md e telas (botão 52 vs 48). [design-system/README.md](design-system/README.md)
13. **Fontes:** baixar Inter e Space Grotesk para `assets/fonts/`.

## Podem esperar a tela correspondente

- Divergências `.dc.html` × DESIGN.md por tela (ordem do Dashboard, Sono 7h05, célula do mês no calendário, KPIs do Ano, chip de refeição salva). Regra: vale o DESIGN.md. [telas/README.md](telas/README.md)
- Comportamentos não desenhados: pulado, bloqueado com várias dependências, confirmação ao desmarcar, seletor de período no Analytics, diálogos de importar/apagar tudo, mensagens de erro do formulário. Ver "Em aberto" em cada arquivo de [telas/](telas/README.md).
- Ambiguidades menores de domínio (mensal no dia 31, lembretes de hábito pausado, arredondamento oz/kJ, formato do backup). Ver "Em aberto" em cada arquivo de [dominio/](dominio/README.md).
- `screens/png/` não existe no handoff: exportar do canvas se quiser comparação visual.
