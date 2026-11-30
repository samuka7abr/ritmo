# Componentes

Catálogo dos componentes base do design, com especificação e nome em `components.slint`, mais os pontos a verificar no esqueleto Slint.

Fonte: [DESIGN.md §3](../ritmo-design-handoff/DESIGN.md), [slint/components.slint](../ritmo-design-handoff/slint/components.slint), [slint/theme.slint](../ritmo-design-handoff/slint/theme.slint), [screens/Components.dc.html](../ritmo-design-handoff/screens/Components.dc.html), [screens/NavBar.dc.html](../ritmo-design-handoff/screens/NavBar.dc.html)

> **`components.slint` é um ESQUELETO NÃO COMPILADO.** Foi escrito a partir do design sem passar por compilador. Antes de construir qualquer tela em cima dele, compile-o contra a versão do Slint do projeto, corrija o que falhar e renderize cada componente em Light e Dark. A seção "Pontos a verificar no esqueleto" lista o que provavelmente falha. Ela vem de leitura estática, não de compilação.

## Regras

1. Componente recebe dados por propriedades e devolve eventos por `callback`. Não acessa banco, não calcula estado de hábito, não conhece regra de negócio.
2. Toda cor, fonte, raio, espaço, tamanho e duração vem de `Theme` ([tokens.md](tokens.md)). Nenhum hex, nenhuma família de fonte literal.
3. Estado do componente que também existe no modelo (feito, ligado, aba ativa) tem dono único: o Rust. O componente reflete e avisa; não guarda cópia própria (ver ponto 17 em "Pontos a verificar no esqueleto").
4. Alvo de toque mínimo 44×44 ([acessibilidade.md](acessibilidade.md)).
5. Mesmo visual em Light e Dark; só os tokens mudam.
6. Componente novo só depois de checar esta tabela e as telas em `screens/`.

## Catálogo

| Componente | Especificação (DESIGN.md §3) | Slint | API no esqueleto |
|---|---|---|---|
| Card | `surface`, borda 1 px `line`, raio 22, padding 16 | `Card` | Sem props. Padding fica por conta de quem usa. |
| Botão primário | `accent`, texto `on-accent` 15/700, altura 52, raio 16 | `PrimaryButton` | `text`, `enabled`, `clicked` |
| Botão secundário | Borda `line`, transparente. Variante destrutiva em `missed` | `SecondaryButton` | `text`, `destructive`, `clicked` |
| Botão de ícone | 44×44, raio 14, `surface` + borda | `IconButton` | `icon`, `accessible-label`, `clicked` |
| FAB central (+) | 64×64, raio 22, `accent`, **borda 4 px na cor `bg`** (recorte), sobe 30 px acima da barra | `Fab` | `clicked` |
| Check de hábito | Círculo 44. Vazio: borda 2 px `line`. Feito: `accent` + check `on-accent`. Toque = conclusão manual | `CheckCircle` | `checked` (in-out), `toggled(bool)` |
| Checkbox de subtarefa | Quadrado 28, raio 9. Feito: cor da categoria + check | sem componente | Criar como variação |
| Toggle | 52×32, knob 26 | `Toggle` | `on` (in-out), `changed(bool)` |
| Chip de filtro | Altura 36, raio 18. Selecionado: fundo `text`, texto `bg` | `Chip` | `text`, `selected`, `dot`, `clicked` |
| Segmentado | Trilho `surface-2`, raio 16, padding 4. Item ativo `surface` (Light) ou `#2A2F2C` (Dark) | `Segmented` | `options`, `current` (in-out), `changed(int)` |
| Barra de progresso | Altura 4–8, trilho `surface-2`, preenchimento na cor da categoria | `ProgressBar` | `value` (0..1), `tint` |
| Anel de progresso | 120/84/40 px, traço 11/8/3, começa no topo, sentido horário, ponta arredondada | `ProgressRing` | `value` (0..1), `thickness`, `tint`, `track` |
| Linha de hábito | Ícone de categoria 40, nome 15/600, subtítulo 12, barra se parcial, check 44 à direita | `HabitRow` | `name`, `subtitle`, `category`, `icon`, `progress`, `show-quick-add`, `quick-add-label`, `done`; `opened`, `toggled`, `quick-add` |
| Célula de calendário | Círculo 38 + anel de seleção 2 px `text` + ponto "hoje" | `DayCell` | `day`, `status`, `selected`, `today`, `outside-month`, `clicked` |
| Navegação inferior | 5 slots: Início, Calendário, (+), Hábitos, Analytics. Ativo: pílula `accent-soft` 56×32 atrás do ícone | `NavBar` | `active` (`Tab`), `navigate(Tab)`, `create()` |
| Snackbar | Altura 52, raio 16, cores invertidas, ação "Desfazer" | `Snackbar` | `message`, `action`, `action-clicked` |
| Bottom sheet | Scrim + painel com raio 28 no topo, alça 40×5 | `BottomSheet` | `sheet-height`, `dismissed`, `@children` |
| Heatmap | Células 15 px (dashboard) ou 10 px (anual), gap 3/2, raio 4/3, 5 níveis | sem componente | Usar `Theme.heatmap` |

