# Movimento

Durações, curvas e feedback de animação do app, e como respeitar a redução de animação do sistema.

Fonte: [DESIGN.md §2.4](../ritmo-design-handoff/DESIGN.md), [tokens.json (motion)](../ritmo-design-handoff/tokens/tokens.json), [components.slint](../ritmo-design-handoff/slint/components.slint)

## Regras

1. Animar só o que a tabela abaixo lista. Sem animação decorativa.
2. Duração e curva vêm de tokens. Hoje `Theme` não tem tokens de movimento; adicioná-los antes de usar (ver Divergências).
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
- No `components.slint`, `animate` aplicado em `CheckCircle` (150 ms), `Toggle` (150 ms no fundo e 180 ms no knob) e `ProgressBar` (250 ms na largura).
- Vibração curta ao concluir um hábito, só se "Vibração ao concluir" estiver ligado em Configurações. É responsabilidade do lado Rust/Android, não do Slint.
- O DESIGN.md não define transição entre telas nem animação de seleção do calendário. Não inventar: sem animação até haver decisão.

## Redução de animação

O DESIGN.md pede respeitar "remover animações" do sistema, se o Slint expuser.

- Primeiro verificar se o Slint 1.19.1 (decisão D9, ver [../decisoes.md](../decisoes.md)) expõe essa preferência. Não verificado.
- Se não expuser, o Rust lê a configuração do Android por JNI (por exemplo, a escala de duração de animação do sistema) e publica um booleano em `Theme`. Proposta, ainda não existe em `Theme`.
- Com a preferência ativa, todas as durações da tabela viram 0 e o sheet aparece sem deslizar. O estado final não muda; só o caminho até ele.
- Confirmar no spike do passo 2.0 ([componentes.md](componentes.md)) que o Slint aceita `duration` dependente de propriedade dentro de `animate`. Se não aceitar, centralizar as animações num componente base que desligue a animação por inteiro.

## Divergências

Vale o DESIGN.md.

1. `tokens.json` tem `motion.default` = 200 ms ease-out, que o DESIGN.md não cita e nenhum componente usa. Não usar sem decisão.
2. O DESIGN.md define check e toggle em 150–180 ms, sem token. O esqueleto usa 150 ms no check e 150 ms/180 ms no toggle. Em aberto: tokenizar (por exemplo, um único valor dentro da faixa).
3. `Theme` não expõe nenhum token de movimento; o esqueleto usa literais (`120ms`, `150ms`, `180ms`, `250ms`).
4. O esqueleto não implementa a entrada do `BottomSheet` (280 ms) nem o fade do scrim.
