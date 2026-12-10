# ia-acta: acta de la decisión (bloque D del reto 2, IA y comunidad)

Rama `feat/ia-acta`. Bloque D de `docs/requerimientos/reto2-ia-comunidad.md`, entero. Se apoya en el módulo común de IA del bloque A. La tarea madre es `odd/tasks/ia-comunidad.md`.
Pruebas: `DB_CONNECTION=sqlite cargo test` y `cargo clippy --all-targets -- -D warnings` en `app/`; `npm run check`, `npm run types:check` y `npm test` en `app/`; recorrido real en navegador. Congelar a las 3:00 p. m. del 10 de diciembre.

## Specs

- **S1** Requisitos: bloque D (RF-D1 a RF-D3) y secciones 2, 3, 6, 7, 8 y 9 de `docs/requerimientos/reto2-ia-comunidad.md`. Si algo de abajo choca con el documento, manda el documento.
- **S2** El acta es un documento interno de Planeación. Sus secciones y su orden los fija el código (RF-D2): contexto; estrategia y criterio; zonas y medidas; monto y gasto; críticos antes y después esperados; población protegida (conteos); objeciones de la segunda opinión, si existe una guardada para esa estrategia y ese monto; qué se verifica y quién lo verifica; quién aprobó.
- **S3** Hechos. Todas las cifras del acta son hechos numerados que el código saca de la decisión guardada y de sus intervenciones (monto, gasto, críticos antes y después, personas y grupos vulnerables protegidos, por zona: medida, costo, críticos que bajan y estado). Nada se recalcula con otra versión de datos.
- **S4** Qué sale al modelo (sección 3): esos hechos, los nombres de la estrategia, las zonas y las medidas, y los títulos y gravedades de las objeciones de la segunda opinión. Nunca notas de la decisión ni de las intervenciones, nombres o correos de personas, ni inmuebles.
- **S5** Salida del modelo: una petición, sin herramientas, con `json_schema` estricto: un párrafo por cada sección de prosa (contexto; estrategia y criterio; qué se verifica y quién), con las cifras como marcas `{Hn}`. Las tablas (zonas y medidas, monto y gasto, críticos, población, objeciones) y la línea de quién aprobó y cuándo las arma el código, sin el modelo.
- **S6** Verificación: la del módulo común (marcas solo de hechos numéricos, sin cifras sueltas, códigos de zona de la decisión). Además, el acta habla siempre de riesgo esperado: el código agrega una frase fija que lo dice y descarta un párrafo que afirme resultados ya logrados (lista corta de expresiones en código). Si algo falla: un reintento y después plantilla fija determinista. El acta dice si su prosa es de `ia` o de `plantilla`.
- **S7** Rutas (sección 7), solo Planeación: `POST /api/decisiones/{id}/acta` redacta y guarda una nueva (con la IA apagada o sin configurar sale con plantilla y lo dice; el acta no depende de la IA); `GET /api/decisiones/{id}/acta` devuelve la última, en JSON, con `markdown` listo para descargar. Tabla `actas` de la sección 6; cada redacción agrega una fila.
- **S8** Interfaz: en el seguimiento de cada decisión de la hoja Plan, «Redactar acta» (con progreso y reintento), la vista del acta y «Descargar en Markdown» (archivo `acta-decision-{id}.md`).

## Tasks

| ID | Specs | Ruta | Commit |
|---|---|---|---|
| T1 | S2–S7 | Servidor: hechos, generación, verificación, plantilla, rutas y pruebas (sección 9: 1, 4, 10) | 0483236 |
| T2 | S7, S8 | Interfaz en la hoja Plan y descarga; helpers con pruebas | 0483236 |
| T3 | S1 | Recorrido real y documentación | 0483236 |

## Log

- **L1** (2026-12-10) Decisiones de quien integra que el documento no fija: las tablas y la línea de quién aprobó las arma el código (el nombre de quien aprobó es un dato personal y no sale al modelo); con la IA apagada el acta sale con plantilla en vez de responder 422, porque es un documento interno que no debe depender de la IA.
- **L2** (2026-12-10) Servidor del acta (T1). Decisiones de quien implementa: los «críticos que bajan» por zona no están guardados en la intervención; salen de `decisiones::bajan` con el plan de la versión de la decisión solo si esa versión está en uso, y si no la celda dice «Sin dato» y no hay hecho (S3: nada se recalcula con otra versión). Hechos: `H1`–`H8` de la decisión y, por zona en orden de intervención, costo y críticos que bajan. Si un párrafo no pasa, se descarta toda la prosa de la IA (un reintento y luego plantilla). `POST` responde 201; `GET` de una decisión inexistente da 404 sin cuerpo y sin acta 404 con «Esta decisión todavía no tiene acta.». La fecha de aprobación va en hora de Colombia. El `markdown` y las secciones se guardan ya armados en `contenido`, junto con los hechos.
- **L3** (2026-12-10) Recorrido real con la imagen, PostgreSQL 16 y el servidor de IA del reto: el acta se redactó en 10 s con prosa del modelo y las cifras de la decisión (monto 5.000.000, gasto 3.647.500, críticos de 88 a 74); ocho secciones con cuatro tablas; la nota interna de la decisión no aparece y no hay ningún correo; con la IA apagada sale con plantilla y lo dice; en pantalla se ve y se descarga `acta-decision-1.md`; sin sesión 403 y decisión inexistente 404.
- **L4** (2026-12-10) Hallazgos del verificador independiente, cerrados: la prosa del modelo debe ser un solo párrafo de texto llano (sin saltos de línea, `#`, `<`, `>`, `[`, `]`, `|`, acento grave ni inicio de bloque; motivo «formato Markdown»), así ya no puede armar una sección falsa de «Quién aprobó»; todo lo que el código pone en el Markdown pasa por un escape único (nombre de quien aprobó, zonas, medidas, objeciones y prosa) y el JSON queda en texto llano; las cifras en palabras se rechazan con «cifra en palabras» (verificación común con boletín y biblioteca); la lista de resultado logrado suma los pretéritos («redujo», «bajó», «disminuyó», «ya está protegid»…), sin tildes. Efecto conocido: sin tildes, «bajo» (riesgo bajo) también cuenta como «bajó» y ese párrafo cae al reintento. La plantilla no cambió.
