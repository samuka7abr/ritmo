# Documentação do Ritmo

Regras do projeto, separadas por assunto. Ponto de entrada para agentes: [`../CLAUDE.md`](../CLAUDE.md).

Decisões tomadas que ajustam o handoff: [decisoes.md](decisoes.md). Decisões ainda em aberto: [pendencias.md](pendencias.md).

## produto/
- [escopo.md](produto/escopo.md): o que o app é e o que está fora de escopo.
- [principios.md](produto/principios.md): princípios de produto como regras de implementação.
- [briefing-original.md](produto/briefing-original.md): pedido original que gerou o design (histórico).

## arquitetura/
- [stack.md](arquitetura/stack.md): Rust, Slint, SQLite, Android; decisões pendentes.
- [estrutura-do-projeto.md](arquitetura/estrutura-do-projeto.md): camadas e regra de dependência.
- [android.md](arquitetura/android.md): tema do sistema, insets, voltar, notificações via JNI, ícone, datas.
- [performance.md](arquitetura/performance.md): agregados diários e custo de render.

## dados/
- [banco.md](dados/banco.md): tabelas, invariantes, migrations.
- [seed.md](dados/seed.md): dados fictícios para desenvolvimento.

## dominio/
Regras de negócio. Índice e glossário em [dominio/README.md](dominio/README.md).

## design-system/
Tokens, tipografia, ícones, componentes, estados visuais, movimento, acessibilidade. Índice em [design-system/README.md](design-system/README.md).

## telas/
Navegação e spec de cada tela. Índice em [telas/README.md](telas/README.md).

## convencoes/
- [fluxo-de-trabalho.md](convencoes/fluxo-de-trabalho.md): ordem de implementação e ciclo de uma tarefa.
- [rust.md](convencoes/rust.md): código Rust.
- [slint.md](convencoes/slint.md): código Slint.
- [testes.md](convencoes/testes.md): o que testar e como.
- [git-e-commits.md](convencoes/git-e-commits.md): versionamento.

## qualidade/
- [criterios-de-aceite.md](qualidade/criterios-de-aceite.md): checklist de entrega.

## ritmo-design-handoff/
Pacote original do design (somente leitura): `DESIGN.md`, tokens, esqueleto Slint, schema SQL, assets e telas `.dc.html`. Veja o [README do pacote](ritmo-design-handoff/README.md).
