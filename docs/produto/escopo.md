# Escopo do produto

Define o que o Ritmo é, o que está dentro e fora do escopo, e os tipos e mecanismos de hábito suportados.

Fonte: [DESIGN.md §0, §1, §4, §5](../ritmo-design-handoff/DESIGN.md). O [briefing original](briefing-original.md) é registro histórico; em caso de conflito vale o DESIGN.md.

## O que o Ritmo é

App Android de hábitos, metas e rotina pessoal. Funciona 100% offline: banco SQLite no aparelho, distribuição por APK, uma pessoa por instalação. Stack: Rust + Slint + SQLite (ver [stack](../arquitetura/stack.md)). Versão mínima: Android 8 (API 26), decisão D9 (ver [decisoes](../decisoes.md)).

O idioma da interface é português do Brasil. Todos os textos do design estão em pt-BR; internacionalização não está prevista.

## Dentro do escopo

| Área | O que entrega | Referência |
|---|---|---|
| Dashboard | Percentual do dia, sequência, recorde, taxa semanal, lista de hábitos do dia com registro direto, cards de água e nutrição, heatmap de 16 semanas, gráfico de taxa semanal | DESIGN.md §5.1 |
| Calendário | Visões Dia, Semana e Mês, com o estado de cada dia e o detalhe do dia selecionado | §5.2 |
| Hábitos | Lista de ativos, pausados e arquivados, busca, filtros, templates | §5.3 |
| Detalhe do hábito | Histórico individual, metas, ações (editar, duplicar, pausar, arquivar, excluir) | §5.4 |
| Analytics | Consistência, desempenho individual, alimentação e hidratação por semana, mês, ano ou período | §5.5 |
| Configurações | Tema, notificações locais, unidades, preferências, dados locais | §5.6 |
| Criação | Sheet do botão (+), formulário de hábito (criar e editar), salvar como template | §5.7, §5.8 |
| Treino | Hábito com subtarefas, conclusão automática e manual | §5.9 |
| Alimentação | Refeições, nutrientes opcionais, metas, refeições salvas, histórico | §5.10, §5.11 |
| Hidratação | Registro rápido e personalizado, desfazer, evolução | §5.12 |
| Estados especiais | Vazio (primeiro uso), Dia completo, Ações do hábito, Excluir | §5.13 |
| Lembretes locais | Notificações com o app fechado, resumo do dia, sequência em risco, não perturbar | §6.9 |
| Backup | Exportar e importar arquivo; apagar todos os dados | §6.10 |

## Fora do escopo

Nada desta tabela deve ser implementado, esboçado ou preparado "para depois".

| Item | Consequência para quem implementa |
|---|---|
| Autenticação, conta, perfil | Nenhuma tela de login e nenhum identificador de usuário no banco |
| Nuvem e servidor | Nenhum backend, nenhuma API própria |
| Sincronização (entre aparelhos ou com serviços externos) | Backup é só arquivo escolhido pelo usuário (ver [backup](../dominio/backup.md)) |
| Widgets Android | Nenhum `AppWidgetProvider` |
| Rede de qualquer tipo | O `AndroidManifest` não declara `INTERNET`. Nenhuma dependência que abra socket, faça telemetria, relatório de falha remoto, verificação de atualização ou carregue fonte ou imagem remota |
| Instalação por loja ou atualização pelo próprio app | A distribuição é por APK. O ícone de 512 px da Play Store existe só como ativo de marca |
| Backend e infraestrutura | O briefing pede explicitamente que não sejam desenvolvidos |

Regra geral: o que não está no DESIGN.md está fora do escopo até haver decisão registrada. Antes de adicionar recurso, tela ou permissão novos, atualize este arquivo.

## Tipos de hábito (7)

O tipo é escolhido no sheet do botão (+) e pré-preenche o formulário. Mecanismo e categoria continuam editáveis: o próprio design traz hábitos de treino com mecanismo de duração (Corrida 5 km) e de estudos com contador (Duolingo).

| Tipo | Chave (`habit.kind`) | Pré-preenchimento do formulário |
|---|---|---|
| Genérico | `generic` | Checkbox |
| Treino | `workout` | Subtarefas |
| Alimentação | `food` | Quantidade em kcal, alimentada pelas refeições |
| Hidratação | `water` | Contador em ml, meta 3000 |
| Leitura | `reading` | Quantidade em páginas |
| Estudos | `study` | Duração em min |
| Sono | `sleep` | Duração em h |

Os tipos Alimentação e Hidratação têm progresso derivado de registros próprios (`meal_nutrient` e `water_entry`), não de `habit_log.value`. Ver [banco](../dados/banco.md) e [estado do hábito](../dominio/estado-do-habito.md).

Pode haver no máximo um hábito `water` e um `food` (decisão D4, ver [decisoes](../decisoes.md)). O sheet (+) também oferece Registro rápido de Refeição e de Água e a opção Usar template. Eles não criam um tipo novo; se o hábito `food` ou `water` ainda não existe, o Registro rápido abre a criação dele pré-preenchida (água: 3.000 ml). A meta de kcal do hábito de alimentação vem de `nutrition_goal` (decisão D5).

## Mecanismos de acompanhamento (5)

| Mecanismo | Chave (`habit.tracking`) | Progresso do dia |
|---|---|---|
| Checkbox | `checkbox` | 0 ou 1. Meta mínima = ideal = feito |
| Subtarefas | `subtasks` | Concluídas / total |
| Contador | `counter` | Valor acumulado no dia, com unidade |
| Duração | `duration` | Valor acumulado no dia, com unidade de tempo |
| Quantidade | `quantity` | Valor acumulado no dia, com unidade |

Contador, Duração e Quantidade usam valor por registro mais unidade (DESIGN.md §5.8). As regras de cálculo estão em [estado do hábito](../dominio/estado-do-habito.md) e [subtarefas e dependências](../dominio/subtarefas-e-dependencias.md).

## Três eixos independentes

`kind` (tipo), `tracking` (mecanismo) e `category` (categoria, usada em cor e ícone) são campos separados em `habit`. Nunca deduza um a partir do outro no código.

## Não especificado no handoff

Decidir e registrar aqui antes de implementar:

- Orientação e telas grandes: o design cobre só retrato em 390 px de largura.
