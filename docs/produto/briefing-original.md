# Briefing original

Prompt usado para gerar o design do Ritmo (pacote em [`../ritmo-design-handoff/`](../ritmo-design-handoff/)). Registro histórico: as regras operacionais estão nas outras pastas de `docs/`. Se algo aqui contradizer o `DESIGN.md`, vale o `DESIGN.md`, que refinou este pedido.

---

Crie o design completo de um aplicativo mobile Android de gerenciamento de hábitos, metas e acompanhamento de rotina pessoal (Habit Tracker).

O aplicativo será **100% offline**, com banco de dados local no próprio dispositivo e distribuição via APK. Não haverá autenticação, serviços em nuvem, sincronização externa ou widgets Android.

## 1. Identidade visual

- Design minimalista, moderno e sofisticado.
- Suporte completo aos modos Light e Dark.
- Interface limpa, intuitiva e com hierarquia visual bem definida.
- Cards compactos, indicadores de progresso, gráficos e microinterações.
- Consistência visual entre todas as telas.
- Priorização da experiência mobile e da facilidade de registrar atividades com poucos toques.

## 2. Navegação principal

A navegação inferior deverá conter:

- Dashboard;
- Calendário;
- Botão central (+) para criação;
- Hábitos;
- Analytics.

As configurações gerais do aplicativo deverão ser acessíveis pelo cabeçalho.

## 3. Dashboard

A tela inicial deverá oferecer uma visão rápida do dia e do desempenho geral do usuário.

- Percentual de conclusão dos hábitos diários;
- Quantidade de hábitos concluídos e pendentes;
- Sequência atual de dias com metas cumpridas;
- Recorde de consistência;
- Taxa de conclusão semanal;
- Lista interativa dos hábitos do dia;
- Resumo nutricional diário;
- Progresso da meta de hidratação;
- Calendário de consistência no estilo GitHub;
- Indicadores circulares e barras de progresso.

O usuário deverá conseguir registrar e concluir atividades diretamente pelo dashboard, sem precisar navegar entre várias telas.

## 4. Criação de hábitos

Toda criação deverá partir de um único botão central (+), que abrirá uma interface de seleção do tipo de hábito.

### Tipos de hábitos

- Genérico;
- Treino;
- Alimentação;
- Hidratação;
- Leitura;
- Estudos;
- Sono.

Os hábitos poderão utilizar diferentes mecanismos de acompanhamento:

- Checkbox;
- Subtarefas;
- Contador;
- Duração;
- Quantidade.

### Configurações

- Nome;
- Descrição;
- Ícone;
- Cor;
- Categoria;
- Data de início e término (opcional);
- Dias específicos da semana;
- Frequência diária, semanal ou mensal;
- Horário;
- Lembretes locais;
- Meta mínima e meta ideal;
- Dependências entre tarefas;
- Subtarefas personalizadas.

## 5. Treinos e hábitos com subtarefas

O usuário poderá criar hábitos compostos por múltiplas subtarefas.

Por exemplo:

**Upper Body — Segunda-feira**

- Supino reto;
- Supino inclinado;
- Remada curvada;
- Desenvolvimento;
- Rosca direta.

Cada exercício poderá ser marcado individualmente.

O hábito principal será concluído automaticamente quando todas as subtarefas forem concluídas. Também deverá ser possível concluir o hábito principal manualmente.

Exibir indicadores de progresso, como 3/5 exercícios concluídos, acompanhados de uma barra de progresso.

## 6. Alimentação e acompanhamento nutricional

Permitir o registro de múltiplas refeições ao longo do dia.

Cada refeição poderá conter:

- Nome;
- Horário;
- Calorias;
- Proteínas;
- Carboidratos;
- Gorduras;
- Fibras;
- Outros nutrientes opcionais.

Os campos nutricionais deverão ser opcionais. Nutrientes não informados não deverão ser contabilizados como zero nem considerados nos totais diários.

As métricas deverão ser exibidas dinamicamente conforme os nutrientes registrados.

Disponibilizar:

- Meta calórica diária;
- Metas individuais de macronutrientes;
- Resumo nutricional;
- Histórico de refeições;
- Refeições salvas e reutilizáveis;
- Distribuição de macronutrientes;
- Evolução do consumo nutricional.

## 7. Hidratação

Criar uma interface de acompanhamento do consumo diário de água.

- Meta diária personalizável;
- Indicador visual de progresso;
- Quantidade consumida e restante;
- Botões de adição rápida: +100 ml, +250 ml, +500 ml e +1 L;
- Adição de quantidade personalizada;
- Histórico de consumo;
- Possibilidade de desfazer registros;
- Evolução semanal e mensal.

## 8. Calendário

Disponibilizar três visualizações:

- Diária;
- Semanal;
- Mensal.

O calendário deverá apresentar os hábitos programados e seus respectivos estados:

- Concluído;
- Parcialmente concluído;
- Pendente;
- Não cumprido;
- Não programado.

Permitir selecionar qualquer data para visualizar seus hábitos, refeições, hidratação e progresso.

## 9. Gerenciamento de hábitos

Criar uma tela dedicada ao gerenciamento dos hábitos cadastrados.

- Hábitos ativos;
- Hábitos pausados;
- Hábitos arquivados;
- Edição e exclusão;
- Duplicação de hábitos;
- Filtros por categoria e tipo;
- Configuração de recorrência;
- Templates reutilizáveis;
- Histórico individual de desempenho.

## 10. Analytics

Criar um dashboard analítico com filtros por semana, mês, ano e período personalizado.

### Consistência

- Heatmap anual estilo GitHub;
- Taxa de conclusão de hábitos;
- Dias com todas as metas cumpridas;
- Streak atual e recorde;
- Comparação entre períodos;
- Evolução da consistência;
- Dias da semana com melhor desempenho.

### Desempenho individual

- Taxa de conclusão por hábito;
- Histórico de execução;
- Frequência de cumprimento;
- Evolução de metas quantitativas.

### Alimentação

- Evolução do consumo calórico;
- Média diária de calorias;
- Evolução dos macronutrientes registrados;
- Comparação entre consumo e metas.

### Hidratação

- Média diária de consumo;
- Frequência de cumprimento da meta;
- Evolução histórica.

## 11. Configurações

- Tema Light, Dark ou padrão do sistema;
- Configuração de notificações locais;
- Unidades de medida;
- Preferências gerais;
- Gerenciamento dos dados locais.

## 12. Entrega do design

Crie todas as telas necessárias para representar os fluxos completos do aplicativo, incluindo telas principais, formulários, modais, bottom sheets, estados vazios, estados de conclusão e componentes reutilizáveis.

Apresente as interfaces nos modos Light e Dark, mantendo uma identidade visual consistente.

Utilize dados fictícios realistas para demonstrar o funcionamento dos dashboards, gráficos, calendários e hábitos.

O resultado deverá representar um aplicativo Android moderno, minimalista, funcional e visualmente refinado, pronto para servir como referência para a implementação.

Não desenvolva o backend ou a infraestrutura. Concentre-se no design, na experiência do usuário e nos fluxos de interação entre as telas.
