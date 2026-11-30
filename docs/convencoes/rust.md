# Convenções de Rust

Regras de código para a parte Rust do Ritmo. Ferramentas e versões exatas ainda não foram fixadas; veja [`../arquitetura/stack.md`](../arquitetura/stack.md).

## Formatação e lint

- `cargo fmt` sem diff e `cargo clippy --all-targets -- -D warnings` limpo antes de cada commit.
- Nada de `#[allow(...)]` sem comentário explicando o motivo.

## Erros

- Nunca `unwrap()`/`expect()` em código de produção fora de invariantes provadas (e então com mensagem no `expect` dizendo qual invariante).
- Erros de domínio são tipos próprios (`enum`), não `String`.
- Erro de I/O ou banco nunca derruba o app: propaga até a camada de UI, que mostra mensagem.

## Domínio

- A camada de domínio é pura: sem Slint, sem SQL, sem JNI, sem relógio do sistema. Data "hoje" entra como parâmetro.
- Estados e mecanismos são `enum`s exaustivos, espelhando [`../dominio/README.md`](../dominio/README.md). `match` sem braço `_` coringa quando o enum é do domínio, para o compilador apontar casos novos.
- Nutriente não informado é `Option::None`, nunca `0`. Veja [`../dominio/alimentacao.md`](../dominio/alimentacao.md).
- Valores armazenados em unidade canônica (ml, kcal). Conversão para oz/kJ só na formatação de exibição.

## Datas

- Use `chrono` com datas locais (`NaiveDate` no domínio, `chrono::Local` só na borda). Nunca compare datas via string.

## Nomes

- Código (identificadores, tipos, módulos) em inglês. Textos de interface em português, conforme os docs de tela.
- Comentários só onde o "porquê" não é óbvio pelo código.

## Dependências

- Adicionar crate exige motivo. Prefira crates mantidas e sem dependência de rede: o app é 100% offline ([`../produto/escopo.md`](../produto/escopo.md)).
