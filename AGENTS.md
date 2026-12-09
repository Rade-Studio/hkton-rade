# Territorio Previene (hkton-rade) — instrucciones para agentes de IA

Hackatón de 2 días (entrega: 2026-12-10). Herramienta web para planear la prevención del riesgo por zona.
Lee primero `docs/arquitectura-y-equipo.md` (arquitectura, contrato JSON, reparto) y el enunciado resumido abajo.

## Qué construimos

Responder en minutos: «¿qué zonas atiendo primero, con qué medida y por qué?» y «¿cuántos inmuebles críticos bajarían de nivel si se ejecuta el plan?».

Obligatorio:
1. Cargar y limpiar el sample (`docs/sample_datos_reto_prevencion/`): duplicados, lat/lon invertidas, barrios inconsistentes, vacíos, construcciones 2026.
2. Mapa interactivo: polígonos de amenaza alta/media, cauces, inmuebles coloreados por nivel de riesgo.
3. Puntaje 0–100 y nivel (crítico, alto, medio, bajo) que combine amenaza, vulnerabilidad física y social.
4. Lista priorizada con filtros por localidad, barrio, zona y tipo de amenaza.
5. Explicación por inmueble: qué variables subieron su puntaje.
6. Plan por zona: medida (mitigar, reubicar, vigilar y controlar ocupación, comunicar), inmuebles y personas cubiertas, orden y regla que lo justifica.
7. Indicadores y meta de reducción: críticos que bajarían de nivel; menores de 5, adultos mayores y discapacidad en riesgo crítico.

Bonus elegidos: notificaciones por correo (Resend) y SMS (Telnyx), alerta cuando la lluvia supera el umbral de la zona, costeo mitigar vs. reubicar, ficha imprimible para la familia, interfaz cuidada.

Las 3 amenazas (inundación, deslizamiento, incendio forestal) van en el mismo modelo; solo cambia la variable de intensidad.

## Estructura

| Carpeta | Qué es | Dueño |
|---|---|---|
| `crates/riesgo/` | Motor de riesgo en Rust puro: limpieza, puntaje, explicación, plan, meta. CLI que genera `salidas/` | líder |
| `app/` | App Laravel Rust 0.3 (Axum/Tokio) + Inertia + React + TypeScript + Tailwind. SQLite | dev1 (backend), dev2 (frontend) |
| `salidas/` | Archivos generados por el motor (entregables 2 y 3, y datos de ejemplo para el frontend) | motor |
| `docs/` | Datos del reto, arquitectura, guía de Engram, documento de integración | todos |

La app depende del motor por ruta (`riesgo = { path = "../crates/riesgo" }`) y lo llama en memoria: un solo binario. Nunca reimplementes el modelo dentro de `app/`.

## Reglas para el agente

- **Laravel Rust es beta (0.3).** No adivines APIs desde Laravel PHP ni desde Axum. Dentro de `app/` sigue `app/AGENTS.md` y carga las skills de `app/.agents/skills/` (por ejemplo `writing-laravel-rust-apps`, `inertia-frontend`, `auth-and-authorization`). La documentación exacta de la versión instalada está en `~/.cargo/registry/src/*/laravel-rust-0.3.0/docs/`.
- **Privacidad (Ley 1581, se evalúa):** la vista pública muestra solo agregados por zona o barrio; nunca hogares ni inmuebles individuales. Mínimo dos roles: `funcionario` y `publico`. Mensajes a un hogar solo si `acepta_notificaciones = True`. Nunca expongas teléfono, canal, sexo ni edad del jefe de hogar.
- **Destinatarios reales:** solo correos y teléfonos del propio equipo. Los datos del sample son ficticios.
- **Secretos:** nunca en el repo. `.env` está ignorado; usa `.env.example` como plantilla.
- Español en la interfaz, en los mensajes de commit y en la memoria compartida.

## Flujo de trabajo

- `main` está protegida: rama propia (`feat/...`, `fix/...`) y PR. Solo el líder (`@ahernand53`) aprueba.
- PRs pequeños y frecuentes; actualiza tu rama desde `main` a menudo.
- Antes del PR: `cargo test`, `cargo clippy --all-targets` y, si tocaste frontend, `npm run types:check` dentro de `app/`.

## Comandos

```bash
# Motor
cargo test --manifest-path crates/riesgo/Cargo.toml
cargo run --release --manifest-path crates/riesgo/Cargo.toml -- --datos docs/sample_datos_reto_prevencion --salida salidas

# App (desde app/; requiere el CLI: curl -fsSL https://laravel.com/install.sh | sh)
cp .env.example .env            # y ajusta DB_CONNECTION=sqlite / DATABASE_URL (ver docs/para-el-equipo.md)
laravel migrate
laravel dev                      # app + cola + Vite en http://127.0.0.1:8000
```

## Memoria compartida (Engram)

Proyecto `hkton-rade` (`.engram/config.json`). Guarda decisiones, contratos y bugs resueltos con `scope: project`, en español. Configuración: `docs/guia-engram.md`.
