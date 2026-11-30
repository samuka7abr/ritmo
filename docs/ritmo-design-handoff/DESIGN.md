# Ritmo · Especificação de design para implementação

App Android de hábitos, metas e rotina. **100% offline**: banco SQLite local, distribuição por APK, sem conta, sem nuvem, sem widgets.
Stack alvo: **Rust + Slint + SQLite**.

Este documento é a fonte da verdade. As telas em `screens/` são a referência visual exata (medidas, textos, cores). Quando os dois divergirem, vale este documento.

---

## 0. Como ler este pacote

| Pasta | Conteúdo | Uso |
|---|---|---|
| `DESIGN.md` | Este documento | Regras, telas, fluxos, comportamento |
| `tokens/tokens.json` | Cores Light/Dark, tipografia, espaçamento, raios, movimento | Fonte dos valores |
| `slint/theme.slint` | `global Theme` com os tokens e enums | Importar em toda tela |
| `slint/components.slint` | Componentes base (botões, check, toggle, anel, linha de hábito, navegação, sheet) | Esqueleto, **não compilado** |
| `sql/schema.sql` | Esquema SQLite sugerido (validado: carrega sem erro) | Ponto de partida das migrations |
| `assets/icons/*.svg` | 45 ícones de traço 24×24, cor `#000` | `Image { colorize: ... }` |
| `assets/logo/*.svg` | Símbolo, lockups, ícone adaptativo, Play Store | Marca |
| `android/res/` | Ícone adaptativo pronto (VectorDrawable + XML) | Copiar para `res/` do APK |
| `screens/*.dc.html` | Fonte das telas do design (HTML + estilos inline) | Consultar medidas e textos |
| `screens/README.md` | Mapa arquivo → tela | |

Medidas em px lógicos, tela de referência com **390 px de largura** (equivale a dp no Android). Margem lateral padrão: 20 px.

---

## 1. Princípios

1. **Registrar com poucos toques.** Tudo que é diário pode ser concluído direto no Dashboard: check, +250 ml, abrir treino.
2. **Estado = forma + cor.** Nenhum estado depende só de cor (concluído tem check, não cumprido tem ×, parcial é meio preenchido, não programado é tracejado).
3. **Um acento só.** Verde para progresso/ação. Cores de categoria apenas em ícones, barras e gráficos.
4. **Sem dados inventados.** Nutriente não informado não vira zero; dia futuro não vira "não cumprido".
5. **Offline e local.** Nada de rede. Backup é exportar/importar arquivo.

---

## 2. Tokens

Valores completos em `tokens/tokens.json` e `slint/theme.slint`. Resumo:

### 2.1 Cores

| Token | Light | Dark | Uso |
|---|---|---|---|
| bg | `#F5F6F3` | `#0D0F0E` | Fundo das telas |
| surface | `#FFFFFF` | `#161917` | Cards |
| surface-2 | `#EEF0EC` | `#1F2321` | Trilhas de progresso, tiles, segmentado |
| sheet | `#F8F9F7` | `#141716` | Bottom sheets |
| line | `#E3E6E1` | `#272C29` | Bordas e divisórias |
| text | `#121613` | `#EDEFEC` | Texto principal |
| text-muted | `#5C635E` | `#9BA39E` | Secundário (passa 4.5:1 nos dois temas) |
| accent | `#0B7A53` | `#3DD68C` | Progresso, ações primárias, concluído |
| on-accent | `#FFFFFF` | `#06140D` | Texto/ícone sobre accent |
| partial | `#A35F00` | `#F2B84B` | Estado parcial |
| missed | `#C2372C` | `#FF7B6E` | Não cumprido, ações destrutivas |
| scrim | `#121613` 45% | `#000` 62% | Fundo de sheets e diálogos |

Categorias (ícone e gráficos): genérico `#0B7A53/#3DD68C`, treino `#D9572B/#FF8A5C`, alimentação `#B97F00/#F2B84B`, hidratação `#2A72CF/#5EA2FF`, leitura `#7C4DE0/#B79CFF`, estudos `#4652C9/#8B95FF`, sono `#56647F/#A5B3CF`. Fundo do quadrado do ícone: a cor com alpha 10% (light) ou 15% (dark).