Auxiliares no `components.slint`, fora do §3: `Icon` (imagem tingida, 20×20), `CategoryIcon` (quadrado 40, raio 12, fundo `category-soft`, ícone 20), `NavItem` (interno ao `NavBar`) e o enum `Tab { dashboard, calendar, habits, analytics }`.

Usados nas telas e sem componente no esqueleto: campo de texto, tile de métrica, selo, diálogo de confirmação, checkbox de subtarefa, heatmap, variação bloqueada da linha de hábito.

### Notas por componente

- **Check de hábito:** vazio usa borda `line`, não `text-muted`. Estado bloqueado (cadeado, desabilitado) ainda não existe ([estados-visuais.md](estados-visuais.md)).
- **FAB:** o recorte de 4 px na cor `bg` é obrigatório. Em Slint a borda é desenhada dentro do retângulo (confirmar), então `border-width: 4px` com `border-color: Theme.bg` reproduz o recorte do design.
- **Chip:** o ponto de 8 px colorido (categoria) é opcional.
- **Anel:** tamanhos 120/84/40 com traço 11/8/3. O esqueleto assume 120 e 11 por padrão; os outros tamanhos passam `width`, `height` e `thickness`.
- **Linha de hábito:** a barra só aparece quando 0 < progresso < 1 e o hábito não está concluído. Concluído: nome em `text-muted`, sem barra. O botão inline "+250 ml" só em hidratação e some quando concluído.
- **Navegação:** altura 88 sem contar insets. Item ativo em `accent`, inativo em `text-muted`, rótulo 11 px.
- **Bottom sheet:** o painel não fecha ao tocar dentro; só o scrim fecha. Voltar do Android fecha sheet, depois diálogo, depois tela.

## Pontos a verificar no esqueleto

Lista de trechos de `components.slint` e `theme.slint` que provavelmente não compilam, usam API a confirmar ou diferem do design. **Não foram corrigidos.** Linhas referem-se ao arquivo do handoff.

### Provável erro de compilação

1. **`IconButton`, linhas 95 e 104:** declara `in property <string> accessible-label;` e depois `accessible-label: root.accessible-label;`. O nome colide com a propriedade embutida `accessible-label` e o binding aponta para si mesmo. Remover a propriedade própria e deixar quem usa preencher `accessible-label` direto, ou renomear (ex.: `label`).
2. **`x`/`y` em filhos de layout:** `Chip` (linha 221, ponto com `y:`), `HabitRow` (linha 363, `CategoryIcon { y: ... }`, e linha 392, botão +250 ml com `y: ...`). O Slint não aceita posição manual em filho direto de `HorizontalLayout`/`VerticalLayout`; o layout já define `x` e `y`. Usar `alignment`, ou envolver o elemento num `Rectangle`.
3. **`callback changed(...)`** em `Toggle` (linha 176) e `Segmented` (linha 239): `changed` tem sentido próprio no Slint recente (`changed <propriedade> => { }`, observador de propriedade). Pode conflitar na leitura do compilador. Renomear (ex.: `toggled`, `selected`).

### API a confirmar na versão do projeto

4. **Fontes (`theme.slint` linhas 10–12):** `import "...ttf"` registra a fonte, mas fonte variável pode não distinguir os pesos 400/600/700 no renderizador. Testar e, se necessário, usar `.ttf` estáticos por peso ([tipografia-e-icones.md](tipografia-e-icones.md)).
5. **`font-family` ausente:** só `PrimaryButton` e `SecondaryButton` declaram `font-family: Theme.font-body`. `Chip`, `Segmented`, `DayCell`, `NavItem`, `Snackbar` e os `Text` de `HabitRow` usariam a fonte padrão do sistema, o que o design proíbe. Definir a família padrão na janela (propriedade `default-font-family` do `Window`, a confirmar) ou em cada `Text`.
6. **`ProgressRing` (linhas 292–327):** confirmar (a) que `stroke-width` do `Path` não é escalado pela `viewbox`, senão trilho e arco desalinham, pois o cálculo de `r` assume traço em px; (b) que `commands` aceita string dinâmica com `\{...}`; (c) `stroke-line-cap: round`, deixado em comentário: o DESIGN.md pede ponta arredondada, então ativar se a versão tiver. Arco quase completo é limitado a 0,9999 para evitar arco degenerado; conferir o visual em 100%.
7. **`accessible-role`:** `switch` (Toggle) e `tab` (NavItem) e `accessible-checked` podem não existir em versões mais antigas. Confirmar também se o backend Android repassa ao TalkBack.
8. **`drop-shadow-*`:** aceita uma sombra por elemento. O `shadow-card` do design tem duas camadas; aproximar. No `Segmented` (linhas 249–250) a sombra está sempre declarada com blur 0 no estado inativo; conferir que não gera artefato.
9. **`Color.darker(0.12)` e `with-alpha`:** existem em Slint 1.x, mas conferir se `darker(0.12)` reproduz o "escurece 12%" do design.
10. **`text: root.day` (DayCell, linha 445):** `int` para `string` sem conversão explícita. Mais seguro: `text: "\{root.day}"`.
11. **`animate`:** confirmar se `duration` aceita expressão (necessário para redução de animação, [movimento.md](movimento.md)).
12. **Texto:** `letter-spacing` no `Text` (tracking −2% e +8% da escala), caixa alta e algarismos tabulares não aparecem no esqueleto; confirmar suporte na versão.
13. **Caminhos de `@image-url` e `import`:** são relativos ao arquivo `.slint` e assumem `slint/` e `assets/` lado a lado (`../assets/icons/...`). Ajustar ao layout do projeto e ao `build.rs`.
14. **Nomes próprios que podem colidir com embutidos:** `enabled`, `text`, `icon`, `on`. Se o compilador reclamar de duplicata, renomear.
15. **Bordas tracejadas:** o Slint não tem borda tracejada nativa até onde se sabe, e o design exige tracejado em "não programado" e nos dias futuros do heatmap. Verificar; alternativas: compor segmentos num `Path` ou usar SVG pré-desenhado.
16. **`theme.slint`:** `heatmap` como `<[color]>` dentro de operador ternário (linhas 58–60). Provavelmente ok; confirmar. O restante (propriedades `out` derivadas de `dark`, funções `public pure`) parece válido.

