# Ritmo

App Android de hábitos, metas e rotina pessoal. **100% offline**: SQLite local, distribuição por APK, sem conta, sem nuvem, sem sync, sem widgets. Stack: **Rust + Slint + SQLite**.

Este arquivo é o ponto de entrada. As regras do projeto ficam em [`docs/`](docs/README.md), separadas por assunto. Leia o doc da área antes de mexer nela.

## Regras inegociáveis

1. **Nada de rede.** Nenhuma dependência, chamada ou permissão de internet. Backup é exportar/importar arquivo.
2. **Nutriente não informado é ausência, nunca 0.** Não grava linha, não entra em total nem média. Zero digitado é válido.
3. **Regra de negócio mora no domínio puro** (sem UI, sem SQL, sem relógio), com teste unitário. O `.slint` só exibe.
4. **Nenhum valor visual solto.** Cor, fonte, espaço e raio sempre via `Theme`/tokens. Light e Dark mudam só tokens.
5. **Estado = forma + cor.** Nenhum estado comunicado só por cor. Alvo de toque mínimo 44×44.
6. **Unidade canônica no banco** (ml, kcal). oz, kJ e lb só na exibição.
7. **Schema muda só por migration nova.** Nunca editar migration aplicada.
8. **Não invente comportamento.** Ambiguidade ou item "Em aberto" nos docs → pergunte ao usuário.
9. **Commits só pela skill `/commit`**, nunca `git commit` direto. Commitar só quando pedido.
10. **`docs/ritmo-design-handoff/` é somente leitura.** É o material original do design.

## Onde está cada regra

| Preciso de… | Vá em |
|---|---|
| Escopo, o que está fora, princípios | [`docs/produto/`](docs/produto/) |
| Stack, camadas, Android/JNI, performance | [`docs/arquitetura/`](docs/arquitetura/) |
| Tabelas, invariantes, migrations, seed | [`docs/dados/`](docs/dados/) |
| Regras de negócio (estado, sequência, alimentação, água…) | [`docs/dominio/`](docs/dominio/README.md) |
| Tokens, componentes, estados visuais, acessibilidade | [`docs/design-system/`](docs/design-system/README.md) |
| Spec de cada tela e navegação | [`docs/telas/`](docs/telas/README.md) |
| Código Rust/Slint, testes, git, ordem de trabalho | [`docs/convencoes/`](docs/convencoes/) |
| Checklist de entrega | [`docs/qualidade/criterios-de-aceite.md`](docs/qualidade/criterios-de-aceite.md) |
| Decisões tomadas que ajustam o handoff (D1–D13) | [`docs/decisoes.md`](docs/decisoes.md) |
| Decisões em aberto (perguntar antes de implementar) | [`docs/pendencias.md`](docs/pendencias.md) |
| Design original (medidas, textos, assets) | [`docs/ritmo-design-handoff/`](docs/ritmo-design-handoff/README.md) |

## Precedência em caso de conflito

1. Pedido explícito do usuário, incluindo o registrado em [`docs/decisoes.md`](docs/decisoes.md).
2. `docs/ritmo-design-handoff/DESIGN.md` (fonte da verdade do design).
3. Docs temáticos em `docs/`.
4. `screens/*.dc.html` (referência visual: medidas e textos).

Ao encontrar conflito, siga a precedência e corrija o doc temático no mesmo commit.

## Como trabalhar

- Siga a ordem de implementação de [`docs/convencoes/fluxo-de-trabalho.md`](docs/convencoes/fluxo-de-trabalho.md). Uma tela por vez.
- Antes de concluir: `cargo fmt`, `cargo clippy --all-targets -- -D warnings`, `cargo test` e o checklist de [`criterios-de-aceite.md`](docs/qualidade/criterios-de-aceite.md).
- Mudou comportamento? Atualize o doc correspondente junto. Doc desatualizado é bug.