Macros: proteínas = cor de estudos, carboidratos = cor de alimentação, gorduras = cor de treino, fibras = accent.

### 2.2 Tipografia

- **Space Grotesk** 600: títulos de tela (28), títulos de sheet (22), números grandes (24–34). Tracking −2%.
- **Inter**: seção 17/600, título de card 15/600, corpo 14/400, botão 15/700, legenda 12/400, rótulo em caixa alta 12/700 tracking +8%, micro 11/600.
- Números em listas e horários: `font-variant-numeric: tabular-nums` quando disponível.
- Embutir os `.ttf` (ambas OFL, Google Fonts). Não usar fontes do sistema.

### 2.3 Espaço, raio, tamanho

- Espaços: 4, 8, 12, 16, 20, 24, 28 (entre seções).
- Raios: chip 10, input 14, botão 16, linha de hábito 18, card 22, card hero 24, sheet 28.
- Alvo de toque mínimo **44×44**. Botão principal 52 de altura. Input 46–48. Navegação 88.
- Sombra só no tema claro e só no card hero; no escuro, borda `line`.

### 2.4 Movimento

- Toque em botão: 120 ms ease-out (escurece 12%).
- Check/toggle: 150–180 ms.
- Barras e anéis de progresso: 250 ms ease-out ao mudar valor.
- Bottom sheet: entra de baixo em 280 ms `cubic-bezier(.2,.8,.2,1)`, scrim com fade.
- Conclusão de hábito: check aparece com fade; vibração curta se "Vibração ao concluir" estiver ligado.
- Respeitar "remover animações" do sistema se o Slint expuser.

---

## 3. Componentes

| Componente | Especificação | Em `components.slint` |
|---|---|---|
| Card | surface, borda 1 px line, raio 22, padding 16 | `Card` |
| Botão primário | accent, texto on-accent 15/700, altura 52, raio 16 | `PrimaryButton` |
| Botão secundário | borda line, transparente; variante destrutiva em missed | `SecondaryButton` |
| Botão de ícone | 44×44, raio 14, surface + borda | `IconButton` |
| FAB central (+) | 64×64, raio 22, accent, **borda 4 px na cor bg** (recorte), sobe 30 px acima da barra | `Fab` |
| Check de hábito | círculo 44; vazio = borda 2 px line; feito = accent + check on-accent | `CheckCircle` |
| Checkbox de subtarefa | quadrado 28 raio 9; feito = cor da categoria + check | (variação) |
| Toggle | 52×32, knob 26 | `Toggle` |
| Chip de filtro | altura 36, raio 18; selecionado = fundo text, texto bg | `Chip` |
| Segmentado | trilho surface-2 raio 16, padding 4, item ativo surface (light) / `#2A2F2C` (dark) | `Segmented` |
| Barra de progresso | altura 4–8, trilho surface-2, preenchimento na cor da categoria | `ProgressBar` |
| Anel de progresso | 120/84/40 px, traço 11/8/3, começa no topo, sentido horário, ponta arredondada | `ProgressRing` |
| Linha de hábito | ícone de categoria 40, nome 15/600, subtítulo 12, barra se parcial, check 44 à direita | `HabitRow` |
| Célula de calendário | círculo 38 + anel de seleção 2 px text + ponto "hoje" | `DayCell` |
| Navegação inferior | 5 slots: Início, Calendário, (+), Hábitos, Analytics. Item ativo: pílula accent-soft 56×32 atrás do ícone | `NavBar` |
| Snackbar | altura 52, raio 16, cores invertidas, ação "Desfazer" | `Snackbar` |
| Bottom sheet | scrim + painel raio 28 no topo, alça 40×5 | `BottomSheet` |
| Heatmap | células 15 px (dashboard) ou 10 px (anual), gap 3/2, raio 4/3, 5 níveis | — |