### Comportamento que diverge do design

17. **Estado duplicado:** `CheckCircle`, `Toggle`, `Segmented` e `NavBar` alteram a própria propriedade ao tocar (`root.checked = !root.checked`, etc.). Quando o pai liga a propriedade por expressão, a atribuição interna sobrescreve o binding, e o estado da UI pode divergir do banco (por exemplo, hábito bloqueado ou conclusão que o domínio recusa). Preferir propriedade `in` + `callback`, com o Rust devolvendo o novo valor.
18. **`DayCell` (417–474):** só desenha número; sem meio preenchimento no parcial, sem tracejado em não programado, sem check/×; pendente com borda `line` em vez de `text-muted`. Ver [estados-visuais.md](estados-visuais.md).
19. **`Segmented` (248–250):** `#2A2F2C` e `#12161319` fixos e leitura de `Theme.dark` dentro do componente. Quebra a regra de ouro 1. Precisa de token.
20. **`Fab` (125–127):** brilho com `accent` a 0.28 nos dois temas, contra a regra de sombra só no card hero ([tokens.md](tokens.md)).
21. **`NavBar` (519–542):** (a) os 5 slots podem ter larguras diferentes; o `Rectangle` do FAB não tem largura preferida igual à dos `NavItem` e o HTML usa 5 colunas iguais; definir `horizontal-stretch: 1` e largura preferida 0 em todos; (b) o `Fab` com `y: -30px` extrapola o `NavBar`, então confirmar desenho por cima do conteúdo e recebimento de toque, sem `clip` em ancestrais; (c) altura fixa em `Theme.nav-height`, sem inset da barra de gestos.
22. **`BottomSheet` (582–608):** sem animação de entrada (280 ms) nem fade do scrim, sem estado aberto/fechado, altura fixa 600, sem inset inferior e sem tratamento do botão voltar.
23. **Alvos de toque:** `Chip` (36), botão +250 ml (36) e `Toggle` (32) têm `TouchArea` do tamanho do visual, abaixo de 44 ([acessibilidade.md](acessibilidade.md)).
24. **`HabitRow`:** sem variação bloqueada (cadeado, check desabilitado, "Depois de X"); sem rótulos de acessibilidade.
25. **Literais:** o esqueleto usa `px` e `ms` literais (`12px`, `14px`, `16px`, `150ms`...) em vez de `Theme`, porque `theme.slint` não tem todos os tokens ([tokens.md](tokens.md)). Migrar ao validar.
26. **`Snackbar`:** sem temporizador, posição ou inset; largura da ação fixa em 100 px.

### Procedimento de validação sugerido

1. Compilar `theme.slint` e `components.slint` na versão do Slint do projeto, com o `build.rs` do projeto.
2. Corrigir os erros dos itens 1 a 3 e o que mais o compilador apontar.
3. Montar uma tela de teste com todos os componentes, em Light e Dark, e comparar com `screens/Components.dc.html` e `screens/NavBar.dc.html`.
4. Registrar neste arquivo o que mudou e remover os pontos já resolvidos.

## Divergências

Vale o DESIGN.md.

1. **Altura de botão:** DESIGN.md 52 (e `components.slint`); `Components.dc.html` desenha botões de 48. Usar 52.
2. **Altura do segmentado:** o DESIGN.md só dá raio 16 e padding 4. `components.slint` usa 48. As telas Calendário, Hábitos e Analytics usam itens de 40 (total 48); `Components.dc.html` mostra itens de 38. Usar 48.
3. **Altura de input:** ver [tokens.md](tokens.md).
4. **Sombra do FAB e do segmentado:** ver [tokens.md](tokens.md).
5. **Fonte 13/600** em Chip, Segmented e DayCell: ver [tipografia-e-icones.md](tipografia-e-icones.md).
