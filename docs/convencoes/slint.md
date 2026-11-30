# Convenções de Slint

Regras para os arquivos `.slint` da interface.

Fonte: [DESIGN.md §2, §3, §8](../ritmo-design-handoff/DESIGN.md), [`slint/`](../ritmo-design-handoff/slint/).

## Tema e valores

- Toda cor, fonte, espaço e raio vem de `Theme` (origem: [`theme.slint`](../ritmo-design-handoff/slint/theme.slint)). Nunca hex, tamanho de fonte ou raio solto numa tela.
- Token novo: adicione em `tokens.json` e no `Theme` juntos, nas duas variantes (Light e Dark). Detalhes em [`../design-system/tokens.md`](../design-system/tokens.md).
- `Theme.dark` é controlado pelo Rust. A UI não decide o tema sozinha.

## Componentes

- Telas são montadas com os componentes base de [`../design-system/componentes.md`](../design-system/componentes.md). Antes de criar um componente novo, verifique se um existente com uma propriedade resolve.
- O `components.slint` do handoff é esqueleto não compilado. Ao trazê-lo para o projeto, compile, corrija contra a versão do Slint usada e só então construa telas em cima.
- Estados visuais (concluído, parcial etc.) sempre pelos mesmos componentes, conforme [`../design-system/estados-visuais.md`](../design-system/estados-visuais.md).

## Lógica

- `.slint` não contém regra de negócio. Percentuais, estados, sequência e totais chegam calculados do Rust. A UI só exibe e emite callbacks.
- Callbacks com nomes de intenção (`toggle-habit(id)`, `add-water(ml)`), não de gesto (`clicked-row-3`).

## Ícones e fontes

- Ícones: `Image { source: @image-url(...); colorize: Theme.<cor>; }`. Veja [`../design-system/tipografia-e-icones.md`](../design-system/tipografia-e-icones.md).
- Fontes embutidas (Inter, Space Grotesk), importadas no `.slint` raiz. Nunca fonte do sistema.

## Layout

- Largura de referência 390 px lógicos, margem lateral 20.
- Alvo de toque mínimo 44×44 ([`../design-system/acessibilidade.md`](../design-system/acessibilidade.md)).
- Respeitar insets de status bar e barra de gestos ([`../arquitetura/android.md`](../arquitetura/android.md)).