### Estados do calendário (usar em todo lugar)

| Estado | Visual | Quando |
|---|---|---|
| Concluído | círculo accent cheio + check | todos os hábitos programados atingiram a meta ideal (ou conclusão manual) |
| Parcial | borda partial + preenchimento pela metade | algum progresso, mas nem tudo concluído |
| Pendente | só borda 2 px (text-muted) | programado, hoje ou futuro, sem conclusão |
| Não cumprido | fundo missed-soft + borda missed + × | dia passado, programado, abaixo da meta mínima |
| Não programado | borda tracejada line, vazio | o hábito não ocorre naquele dia |

---

## 4. Navegação

```
Barra inferior: Início | Calendário | (+) | Hábitos | Analytics
Cabeçalho das 4 abas principais: botão ⚙ → Configurações
```

| De | Ação | Para |
|---|---|---|
| Qualquer aba | (+) | Sheet "Novo hábito" (tipos + registro rápido) |
| Sheet Novo hábito | toca um tipo | Formulário de hábito (pré-preenchido com o tipo) |
| Sheet Novo hábito | Registro rápido · Refeição | Sheet Nova refeição |
| Sheet Novo hábito | Registro rápido · Água | Tela Hidratação |
| Sheet Novo hábito | Usar template | Hábitos (seção Templates) |
| Dashboard | toca linha de treino | Treino (subtarefas) |
| Dashboard | toca Alimentação / card Nutrição | Alimentação |
| Dashboard | toca Hidratação / card Água | Hidratação |
| Dashboard | toca outro hábito | Detalhe do hábito |
| Dashboard | faixa de 7 dias | Calendário |
| Hábitos | toca item | Detalhe do hábito |
| Hábitos / Detalhe | ⋮ | Sheet Ações do hábito |
| Ações / Detalhe | Excluir | Diálogo de exclusão |
| Detalhe | ✎ | Formulário (modo edição) |
| Alimentação | Adicionar refeição / toca refeição | Sheet Nova refeição (criar/editar) |
| Dashboard (ao concluir o último hábito do dia) | automático | Tela "Dia completo" (uma vez por dia) |

Telas empilhadas (Treino, Alimentação, Hidratação, Detalhe, Configurações, Formulário) **não mostram a barra inferior** e têm seta de voltar. O gesto/botão voltar do Android fecha sheet → diálogo → tela, nessa ordem.

---

## 5. Telas

Referência visual de cada tela em `screens/` (ver `screens/README.md`). Dados fictícios usados no design: hoje = **segunda, 30/11/2026, ~16h40**.

### 5.1 Dashboard (Início)
1. Cabeçalho: data por extenso (12/500 muted) + saudação por período ("Bom dia/Boa tarde/Boa noite", 28 display). ⚙ à direita.
2. Faixa dos últimos 7 dias: letra do dia + anel 40 px com % do dia; hoje = círculo accent cheio.
3. Card resumo: anel 120 com % de hábitos concluídos hoje; "X de Y hábitos"; legenda Concluídos/Pendentes; 3 tiles: **Sequência atual** (dias), **Recorde**, **% últimos 7 dias**.
4. "Hábitos de hoje" + link "Gerenciar". Lista de `HabitRow` dos hábitos programados para hoje, ordenados por horário (sem horário no fim). Subtítulo por tipo:
   - checkbox: horário ou nota ("Após o almoço")
   - subtarefas: "3/5 exercícios · 18:30" + barra
   - quantidade/duração/contador: "12 / 20 páginas" + barra
   - alimentação: "1.480 / 2.400 kcal · 3 refeições" + barra
   - hidratação: "1.750 / 3.000 ml" + barra + botão **+250 ml** inline
   - concluído: nome em text-muted, sem barra
   - bloqueado por dependência: ícone de cadeado no lugar do check e subtítulo "Depois de <hábito>" (não está desenhado; seguir este texto)
