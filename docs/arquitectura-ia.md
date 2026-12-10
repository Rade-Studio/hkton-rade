# Segunda opinión con IA

Antes de aprobar un presupuesto, Planeación puede pedir una segunda opinión: un modelo de lenguaje ataca la estrategia elegida y devuelve hasta tres objeciones y una mejora. La IA no calcula ni decide: toda cifra sale del motor (`crates/riesgo`) y aprobar nunca depende de ella.

## Dónde corre el modelo

```
Navegador de Planeación ──> App (Rust) ──> Servidor de inferencia QVAC del reto
                              │  ▲              POST /v1/chat/completions, token Bearer
                              ▼  │
                        Motor de riesgo (en memoria): responde a las herramientas
```

El modelo corre en el servidor de inferencia de QVAC que la organización del reto pone a disposición de los equipos, no en la app ni en un equipo del grupo. La convocatoria lo permite cuando el equipo no tiene cómputo para inferencia local, y nombra el modelo Qwen3.8-27B-Q4_K_M; el servidor lo anuncia como `qwen4-mtp`. La app no llama a ninguna otra IA: es la única salida de inferencia del código. La app lo llama directamente con su cliente HTTP, por la API compatible con OpenAI de ese servidor (`POST {QVAC_URL}/chat/completions`, con herramientas). No hay servicio aparte.

## Variables

| Variable | Qué es |
|---|---|
| `QVAC_URL` | Base de la API, termina en `/v1` |
| `QVAC_API_KEY` | Token (secreto). Solo se lee de la configuración del servidor y solo viaja en el encabezado `Authorization` hacia `QVAC_URL`; nunca va a registros, respuestas al navegador ni la base |
| `QVAC_MODELO` | Opcional; si falta, el primero de `GET {QVAC_URL}/models` que no es de embeddings ni de voz |
| `QVAC_ORIGEN` | Texto que se muestra junto al modelo; por defecto «Servidor del reto» |

Sin `QVAC_URL` o sin `QVAC_API_KEY` la IA aparece como no disponible y no se llama a nadie. El interruptor (`POST /api/ia`) empieza apagado, se guarda en la base y vale para toda la app.

## Ruta de una consulta

1. Planeación pide `POST /api/segunda-opinion` con monto (miles de pesos) y criterio.
2. La app manda al modelo un encargo (contralor del plan), la estrategia y el monto, y las seis herramientas: `comparar_estrategias`, `robustez_de_zonas`, `calidad_de_datos`, `condicion_de_hoy`, `siguiente_zona` e `intervenciones_actuales`.
3. Ninguna herramienta recibe un monto: todas usan el de la consulta, aunque el modelo mande otro (Log L8). El modelo pide herramientas; la app las corre en memoria sobre la versión de datos activa y responde con hechos numerados (`H1`, `H2`…), cada uno con descripción, valor y unidad. La robustez usa `riesgo::robustez::analizar` (semilla, corridas y rangos por defecto), calculada una vez por versión.
4. El modelo responde un JSON con veredicto, objeciones y mejora. Las marcas `{H3}` son solo para números (la unidad la escribe el modelo después); un hecho de texto (sí o no, zonas, nivel, estado) se dice con palabras y se cita en la lista de hechos. Las descripciones de los hechos dicen cuántas zonas financia cada estrategia, lo que sobra del monto, el costo de la zona siguiente y el dinero adicional para incluirla, y que los conteos de calidad son debilidades de los datos; ninguna lleva años.
5. La app verifica. Una marca debe ir suelta: no puede tocar una letra, un dígito u otra marca, ni llevar `-` delante, ni quedar unida por `.` o `,` a un dígito o a otra marca (así no se arman cifras como `{H1}{H2}` o `{H2}.{H1}`); `{H1}.`, `{H1}, {H2}`, `({H1})` y `{H1} %` valen. Solo se permiten los códigos de zona del plan de la versión activa. Una cita entre paréntesis que solo trae ids (`(H19)`, `(H1, H2)`, `(H1 y H2)`) se quita del texto con el espacio de antes y sus hechos cuentan como citados; si un id no existe, se descarta. Un id suelto en la frase (`H13 lista…`) es una cifra suelta. Solo un hecho cuyo valor es una cifra puede ir en una marca: marcar uno de texto (sí o no, una zona, una lista de zonas, un nivel, un estado) descarta con «marca de texto», aunque ese hecho sí se puede citar en la lista o entre paréntesis; cada hecho sabe si es cifra desde que la herramienta lo crea, y ese dato no sale del servidor. Todo lo que empieza como marca y no lo es (`{Hn}`, `{H}`, `{H 3}`, `{h3}`, `{H3 }`, `{H3` sin cerrar) descarta con «marca inválida»; un id inexistente, con «hecho inexistente». El encargo usa ids de ejemplo que no existen (`{Hx}`, `{Hy}`, `{Hz}`) y pide tomar cada id del resultado cuya descripción dice lo mismo que la frase. Además: pone el valor del motor en cada marca y descarta toda objeción o mejora que cite un hecho inexistente, que no cite ninguno o que traiga dígitos fuera de una marca . La respuesta dice cuántas se descartaron por no pasar esta verificación (las válidas de más de tres se recortan sin contarse) y trae solo los hechos citados. Cada descarte se registra solo con un motivo fijo, nunca con el texto del modelo.
6. La respuesta (`POST /api/segunda-opinion`) trae `veredicto`, `objeciones`, `mejora`, `hechos`, `consultas`, `descartadas`, `modelo`, `origen`, `ms` e `id`. Cada objeción y la mejora traen `titulo` (texto llano), `texto` con los valores puestos, `hechos` y `partes`: el `texto` troceado en orden en `{ "t": "…" }` y `{ "h": "H7", "v": "3" }`, una parte `h` por cada marca; unir los `t` y los `v` da exactamente `texto`, y las citas entre paréntesis quitadas no dejan parte. Cada hecho trae `id`, `texto`, `valor`, `unidad`, `herramienta`, `tipo` (`estrategia`, `zona` o `general`), `sujeto` (nombre de la estrategia, código de zona o `null`) y `medida` (la descripción sin el sujeto). `tipo`, `sujeto`, `medida` y `partes` son solo de la respuesta: al modelo los hechos le llegan como siempre (`id`, `descripcion`, `valor`, `unidad`).
7. La opinión se guarda en `segundas_opiniones` (solo se agrega) con versión, criterio, monto, contenido, modelo, origen, milisegundos y quién la pidió.

