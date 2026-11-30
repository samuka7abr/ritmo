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

Traits definidas na Aplicação, implementadas fora dela:

| Porta | Implementações |
|---|---|
| Repositórios de dados e transação | Persistência (SQLite); implementação em memória nos testes |
| Relógio (data e hora local) | Sistema (`chrono::Local`); relógio fixo nos testes e no seed |
| Notificações e alarmes | Ponte Android; implementação neutra fora do Android |
| Tema do sistema, insets, vibração | Ponte Android; implementação neutra fora do Android |
| Seletor de arquivos | Ponte Android; implementação neutra fora do Android |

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
