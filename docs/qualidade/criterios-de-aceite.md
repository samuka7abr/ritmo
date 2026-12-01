# Critérios de aceite

Checklist que toda entrega deve passar antes de ser considerada pronta.

Fonte: [DESIGN.md §9 "Critérios de aceite gerais"](../ritmo-design-handoff/DESIGN.md) e [§1 Princípios](../ritmo-design-handoff/DESIGN.md).

## Gerais (toda tela)

- [ ] Light e Dark idênticos em layout, mudando só tokens.
- [ ] Nenhum alvo de toque menor que 44×44.
- [ ] Nenhum hex, fonte ou raio solto: tudo via `Theme`.
- [ ] Nenhum estado comunicado só por cor (check, ×, meio preenchido, tracejado).
- [ ] Funciona em modo avião. Nenhuma chamada de rede no app inteiro.
- [ ] Botão/gesto voltar fecha sheet → diálogo → tela, nessa ordem.
- [ ] Insets de status bar e barra de gestos respeitados.
- [ ] Textos e ordem dos elementos conferidos com o `.dc.html` da tela.

## Dados e regras

- [ ] Nutriente vazio nunca aparece como 0 nem entra em total ou média.
- [ ] Dia futuro nunca aparece como "não cumprido".
- [ ] Período pausado não conta como não cumprido nem quebra sequência.
- [ ] Desfazer água e desmarcar hábito atualizam Dashboard, anel, barra e sequência imediatamente.
- [ ] Unidades alternativas (oz, kJ, lb) só na exibição; banco em ml/kcal.

## Código

- [ ] `cargo fmt`, `cargo clippy -D warnings` e `cargo test` passando.
- [ ] Regras de domínio novas ou alteradas com teste unitário.
- [ ] Docs em `docs/` atualizados se o comportamento mudou.