## Última opinión guardada

`GET /api/segunda-opinion/ultima?criterio=&monto=` (solo Planeación; mismas validaciones y 422 que el POST) lee `segundas_opiniones` y nunca llama al servidor de IA: sirve con la IA apagada, sin configurar o caída, y no consume el cupo del modelo. Devuelve la última fila de la versión de datos activa con ese criterio y monto; si no hay, la última de la versión, nunca de otra. El cuerpo es el `contenido` guardado tal cual, más `id`, `guardada: true`, `guardada_en` (ISO 8601), el `criterio` y el `monto` de esa fila y `coincide` (si ambos son los pedidos). Sin ninguna opinión en la versión: 404 con «Todavía no hay una opinión guardada para esta versión de datos.». En la hoja Plan, «Ver la última guardada» la muestra con la banda «Opinión guardada el …» y, si no es de la selección, sobre qué estrategia y monto es.

## Capacidades del servidor

`GET /api/ia` y `POST /api/ia` devuelven `capacidades: { texto, embeddings, voz }`, deducidas de los ids que publica `GET {QVAC_URL}/models` (embeddings: `embed`, `gte`, `bge`, `e5`; voz: `tts`, `speech`, `supertonic`, `chatterbox`; cualquier otro es de texto). La lista se pide una vez por proceso y por URL; un fallo o una lista vacía no se guarda y deja solo `texto` si `QVAC_MODELO` está fijado. Sin configuración las tres son `false` y no sale ninguna petición. La pantalla las muestra en una línea junto al interruptor («Capacidades: texto»).

Resultado real del servidor del reto (comprobado el 2026-12-10): `GET /models` devuelve solo `qwen4-mtp`; `/embeddings`, `/audio/speech`, `/audio/transcriptions` y `/rerank` responden 404. Por eso RF-E2 (búsqueda semántica) y RF-E3 (voz) no aplican y la app no ofrece nada de ellas (RF-E4). La transcripción de voz queda fuera de alcance por privacidad.

## Qué sale y qué no

Sale: el encargo, la estrategia y el monto, y hechos agregados por zona (conteos, montos, niveles y códigos de zona).

No sale nunca: códigos de inmueble, direcciones, datos de hogares o personas, teléfonos, notas de las decisiones ni textos de personas. Una prueba (`tests/segunda_opinion.rs`) captura cada petición al servidor falso y lo comprueba.

## Límites

