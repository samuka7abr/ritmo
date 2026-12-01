# Design system do Ritmo

Índice da pasta e as regras de ouro que valem para toda tela e todo componente.

Fonte: [DESIGN.md §1–§3](../ritmo-design-handoff/DESIGN.md), [README do handoff](../ritmo-design-handoff/README.md), [decisoes.md](../decisoes.md) (D2, D8, D10–D13)

## Índice

| Arquivo | Conteúdo |
|---|---|
| [tokens.md](tokens.md) | Onde ficam os tokens, nomes, como o Rust controla `Theme.dark`, regra de uso de cada família |
| [tipografia-e-icones.md](tipografia-e-icones.md) | Fontes, escala, ícones SVG, marca e logo |
| [componentes.md](componentes.md) | Catálogo e API real dos componentes de `ui/`, resultado do spike do Slint 1.19.1, pendências e decisões provisórias |
| [estados-visuais.md](estados-visuais.md) | Os 5 estados do calendário/hábito, o dia neutro e o bloqueado |
| [movimento.md](movimento.md) | Durações, easings e redução de animação |
| [acessibilidade.md](acessibilidade.md) | Toque mínimo, contraste, estado sem depender de cor, insets |

## Regras de ouro

1. **Nunca hex solto em tela.** Toda cor, fonte, espaço, raio, tamanho e duração vem de `Theme` (espelho de `tokens.json`). Isso vale para componentes também. Se faltar um token, adicione-o a `Theme` e a [tokens.md](tokens.md) antes de usar (o `tokens.json` do handoff é somente leitura). Nenhum componente ou tela lê `Theme.dark` para escolher cor.
2. **Um acento só.** Verde (`accent`) é a única cor de progresso, ação primária e concluído. Cores de categoria aparecem só em ícones, barras de progresso e gráficos (exceções em [tokens.md](tokens.md)). Nunca use cor de categoria como botão, link ou fundo de card.
3. **Estado = forma + cor.** Nenhum estado é comunicado só por cor: concluído tem check, não cumprido tem ×, parcial é meio preenchido, pendente é só borda, não programado (e o dia neutro) é tracejado. Ver [estados-visuais.md](estados-visuais.md).
4. **Light e Dark idênticos em layout.** Os dois temas diferem apenas nos valores dos tokens. Nenhuma tela ramifica estrutura, tamanho ou posição por tema.

## Ordem de precedência

[`decisoes.md`](../decisoes.md) vence o `DESIGN.md` nos pontos que toca (são pedido explícito do usuário). Depois, `DESIGN.md` vence `tokens.json`, que vence `theme.slint`, que vence `components.slint` (esqueleto). As telas `screens/*.dc.html` são referência de medida e texto, abaixo de todos os anteriores. Divergências encontradas estão na seção "Divergências" de cada arquivo desta pasta.

Onde uma decisão muda o DESIGN.md, os arquivos desta pasta citam "(decisão Dn, ver [../decisoes.md](../decisoes.md))".

## Divergências e lacunas: resumo

| Assunto | Onde |
|---|---|
| Tokens que existem só em `Theme` (handoff é somente leitura), como `segmented-active`; sombra do FAB; raio 12 fora da escala; sombra fora do card hero; cartões do "Dia completo" | [tokens.md](tokens.md) |
| Escala tipográfica (13/600, 14/700, 12/600), peso do rótulo da navegação, espessura de traço dos ícones, cor do cadeado | [tipografia-e-icones.md](tipografia-e-icones.md) |
| Altura do segmentado; pendências do spike (Android, comparação com os `.dc.html`); decisões provisórias da onda 1 | [componentes.md](componentes.md) |
| Célula do mês sem meio preenchimento e com borda de pendente errada, "pulado" sem visual, cor do cadeado | [estados-visuais.md](estados-visuais.md) |
| Token `default` 200 ms sem uso, 150–180 ms sem token | [movimento.md](movimento.md) |
| Alvos abaixo de 44 (chip, +250 ml, toggle, círculos de dia 42) | [acessibilidade.md](acessibilidade.md) |

## Pendências fora do design

- O spike do passo 2.0 do [fluxo de trabalho](../convencoes/fluxo-de-trabalho.md) foi feito: `ui/theme.slint` e `ui/components/` compilam com Slint 1.19.1 e têm galeria (`cargo run -p ritmo-ui --example gallery`). Resultado e pendências (Android, comparação com os `.dc.html`) em [componentes.md](componentes.md). O `components.slint` do handoff continua sendo só o esqueleto original.
- Imagens de referência das telas (`screens/png/`) não foram exportadas.