5. Dois cards lado a lado: **Água** (litros, "de 3 L · restam X", barra, botões +250/+500) e **Nutrição** (kcal, barras P/C/G).
6. **Consistência**: heatmap estilo GitHub das últimas 16 semanas (colunas = semanas, linhas = dom..sáb), legenda Menos→Mais, "% dos dias com metas cumpridas". Dias futuros tracejados; hoje com contorno.
7. **Taxa semanal**: 7 barras (últimos 7 dias) com % acima; hoje com barra tracejada; variação vs semana anterior.
- Estado vazio: ver 5.13.

### 5.2 Calendário
Segmentado **Dia | Semana | Mês**, navegação ‹ período ›.
- **Mês**: grade dom–sáb, `DayCell` com estado agregado do dia; dias do mês seguinte esmaecidos (55%). Legenda dos 5 estados. Toque seleciona.
- **Semana**: matriz hábito × dia (7 colunas), marcador de 24 px por célula com o estado do hábito naquele dia. Toque no cabeçalho do dia seleciona.
- **Dia**: linha do tempo do dia selecionado.
- Abaixo (todas as visões): card do dia selecionado: título, selo de estado ("Metas cumpridas", "Parcial", "Não cumprido", "Programado"), tiles Hábitos X/Y · Calorias · Água, e lista por horário com ícone, nome, detalhe e status textual. Dia futuro mostra "—" em calorias/água.

### 5.3 Hábitos (gerenciamento)
- Busca por nome/categoria.
- Segmentado **Ativos (n) | Pausados (n) | Arquivados (n)**.
- Chips de categoria (rolagem horizontal) + filtro "Tipo".
- Item: ícone, nome, recorrência ("Semanal · Seg · 18:30"), selo do mecanismo ("Subtarefas · 5"), mini-barras dos últimos 14 dias, taxa de 30 dias, ⋮.
  - Pausados: "Pausado desde 12 nov" + botão **Retomar**. Arquivados: "Arquivado em …" + **Restaurar**, opacidade 80%.
- Seção **Templates**: cards horizontais + "Novo template".

### 5.4 Detalhe do hábito (histórico individual)
Cabeçalho com voltar, ✎ e ⋮. Ícone 60 + nome + descrição + selos (mecanismo, recorrência, categoria). Tiles: taxa de conclusão (variação), sequência atual + recorde, total acumulado, média diária. Gráfico de barras dos últimos 14 dias com linhas tracejadas de **meta mínima** e **meta ideal** (barra cheia ≥ ideal, clara entre mín. e ideal, vermelha abaixo do mínimo). Mapa do mês. Histórico (data, horário do registro, valor, selo Ideal/Mínima/Não cumprido). Resumo da configuração. Ações: Editar, Duplicar, Pausar, Arquivar + "Excluir hábito".

### 5.5 Analytics
Segmentado **Semana | Mês | Ano | Período** (personalizado abre seletor de intervalo). Botão com o intervalo e "comparado a <período anterior>".
- KPIs 2×2: taxa de conclusão, dias perfeitos, streak atual/recorde, hábitos ativos (com variação).
- **Consistência**: heatmap anual em dois blocos de 26 semanas (jan–jun, jul–dez); evolução (linha do período atual + linha tracejada do anterior); melhores dias da semana (barras horizontais, melhor em destaque).
- **Desempenho individual**: lista de hábitos com taxa, frequência "26/30" e barra; cards de metas quantitativas (média vs meta + mini barras).
- **Alimentação**: média diária de kcal, barras diárias com linha de meta (acima da meta na cor de gordura), macros média vs meta, nota de quantos dias cada nutriente foi informado.
- **Hidratação**: média diária, dias com meta cumprida, barras diárias com linha de meta.

### 5.6 Configurações
Aparência (Claro / Escuro / Sistema, com miniatura), Notificações locais (lembretes, resumo do dia 21:00, sequência em risco 20:00, não perturbe 22–07), Unidades (água ml/oz, energia kcal/kJ, peso kg/lb, formato de hora), Preferências (primeiro dia da semana, tela inicial, vibração, sons, confirmar ao desmarcar), Dados locais (tamanho, nº de registros, último backup, Exportar, Importar, Apagar tudo em vermelho). Rodapé: versão + "100% offline".