- Hasta 6 rondas de herramientas y 12 llamadas en total; después se pide la respuesta final sin herramientas.
- 60 s por petición al modelo y 120 s en total.
- Un 503 («The server is busy») se reintenta hasta 5 intentos, con 3 s entre ellos, dentro del tiempo total.
- Si el JSON final no se puede leer, se pide una vez más; si vuelve a fallar, 503 con un mensaje en español.
- `temperature` 0,2 y `max_tokens` 3.000: el modelo gasta tokens de salida en su razonamiento aparte, que la app ignora.
- `POST /api/segunda-opinion`: 6 por minuto.
- `GET /api/segunda-opinion/ultima`: 60 por minuto, con su propio cupo.
- `GET /api/ia`: 60 por minuto; `POST /api/ia`: 20 por minuto.
- Las dos peticiones al servidor de IA no siguen redirecciones.
- Una respuesta con más de 24 llamadas a herramientas se trata como ilegible; un título de más de 160 caracteres o un texto de más de 1.200 se descarta como «forma inválida».

## Boletín por zona

El cliente de chat (`services/ia`) y la verificación de marcas (`services/ia/marcas.rs`) son comunes a la segunda opinión y al boletín; `services/boletines.rs` arma el boletín.

- **Qué sale**: por zona, un mensaje con `zona`, `amenaza`, `medida`, `estado_intervencion`, `nivel` (del puntaje medio de la zona), `hechos` (solo `H1`, «Inmuebles en riesgo crítico que bajarían de nivel en la zona», si vale al menos 5) y `guias` (`id` y `texto` de las guías revisadas de su amenaza y las `general`). Nunca montos, costos, notas, estrategia, otras zonas, inmuebles, hogares, teléfonos, direcciones ni barrios. Una petición por zona, sin herramientas, con `response_format` `json_schema` estricto; las zonas van de a tres a la vez y el resultado sale en el orden del plan. La ruta declara `Timeout::after(120 s)` (y `POST /api/segunda-opinion`, 130 s): el corte de 30 s del framework no termina el trabajo antes que el presupuesto de 100 s. `tests/boletines.rs` captura cada petición y lo comprueba.
- **Verificación**: cifras solo con `{H1}` (cualquier dígito Unicode cuenta como cifra); una marca no se une por `/` o `:` a otra marca o a un dígito; solo el código de la propia zona, tal cual está escrito y sin pegarse a otra letra, cifra o marca; sin meses ni plazos («mañana», «la próxima semana», «este mes», «este año», «en pocos días»); sin ids de guía en el texto (de todas las del archivo, revisadas o no); «Qué haremos» de cero a tres frases; guías revisadas y de la zona; longitudes con las marcas puestas (título 80, resumen 280, hasta tres frases de 120, SMS 160, medido después de la normalización con la que se envía). Si no pasa, un reintento; luego plantilla. Servidor caído u ocupado, IA apagada a mitad del lote o lote de más de 100 s: plantilla para esa zona y las siguientes. El motivo se guarda con un texto fijo.
- **Plantilla fija**: «Plan de prevención en la zona ZD-01»; «En la zona ZD-01, con amenaza de deslizamiento, el Distrito aprobó esta medida: mitigar con obra. Con el plan, {H1} inmuebles en riesgo crítico bajarían de nivel.»; dos frases fijas por medida; las tres primeras guías; un SMS sin cifras. Pasa la misma verificación antes de guardarse; si ni la plantilla pasa, esa zona no deja borrador y la respuesta la lista en `sin_boletin` con su motivo. Al guardar se relee cada intervención: una zona cancelada mientras se redactaba tampoco deja borrador.
- **Cuándo llamar** (fijo): «En una emergencia llama al 123. Para reportes y trámites del Distrito, Línea 195.»
- **Estados**: `borrador → publicado → retirado`, en la tabla `boletines`. A lo sumo un borrador y un publicado por decisión y zona; redactar de nuevo retira el borrador anterior y nunca el publicado; publicar retira el publicado anterior y se niega (422) si el título, el resumen o el SMS quedan vacíos o si la intervención está cancelada; cancelar la intervención retira sus boletines. Editar pasa por la misma verificación (`{H1}` es la única forma de escribir una cifra). Publicar, editar y retirar no llaman al modelo.
- **Público**: `zonas[id].boletin` en `/api/panel` (`titulo`, `resumen`, `que_haremos`, `acciones` con `texto`, `fuente` y `url`, `cuando_llamar`, `publicado_en`, `con_ia`), solo publicado, de la versión activa y con la intervención no cancelada; igual para los tres roles.

## Biblioteca de explicaciones para «Mi vivienda»

`services/explicaciones.rs` usa el cliente común (`services/ia`) y las guías revisadas.

