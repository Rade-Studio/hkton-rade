# Territorio Previene — hkton-rade

Herramienta web para planear la prevención del riesgo por zona: mapa de inmuebles en zona de amenaza, puntaje de riesgo explicable (0–100), plan por zona (mitigar, reubicar, vigilar y controlar la ocupación, comunicar), orden de intervención y meta de reducción.

Hackatón Territorios Inteligentes — Reto Prevención del Riesgo en el Territorio. Todos los datos de `docs/sample_datos_reto_prevencion/` son **sintéticos** y los entrega el organizador.

URL pública: https://previene.radestudio.org (despliegue en [docs/despliegue.md](docs/despliegue.md)).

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
| `Dockerfile` | Imagen para el despliegue en Coolify |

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

## Salidas del motor (`salidas/`)

| Archivo | Qué es |
|---|---|
| `resultados.csv` | Entregable 2: puntaje, nivel y prioridad de cada inmueble |
| `plan.json` | Entregable 3: plan por zona y meta de reducción |
| `indicadores.json`, `calidad.json`, `inmuebles.json`, `pesos.json`, `zonas.geojson` | Indicadores, reporte de calidad, detalle por inmueble, pesos y capa de zonas ([crates/riesgo/README.md](crates/riesgo/README.md)) |
| `robustez.json` | Cuánto aguanta el nivel de cada inmueble si cambian pesos, umbrales y datos rellenados (200 corridas con semilla fija) |

## Más documentación

- Arquitectura y decisiones: [docs/arquitectura-y-equipo.md](docs/arquitectura-y-equipo.md)
- Carga de datos: [docs/carga-de-datos.md](docs/carga-de-datos.md) · Avisos por SMS: [docs/avisos-sms.md](docs/avisos-sms.md) · Visitas: [docs/visitas-de-campo.md](docs/visitas-de-campo.md)
- Memoria compartida (Engram, proyecto `hkton-rade`): [docs/guia-engram.md](docs/guia-engram.md)