### 5.7 Sheet "Novo hábito" (botão +)
Título, subtítulo, fechar. Grade 2×4: Genérico, Treino, Alimentação, Hidratação, Leitura, Estudos, Sono, Usar template (cada um com ícone, nome, descrição de uma linha). Seção **Registro rápido**: Refeição, Água.

### 5.8 Formulário de hábito (criar/editar)
Barra: fechar, "Novo hábito / Tipo: X", **Salvar**. Rodapé fixo: **Salvar template** + **Criar hábito**.
1. Ícone grande (cor escolhida) + Nome (obrigatório) + Descrição (opcional).
2. Ícone (6 opções) e Cor (8 swatches, `habit-color-picker`).
3. Categoria (chips).
4. Acompanhamento: Checkbox, Subtarefas, Contador, Duração, Quantidade (cards selecionáveis). Conteúdo condicional:
   - Subtarefas: lista ordenável (alça, número, nome, detalhe, remover), "Adicionar exercício", toggle **Concluir automaticamente** (ligado por padrão).
   - Contador/Duração/Quantidade: valor por registro + unidade.
5. Metas: **mínima** ("mantém a sequência") e **ideal** ("conta como dia perfeito").
6. Recorrência: Diária / Semanal / Mensal; dias da semana (círculos 42) ou dias do mês; horário.
7. Lembretes locais (lista com toggle) + adicionar.
8. Período: início (obrigatório) e término (opcional).
9. Dependências: lista + adicionar, com explicação.
Validação: nome obrigatório; subtarefas ≥ 1 quando o mecanismo for subtarefas; meta mínima ≤ ideal; semanal precisa de ≥ 1 dia.
Pré-preenchimento por tipo: Treino → subtarefas; Hidratação → contador ml, meta 3000; Leitura → quantidade páginas; Estudos → duração min; Sono → duração h; Alimentação → quantidade kcal (alimentado pelas refeições); Genérico → checkbox.

### 5.9 Treino (subtarefas)
Card: anel 84 com "3/5", dia + horário, nome, selo Em andamento/Concluído, barra e "Meta mínima: 4". Lista de exercícios (linha inteira tocável, checkbox 28, nome, detalhe, marcadores de séries). Ao marcar todos → banner "Treino concluído automaticamente" + sequência. Botão **Concluir treino manualmente** (vira "Desfazer conclusão manual"). Observações. Sessões anteriores (data, duração, x/5).

### 5.10 Alimentação
Seletor de data. Card: anel de kcal (consumido/meta), restante, refeições do dia. **Nutrientes registrados**: uma barra por nutriente **que tenha pelo menos um valor no dia**, com nota quando não foi informado em todas as refeições ("Informadas em 2 de 3 refeições. O lanche não entra neste total."). Distribuição (donut P/C/G por kcal: P×4, C×4, G×9). Lista de refeições (horário, nome, descrição, kcal, chips só dos nutrientes informados). Adicionar refeição. Refeições salvas (+ Adicionar com um toque). Últimos 7 dias (barras + linha de meta). Histórico por dia.

### 5.11 Sheet "Nova refeição"
Refeições salvas (chips), Nome, Horário, Nutrientes (Calorias em destaque; Proteínas, Carboidratos, Gorduras, Fibras; todos opcionais, placeholder "Não informado"), "+ Outro nutriente", aviso "Campos vazios não contam como zero…", prévia do total do dia após adicionar, checkbox "Salvar como refeição reutilizável", Cancelar / Adicionar refeição.

### 5.12 Hidratação
Copo visual (preenchimento = % da meta, marcas a 25/50/75%), consumido, %, restante, próximo lembrete. Adição rápida **+100 ml, +250 ml, +500 ml, +1 L** (blocos de 76 px). Quantidade personalizada (numérico) + Adicionar. Snackbar "+250 ml adicionado · Desfazer" após cada adição. Registros de hoje (mais recente no topo) com desfazer por item. Evolução Semana/Mês (média, dias com meta, barras com linha de meta).

