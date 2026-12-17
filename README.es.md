<p align="center"><img src="assets/demo.gif" alt="ARA 1363 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1363 logo" width="120"></p>

# ARA 1363 — Explorador de Cocina Regional

**Un mapa de ingredientes que traza cómo se conectan los platos regionales — y por qué.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1363/actions/workflows/ci.yml/badge.svg)

## Qué hace

ARA 1363 explora la cocina regional por sus ingredientes: indica tu despensa y encuentra de qué platos emblemáticos estás cerca, puntúa cada encuentro (cobertura de despensa + peso patrimonial), dibuja las conexiones entre platos que comparten ingredientes y aporta una curiosidad por plato — todo desde un pequeño catálogo integrado, sin conexión.

- Mapa de ingredientes con nodos de platos, puntuación y conexiones por ingrediente compartido
- Curiosidad por plato en EN/PT/ES, alias en portugués (mandioca, camarão, arroz…)
- Ingredientes desconocidos informados con honestidad, sin adivinar
- Interfaz trilingüe EN (por defecto) / PT / ES con preferencia guardada
- CLI + API JSON local, demo determinista sin conexión, gráfico SVG del propio código

## Interfaz

![ARA 1363](assets/print.png)

## Gráfico generado por el propio código

![chart](assets/grafico.svg)

## Cómo ejecutar

Sin dependencias externas. Solo biblioteca estándar. (Rust, sin crates externas)

```bash
./bin/ara1363 demo
./bin/ara1363 explore exemplo/ingredientes.json
./bin/ara1363 grafico assets/grafico.svg
./bin/ara1363 serve   # http://127.0.0.1:13630
make check
```

## Demo determinista

```text
ARA 1363 — Regional Cuisine Explorer (demo, 2026-12-17)
- Tacacá           Pará               score  62.0  matched cassava+shrimp  missing jambu+tucupi
- Arroz de cuxá    Maranhão           score  59.0  matched rice+shrimp  missing sorrel leaves+sesame
- Churrasco        Rio Grande do Sul  score  47.3  matched cassava  missing beef+coarse salt
- Acarajé          Bahia              score  44.5  matched shrimp  missing black-eyed peas+onion+palm oil
- Barreado         Paraná             score  41.5  matched cassava  missing beef+onion+bay leaf
- Pão de queijo    Minas Gerais       score  41.5  matched cassava  missing cheese+milk+egg
- Arroz com pequi  Goiás              score  38.5  matched rice  missing pequi+chicken+garlic
7 dishes · 11 connections · closest Tacacá
  Churrasco <-> Barreado via beef, cassava
  Acarajé <-> Arroz de cuxá via shrimp
  Acarajé <-> Barreado via onion
  Acarajé <-> Tacacá via shrimp
  Arroz com pequi <-> Arroz de cuxá via rice
  Pão de queijo <-> Barreado via cassava
  Pão de queijo <-> Churrasco via cassava
  Pão de queijo <-> Tacacá via cassava
  Tacacá <-> Arroz de cuxá via shrimp
  Tacacá <-> Barreado via cassava
  Tacacá <-> Churrasco via cassava
```

## Ejemplo de entrada

Consulta [`exemplo/`](exemplo/) — datos ficticios y fijos (fecha de referencia 2026-12-17), totalmente sin conexión. `{"ingredients":["cassava","shrimp","rice"]}`.

## API local

| Método | Ruta | Descripción |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1363","porta":13630}` |
| GET | `/api/demo` | demo determinista |
| POST | `/api/explore` | explorar `{"ingredients":[...]}` |

## Pruebas

```bash
make test
make check   # pruebas + diff del gráfico byte a byte + demo + ejemplo
```

## Privacidad

Funciona solo en `127.0.0.1`, sin conexión, sin telemetría, sin CDN y sin nube. Tus datos nunca salen de tu máquina. La interfaz es trilingüe (EN por defecto, PT, ES) con la preferencia guardada en `localStorage`.

## Límites honestos

El catálogo es un punto de partida pequeño y curado (8 platos emblemáticos), no una enciclopedia ni un recetario con cantidades. Las curiosidades son notas culturales breves, no prueba histórica; para alergias y seguridad alimentaria, verifica siempre la receta y los ingredientes reales.

## Licencia

MIT © 2026 allyxzs. Consulta [LICENSE](LICENSE).
