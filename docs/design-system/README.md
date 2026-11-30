# Design system do Ritmo

Índice da pasta e as regras de ouro que valem para toda tela e todo componente.

Fonte: [DESIGN.md §1–§3](../ritmo-design-handoff/DESIGN.md), [README do handoff](../ritmo-design-handoff/README.md)

## Índice

| Arquivo | Conteúdo |
|---|---|
| [tokens.md](tokens.md) | Onde ficam os tokens, nomes, como o Rust controla `Theme.dark`, regra de uso de cada família |
| [tipografia-e-icones.md](tipografia-e-icones.md) | Fontes, escala, ícones SVG, marca e logo |
| [componentes.md](componentes.md) | Catálogo de componentes, nome em `components.slint`, pontos a verificar no esqueleto |
| [estados-visuais.md](estados-visuais.md) | Os 5 estados do calendário/hábito e o bloqueado |
| [movimento.md](movimento.md) | Durações, easings e redução de animação |
| [acessibilidade.md](acessibilidade.md) | Toque mínimo, contraste, estado sem depender de cor, insets |

## Regras de ouro

1. **Nunca hex solto em tela.** Toda cor, fonte, espaço, raio, tamanho e duração vem de `Theme` (espelho de `tokens.json`). Isso vale para componentes também. Se faltar um token, adicione-o a `tokens.json` e a `Theme` antes de usar. Nenhum componente ou tela lê `Theme.dark` para escolher cor.
2. **Um acento só.** Verde (`accent`) é a única cor de progresso, ação primária e concluído. Cores de categoria aparecem só em ícones, barras de progresso e gráficos (exceções em [tokens.md](tokens.md)). Nunca use cor de categoria como botão, link ou fundo de card.
3. **Estado = forma + cor.** Nenhum estado é comunicado só por cor: concluído tem check, não cumprido tem ×, parcial é meio preenchido, pendente é só borda, não programado é tracejado. Ver [estados-visuais.md](estados-visuais.md).
4. **Light e Dark idênticos em layout.** Os dois temas diferem apenas nos valores dos tokens. Nenhuma tela ramifica estrutura, tamanho ou posição por tema.

## Ordem de precedência

`DESIGN.md` vence `tokens.json`, que vence `theme.slint`, que vence `components.slint` (esqueleto). As telas `screens/*.dc.html` são referência de medida e texto, abaixo de todos os anteriores. Divergências encontradas estão na seção "Divergências" de cada arquivo desta pasta.

## Divergências e lacunas: resumo

| Assunto | Onde |
|---|---|
| Tokens de `tokens.json` ausentes em `theme.slint`; valores fora dos tokens (`#2A2F2C`, sombra do FAB, azul do bloco de água); raio 12 fora da escala; sombra fora do card hero | [tokens.md](tokens.md) |
| Escala tipográfica (13/600, 14/700, 12/600), tracking do título de sheet, peso do rótulo da navegação, espessura de traço dos ícones, cadeado ausente | [tipografia-e-icones.md](tipografia-e-icones.md) |
| Alturas de botão e input, `components.slint` com literais e sem `font-family` | [componentes.md](componentes.md) |
| Célula do mês sem meio preenchimento, borda de pendente, "não cumprido" em §3 vs §6.2, "pulado" sem visual | [estados-visuais.md](estados-visuais.md) |
| Token `default` 200 ms sem uso, 150–180 ms sem token | [movimento.md](movimento.md) |
| Alvos abaixo de 44 (chip, +250 ml, toggle, círculos de dia 42) | [acessibilidade.md](acessibilidade.md) |

## Pendências fora do design

- Fontes `.ttf` de Inter e Space Grotesk (OFL, Google Fonts) ainda não estão no repositório. Baixar para `assets/fonts/` do projeto (detalhes em [tipografia-e-icones.md](tipografia-e-icones.md)).
- `components.slint` é esqueleto não compilado. Validar antes de construir telas (ver [componentes.md](componentes.md)).
- Não existe ícone de cadeado em `assets/icons/`, mas o hábito bloqueado exige um.
- Imagens de referência das telas (`screens/png/`) não foram exportadas.
