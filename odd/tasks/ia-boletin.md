# ia-boletin: boletín por zona (bloque A del reto 2, IA y comunidad)

Rama `feat/ia-boletin`. Bloque A de `docs/requerimientos/reto2-ia-comunidad.md`, entero: base de guías, módulo común de IA, generación y verificación, estados, vista pública e interfaz. La tarea madre es `odd/tasks/ia-comunidad.md`.
Pruebas: `DB_CONNECTION=sqlite cargo test` y `cargo clippy --all-targets -- -D warnings` en `app/`; `npm run check`, `npm run types:check` y `npm test` en `app/`; recorrido en navegador sin cabeza con la imagen real, PostgreSQL y el servidor de IA del reto. Congelar a las 3:00 p. m. del 10 de diciembre.

## Specs

- **S1** Requisitos: bloque A (RF-A1 a RF-A7) y secciones 2, 3, 5, 6, 7, 8, 9 y 10 de `docs/requerimientos/reto2-ia-comunidad.md`. Lo de abajo fija lo que ese documento deja abierto; si algo choca, manda el documento.
- **S2** Guías (`app/data/guias.json`, sección 5). Cada guía tiene `id` (un nombre sin dígitos), `amenaza`, `texto`, `fuente`, `url`, `consultado`, `cita` (la frase de la fuente), `leida_en_la_pagina` y `revisado_por`.
  - Solo se usan y se muestran las guías con `revisado_por` lleno. Lo llena una persona; ningún código ni agente lo escribe.
  - Para una zona valen las guías de su amenaza y las `general`.
  - Sin al menos una guía revisada para la amenaza de una zona, su boletín no trae acciones y lo dice el borrador; no se inventa ninguna.
- **S3** Módulo común (regla 8). El cliente de chat (token, tiempos de 60 s por petición y 120 s en total, reintento ante 503, sin redirecciones, registro solo del estado HTTP) y la verificación de marcas (`{Hn}` solo de hechos numéricos, marcas mal formadas, cifras sueltas, códigos de zona válidos, citas entre paréntesis, `partes`) salen de `services/segunda_opinion` a un módulo común que usan la segunda opinión y el boletín. Es un traslado: el comportamiento de la segunda opinión no cambia y ninguna de sus pruebas se toca salvo por rutas de importación.
- **S4** Qué sale al modelo en un boletín (sección 3), y nada más: el código de la zona y su tipo de amenaza; la medida; el estado de la intervención; el nivel agregado de la zona; un hecho numérico `H1`, «Inmuebles en riesgo crítico que bajarían de nivel en la zona», solo si su valor es al menos `MINIMO_PUBLICO`; y los ids y textos de las guías que valen para la zona. Nunca montos, costos, notas, la estrategia, otras zonas, inmuebles, hogares, personas, teléfonos, direcciones ni barrios.
- **S5** Salida del modelo (RF-A2): una sola petición por zona, sin herramientas, con `response_format` de tipo `json_schema` estricto: `titulo` (≤ 80), `resumen` (≤ 280), `que_haremos` (hasta 3 de ≤ 120), `guias` (hasta 3 ids, de la lista enviada) y `sms` (≤ 160). Las longitudes se miden con las marcas ya reemplazadas.
- **S6** Verificación (RF-A3), sobre cada texto:
  - las cifras solo entran con la marca `{H1}`; cualquier otro dígito, una marca inválida o un id de guía escrito dentro de un texto lo invalidan;
  - el único código de zona permitido es el de la propia zona;
  - sin nombres de mes ni promesas de plazo («mañana», «la próxima semana», «este mes», «este año», «en pocos días»);
  - `guias`: ids que existen, revisadas y válidas para la zona;
  - si algo falla, un reintento; si vuelve a fallar, o el servidor está ocupado, caído o apagado a mitad del lote, plantilla fija. El motivo se registra con un texto fijo, nunca con el texto del modelo.
