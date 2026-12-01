# Estrutura do projeto

Propõe as camadas do código, a regra de dependência entre elas e a organização de pastas.

Fonte: [DESIGN.md §8, §9](../ritmo-design-handoff/DESIGN.md) (a ordem de implementação começa por domínio testado) e [stack](stack.md).

Esta estrutura é uma proposta. Ainda não existe código. A estrutura concreta de pastas e crates deve ser confirmada, ou corrigida aqui, no primeiro commit de código.

## Camadas

| Camada | Responsabilidade | Pode depender de |
|---|---|---|
| Domínio | Tipos do negócio e regras puras: programação, progresso, estado, dia, sequência, nutrientes, conversões | Nada além da biblioteca padrão, `chrono` (tipos de data, sem relógio) e `serde` se necessário |
| Aplicação | Casos de uso, portas (traits) para banco, relógio e plataforma, orquestração de recálculo | Domínio |
| Persistência | SQLite, migrations, consultas, agregados, arquivo de backup. Implementa as portas de dados | Domínio, Aplicação (só as portas) |
| UI Slint | Arquivos `.slint`, mapeamento de dados para estruturas do Slint, formatação, navegação, callbacks | Aplicação, Domínio (tipos) |
| Ponte Android | JNI (crate `jni`) e módulo Kotlin do projeto Gradle: alarmes, notificações, insets, tema do sistema, vibração, seletor de arquivos. Implementa as portas de plataforma | Aplicação (só as portas), Domínio (tipos) |
| Composição | Crate `cdylib` com `android_main` (Android) e `main` de desktop, que cria as implementações, liga as camadas e inicia a UI | Todas |

A camada de aplicação se soma às quatro camadas básicas (domínio, persistência, UI e ponte Android): sem ela, as regras de "o que recalcular depois de cada toque" cairiam na UI ou na persistência. Ela pode nascer como módulo e virar crate quando crescer.

## Regra de dependência

As setas apontam para dentro. Nada em uma camada importa algo de uma camada acima dela.

```
            Composição
      /        |         \         \
   UI Slint  Ponte     Persistência
      \      Android      /
       \        |        /
            Aplicação
                |
             Domínio
```

Regras:

1. Domínio não importa `rusqlite`, `slint`, `jni`, nem nenhum outro crate de I/O ou de plataforma. É o que garante teste sem UI e sem banco.
2. Domínio nunca lê o relógio: nada de `Local::now()` ou `Utc::now()` nele. Toda função que precisa de "hoje" recebe a data (e a hora, quando preciso) como parâmetro. `chrono::Local` só aparece na implementação da porta de relógio.
3. Persistência não calcula estado de hábito, progresso nem sequência. SQL devolve linhas e somas (como as views `v_daily_nutrient` e `v_daily_water`); as regras de §6 vivem só no domínio. Agregados pré-calculados são escritos pela Aplicação com o resultado do domínio ([performance](performance.md)).
4. UI não acessa banco, Android nem relógio. Chama casos de uso e recebe dados prontos.
5. Ponte Android não conhece SQLite. Se um receptor Kotlin precisar de dados com o app fechado, ele chama a biblioteca Rust por JNI; nunca consulta o banco por conta própria nem reimplementa regra ([android](android.md)).
6. Persistência e Ponte Android nunca dependem uma da outra.
7. Nenhuma camada chama a Composição.
8. Em `.slint`, nenhuma regra de negócio ([stack](stack.md)).

## Onde cada regra de negócio vive

| Regra (DESIGN.md §6) | Documento | Camada |
|---|---|---|
| §6.1 Programação | [programacao](../dominio/programacao.md) | Domínio |
| §6.2 Progresso e estado | [estado-do-habito](../dominio/estado-do-habito.md) | Domínio |
| §6.3 Dia, sequência, recorde | [dia-e-sequencia](../dominio/dia-e-sequencia.md) | Domínio |
| §6.4 e §6.5 Subtarefas e dependências | [subtarefas-e-dependencias](../dominio/subtarefas-e-dependencias.md) | Domínio (ciclos validados antes de salvar) |
| §6.6 Alimentação | [alimentacao](../dominio/alimentacao.md) | Domínio (somas e notas) e Persistência (views) |
| §6.7 Hidratação | [hidratacao](../dominio/hidratacao.md) | Domínio |
| §6.8 Pausar, arquivar, excluir, duplicar | [ciclo-de-vida](../dominio/ciclo-de-vida.md) | Domínio e Aplicação |
| §6.9 Lembretes | [lembretes](../dominio/lembretes.md) | Domínio decide o que agendar; Ponte Android agenda |
| §6.10 Backup | [backup](../dominio/backup.md) | Aplicação e Persistência; seletor de arquivo na Ponte Android |

