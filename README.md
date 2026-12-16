# ARA 119 · Design Essencial

![Demonstração do ARA 119](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="Logo do ARA 119: três anéis neon sobrepostos">

**Cor, tipografia e espaçamento para não-designers.** Quatro decisões —
fonte base, razão da escala, unidade de espaçamento e cor principal —
viram um mini-sistema de design coerente, com harmonias de cor e
contraste calculados. Tudo local, sem conta e sem nuvem.

## O que ele faz

- **Escala tipográfica modular**: base × razãoⁿ, de legenda a capa, em
  px e rem, com o nome clássico da razão (terça maior, proporção áurea…).
- **Régua de espaçamento** em múltiplos de 4 ou 8px — chega de margens
  inventadas na hora.
- **Harmonias de cor em HSL**: complementar, análogas, tríade e seis
  tons da sua cor principal.
- **Contraste da cor** sobre branco e sobre preto, com a dica de onde
  ela funciona (texto, fundo escuro ou só destaque).
- **Sliders ao vivo**: mude base, razão, espaçamento e cor e veja a
  escala e um cartão de exemplo se reorganizarem na hora.

## Demonstração (saída real)

```console
$ ./bin/ara119 demo
ARA 119 · Design Essencial — demo offline (2026-12-16)
Base 16px · razão 1.25 (terça maior — presença sem exagero) · espaçamento em múltiplos de 8px · cor #7C3AED

Escala tipográfica:
  legenda       12.8px     0.8rem  notas, rodapés, etiquetas
  corpo           16px       1rem  texto principal de leitura
  destaque        20px    1.25rem  introduções e chamadas curtas
  subtítulo       25px   1.563rem  títulos de seção menores
  título        31.3px   1.953rem  títulos de seção
  manchete      39.1px   2.441rem  título da página
  capa          48.8px   3.052rem  número-herói e capa

Espaçamentos: 4px · 8px · 16px · 24px · 32px · 48px · 64px · 96px

Harmonias de #7C3AED: complementar #ABED3A, análogas #3A52ED e #D53AED, tríade #ED7C3A e #3AED7C
Contraste da cor: 5.7:1 sobre branco · 3.69:1 sobre preto
```

## A interface

Preto com gradiente aquarela lateral, anéis neon e a escala tipográfica
como herói da página.

![Print da interface do ARA 119](assets/print.png)

![Gráfico da escala tipográfica](assets/grafico.svg)

## Como rodar

Requer Rust (cargo). Nenhuma crate externa — só a biblioteca padrão.

```bash
./bin/ara119 demo                        # demonstração offline
./bin/ara119 escala exemplo/design.json  # monta o sistema do arquivo
./bin/ara119 serve                       # painel em http://127.0.0.1:1190/
make check                               # testes + gráfico byte a byte
```

O arquivo de escala é um JSON simples:
`{"base_px":16,"razao":1.25,"unidade_espaco":8,"cor":"#7C3AED"}`.

## API local (127.0.0.1:1190)

| Rota | O que devolve |
|---|---|
| `GET /api/health` | `{"ok":true,"agente":"ara119","porta":1190}` |
| `GET /api/demo` | o sistema da demo em JSON |
| `POST /api/escala` | base/razão/espaço/cor → sistema completo |

## Testes

```bash
cargo test
```

## Privacidade

Servidor só em `127.0.0.1:1190`, nenhuma chamada de rede externa, nada
gravado em disco. Seu sistema de design não sai desta máquina.

## Licença

MIT © 2026 allyxzs — veja [LICENSE](LICENSE).
