# Testes

O que precisa de teste e como.

## Obrigatório

- Toda regra de [`../dominio/`](../dominio/README.md) tem teste unitário na camada de domínio pura, sem banco e sem UI. As tabelas de casos em [`../dominio/estado-do-habito.md`](../dominio/estado-do-habito.md) e [`../dominio/dia-e-sequencia.md`](../dominio/dia-e-sequencia.md) são o mínimo.
- Persistência: teste de integração contra SQLite em memória cobrindo migrations do zero e as invariantes de [`../dados/banco.md`](../dados/banco.md) (nutriente ausente sem linha, cascade na exclusão).
- Bug corrigido ganha teste que falhava antes da correção.

## Como escrever

- Data "hoje" sempre injetada. Nenhum teste depende do relógio real.
- Use os dados de [`../dados/seed.md`](../dados/seed.md) como fixture base quando fizer sentido (hoje = seg 30/11/2026).
- Nome do teste descreve o comportamento: `missed_when_past_day_has_no_progress`, não `test_state_3`.

## UI

- Sem testes automatizados de UI por enquanto. Verificação manual: Light e Dark, modo avião, comparar com o `.dc.html` (e `screens/png/`, se existir).

## Rodar

Comandos concretos entram aqui quando o projeto Cargo existir. Até lá: `cargo test` na raiz do workspace.
