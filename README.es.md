<p align="center"><img src="assets/demo.gif" alt="ARA 2055 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 2055 logo" width="120"></p>

# ARA 2055 — Atlas de Movilidad Futura

**Modos en una tarjeta de ruta: velocidad, emisiones y costo lado a lado.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara2055/actions/workflows/ci.yml/badge.svg)

## Qué hace

Compara modos de transporte futuros por velocidad típica, emisiones por kilómetro y costo por kilómetro, con una nota de movilidad transparente para escenarios urbanos.

- Dark premium dashboard with its own visual metaphor (route), accent #4ade80
- Trilingual interface EN (default) / PT / ES with saved preference
- CLI + local JSON API, deterministic offline demo, chart SVG from the code itself

## Interfaz

![ARA 2055](assets/print.png)

## Gráfico generado por el propio código

![chart](assets/grafico.svg)

## Cómo ejecutar

Sin dependencias externas. Solo biblioteca estándar. (Rust)

```bash
./bin/ara2055 demo
./bin/ara2055 compare exemplo/items.json
./bin/ara2055 grafico assets/grafico.svg
./bin/ara2055 serve   # http://127.0.0.1:20550
make check
```

## Demo determinística

```text
ARA 2055 — Atlas de Movilidad Futura (demo, 2026-12-18)
- Regional train          83.1  high
- E-bike                  74.3  moderate
- Walking                 71.3  moderate
- Tram                    70.4  moderate
- Bus rapid transit       66.3  moderate
- Robotaxi                50.0  watch
average 69.2 · top Regional train · 6 items
```

## Ejemplo de entrada

See [`exemplo/items.json`](exemplo/items.json) — Datos ficticios y fijos (fecha de referencia 2026-12-18), totalmente sin conexión. Cada elemento tiene nombre y tres campos numéricos: `speed_kmh` (Velocidad típica km/h), `emissions_g_km` (Emisiones g/km), `cost_per_km` (Costo por km).

## API local

| Method | Ruta | Descripción |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara2055","porta":20550}` (comprobación de salud) |
| GET | `/api/demo` | resumen de la demo determinística |
| POST | `/api/compare` | analiza elementos y devuelve el resumen clasificado `{"items":[...]}` |

## Pruebas

```bash
make test
make check   # tests + chart byte-for-byte diff + demo + example
```

## Privacidad

Funciona solo en `127.0.0.1`, sin conexión, sin telemetría, sin CDN y sin nube. Tus datos nunca salen de tu máquina. La interfaz es trilingüe (EN por defecto, PT, ES) con la preferencia guardada en `localStorage`.

## Límites honestos

Las cifras por kilómetro esconden ocupación, infraestructura, accesibilidad y uso del suelo. Este atlas inicia comparaciones; no decide la política de transporte.

## Licencia

MIT © 2026 allyxzs. See [LICENSE](LICENSE).
