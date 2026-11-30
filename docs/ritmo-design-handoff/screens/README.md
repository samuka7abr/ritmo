# Fontes das telas

Cada arquivo é uma tela do design em HTML com estilos inline, no formato do canvas de design (`.dc.html`). Não é código para portar: use para ler **medidas, espaçamentos, textos e a ordem dos elementos**.

Como ler:
- `{{c.xxx}}` é uma cor do tema. O mapa de cada nome está no método `theme(d)` no `<script>` do fim do arquivo (`d = true` é o Dark) e equivale aos tokens de `tokens/tokens.json`.
- `<sc-for list=...>` é um laço, `<sc-if value=...>` é condicional, `<dc-import name="X">` insere o componente do arquivo `X.dc.html`.
- O `renderVals()` no fim de cada arquivo contém os dados fictícios e a lógica de exemplo (ex.: como o percentual do dia é calculado).
- Toda tela tem um prop `dark`; as versões Dark do canvas são estas mesmas telas com `dark = true`.

| Arquivo | Tela | DESIGN.md |
|---|---|---|
| `Main.dc.html` | Dashboard (Início) | §5.1 |
| `Calendar.dc.html` | Calendário: prop/estado `view` = `month`, `week`, `day` | §5.2 |
| `Habits.dc.html` | Hábitos: Ativos / Pausados / Arquivados, filtros, templates | §5.3 |
| `HabitDetail.dc.html` | Detalhe e histórico individual (exemplo: Leitura) | §5.4 |
| `Analytics.dc.html` | Analytics | §5.5 |
| `Settings.dc.html` | Configurações | §5.6 |
| `CreateSheet.dc.html` | Sheet do botão (+) | §5.7 |
| `HabitForm.dc.html` | Formulário de hábito | §5.8 |
| `Workout.dc.html` | Treino com subtarefas | §5.9 |
| `Nutrition.dc.html` | Alimentação | §5.10 |
| `MealSheet.dc.html` | Sheet Nova refeição | §5.11 |
| `Hydration.dc.html` | Hidratação | §5.12 |
| `HabitMenu.dc.html` | Sheet Ações do hábito | §5.13 |
| `EmptyState.dc.html` | Estado vazio (primeiro uso) | §5.13 |
| `DayComplete.dc.html` | Dia completo | §5.13 |
| `ConfirmDelete.dc.html` | Diálogo Excluir hábito | §5.13 |
| `NavBar.dc.html` | Navegação inferior | §3 |
| `Components.dc.html` | Quadro de componentes e tokens | §2, §3 |
| `LogoMark.dc.html` | Símbolo da marca (geometria) | README da logo |
| `LogoVersoes.dc.html` | Versões da logo, construção, área de proteção | |
| `LogoIcone.dc.html` | Ícone do app: zona segura, máscaras, tamanhos, temático, splash | |

Para comparação visual, exporte imagens das telas pelo canvas de design e coloque em `screens/png/` com o mesmo nome do arquivo.
