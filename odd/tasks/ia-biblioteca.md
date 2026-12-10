# ia-biblioteca: explicaciones para «Mi vivienda» (bloque B del reto 2, IA y comunidad)

Rama `feat/ia-biblioteca`. Bloque B de `docs/requerimientos/reto2-ia-comunidad.md`, entero. Se apoya en el módulo común de IA y en la base de guías que llegaron con el bloque A (`odd/tasks/ia-boletin.md`). La tarea madre es `odd/tasks/ia-comunidad.md`.
Pruebas: `DB_CONNECTION=sqlite cargo test` y `cargo clippy --all-targets -- -D warnings` en `app/`; `npm run check`, `npm run types:check` y `npm test` en `app/`; recorrido en navegador sin cabeza con la imagen real, PostgreSQL y el servidor de IA del reto. Congelar a las 3:00 p. m. del 10 de diciembre.

## Specs

- **S1** Requisitos: bloque B (RF-B1 a RF-B6) y secciones 2, 3, 5, 6, 7, 8, 9 y 10 de `docs/requerimientos/reto2-ia-comunidad.md`. Lo de abajo fija lo que ese documento deja abierto; si algo choca, manda el documento.
- **S2** Combinaciones (RF-B1): una por cada trío (tipo de amenaza de la zona, nivel del inmueble, medida de la zona) que exista en la versión de datos activa. La clave es estable y legible, por ejemplo `inundacion|alto|mitigar`.
- **S3** Qué sale al modelo (sección 3), y nada más: la combinación (amenaza, nivel, medida, con sus nombres en español), la lista cerrada de marcadores de S5 con lo que significa cada uno, y los ids y textos de las guías revisadas que valen para esa amenaza. Nunca una vivienda, una dirección, un código de inmueble, un hogar, una persona, una zona concreta ni una cifra.
- **S4** Salida del modelo (RF-B2): una petición por combinación, sin herramientas, con `json_schema` estricto: `resumen` (hasta 60 palabras), `por_que` (hasta 3 frases) y `guias` (hasta 3 ids de la lista enviada).
- **S5** Marcadores (RF-B3). Lista cerrada, definida en código a partir de campos que `POST /api/vivienda` ya devuelve hoy, con la forma `{nombre}`. Solo entran campos que esa ruta ya muestra a quien consulta su vivienda; ninguno nuevo. Cualquier otro marcador, una llave sin cerrar o un dígito suelto invalida el texto. Los valores los pone el código al mostrar la explicación.
- **S6** Verificación: la de S5; `guias` existentes, revisadas y válidas para la amenaza (más las `general`); sin ids de guía dentro de los textos; sin nombres de mes ni promesas de plazo. Si falla: un reintento y después plantilla fija (principio 6), determinista, con las mismas reglas. Cada explicación dice si su texto es de `ia` o de `plantilla`. Los descartes se registran con motivo fijo.
- **S7** Generación (RF-B2, regla 8). `POST /api/explicaciones/generar` crea borradores para las combinaciones de la versión activa que no tienen uno vigente, una tras otra, con un presupuesto de 90 s por petición; responde el estado de cada combinación (`generada`, `plantilla`, `pendiente`) y cuántas quedan pendientes, para que la interfaz siga pidiendo dentro del límite de 2 por minuto. Un fallo en una no detiene las demás. Con la IA apagada o sin configurar: 422. Generar de nuevo una combinación crea un borrador nuevo y nunca pisa una aprobada.
- **S8** Estados (RF-B4): `borrador → aprobada`. `POST /api/explicaciones/{id}/aprobar` aprueba una; aprobar una nueva versión de una combinación retira la aprobada anterior. «Aprobar las revisadas» es de la interfaz: aprueba, una por una, las que la persona marcó como leídas. Aprobar funciona con la IA apagada. `GET /api/explicaciones` lista las de la versión activa con su estado, su texto con marcadores, una vista de ejemplo con valores de muestra y las guías con su fuente.
- **S9** «Mi vivienda» (RF-B5, RF-B6). `POST /api/vivienda` agrega `explicacion` solo si hay una aprobada, de la versión de datos activa, para la combinación de esa vivienda: `resumen` y `por_que` con los marcadores ya llenos por código, `acciones` (`texto`, `fuente`, `url`) y `con_ia`. Sin ella, la respuesta es la de hoy. Esa ruta nunca llama al modelo, ni directa ni indirectamente. Marca visible cuando `con_ia`: «Texto redactado con IA y revisado por Planeación».
- **S10** Datos: tabla `explicaciones` de la sección 6, más `version` (regla 8: van atadas a la versión de datos). Rutas y límites de la sección 7. Solo Planeación en todo salvo lo que ya es público en `POST /api/vivienda`.
- **S11** Interfaz. Planeación: una entrada «Biblioteca de explicaciones» donde ya vive lo de Planeación sobre ciudadanía o datos (se elige el sitio que menos estorbe y se dice cuál), con «Generar biblioteca» (progreso por combinación, cancelar, reintentar), la lista por combinación con estado y origen del texto, la vista de ejemplo, «Aprobar» y «Aprobar las revisadas». Ciudadanía: bajo «Explícamelo», la explicación aprobada con sus acciones y fuentes y la marca; sin ella, lo de hoy.

## Tasks

| ID | Specs | Ruta | Commit |
|---|---|---|---|
| T1 | S2–S10 | Servidor: combinaciones, generación, verificación, plantilla, estados, rutas, `explicacion` en «Mi vivienda» y pruebas de la sección 9 (2, 4, 7, 9) | pendiente |
| T2 | S8, S9, S11 | Interfaz de Planeación y de «Mi vivienda»; tipos y helpers con pruebas | pendiente |
| T3 | S1 | Recorrido real en navegador (criterio de aceptación 10.2) y documentación | pendiente |

## Log

- **L1** (2026-12-10) Decisiones de quien integra que el documento no fija: la generación va por tandas de 90 s que la interfaz encadena, en vez de un trabajo en segundo plano; se agrega `version` a la tabla; las guías `general` valen para cualquier combinación.