## Portas

Traits definidas na Aplicação (`crates/ritmo-app/src/ports/`, um arquivo por área), implementadas fora dela:

| Porta | Arquivo | Implementações |
|---|---|---|
| `HabitRepo`: hábitos, períodos de status, subtarefas, dependências, lembretes, ordem | `ports/habits.rs` | Persistência (SQLite); `MemoryStore` nos testes |
| `LogRepo`: `habit_log` e `subtask_log` por dia e intervalo | `ports/logs.rs` | idem |
| `WaterRepo`: `water_entry` | `ports/water.rs` | idem |
| `NutritionRepo`: refeições e nutrientes, refeições salvas, metas, `nutrient_def` | `ports/nutrition.rs` | idem |
| `SettingsRepo`: `setting` (texto por chave) | `ports/settings.rs` | idem |
| `TemplateRepo`: `template` | `ports/templates.rs` | idem |
| `Clock`: data e hora local | `ports/clock.rs` | `SystemClock` (`chrono::Local`, na Aplicação por ser borda); `FixedClock` nos testes e no seed |
| `BackupRepo`: exportar (`VACUUM INTO`), importar (valida e troca o banco), apagar os dados do usuário, tamanho e contagem de registros | `ports/backup.rs` | Persistência (SQLite); `MemoryStore` nos testes (arquivo marcador) |
| `Platform`: alarmes (`ScheduledAlarm` do domínio), tema do sistema, vibração, pasta de temporários (`scratch_dir`), seletor de arquivos de backup (`save_backup_file`, `open_backup_file`) e permissão de notificações (`notifications_allowed`, `request_notification_permission`) | `ports/platform.rs` | Ponte Android; `NullPlatform` (só registra, com respostas programáveis para os seletores) fora do Android. Os métodos do seletor e da permissão têm implementação padrão ("cancelou" / "permitido"), então a ponte Android e a do desktop os implementam depois |

`Store` (`ports/mod.rs`) é `HabitRepo + LogRepo + WaterRepo + NutritionRepo + SettingsRepo + TemplateRepo + BackupRepo + AggregateRepo + Send`, com implementação automática para quem implementa as oito. `App` (`app.rs`) guarda `Box<dyn Store>`, `Box<dyn Clock>` e `Box<dyn Platform>` e não tem lógica: os casos de uso são funções livres `pub fn caso(app: &App, ...)` em `usecases/<área>.rs`.

Contrato para quem implementa as portas de dados (SQLite):

- Os métodos recebem `&self` (conexão com interior mutability, `Send`) e devolvem `AppResult`. Nomes de método são únicos entre as traits, porque `dyn Store` junta todas.
- Operação atômica é UM método: `create_habits` (hábito, período inicial, subtarefas, dependências e lembretes, de todos os registros ou nada), `update_habit` (substitui subtarefas por id, dependências e lembretes), `save_status_periods` (períodos e cache `habit.status`, decisão D1), `add_meal` e `update_meal` (refeição e nutrientes), `set_settings`. Cada um é uma transação.
- A porta fala em tipos do domínio (`Habit`, `StatusPeriod`, `HabitLog`, `Meal`, `NutrientChange`, `TemplateSnapshot`). Serializar o `payload` do template é da implementação.
- Só linhas e somas, sem regra de §6: `water_totals_between` e `kcal_totals_between` mapeiam as views `v_daily_water` e `v_daily_nutrient`. Estado, progresso e sequência saem do domínio, no motor `usecases/engine.rs`.
- Restrições do banco (índices únicos de água e alimentação, `CHECK`s) viram `AppError::Conflict` ou `AppError::Storage`. A Aplicação valida antes (D4, ciclos, metas), então esses erros indicam bug ou concorrência.
- `delete_*` devolvem `false` quando a linha não existia; `update_*` devolvem `AppError::NotFound`.