- **S7** Plantilla fija (principio 6): produce un boletín completo sin IA, con las mismas reglas de S6, a partir de la medida, la amenaza, `H1` si existe y las tres primeras guías revisadas de la zona. Cada boletín dice de dónde salió su texto: `ia` o `plantilla`.
- **S8** «Cuándo llamar» es un texto fijo en código, igual para todos los boletines. El líder eligió (2026-12-10): «En una emergencia llama al 123. Para reportes y trámites del Distrito, Línea 195.» Es el único texto público con dígitos que no pasa por marcas, porque no lo escribe el modelo ni quien edita.
- **S9** Estados (RF-A4) y reglas:
  - `POST /api/decisiones/{id}/boletines` crea un borrador por cada zona de esa decisión con intervención activa (aprobada, en ejecución o verificada), en una sola petición, zona por zona. Presupuesto total de 100 s: las zonas que no alcancen salen con plantilla. Con la IA apagada o sin configurar responde 422 como la segunda opinión.
  - A lo sumo un `borrador` y un `publicado` por decisión y zona. Redactar de nuevo retira el borrador anterior de esa zona y nunca toca el publicado.
  - `PATCH /api/boletines/{id}` edita solo un borrador (`titulo`, `resumen`, `que_haremos`, `guias`, `sms`), con las mismas reglas de S5 y S6: quien edita escribe `{H1}` donde va la cifra. Un texto que no pasa devuelve 422 con el motivo en español.
  - `POST /api/boletines/{id}/publicar`: borrador → publicado; el publicado anterior de esa zona pasa a retirado. `POST /api/boletines/{id}/retirar`: borrador o publicado → retirado.
  - Cancelar la intervención de una zona retira sus boletines. Aprobar, avanzar y verificar intervenciones no llaman al modelo ni esperan nada (principio 7).
  - Publicar, retirar y editar funcionan con la IA apagada (principio 5).
- **S10** Contrato de Planeación. `GET /api/boletines?decision={id}` y las respuestas de las rutas de S9 devuelven boletines así:

  ```json
  {
    "id": 7, "decision_id": 3, "zona": "ZD-01", "amenaza": "deslizamiento", "medida": "Mitigar con obra",
    "estado": "borrador", "texto_de": "ia", "motivo_plantilla": null,
    "plantilla": { "titulo": "…", "resumen": "… {H1} …", "que_haremos": ["…"], "guias": ["deslizamiento-vigilar-grietas"], "sms": "…" },
    "vista": { "titulo": "…", "resumen": "… 12 …", "que_haremos": ["…"], "sms": "…",
               "acciones": [{ "id": "deslizamiento-vigilar-grietas", "texto": "…", "fuente": "UNGRD", "url": "https://…" }],
               "cuando_llamar": "…" },
    "hechos": [{ "id": "H1", "texto": "Inmuebles en riesgo crítico que bajarían de nivel en la zona", "valor": "12", "unidad": "inmuebles" }],
    "guias_disponibles": [{ "id": "…", "texto": "…", "fuente": "…", "url": "…", "amenaza": "…" }],
    "modelo": "qwen4-mtp", "origen": "Servidor del reto", "ms": 5400,
    "creado_en": "…", "publicado_en": null
  }
  ```

  `plantilla` es lo que se edita (con marcas); `vista` es lo que verá la comunidad. `POST …/boletines` responde `{ "boletines": [...], "con_ia": 2, "con_plantilla": 1 }`. Todas son solo de Planeación (403 para Campo, Público y sin sesión), con los límites de la sección 7.
