# Pendências

Decisões ainda em aberto. Nenhum agente deve decidir estes pontos sozinho: pergunte ao usuário, registre a resposta em [decisoes.md](decisoes.md) e no doc temático, e remova o item daqui no mesmo commit.

As pendências que bloqueavam banco, domínio, tema e componentes foram fechadas em [decisoes.md](decisoes.md) (D1–D13). O que sobra não bloqueia o início da implementação e deve ser resolvido quando a tela ou regra correspondente for implementada.

## Resolver ao chegar na tela ou regra

- Divergências `.dc.html` × DESIGN.md por tela (ordem do Dashboard, Sono 7h05, célula do mês no calendário, KPIs do Ano, chip de refeição salva). Regra: vale o DESIGN.md, ajustado por [decisoes.md](decisoes.md). [telas/README.md](telas/README.md)
- Comportamentos não desenhados: pulado, bloqueado com várias dependências, confirmação ao desmarcar, seletor de período no Analytics, diálogos de importar/apagar tudo, mensagens de erro do formulário. Ver "Em aberto" em cada arquivo de [telas/](telas/README.md).
- Ambiguidades menores de domínio (mensal no dia 31, lembretes de hábito pausado, arredondamento oz/kJ, formato do backup). Ver "Em aberto" em cada arquivo de [dominio/](dominio/README.md).
- Decisões de stack não cobertas por D9 (modelo de threads, formato do backup). Ver [arquitetura/stack.md](arquitetura/stack.md).
- `screens/png/` não existe no handoff: exportar do canvas se quiser comparação visual.
