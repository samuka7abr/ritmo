# Fluxo de trabalho

Como uma tarefa de implementação anda do pedido até o commit.

Fonte: [DESIGN.md §9](../ritmo-design-handoff/DESIGN.md) e [README do handoff](../ritmo-design-handoff/README.md).

## Antes de escrever código

1. Leia [`../decisoes.md`](../decisoes.md) (D1–D14) inteiro. É leitura obrigatória antes de implementar qualquer coisa: as decisões valem sobre o `DESIGN.md` nos pontos que tocam.
2. Leia a regra de domínio e a spec de tela envolvidas ([`../dominio/`](../dominio/README.md), [`../telas/`](../telas/README.md)).
3. Para medidas e textos exatos, abra o `.dc.html` da tela em [`../ritmo-design-handoff/screens/`](../ritmo-design-handoff/screens/README.md).
4. Se a regra estiver ambígua ou listada em "Em aberto", pergunte ao usuário antes de decidir. Não invente comportamento.

## Ordem de implementação

Siga esta ordem. Não pule etapa sem pedido explícito do usuário.

1. Banco (`schema.sql` + migrations), modelo de domínio e cálculo de estado, progresso e sequência, com testes unitários.
2. `Theme`, fontes, ícones e componentes base.
   - **Passo 2.0, spike do Slint 1.19.1 (antes de qualquer tela):** compile `theme.slint` e `components.slint` com o Slint 1.19.1 (decisão D10), corrija o que quebrar e renderize cada componente em Light e Dark. No mesmo spike, confirme: se `stroke-dash-array` existe na 1.19.1 (senão, SVG de anel tracejado com `colorize`), se a fonte variável distingue os pesos 400, 600 e 700 (senão, fontes estáticas, decisão D13) e se `duration` de `animate` aceita expressão. Registre o resultado em [`../design-system/componentes.md`](../design-system/componentes.md) e remova os pontos resolvidos.
3. Navegação: abas, telas empilhadas, sheets, voltar.
4. Dashboard com dados reais (seed de [`../dados/seed.md`](../dados/seed.md)).
5. Sheet (+) e formulário de hábito (criar e editar).
6. Treino, Hidratação, Alimentação e Nova refeição.
7. Hábitos (gerenciamento), Detalhe, Ações, Exclusão.
8. Calendário (mês, semana, dia).
9. Analytics.
10. Configurações, backup, lembretes locais, estado vazio e "Dia completo".

## Durante

- Uma tela por vez. Termine, verifique e só então passe para a próxima.
- Regra de negócio nova ou alterada: teste primeiro na camada de domínio, depois a UI.
- Mudança de schema: sempre por migration nova ([`../dados/banco.md`](../dados/banco.md)).

## Quando o código divergir dos docs

Os docs descrevem o comportamento esperado. Se a implementação precisar divergir (limitação do Slint, do Android, decisão do usuário), atualize o doc correspondente no mesmo commit e registre o motivo. Doc desatualizado é bug.

## Antes de dar por concluído

- Build e testes passando (veja [`testes.md`](testes.md)).
- Critérios de [`../qualidade/criterios-de-aceite.md`](../qualidade/criterios-de-aceite.md) aplicáveis à tela conferidos.
- Light e Dark conferidos.
