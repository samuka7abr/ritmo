# Git e commits

Regras de versionamento.

- Todo commit é feito pela skill `commit` (`/commit`). Nunca `git commit` direto, mesmo para pedidos genéricos como "commita isso".
- Padrão Conventional Commits, commits atômicos: uma mudança lógica por commit. Escopo sugerido pela camada ou tela: `feat(domain): ...`, `feat(dashboard): ...`, `fix(db): ...`, `docs: ...`.
- Mudança de comportamento e atualização do doc correspondente em `docs/` vão no mesmo commit.
- Nunca commitar artefatos de build, APKs, chaves de assinatura (`*.jks`, `*.keystore`) ou bancos SQLite de desenvolvimento.
- Commitar e dar push só quando o usuário pedir. Fora da `main`, crie branch antes.
- `docs/ritmo-design-handoff/` é material de entrada: não editar. Correções e decisões vão nos docs das outras pastas.
