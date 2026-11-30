# Integração com o Android

Regras para tudo que o Ritmo precisa do sistema Android e que não é Slint nem Rust puro: tema, insets, botão voltar, notificações e alarmes, datas, ícone e arquivos.

Fonte: [DESIGN.md §8](../ritmo-design-handoff/DESIGN.md), com §2.4, §4, §6.9 e §6.10. Ícone em [android/res](../ritmo-design-handoff/android/res/mipmap-anydpi-v26/ic_launcher.xml) no handoff.

O que é "a decidir" aqui depende de escolhas ainda abertas em [stack](stack.md).

## Tema do sistema

- `Theme.dark` é definido pelo Rust a partir de `setting.theme` (`light`, `dark` ou `system`).
- Com `system`, ler o modo do Android e reagir a mudanças enquanto o app estiver aberto. Se a versão escolhida do Slint expuser o esquema de cores do sistema, usar isso; senão, ler `Configuration.uiMode` por JNI.
- O app pode estar em um tema diferente do sistema (usuário escolheu Escuro com o sistema Claro). A cor dos ícones da barra de status e da barra de gestos deve acompanhar o tema do app, não o do sistema, para não ficar ilegível. Aplicar por JNI.
- Light e Dark têm o mesmo layout; só trocam os tokens ([principios](../produto/principios.md)).

## Insets e bordas seguras

- Respeitar a barra de status no topo e a barra de gestos embaixo.
- A barra de navegação inferior (88 px) fica acima da área de gestos. O FAB sobe 30 px acima da barra.
- Telas empilhadas (sem barra inferior), sheets e diálogos também respeitam o inset inferior: botões fixos no rodapé (formulário, sheet de refeição) nunca ficam sob a barra de gestos.
- A partir do Android 15 o sistema impõe desenho de borda a borda para apps com `targetSdk` 35 ou superior. Tratar insets não é opcional.
- Se o Slint da versão escolhida não expuser os insets, obtê-los por JNI (`WindowInsets`) e entregá-los ao `.slint` por propriedades.

## Botão voltar

O botão e o gesto de voltar fecham, nesta ordem: sheet, diálogo, tela empilhada (DESIGN.md §4, §8).

- O Rust mantém a pilha de navegação (abas, telas empilhadas, sheet e diálogo abertos) como única fonte da verdade. O evento de voltar remove o topo da pilha.
- Se a pilha tiver algo a fechar, o app consome o evento. Se estiver em uma aba principal sem nada aberto, o comportamento não está definido no handoff. A decidir; o padrão do Android é entregar o evento ao sistema.
- A decidir: como o Slint e `android-activity` da versão escolhida entregam o evento de voltar. Verificar se chega ao Rust; se não, tratar na Activity por JNI.

## Notificações e alarmes

Não são do Slint. Exigem `AlarmManager` e `NotificationManager` por JNI, ou um pequeno módulo Java ou Kotlin no APK.

### O que o app deve agendar (DESIGN.md §6.9)

| Origem | Comportamento |
|---|---|
| Lembrete por hábito (`reminder`) | Horário fixo e, se `only_if_pending`, só dispara com o hábito ainda pendente no dia. Título = nome do hábito. Ação "Concluir" quando o hábito for checkbox |
| Resumo do dia (`notify.daily_summary`) | Horário global |
| Sequência em risco (`notify.streak_risk`) | Só se houver hábito pendente |
| Não perturbe (`notify.dnd`) | Suprime todas as notificações dentro da janela |

Todos precisam funcionar com o app fechado. O Rust decide o que agendar a partir do domínio ([lembretes](../dominio/lembretes.md)); a ponte só agenda e exibe.

### Permissões e componentes no manifest

| Item | Regra |
|---|---|
| `POST_NOTIFICATIONS` | Android 13+. Permissão de tempo de execução pedida pela Activity. A decidir: momento do pedido (a sugestão é pedir ao ligar o primeiro lembrete, não na abertura do app). Se negada, o app continua funcionando e a tela de Configurações deve refletir que as notificações não serão exibidas |
| `RECEIVE_BOOT_COMPLETED` | Receptor de broadcast reagenda todos os alarmes após o reinício. Alarmes do sistema se perdem ao reiniciar |
| Canais de notificação | Obrigatórios a partir do Android 8. A decidir: quantos canais (por exemplo, um para lembretes e outro para resumo e sequência) |
| Alarme exato ou inexato | A decidir. Alarmes exatos exigem permissão própria nas versões recentes do Android; verificar o requisito para o `targetSdk` escolhido |
| `VIBRATE` | Para "Vibração ao concluir" |
| `INTERNET` | Nunca declarar |
| Permissões de armazenamento | Não declarar. Arquivos de backup passam pelo seletor de arquivos do sistema |