- **Combinaciones**: una por trío (amenaza de la zona, nivel y medida de la vivienda, los que muestra `POST /api/vivienda`) entre las viviendas de la versión activa, con las claves del motor: `inundacion|alto|obra`. Los datos del reto dan 25. Se generan de a tres a la vez, en orden.
- **Qué sale**: la combinación (claves y nombres en español), la lista cerrada de marcadores con lo que significa cada uno y `id` y `texto` de las guías de la amenaza y las `general`. Nunca una vivienda, dirección, código, hogar, persona, zona concreta ni cifra. Una petición por combinación, sin herramientas, con `json_schema` estricto: `resumen` (hasta 60 palabras), `por_que` (de una a tres frases) y `guias` (hasta tres ids enviados). `tests/explicaciones.rs` captura cada petición.
- **Marcadores** (lista cerrada, de campos que `POST /api/vivienda` ya devuelve): `{nivel}` (`vivienda.n`), `{puntaje}` (`vivienda.p`, con coma decimal y un decimal: «83,7»), `{medida}` (`vivienda.medida`), `{barrio}` (`vivienda.b`) y `{zona}` (`zona.nom`). Otro marcador, una llave suelta o un dígito invalidan el texto.
- **Verificación**: lo anterior, sin ids de guía en el texto, sin meses ni plazos, guías revisadas de la amenaza o `general`. Si no pasa, un reintento; luego plantilla fija determinista. Si el servidor falla, plantilla para esa combinación y el lote sigue. Motivos fijos.
- **Generación**: `POST /api/explicaciones/generar` atiende las combinaciones sin borrador ni aprobada (o las de `claves`, de nuevo) hasta agotar 90 s; las que no alcanzan quedan `pendiente` y la interfaz vuelve a pedir. La ruta tiene un límite de 110 s para que la tanda la corte el presupuesto y no el marco. Regenerar retira el borrador anterior y nunca la aprobada.
- **Estados**: `borrador → aprobada`, y `retirada` para la aprobada anterior al aprobar otra o el borrador anterior al regenerar. Aprobar no llama al modelo.
- **Público**: `POST /api/vivienda`, con clave de visita, agrega `explicacion` (`resumen` y `por_que` con los valores puestos, `acciones` con `texto`, `fuente` y `url`, y `con_ia`) solo si hay una aprobada de la versión activa para la combinación de esa vivienda. Nunca llama al modelo y sigue con la IA apagada.

## Acta de la decisión

`services/actas.rs` y `POST`/`GET /api/decisiones/{id}/acta` (solo Planeación). Las cifras son hechos numerados de la decisión guardada y sus intervenciones (monto, gasto, críticos antes y después esperados, población protegida y, por zona, costo y críticos que bajan); los críticos por zona salen del plan de la versión de la decisión solo si es la que está en uso, si no la tabla dice «Sin dato». Al modelo sale una sola petición sin herramientas, con `json_schema` estricto: estrategia, zonas con medida y estado, hechos y títulos y gravedades de las objeciones de la última segunda opinión de esa estrategia, monto y versión. Nunca notas, nombres, correos ni inmuebles. Devuelve tres párrafos (contexto, estrategia, verificación) con marcas `{Hn}` que pasan por `ia::marcas::sustituir` y por una lista corta de expresiones de resultado logrado; un reintento y luego plantilla fija. Las tablas, el aviso fijo de riesgo esperado y la línea de quién aprobó las arma el código. Con la IA apagada, sin configurar o caída, el acta sale con plantilla. Cada redacción agrega una fila a `actas`.

Cada párrafo del modelo debe ser un solo párrafo de texto llano: sin saltos de línea, sin `#`, `<`, `>`, `[`, `]`, `|` ni acento grave y sin empezar como bloque de Markdown («formato Markdown»); la lista de resultado logrado incluye los pretéritos («redujo», «bajó», «disminuyó», «ya está protegida»…), sin tildes ni mayúsculas. Todo lo que el código pone en el Markdown (prosa, nombre de quien aprobó, zonas, medidas, objeciones) pasa por un solo escape: saltos de línea a espacio, `<` y `>` como entidades y signos de Markdown con `\`; el JSON de la pantalla queda en texto llano.

Boletín, biblioteca y acta comparten `ia::marcas::sin_cifras_en_palabras`: una lista cerrada de cardinales desde «dos» (también «cien», «mil», «millón», «docena», «decena», «centenar»), como palabras enteras y sin tildes ni mayúsculas, rechaza con «cifra en palabras» el texto del modelo y las ediciones de Planeación; «un», «una», «uno» y los ordinales pasan. La biblioteca rechaza cualquier id del archivo de guías dentro del texto, revisada o no.
