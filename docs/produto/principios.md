# Princípios de produto

Os cinco princípios do design, escritos como regras que quem implementa deve seguir e verificar.

Fonte: [DESIGN.md §1](../ritmo-design-handoff/DESIGN.md), com os critérios de aceite do §9.

## 1. Registrar com poucos toques

Tudo que é diário pode ser concluído direto no Dashboard: check, +250 ml, abrir treino.

Regras:

- Toda ação diária de registro deve estar disponível no Dashboard, sem navegar entre telas: concluir hábito, adicionar água (+250 ml e +500 ml no card e +250 ml inline na linha de Hidratação) e abrir Treino, Alimentação e Hidratação a partir da lista.
- Toda ação que altera registro deve poder ser desfeita no ato: snackbar "Desfazer" após adicionar água, e desmarcar o check do hábito.
- Nunca peça confirmação para desmarcar um hábito, a menos que a configuração `confirm.uncheck` esteja ligada (padrão: desligada).
- Em telas de lista, a linha inteira é o alvo de toque quando a ação principal for marcar (exemplo: exercício do Treino).
- Nenhum alvo de toque menor que 44×44 px. Botão principal com 52 de altura.
- Formulários só pedem o que é obrigatório: nome no hábito; nenhum nutriente na refeição. O resto tem padrão ou é opcional.
- Registro rápido de Refeição e Água deve ficar no sheet do botão (+), sem passar pelo formulário de hábito. Exceção: se o hábito `food` ou `water` ainda não existe, o registro rápido abre a criação dele pré-preenchida (água: 3.000 ml), porque há no máximo um de cada tipo (decisão D4, ver [decisoes](../decisoes.md)).

Verificação: desfazer água e desmarcar hábito atualizam Dashboard, anel, barra e sequência imediatamente.

## 2. Estado = forma + cor

Nenhum estado pode depender só de cor.

| Estado | Forma (obrigatória) | Cor |
|---|---|---|
| Concluído | Círculo cheio com check | `accent` |
| Parcial | Círculo meio preenchido | `partial` |
| Pendente | Borda de 2 px, sem preenchimento | `text-muted` |
| Não cumprido | Círculo com × | `missed` (fundo `missed-soft`) |
| Não programado | Borda tracejada, vazio | `line` |

Regras:

- Use esta tabela em todo lugar que mostre estado de dia ou de hábito: Dashboard, Calendário, Detalhe, histórico.
- Gráficos e selos que dependem de cor também precisam de texto ou de linha de referência: o histórico do hábito traz o selo escrito Ideal, Mínima ou Não cumprido; o gráfico de 14 dias traz linhas tracejadas de meta mínima e ideal.
- Dia futuro e hoje no heatmap se distinguem por forma (tracejado e contorno), não só por tom.
- Hábito bloqueado por dependência mostra cadeado e o texto "Depois de <hábito>", não só check esmaecido.
- Texto secundário usa `text-muted`, que já passa 4.5:1 nos dois temas. Não crie tons mais claros para texto.

Detalhes dos valores em [tokens/tokens.json](../ritmo-design-handoff/tokens/tokens.json). O estado agregado do dia é definido em [dia e sequência](../dominio/dia-e-sequencia.md).

## 3. Um acento só

Verde (`accent`) é a única cor de progresso e de ação.

Regras:

- Botão primário, check concluído, anel e barra de progresso do Dashboard usam `accent`.
- Cores de categoria aparecem só em ícones, barras e gráficos. Nunca em botão, texto corrido ou fundo de tela.
- `missed` serve para não cumprido e ações destrutivas (Excluir, Apagar tudo). Nunca como decoração.
- Macros usam as cores fixas do design (proteínas, carboidratos, gorduras, fibras). Não introduza cor nova.
- Sombra só no tema claro e só no card hero. No tema escuro, use a borda `line`.
- Toda cor, fonte, espaço e raio vem de `Theme` (ver [tokens.json](../ritmo-design-handoff/tokens/tokens.json)). Nunca escreva hex solto nas telas.
- Light e Dark têm layout idêntico; só trocam os tokens.

## 4. Sem dados inventados

O app nunca mostra nem grava um valor que o usuário não informou.

Regras:

- Nutriente não informado é ausência de linha em `meal_nutrient`. Nunca grave 0 para "vazio". Zero digitado pelo usuário é um valor válido e deve ser gravado.
- No domínio, valor opcional é `Option`. Nunca converta `None` em 0 para somar, comparar ou exibir. Na tela, mostre "Não informado" no campo e "—" no resumo.
- Total e média de um nutriente consideram só as refeições (ou dias) em que ele foi informado, e a tela diz em quantas ("Informadas em 2 de 3 refeições", "registradas em 18 de 30 dias").
- Dia futuro nunca é "não cumprido": é pendente (hábito programado) ou não programado. Calorias e água de dia futuro aparecem como "—".
- Dia sem hábito programado é neutro (visual de não programado), mostra "—" no percentual e não conta para a sequência nem a quebra, nem entra em denominador algum: taxa, dias perfeitos, heatmap (decisão D8, ver [decisoes](../decisoes.md)).
- Hábito pausado não gera "não cumprido" no período pausado, e o arquivado continua nas análises dos períodos em que esteve ativo: o status é guardado por período (decisão D1, ver [decisoes](../decisoes.md)). Hábito pulado sai do cálculo do dia.
- Não crie linhas de registro com valores padrão para dias sem interação. Sem linha significa nada registrado.
- Período sem dados em Analytics mostra "—" nos KPIs e o texto "Registre alguns dias para ver tendências", nunca zeros.
- Seed de desenvolvimento ([seed](../dados/seed.md)) nunca entra em build de release.

Verificação: nutriente vazio nunca aparece como 0 nem entra em total ou média.

## 5. Offline e local

Nada de rede. Backup é exportar e importar arquivo.

Regras:

- O `AndroidManifest` não declara a permissão `INTERNET`. Nenhuma dependência pode exigir rede, telemetria ou serviço remoto.
- Fontes (Inter e Space Grotesk) e ícones são embutidos no APK. Nunca baixar em tempo de execução nem usar fonte do sistema.
- Todos os dados ficam no banco SQLite local, no armazenamento interno do app.
- Exportar e importar usam o seletor de arquivos do Android, escolhido pelo usuário. Importar substitui os dados só depois de confirmação. Apagar todos os dados exige confirmação digitada ou dupla. Ver [backup](../dominio/backup.md).
- Lembretes e alarmes são locais e funcionam com o app fechado ([lembretes](../dominio/lembretes.md), [android](../arquitetura/android.md)).
- O app inteiro, do primeiro ao último fluxo, deve funcionar em modo avião.

## Critérios de aceite gerais (DESIGN.md §9)

- Light e Dark idênticos em layout, só trocando tokens.
- Nenhum alvo de toque menor que 44×44.
- Nutriente vazio nunca aparece como 0 nem entra em total ou média.
- Desfazer água e desmarcar hábito atualizam Dashboard, anel, barra e sequência imediatamente.
- App funciona em modo avião do primeiro ao último fluxo.
