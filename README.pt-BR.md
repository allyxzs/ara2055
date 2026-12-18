<p align="center"><img src="assets/demo.gif" alt="ARA 2055 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 2055 logo" width="120"></p>

# ARA 2055 — Atlas de Mobilidade Futura

**Modos em um cartão de rota: velocidade, emissões e custo lado a lado.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara2055/actions/workflows/ci.yml/badge.svg)

## O que faz

Compara modos de transporte futuros por velocidade típica, emissões por quilômetro e custo por quilômetro, com uma nota de mobilidade transparente para cenários urbanos.

- Dark premium dashboard with its own visual metaphor (route), accent #4ade80
- Trilingual interface EN (default) / PT / ES with saved preference
- CLI + local JSON API, deterministic offline demo, chart SVG from the code itself

## Interface

![ARA 2055](assets/print.png)

## Gráfico gerado pelo próprio código

![chart](assets/grafico.svg)

## Como rodar

Sem dependências externas. Só biblioteca padrão. (Rust)

```bash
./bin/ara2055 demo
./bin/ara2055 compare exemplo/items.json
./bin/ara2055 grafico assets/grafico.svg
./bin/ara2055 serve   # http://127.0.0.1:20550
make check
```

## Demo determinística

```text
ARA 2055 — Atlas de Mobilidade Futura (demo, 2026-12-18)
- Regional train          83.1  high
- E-bike                  74.3  moderate
- Walking                 71.3  moderate
- Tram                    70.4  moderate
- Bus rapid transit       66.3  moderate
- Robotaxi                50.0  watch
average 69.2 · top Regional train · 6 items
```

## Exemplo de entrada

See [`exemplo/items.json`](exemplo/items.json) — Dados fictícios e fixos (data de referência 2026-12-18), totalmente offline. Cada item tem nome e três campos numéricos: `speed_kmh` (Velocidade típica km/h), `emissions_g_km` (Emissões g/km), `cost_per_km` (Custo por km).

## API local

| Method | Rota | Descrição |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara2055","porta":20550}` (verificação de saúde) |
| GET | `/api/demo` | resumo da demo determinística |
| POST | `/api/compare` | analisa itens e devolve o resumo classificado `{"items":[...]}` |

## Testes

```bash
make test
make check   # tests + chart byte-for-byte diff + demo + example
```

## Privacidade

Roda só em `127.0.0.1`, offline, sem telemetria, sem CDN e sem nuvem. Seus dados nunca saem da sua máquina. A interface é trilíngue (EN padrão, PT, ES) com a preferência salva em `localStorage`.

## Limites honestos

Números por quilômetro escondem ocupação, infraestrutura, acessibilidade e uso do solo. Este atlas inicia comparações; não decide política de transporte.

## Licença

MIT © 2026 allyxzs. See [LICENSE](LICENSE).