Decisões [PROVISÓRIAS](../pendencias.md#aplicacao-decisoes-onda-1) da Aplicação (onda 1), válidas até o usuário decidir:

- Sequência atual e recorde: varredura dos dias do início do hábito mais antigo até hoje, calculando cada dia com o domínio (sem tabela de agregados, [banco](../dados/banco.md), pendência 2; [PROVISÓRIO](../pendencias.md#varredura-sem-agregados)).
- Mudar o tipo de um hábito de água ou alimentação, ou torná-lo um deles, é rejeitado (os registros pertencem ao hábito). Editar `start_date` não mexe nos períodos de status.
- Em alimentação, `goal_min` e `goal_ideal` do formulário são zerados (decisão D5). Hábito de água exige `goal_ideal`.
- O bloqueio por dependência não é imposto nos casos de uso de registro: a UI desabilita o check (`TodayHabit::blocked_by`).
- Tocar o check de um hábito que não é checkbox: concluído vira `manual_done = 0`, não concluído vira `manual_done = 1`. Qualquer escrita que faça o hábito passar a concluído vibra, se `feedback.haptics` estiver ligado.
- Checkbox desmarcado apaga a linha de `habit_log`, exceto se ela ainda guardar nota, pulo ou `manual_done`.
- Nome da refeição é obrigatório (o design não define a validação da sheet de refeição).
- Os alarmes são reconstruídos (`usecases::reminders::reschedule`) depois de cada escrita que muda lembretes ou o estado do dia, sem falhar o caso de uso se a plataforma recusar.

## Estrutura de pastas proposta

```
ritmo/
  Cargo.toml                workspace (edition 2024, Rust 1.95 ou superior)
  crates/
    ritmo-domain/           domínio puro
    ritmo-app/              casos de uso e portas
    ritmo-storage/          SQLite
      migrations/           0001_*.sql, 0002_*.sql ...
    ritmo-android/          JNI com o crate `jni` (compila para todos os alvos; neutra fora do Android)
    ritmo-ui/               Rust de apoio à UI (modelos, formatação, navegação)
    ritmo/                  composição: `cdylib` com android_main e main de desktop
  ui/                       arquivos .slint
    theme.slint
    components.slint
    screens/
  assets/                   assets do app (decisão D13)
    fonts/                  Inter-Variable.ttf, SpaceGrotesk-Variable.ttf e licenças OFL
    icons/                  SVGs de traço (inclui lock.svg, decisão D11)
    logo/
  android/                  projeto Gradle com código Kotlin (decisão D9)
    app/
      src/main/
        AndroidManifest.xml
        kotlin/             alarmes, receptores de alarme e de boot
        res/                ícone adaptativo (copiado do handoff)
        jniLibs/            bibliotecas geradas pelo cargo-ndk
  docs/
```

Notas:

- Separar o domínio em crate próprio é o jeito de o compilador impedir que ele importe I/O. Se a equipe preferir um crate único, a regra de dependência continua valendo entre módulos, mas deixa de ser verificada pelo Cargo.
- `android/` é um projeto Gradle: o `cargo-ndk` gera a biblioteca Rust e o Gradle empacota o APK com o código Kotlin (decisão D9, ver [decisoes](../decisoes.md), e [stack](stack.md)). A disposição exata dentro dela segue o padrão do Gradle e é confirmada no primeiro commit de código Android.
- `assets/` na raiz é onde o app lê fontes, ícones e logo (decisão D13). Os arquivos do handoff são copiados para lá quando forem usados; o handoff continua somente leitura. As fontes são as variáveis do Google Fonts (OFL, licenças ao lado). Se o Slint não distinguir pesos na fonte variável, trocar por estáticas.
- Como o `.slint` é compilado (script de build ou macro) está pendente. Registre a escolha no primeiro commit de código.
- `theme.slint` e `components.slint` partem de [slint/](../ritmo-design-handoff/slint/theme.slint) no handoff. O handoff em si não é editado.
- As migrations ficam junto da persistência. Regras em [banco](../dados/banco.md).

## Testes por camada

- Domínio: testes unitários puros, sem banco, sem Slint, com datas fixas. É a primeira etapa de implementação (DESIGN.md §9, item 1).
- Persistência: testes contra SQLite em memória, com as migrations aplicadas a partir do zero.
- Aplicação: testes com repositórios em memória e relógio fixo.
- UI e Ponte Android: verificação em aparelho ou emulador.

A estratégia completa fica em `docs/qualidade/`.
