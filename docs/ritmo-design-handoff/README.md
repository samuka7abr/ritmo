# Ritmo · Pacote de handoff de design

App Android de hábitos, metas e rotina, 100% offline. Stack: **Rust + Slint + SQLite**.

## Para o agente que vai implementar

1. Leia `DESIGN.md` inteiro antes de escrever código. Ele é a fonte da verdade: tokens, componentes, navegação, telas e **regras de negócio (§6)**.
2. Use `tokens/tokens.json` e `slint/theme.slint` para toda cor, fonte, espaço e raio. Não escreva hex solto nas telas.
3. `slint/components.slint` é um **esqueleto não compilado**: confira contra a versão do Slint do projeto e corrija o que for preciso antes de construir as telas em cima dele.
4. `sql/schema.sql` é a proposta de banco (carrega sem erro no SQLite). Atenção à regra: nutriente não informado = ausência de linha, nunca 0.
5. Para medidas e textos exatos de uma tela, abra o arquivo correspondente em `screens/` (mapa em `screens/README.md`). Se houver imagens em `screens/png/`, compare a tela implementada com elas.
6. Siga a ordem de implementação em `DESIGN.md §9` e implemente uma tela por vez.

## Conteúdo

```
DESIGN.md                    especificação completa
tokens/tokens.json           tokens Light/Dark
slint/theme.slint            global Theme + enums Category, DayStatus
slint/components.slint       componentes base (esqueleto)
sql/schema.sql               esquema SQLite sugerido + configurações padrão
assets/icons/*.svg           45 ícones de traço (24×24, cor #000, usar colorize)
assets/logo/*.svg            símbolo, lockups, ícone adaptativo, Play Store 512
android/res/                 ícone adaptativo pronto (VectorDrawable + mipmap-anydpi-v26)
screens/*.dc.html            fontes das telas do design
```

## Pendências fora do design

- Fontes: baixar **Inter** e **Space Grotesk** (Google Fonts, licença OFL) e colocar em `assets/fonts/`. Não estão no pacote.
- Imagens das telas: exportar do canvas de design para `screens/png/`.
- Notificações locais e alarmes dependem de APIs Android via JNI (ver `DESIGN.md §8`).

## Marca

Símbolo: anel de progresso aberto em 70° no canto superior direito, com um ponto na abertura (o dia de hoje completando a sequência). Grade 100×100, raio 34, traço 14 com pontas arredondadas, ponto Ø16 em (74,04; 25,96). Abaixo de 32 px usar a versão bold (traço 16, ponto Ø18). Verde da marca `#0B7A53`, menta `#A8EBC8`.