- **S11** Público (RF-A5). En `/api/panel`, dentro de `zonas[id]`, aparece `boletin` solo si hay uno publicado de la versión de datos activa y la intervención de la zona no está cancelada: `titulo`, `resumen`, `que_haremos`, `acciones` (`texto`, `fuente`, `url`), `cuando_llamar` y `publicado_en`. Nada más: ni `sms`, ni ids, ni modelo, ni quién publicó, ni montos. Sin clave nueva de primer nivel. Los tres roles lo reciben igual.
- **S12** Interfaz (RF-A6, RF-A7, regla 8):
  - Planeación, hoja Plan, junto al seguimiento de cada decisión: «Redactar boletines» (con progreso mientras espera, cancelar y reintentar), la lista de boletines por zona con su estado y de dónde salió el texto, y un editor del borrador con la vista previa de cómo lo verá la comunidad, la leyenda de `{H1}` con su valor, los contadores de longitud y la elección de hasta tres guías. Botones «Publicar» y «Retirar» con confirmación. «Usar como aviso» abre el flujo manual de Avisos con el `sms` de la vista precargado; nunca envía solo.
  - Ciudadanía: tarjeta del boletín en la ficha pública de la zona y en «Mi vivienda» cuando la vivienda es de esa zona: título, resumen, «Qué haremos», «Qué hacer mientras» con cada acción y su fuente enlazada, «Cuándo llamar» y la fecha de publicación. Marca visible: «Texto redactado con apoyo de IA y revisado por Planeación» cuando `texto_de` fue `ia` (el dato público para decidirlo es un booleano `con_ia`; se agrega a S11).
  - Estilo «Plancha», lenguaje sencillo, buen contraste, accesible con teclado.

## Tasks

| ID | Specs | Ruta | Commit |
|---|---|---|---|
| T1 | S2 | `app/data/guias.json` con sus fuentes y el cargador con pruebas | 4a2cd22 |
| T2 | S3 | Módulo común de IA; la segunda opinión lo usa sin cambiar de comportamiento | 4a2cd22 |
| T3 | S4–S11 | Servidor del boletín: generación, verificación, plantilla, estados, rutas, panel público y pruebas de la sección 9 | 4a2cd22 |
| T4 | S10–S12 | Interfaz de Planeación y tarjetas públicas; tipos y helpers con pruebas | 4a2cd22 |
| T5 | S1 | Recorrido real en navegador (criterio de aceptación 10.1) y documentación | 4a2cd22 |

## Log

- **L1** (2026-12-10) Guías: 36 recomendaciones reunidas por un agente de investigación, nueve por amenaza, de UNGRD, Cruz Roja Colombiana, Defensa Civil y Alcaldía de Barranquilla. Las de UNGRD, Cruz Roja y Defensa Civil se leyeron en la página o el PDF; las cinco de `barranquilla.gov.co` solo en el índice de un buscador, porque el sitio bloqueó la lectura directa (403), y llevan `leida_en_la_pagina: false`. El líder vio la lista completa con sus fuentes y aprobó las 31 leídas en su página; esas llevan `revisado_por: "ahernand53"`. Las cinco de la Alcaldía quedan con `revisado_por` vacío y no se usan.
- **L2** «Línea 195»: según `barranquilla.gov.co/linea-unica-195` es la línea única de atención para trámites y servicios del Distrito, no una línea de emergencias. Las fuentes del Distrito no coinciden sobre dónde reportar una emergencia: un comunicado de septiembre de 2026 dice 195 y otros dos dicen 123. Defensa Civil publica el 144 en su sitio. El líder eligió el texto de S8.
- **L3** Decisiones de diseño tomadas por quien integra, que el documento no fija: una petición genera todos los borradores de una decisión (el límite es de 3 por minuto); la edición humana pasa por la misma verificación, con `{H1}` como única forma de escribir una cifra (criterio 10.4); `H1` no se ofrece si es menor que `MINIMO_PUBLICO`; las guías `general` valen para cualquier zona.
- **L4** (2026-12-10) Servidor del boletín (T1, T2, T3). El cliente de chat y la verificación de marcas pasaron a `services/ia` (`mod.rs` y `marcas.rs`, con `Hecho`); `segunda_opinion` los reexporta y sus pruebas no cambiaron. Decisiones de quien implementa: «nivel agregado» es el nivel del puntaje medio de la zona con los umbrales del motor; la amenaza `incendio_forestal` del motor usa las guías `incendio`; `PATCH` es parcial (lo que no viene queda igual) y verifica el texto completo; tras un fallo del servidor, las zonas que faltan del lote salen con plantilla sin volver a llamarlo; publicar, editar y retirar devuelven 404 para boletines de otra versión de datos; `con_ia` se agregó al objeto público (S12); si la amenaza no tiene guías revisadas, el boletín sale sin acciones y el contrato de Planeación trae `aviso`. «Usar como aviso» (RF-A7, pedido de T4): `POST /api/avisos` acepta `boletin_id` opcional; el SMS es exactamente `vista.sms` de ese boletín, que debe estar publicado, ser de la versión activa y de la misma zona (422 si no); sin `boletin_id` la ruta no cambia.
- **L5** (2026-12-10) Correcciones tras la prueba real y el verificador. El framework corta cada petición a los 30 s: `POST /api/decisiones/{id}/boletines` declara `Timeout::after(120 s)` y `POST /api/segunda-opinion` 130 s. El lote redacta de a tres zonas a la vez (`tokio::join!` por grupos, sin dependencia nueva), en el orden del plan, dentro de 100 s; con el servidor falso los reintentos no esperan, así que la primera zona agota los cinco intentos y las demás salen con plantilla. El código de la propia zona vale tal cual (`Z-01`, `NORTE-1`, `zd-01`); la plantilla se verifica antes de guardarse y, si no pasa, la zona queda en `sin_boletin`; no se publica ni se usa como aviso un boletín con título, resumen o SMS vacíos; al guardar se relee la intervención y publicar se niega si está cancelada. Se rechazan ids de cualquier guía del archivo, `{H1}/{H1}` y `{H1}:{H1}`; «Qué haremos» acepta cero frases. El SMS de «Usar como aviso» pasa por la misma normalización (`gsm`) que el aviso manual, y su largo se mide sobre lo normalizado.