### 5.13 Estados especiais
- **Vazio (primeiro uso)**: ilustração de anéis, "Seu primeiro hábito começa aqui", botão Criar primeiro hábito, 3 templates sugeridos, "Sem conta e sem internet".
- **Dia completo**: tela cheia com anéis completos, "Dia completo", "Você concluiu os N hábitos de hoje", sequência dos últimos 7 dias, resumo (treino, água, kcal), Ver resumo do dia / Voltar ao início. Mostrar uma vez por dia, quando o último hábito pendente é concluído.
- **Ações do hábito (sheet)**: Concluir hoje, Pular hoje, Editar, Duplicar, Salvar como template, Ver histórico, Pausar, Arquivar, Excluir (vermelho).
- **Excluir (diálogo)**: explica quantos registros serão apagados e sugere Arquivar. Botões: Excluir definitivamente / Arquivar / Cancelar.
- Listas vazias: Pausados/Arquivados sem itens → texto curto centralizado em text-muted ("Nenhum hábito pausado"). Analytics sem dados no período → KPIs com "—" e texto "Registre alguns dias para ver tendências".

---

## 6. Regras de negócio

### 6.1 Programação
Um hábito está **programado** num dia `d` se: `status = active`, `start_date ≤ d`, (`end_date` nulo ou `d ≤ end_date`) e
- daily: o bit do dia da semana está em `weekdays_mask` (padrão: todos);
- weekly: idem (dias escolhidos);
- monthly: o dia do mês está em `month_days`.
Hábitos pausados não são programados (o período pausado não conta como não cumprido nem quebra sequência).

### 6.2 Progresso e estado de um hábito no dia
`progresso` por mecanismo:
- checkbox: 0 ou 1
- subtarefas: concluídas / total
- contador, duração, quantidade: `habit_log.value`
- hidratação: soma de `water_entry.ml` do dia
- alimentação: soma de kcal das refeições do dia (`meal_nutrient` onde nutrient = 'kcal')

Estado:
1. `manual_done = 1` → **concluído** (conclusão manual sempre vence).
2. `manual_done = 0` → ignora o automático (o usuário desmarcou).
3. `skipped = 1` → **pulado**: fora do cálculo do dia (como não programado).
4. Atingiu meta ideal (ou todas as subtarefas, se `auto_complete`) → **concluído**.
5. Progresso > 0 → **parcial** (e "meta mínima atingida" se ≥ goal_min).
6. Sem progresso: hoje/futuro → **pendente**; passado → **não cumprido**.
7. Não programado → **não programado**.

Para checkbox, meta mínima = ideal = feito.

### 6.3 Dia
- **% do dia** = hábitos concluídos / hábitos programados (pulados fora).
- **Dia com metas cumpridas** (conta para a sequência): todo hábito programado atingiu pelo menos a **meta mínima** (ou foi concluído).
- **Dia perfeito**: todos concluídos (meta ideal).
- Estado agregado no calendário: perfeito → concluído; todos não cumpridos → não cumprido; futuro → pendente; resto → parcial.
- **Sequência atual**: dias consecutivos com metas cumpridas até ontem, **mais hoje se hoje já cumpriu**. Hoje ainda em andamento não quebra a sequência.
- **Recorde**: maior sequência histórica (guardar/atualizar ao fechar cada dia ou recalcular).
- Dia sem nenhum hábito programado não quebra nem soma à sequência.

### 6.4 Subtarefas
- Marcar todas → hábito concluído automaticamente (se `auto_complete`). Desmarcar uma depois → volta a parcial (a menos que haja `manual_done = 1`).
- "Concluir manualmente" grava `manual_done = 1` sem marcar as subtarefas.

### 6.5 Dependências
Um hábito com dependências fica **bloqueado** no dia até todas as dependências estarem concluídas: check desabilitado, cadeado, subtítulo "Depois de X". Impedir ciclos ao salvar. Bloqueio não muda o cálculo de "não cumprido".

