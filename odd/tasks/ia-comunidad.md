# ia-comunidad: la IA que defiende la decisión y la explica a la comunidad

Varias ramas desde `main`, una por bloque, cada una con su PR completo. La fuente de requisitos es `docs/requerimientos/reto2-ia-comunidad.md` (documento del líder, literal); aquí se citan sus secciones y sus RF.
Pruebas: `DB_CONNECTION=sqlite cargo test` y `cargo clippy --all-targets -- -D warnings` en `app/`; `npm run check`, `npm run types:check` y `npm test` en `app/`; recorrido en navegador sin cabeza con la imagen real, PostgreSQL y el servidor de IA del reto. Cierre: jueves 10 de diciembre, 4:30 p. m.; congelar a las 3:00 p. m.

## Specs

- **S1** Requisitos: `docs/requerimientos/reto2-ia-comunidad.md`, completo. Sus principios (sección 2), lo que puede salir al modelo (sección 3), los datos (sección 6), la API (sección 7), las reglas (sección 8), las pruebas (sección 9) y los criterios de aceptación (sección 10) obligan a todos los bloques.
- **S2** Forma de entrega, decidida por el líder (2026-12-10): «quiero hacer todo, hagamoslo por contenido completo que si llegamos a no alcanzar siquiera este terminado el punto». Cada bloque se entrega entero (servidor, interfaz, pruebas, documentación) en su propio PR antes de empezar a depender del siguiente. Nada a medias en `main`.
- **S3** Orden: C (última opinión guardada), A (boletín por zona, con la base de guías y el módulo común de la regla 8), B (biblioteca), D (acta), E.
- **S4** Bloque E, según lo comprobado contra el servidor del reto (ver L1): solo aplica RF-E1 (`capacidades`) y RF-E4. RF-E2 y RF-E3 no se pueden hacer con este servidor; sus funciones no aparecen.
- **S5** Guías (sección 5): «Revisión humana obligatoria antes de usarlas». Una guía sin `revisado_por` no se usa ni se muestra. `revisado_por` solo lo llena una persona que la revisó; ni el modelo ni un agente.
- **S6** No cambia nada del reto 1 ni de la segunda opinión ya entregada: su contrato (S14 de `odd/tasks/segunda-opinion.md` y S5 de `odd/tasks/plan-amplio.md`) y su verificación siguen valiendo.

## Tasks

| ID | Specs | Ruta | Commit |
|---|---|---|---|
| T1 | S1 (RF-C1, RF-C2; secciones 7 y 9.8) | Bloque C: última opinión guardada, servidor e interfaz | pendiente |
| T2 | S1 (sección 5), S5 | Base de guías verificadas con fuente | pendiente |
| T3 | S1 (regla 8), S6 | Módulo común de IA: cliente, reintentos, límites y verificación | pendiente |
| T4 | S1 (RF-A1 a RF-A7) | Bloque A: boletín por zona | pendiente |
| T5 | S1 (RF-B1 a RF-B6) | Bloque B: biblioteca para «Mi vivienda» | pendiente |
| T6 | S1 (RF-D1 a RF-D3) | Bloque D: acta de la decisión | pendiente |
| T7 | S4 (RF-E1, RF-E4) | Bloque E: capacidades | pendiente |

## Log

- **L1** (2026-12-10, 09:21) Comprobado contra `https://64.226.114.64/v1` con el token real: `GET /models` devuelve solo `qwen4-mtp`; `/embeddings`, `/audio/speech`, `/audio/transcriptions` y `/rerank` responden 404. La salida con `response_format` de tipo `json_schema` funciona: 200 en 5,4 s, JSON válido que respetó las longitudes pedidas. En esa prueba el modelo escribió ids de guía y una marca dentro del `sms`: la verificación de RF-A3 es necesaria.
- **L2** Estimación dada al líder antes de empezar: entre 7 y 9 horas para todo, con 5 horas y media hasta congelar. Eligió hacerlo todo, bloque por bloque (S2).
