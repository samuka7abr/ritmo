# Movimento

Durações, curvas e feedback de animação do app, e como respeitar a redução de animação do sistema.

Fonte: [DESIGN.md §2.4](../ritmo-design-handoff/DESIGN.md), [tokens.json (motion)](../ritmo-design-handoff/tokens/tokens.json), [components.slint](../ritmo-design-handoff/slint/components.slint)

## Regras

1. Animar só o que a tabela abaixo lista. Sem animação decorativa.
2. A duração vem de tokens (`Theme.motion-*`, ver abaixo). A curva fica literal em cada `animate`: o Slint 1.19.1 não expõe propriedade do tipo `easing` na API pública.
3. Nenhuma animação pode atrasar o registro: o estado muda na hora e a animação só acompanha (DESIGN.md §9: desfazer e desmarcar atualizam a tela imediatamente).
4. Respeitar a configuração do sistema de remover animações (ver abaixo).

## Tabela

| Onde | Duração | Curva | Token (`tokens.json`) |
|---|---|---|---|
| Toque em botão (escurece 12%) | 120 ms | ease-out | `fast` |
| Check e toggle | 150–180 ms | não especificada (esqueleto usa ease-out) | sem token |
| Barras e anéis de progresso ao mudar valor | 250 ms | ease-out | `progress` |
| Bottom sheet entra de baixo | 280 ms | `cubic-bezier(.2,.8,.2,1)` | `sheet` |
| Scrim do sheet | fade, duração não especificada | não especificada | sem token |
| Conclusão de hábito | check aparece com fade | não especificada | sem token |

- Botão primário: no toque, o fundo vira `accent.darker(0.12)` em 120 ms. Botão secundário: fundo `surface-2` no toque (esqueleto).
- Tokens em `Theme`: `motion-fast` 120 ms, `motion-progress` 250 ms, `motion-sheet` 280 ms, `motion-control` 160 ms (**[PROVISÓRIO](../pendencias.md#motion-control):** valor único para check, toggle e demais controles, dentro da faixa 150–180 ms) e `motion-default` 200 ms (sem uso). Todos viram 0 com `Theme.reduce-motion`.
- Em `ui/components/`: `animate` em botões (fundo, `motion-fast`), `CheckCircle`, `SubtaskCheckbox`, `Toggle`, `Segmented` (`motion-control`), `ProgressBar` e `ProgressRing` (`motion-progress`) e `BottomSheet` (`motion-sheet`, `cubic-bezier(.2,.8,.2,1)`, com fade do scrim). O diálogo de confirmação não anima.
- Vibração curta ao concluir um hábito, só se "Vibração ao concluir" estiver ligado em Configurações. É responsabilidade do lado Rust/Android, não do Slint.
- O DESIGN.md não define transição entre telas nem animação de seleção do calendário. Não inventar: sem animação até haver decisão.

## Redução de animação

O DESIGN.md pede respeitar "remover animações" do sistema, se o Slint expuser.

- O Slint 1.19.1 não tem propriedade de janela para a preferência de redução de animação do sistema (nenhuma no `Window`). O Rust lê a configuração do Android por JNI (por exemplo, a escala de duração de animação do sistema) e publica o booleano em `Theme.reduce-motion` (`in-out`, existe desde a onda 1). A leitura via JNI ainda não existe.
- Com `reduce-motion` ligado, todas as durações `Theme.motion-*` viram 0 e o sheet aparece sem deslizar. O estado final não muda; só o caminho até ele.
- **Confirmado no spike** ([componentes.md](componentes.md)): `duration` de `animate` aceita expressão e é reavaliada em tempo de execução (com `Theme.reduce-motion` ligado a sonda saltou direto ao valor final; desligado, animou 300 ms). Não foi preciso um componente base que desligue a animação.

## Divergências

Vale o DESIGN.md.

1. `tokens.json` tem `motion.default` = 200 ms ease-out, que o DESIGN.md não cita e nenhum componente usa. Não usar sem decisão.
2. O DESIGN.md define check e toggle em 150–180 ms, sem token. **[PROVISÓRIO](../pendencias.md#motion-control):** `motion-control` = 160 ms. Em aberto: confirmar.
3. O fade do scrim do sheet não tem duração no DESIGN.md. **[PROVISÓRIO](../pendencias.md#motion-control):** a mesma do sheet (`motion-sheet`, 280 ms).