### 6.6 Alimentação
- **Nutriente não informado = ausência de linha em `meal_nutrient`.** Nunca gravar 0 para "vazio". Zero digitado pelo usuário é um valor válido.
- Total do dia de um nutriente = soma só das refeições que o informaram. Mostrar o nutriente no resumo se ao menos uma refeição do dia o tiver.
- Se um nutriente foi informado em menos refeições do que o total do dia, mostrar a nota "Informadas em X de Y refeições".
- Médias de período (Analytics) consideram só os dias em que o nutriente foi informado e dizem em quantos dias foi ("Fibras foram registradas em 18 de 30 dias").
- Refeição salva: ao usar, copia nome e nutrientes para a nova refeição (editável).
- Distribuição de macros usa kcal derivadas: P×4, C×4, G×9, sobre a soma das três.
- Unidade kJ: converter só na exibição (1 kcal = 4,184 kJ); armazenar sempre kcal.

### 6.7 Hidratação
- Cada toque = uma linha em `water_entry`. Desfazer = apagar a linha (a última via snackbar ou qualquer uma pela lista).
- Meta cumprida quando soma ≥ meta → hábito de hidratação concluído automaticamente.
- Unidade oz: só na exibição (1 oz = 29,5735 ml).

### 6.8 Pausar, arquivar, excluir, duplicar
- Pausar: some do Dashboard e do calendário a partir de hoje; histórico mantido; Retomar volta ao normal.
- Arquivar: sai das listas e do cálculo dali em diante; histórico continua nas análises de períodos passados; Restaurar volta como ativo.
- Excluir: apaga hábito e registros (cascade). Sempre com o diálogo de confirmação, oferecendo Arquivar.
- Duplicar: cópia da configuração + subtarefas, nome "<nome> (cópia)", sem registros.
- Template: snapshot JSON (configuração + subtarefas) de um ou mais hábitos; "Usar" cria hábitos a partir dele.

### 6.9 Lembretes locais
- Por hábito: horário fixo e/ou "só se ainda estiver pendente".
- Globais: resumo do dia, sequência em risco (só se houver pendentes), não perturbe (suprime tudo na janela).
- Notificação de lembrete: título = nome do hábito; ação "Concluir" quando for checkbox.
- Precisam funcionar com o app fechado (ver §8).

### 6.10 Backup
Exportar = cópia do arquivo SQLite (ou dump JSON) para um local escolhido pelo usuário (seletor de arquivos do Android). Importar = substituir após confirmação. "Apagar todos os dados" pede confirmação digitada ou dupla.

---

## 7. Dados fictícios (para popular o app em desenvolvimento)

Hoje: seg 30/11/2026.

| Hábito | Tipo / mecanismo | Programação | Meta | Hoje |
|---|---|---|---|---|
| Meditação | genérico / checkbox | diário 07:00 | — | feito |
| Sono | sono / duração | diário, registro 06:30 | mín. 7h · ideal 8h | 7h05 (mínima) |
| Estudos · Inglês | estudos / duração | seg–sex 08:00 | 45 min | 45 min |
| Creatina | genérico / checkbox | diário 13:00 | — | feito |
| Upper Body | treino / subtarefas | seg 18:30 | mín. 4 de 5 | 3/5 |
| Lower Body | treino / subtarefas (6) | qua 18:30 | | |
| Full Body | treino / subtarefas (7) | sex 18:30 | | |
| Alimentação | alimentação / quantidade kcal | diário | 2.400 kcal | 1.480 |
| Hidratação | hidratação / contador ml | diário, lembrete a cada 2h | 3.000 ml | 1.750 |
| Leitura | leitura / quantidade páginas | diário 21:30 | mín. 10 · ideal 20 | 20 |

