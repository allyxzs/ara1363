<p align="center"><img src="assets/demo.gif" alt="ARA 1363 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1363 logo" width="120"></p>

# ARA 1363 — Explorador de Culinária Regional

**Um mapa de ingredientes que traça como pratos regionais se conectam — e por quê.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1363/actions/workflows/ci.yml/badge.svg)

## O que faz

O ARA 1363 explora a culinária regional pelos ingredientes: informe sua despensa e ele encontra de quais pratos emblemáticos você está perto, pontua cada encontro (cobertura da despensa + peso patrimonial), desenha as conexões entre pratos que compartilham ingredientes e traz uma curiosidade por prato — tudo de um pequeno catálogo embutido, offline.

- Mapa de ingredientes com nós de pratos, pontuação e conexões por ingrediente compartilhado
- Curiosidade por prato em EN/PT/ES, apelidos em português (mandioca, camarão, arroz…)
- Ingredientes desconhecidos relatados com honestidade, sem chute
- Interface trilíngue EN (padrão) / PT / ES com preferência salva
- CLI + API JSON local, demo determinística offline, gráfico SVG do próprio código

## Interface

![ARA 1363](assets/print.png)

## Gráfico gerado pelo próprio código

![chart](assets/grafico.svg)

## Como rodar

Sem dependências externas. Só biblioteca padrão. (Rust, sem crates externas)

```bash
./bin/ara1363 demo
./bin/ara1363 explore exemplo/ingredientes.json
./bin/ara1363 grafico assets/grafico.svg
./bin/ara1363 serve   # http://127.0.0.1:13630
make check
```

## Demo determinística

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

## Exemplo de entrada

Veja [`exemplo/`](exemplo/) — dados fictícios e fixos (data de referência 2026-12-17), totalmente offline. `{"ingredients":["cassava","shrimp","rice"]}` (aceita mandioca, camarão, arroz).

## API local

| Método | Rota | Descrição |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1363","porta":13630}` |
| GET | `/api/demo` | demo determinística |
| POST | `/api/explore` | explorar `{"ingredients":[...]}` |

## Testes

```bash
make test
make check   # testes + diff do gráfico byte a byte + demo + exemplo
```

## Privacidade

Roda só em `127.0.0.1`, offline, sem telemetria, sem CDN e sem nuvem. Seus dados nunca saem da sua máquina. A interface é trilíngue (EN padrão, PT, ES) com a preferência salva em `localStorage`.

## Limites honestos

O catálogo é um ponto de partida pequeno e curado (8 pratos emblemáticos), não uma enciclopédia nem um livro de receitas com quantidades. As curiosidades são notas culturais curtas, não prova histórica; para alergias e segurança alimentar, confira sempre a receita e os ingredientes reais.

## Licença

MIT © 2026 allyxzs. Veja [LICENSE](LICENSE).