O receptor de boot e o receptor de alarme são classes Java ou Kotlin declaradas no manifest. É essa exigência que impõe, na ferramenta de build do APK, a capacidade de empacotar código Java ou Kotlin ([stack](stack.md)).

### Decisão pendente: como o receptor decide com o app fechado

"Só se ainda estiver pendente", "sequência em risco só se houver pendentes", a janela de não perturbar e a ação "Concluir" da notificação dependem do estado do banco quando o alarme dispara, com o app fechado.

| Opção | Efeito |
|---|---|
| Receptor chama a biblioteca Rust por JNI | Regra única no domínio. O receptor carrega a biblioteca nativa e consulta o banco |
| Receptor Kotlin consulta o SQLite direto | Duplica regra do domínio. Contraria a [regra 5 de dependência](estrutura-do-projeto.md) |
| App reagenda e cancela alarmes a cada mudança de estado, e o receptor só exibe | Receptor simples, mas o agendamento do dia seguinte e a ação "Concluir" ainda precisam alcançar o banco |

Escolher antes de implementar o item 10 de §9. A ação "Concluir" da notificação grava no banco, então qualquer opção precisa de acesso à persistência fora da UI.

## Datas e virada do dia

- Trabalhar com a data local do aparelho (`chrono::Local`). Datas gravadas são o dia local em texto (`YYYY-MM-DD`) e nunca são convertidas por fuso ([banco](../dados/banco.md)).
- Virada do dia: recalcular o Dashboard quando o app volta ao primeiro plano.
- A decidir: se o app permanecer em primeiro plano durante a meia-noite, o handoff não define o que acontece. Opção a avaliar: agendar um recálculo para a meia-noite local.
- A decidir: mudança de fuso ou de hora do aparelho com o app fechado muda a data local e o horário dos lembretes. Avaliar reagendar alarmes quando o sistema avisar (broadcasts de mudança de data, hora e fuso).
- A confirmar em aparelho: que `chrono::Local` reflete o fuso configurado no Android.
- O domínio não lê o relógio; recebe a data por parâmetro ([estrutura](estrutura-do-projeto.md)).

## Ícone adaptativo

1. Copiar `android/res/drawable/*.xml` e `android/res/mipmap-anydpi-v26/*.xml` do handoff para o `res/` do APK.
2. No manifest: `android:icon="@mipmap/ic_launcher"` e `android:roundIcon="@mipmap/ic_launcher_round"`.
3. Para Android anterior ao 8 (sem ícone adaptativo), gerar PNGs a partir de [assets/logo/playstore-512.svg](../ritmo-design-handoff/assets/logo/playstore-512.svg). Se o `minSdk` for 26 ou superior, este passo não existe.
4. Versão monocromática (`ic_launcher_monochrome.xml`) já vem no pacote para ícone temático.
5. Não editar os arquivos dentro de `docs/ritmo-design-handoff/`. A cópia vive em `android/res/` no projeto.

## Seletor de arquivos

Exportar e importar backup usam o seletor de arquivos do Android (DESIGN.md §6.10), por JNI ou módulo Kotlin. O app não pede permissão de armazenamento. O banco vive no armazenamento interno do app. Regras do conteúdo em [backup](../dominio/backup.md) e [banco](../dados/banco.md).

## Checklist do manifest

- [ ] Sem `INTERNET`.
- [ ] `POST_NOTIFICATIONS`, `RECEIVE_BOOT_COMPLETED`, `VIBRATE` declaradas.
- [ ] Receptores de boot e de alarme declarados.
- [ ] Ícone e ícone redondo apontando para `@mipmap/ic_launcher` e `@mipmap/ic_launcher_round`.
- [ ] Nenhum `AppWidgetProvider`.