Upper Body: Supino reto 4×10 60 kg; Supino inclinado 3×12 22 kg; Remada curvada 4×10 50 kg; Desenvolvimento 3×12 18 kg; Rosca direta 3×12 14 kg (3 primeiros feitos).
Refeições de hoje: Café da manhã 07:40 (420 kcal, P26 C38 G18 F5); Almoço 12:30 (720 kcal, P52 C88 G16 F13); Lanche 16:00 (340 kcal, P20 C39 G10, **sem fibras**). Metas: 2.400 kcal, P160, C270, G75, F30.
Água hoje: 07:30 500, 09:45 250, 12:40 500, 15:10 250, 16:20 250.
Pausados: Corrida 5 km, Diário de gratidão. Arquivados: Duolingo, Jejum 16h, Sem telas após 22h.
Sequência atual 12, recorde 34.

---

## 8. Notas para Rust + Slint + Android

- **Tema**: `Theme.dark` é definido pelo Rust a partir de `setting.theme`. Para "Sistema", ler o modo do Android (o Slint expõe o esquema de cores do sistema em versões recentes; se não, consultar `Configuration.uiMode` via JNI) e reagir a mudanças.
- **Fontes**: importar os `.ttf` no arquivo `.slint` raiz e usar `Theme.font-display` / `Theme.font-body`.
- **Ícones**: SVGs de traço com cor `#000`; usar `Image { source: @image-url(...); colorize: <cor>; }`. Tamanhos: 20 (listas), 22 (navegação), 16–18 (inline).
- **Anel de progresso**: `ProgressRing` usa `Path` com arco calculado. Se a versão do Slint tiver `stroke-line-cap`, usar `round`.
- **Bordas seguras**: respeitar barra de status e barra de gestos (insets) no topo e embaixo; a barra inferior de 88 px fica acima da área de gestos.
- **Voltar**: tratar o botão/gesto voltar do Android para fechar sheet → diálogo → tela empilhada.
- **Notificações e alarmes locais**: não são do Slint. Exigem `AlarmManager`/`NotificationManager` via JNI (ou um pequeno módulo Java/Kotlin no APK) e permissão `POST_NOTIFICATIONS` (Android 13+). Reagendar no boot (`RECEIVE_BOOT_COMPLETED`).
- **Datas**: trabalhar com data local do aparelho (`chrono::Local`). Virada do dia: recalcular o Dashboard quando o app volta ao primeiro plano.
- **Performance**: pré-calcular agregados diários (view ou tabela de cache) para heatmap anual e Analytics; não varrer todos os logs a cada render.
- **Ícone do app**: copiar `android/res/drawable/*.xml` e `android/res/mipmap-anydpi-v26/*.xml` para o `res/` do APK e apontar `android:icon="@mipmap/ic_launcher"` e `android:roundIcon="@mipmap/ic_launcher_round"`. Para Android < 8, gerar PNGs a partir de `assets/logo/playstore-512.svg`.
- **Lockups com texto** (`assets/logo/lockup-*.svg`) usam a fonte Space Grotesk; converter o texto em curvas antes de usar fora do app.

---

## 9. Ordem sugerida de implementação

1. Banco (`schema.sql` + migrations), modelo de domínio e cálculo de estado/progresso/sequência (§6) com testes unitários.
2. `Theme` + fontes + ícones + componentes base.
3. Navegação (abas, telas empilhadas, sheets, voltar).
4. Dashboard com dados reais (seed do §7).
5. Sheet (+) e Formulário de hábito (criar/editar).
6. Treino, Hidratação, Alimentação + Nova refeição.
7. Hábitos (gerenciamento), Detalhe, Ações, Exclusão.
8. Calendário (mês, semana, dia).
9. Analytics.
10. Configurações, backup, lembretes locais, estados vazio e "Dia completo".

### Critérios de aceite gerais
- Light e Dark idênticos em layout, só trocando tokens.
- Nenhum alvo de toque menor que 44×44.
- Nutriente vazio nunca aparece como 0 nem entra em total/média.
- Desfazer água e desmarcar hábito atualizam Dashboard, anel, barra e sequência imediatamente.
- App funciona em modo avião do primeiro ao último fluxo.
