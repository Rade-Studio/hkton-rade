# Territorio Previene — hkton-rade

Herramienta web para planear la prevención del riesgo por zona: mapa de inmuebles en zona de amenaza, puntaje de riesgo explicable (0–100), plan por zona (mitigar, reubicar, vigilar y controlar la ocupación, comunicar), orden de intervención y meta de reducción.

[![CI](https://github.com/Rade-Studio/hkton-rade/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/Rade-Studio/hkton-rade/actions/workflows/ci.yml?query=branch%3Amain)
[![Última versión](https://img.shields.io/github/v/release/Rade-Studio/hkton-rade)](https://github.com/Rade-Studio/hkton-rade/releases/latest)

## Demo pública

https://previene.radestudio.org (despliegue en [docs/despliegue.md](docs/despliegue.md)).

## Qué es

Hackatón Territorios Inteligentes — Reto Prevención del Riesgo en el Territorio. Todos los datos de `docs/sample_datos_reto_prevencion/` son **sintéticos** y los entrega el organizador.

## Entregables del reto

| # | Entregable | Dónde |
|---|---|---|
| 1 | Prototipo funcional | https://previene.radestudio.org; código en `app/` |
| 2 | Modelo de clasificación + resultados | [crates/riesgo/README.md](crates/riesgo/README.md); `salidas/resultados.csv` |
| 3 | Plan de prevención por zona + meta de reducción | `salidas/plan.json`, `salidas/indicadores.json` y la app |
| 4 | Documento de integración | [docs/integracion.md](docs/integracion.md) |
| 5 | Pitch con demo en vivo | [docs/demo.md](docs/demo.md) |

## Reto 2: «Sé tu propio Centro de Datos» (QVAC by Tether)

Antes de aprobar un presupuesto, Planeación puede pedir una **segunda opinión**: un modelo servido con QVAC interroga al motor de riesgo con herramientas y ataca la estrategia elegida. La IA no calcula ni decide: toda cifra en pantalla sale del motor y una persona aprueba.

- **Inferencia:** solo en el servidor de inferencia de QVAC que la organización pone a disposición de los equipos (modelo Qwen3.8-27B-Q4_K_M, que el servidor anuncia como `qwen4-mtp`), por su API compatible con OpenAI y con llamadas a herramientas. Ninguna nube de inferencia ni API de pago.
- **Ruta de datos e inferencia, privacidad y límites:** [docs/arquitectura-ia.md](docs/arquitectura-ia.md).
- **Configuración:** variables `QVAC_URL`, `QVAC_API_KEY` y `QVAC_MODELO` ([docs/despliegue.md](docs/despliegue.md)). Sin ellas la app funciona igual y la IA no aparece.
- **Uso:** entrar como Planeación, abrir la hoja Plan, encender «IA» y pulsar «Pedir segunda opinión».

## Cómo ejecutar

Motor (desde la raíz):

```bash
cargo test --manifest-path crates/riesgo/Cargo.toml
cargo run --release --manifest-path crates/riesgo/Cargo.toml -- --datos docs/sample_datos_reto_prevencion --salida salidas
```

App (desde `app/`; requiere el CLI de Laravel: `curl -fsSL https://laravel.com/install.sh | sh`):

```bash
cp .env.example .env    # ajusta DB_CONNECTION=sqlite / DATABASE_URL (ver docs/para-el-equipo.md)
laravel migrate
laravel dev             # http://127.0.0.1:8000
```

## Roles

| Rol | Qué ve |
|---|---|
| `planeacion` | Todo: inmuebles, plan, carga de datos, escenarios de lluvia y avisos por SMS |
| `campo` | Lo necesario para las visitas de campo |
| `publico` (o sin sesión) | Solo agregados por zona o barrio |

## Estructura

| Carpeta | Qué es |
|---|---|
| `crates/riesgo/` | Motor de riesgo en Rust puro: limpieza, puntaje, explicación, plan y meta. CLI que genera `salidas/` |
| `crates/clima/` | Reglas de lluvia y clima por zona (Open-Meteo, NASA POWER) |
| `app/` | App Laravel Rust (Inertia + React + TypeScript). Usa el motor en el mismo binario |
| `salidas/` | Archivos generados por el motor |
| `docs/` | Datos del reto, arquitectura, guías y documento de integración |
| `design/` | Referencias de diseño de la interfaz |
| `odd/` | Tareas y especificaciones de trabajo |
| `.github/workflows/` | Integración continua, despliegue y releases |
| `Dockerfile` | Imagen para el despliegue en Coolify |

## Salidas del motor (`salidas/`)

| Archivo | Qué es |
|---|---|
| `resultados.csv` | Entregable 2: puntaje, nivel y prioridad de cada inmueble |
| `plan.json` | Entregable 3: plan por zona y meta de reducción |
| `indicadores.json`, `calidad.json`, `inmuebles.json`, `pesos.json`, `zonas.geojson` | Indicadores, reporte de calidad, detalle por inmueble, pesos y capa de zonas ([crates/riesgo/README.md](crates/riesgo/README.md)) |
| `robustez.json` | Cuánto aguanta el nivel de cada inmueble si cambian pesos, umbrales y datos rellenados (200 corridas con semilla fija) |

## Integración y despliegue continuos

El flujo [.github/workflows/ci.yml](.github/workflows/ci.yml) corre en cada pull request y en cada push a `main`; una corrida nueva de la misma rama cancela la anterior. Usa Rust 1.99 (la versión del `Dockerfile`) y Node 24.

| Trabajo | Qué hace |
|---|---|
| `motor` | `cargo test` y `cargo clippy --all-targets -- -D warnings` de `crates/riesgo` y `crates/clima`; regenera `salidas/` con el CLI y falla si cambia algo más que el último decimal de un número ([scripts/ci/salidas_al_dia.py](scripts/ci/salidas_al_dia.py)) |
| `app` | `cargo test -- --test-threads=1` y `cargo clippy --all-targets -- -D warnings` en `app/`, con `DB_CONNECTION=sqlite` |
| `web` | `npm ci`, `npm run check`, `npm run types:check` y `npm test` en `app/` |
| `deploy` | Solo en push a `main`, sin esperar a los tres anteriores (ya pasaron en el pull request, donde son obligatorios): pide el despliegue a Coolify, espera su resultado (hasta 25 minutos), comprueba que https://previene.radestudio.org/up responda 200 y queda registrado en el entorno `production` de GitHub. No despliega si el push solo tocó documentación (`docs/`, `odd/`, `design/`, `*.md`) |

Los secretos `COOLIFY_URL`, `COOLIFY_TOKEN` y `COOLIFY_APP_UUID_PRODUCTION` son del entorno `production` de GitHub y nunca se guardan en el repositorio.

## Versiones

Las versiones usan etiquetas `vX.Y.Z` (serie 0.1.x). Para publicar una: se fusiona el PR con la entrada nueva en [CHANGELOG.md](CHANGELOG.md) y quien integra sube la etiqueta desde `main` (por ejemplo `git tag v0.1.0` y `git push origin v0.1.0`). El flujo [.github/workflows/release.yml](.github/workflows/release.yml) crea entonces el release de GitHub con notas generadas; si ya existe, no hace nada.

## Equipo

| Integrante | Nombre | Aporte |
|---|---|---|
| [@ahernand53](https://github.com/ahernand53) | Asdrubal Hernandez | Líder del equipo; motor de riesgo, app e integración |
| [@RockMake](https://github.com/RockMake) | Duban Leonardo Ramirez Vasquez | Idea, conceptos y diseño |
| [@LuisNunez3182](https://github.com/LuisNunez3182) | Luis Ernesto Nuñez Celis | Validación del modelo y calidad de datos |

## Más documentación

- Arquitectura y decisiones: [docs/arquitectura-y-equipo.md](docs/arquitectura-y-equipo.md)
- Carga de datos: [docs/carga-de-datos.md](docs/carga-de-datos.md) · Avisos por SMS: [docs/avisos-sms.md](docs/avisos-sms.md) · Visitas: [docs/visitas-de-campo.md](docs/visitas-de-campo.md)
- Memoria compartida (Engram, proyecto `hkton-rade`): [docs/guia-engram.md](docs/guia-engram.md)
- Historial de cambios: [CHANGELOG.md](CHANGELOG.md)

## Licencia

MIT, a nombre de Rade Studio: ver [LICENSE](LICENSE). `app/LICENSE.md` es la licencia del esqueleto de Laravel del que partió la app.
