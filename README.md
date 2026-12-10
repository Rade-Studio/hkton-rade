# Territorio Previene — hkton-rade

Herramienta web para planear la prevención del riesgo por zona: mapa de inmuebles en zona de amenaza, puntaje de riesgo explicable (0–100), plan por zona (mitigar, reubicar, vigilar, comunicar), orden de intervención y meta de reducción.

Hackatón Territorios Inteligentes — Reto Prevención del Riesgo en el Territorio. Todos los datos de `docs/sample_datos_reto_prevencion/` son **sintéticos** y los entrega el organizador.

## Estado

Día 1. Repositorio inicial: datos, decisiones y reparto del equipo. El código entra en las carpetas de abajo.

## Estructura prevista

```
hkton-rade/
├─ crates/riesgo/      Motor de riesgo (Rust puro, sin framework)
│   ├─ src/lib.rs        limpieza · puntaje + explicación · plan + meta
│   └─ src/main.rs       CLI: genera salidas/ (resultados_riesgo.csv, plan.json, ...)
├─ app/                Aplicación Laravel Rust (Inertia + React + MapLibre GL)
│                        depende de crates/riesgo por ruta: un solo binario
├─ salidas/            Entregables generados por el motor (versionados)
├─ docs/
│   ├─ sample_datos_reto_prevencion/   datos del reto
│   ├─ arquitectura-y-equipo.md        decisiones, contrato de datos y reparto
│   ├─ guia-engram.md                  cómo conectar la memoria compartida
│   └─ integracion.md                  entregable 4 (máx. 3 páginas)
└─ Dockerfile          build para Coolify
```

## Entregables del reto

| # | Entregable | Dónde |
|---|---|---|
| 1 | Prototipo funcional (URL pública) | `app/`, desplegado en Coolify |
| 2 | Modelo de clasificación + `resultados_riesgo.csv` | `crates/riesgo/`, `salidas/` |
| 3 | Plan de prevención por zona + meta de reducción | `salidas/plan.*` y vista Plan |
| 4 | Documento de integración | `docs/integracion.md` |
| 5 | Pitch de 5 minutos | demo en vivo |

## Memoria compartida

El proyecto usa Engram con el nombre `hkton-rade` (ver `.engram/config.json`). Guía: [docs/guia-engram.md](docs/guia-engram.md).