- **L6** (2026-12-10) Recorridos reales con la imagen, PostgreSQL 16 y el servidor de IA del reto.
  - Primero: `POST /api/decisiones/{id}/boletines` con tres zonas fue cortado por el framework a los 30 s (503 «Server Error») y no se guardó nada. El framework corta toda petición a los 30 s salvo que la ruta declare su límite. Lo mismo valía, sin haberse notado, para `POST /api/segunda-opinion`, que ya estaba en producción con un tope propio de 120 s.
  - Verificador independiente sobre 46486ed: pasa con hallazgos. Nada interno llega al público; ninguna cifra sin respaldo pasa por el modelo ni por edición humana; permisos correctos. Halló que un boletín podía salir en blanco con códigos de zona de otra forma y que una cancelación durante la redacción dejaba un borrador publicable. Cerrados en L5.
  - Segundo recorrido, tras los arreglos: tres boletines redactados a la vez en 13,2 s, los tres con texto de la IA; editar con una cifra suelta da 422; publicar; la vista pública trae solo `titulo`, `resumen`, `que_haremos`, `acciones`, `cuando_llamar`, `publicado_en` y `con_ia`; cancelar la intervención retira el boletín y desaparece de la vista pública; con la IA apagada lo publicado sigue y redactar responde 422; Campo y sin sesión, 403. En pantalla: lista, editor con vista previa, aviso por SMS de solo lectura en el publicado. Sin errores de consola.
  - En ese recorrido el modelo escribió «Hay 11 inmuebles en riesgo crítico» con `H1`, que mide cuántos bajarían de nivel (la zona tiene 12 críticos). Se aclaró en las instrucciones qué mide `H1`. Sigue valiendo el límite conocido: el código garantiza el origen de la cifra, y Planeación revisa la frase antes de publicar.
  - No se recorrió en navegador la tarjeta pública de la ficha de la zona ni la de «Mi vivienda»: el guion no logró elegir la zona en el formulario ciudadano. Su contenido se comprobó por la API.
- **L7** (2026-12-10) Hallazgos del verificador independiente, cerrados: las cifras en palabras se rechazan con «cifra en palabras» en el texto del modelo y en las ediciones (verificación común con biblioteca y acta); la plantilla no tenía ninguna y no cambió. Capacidades: una lista de modelos vacía no se guarda, y sin `QVAC_MODELO` el modelo de texto es el primer id que no es de embeddings ni de voz.
