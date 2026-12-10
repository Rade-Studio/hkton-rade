# segunda-opinion: la IA audita la estrategia antes de aprobar (reto 2, QVAC)

Rama `feat/segunda-opinion`, desde `main`. Antes de aprobar un presupuesto, Planeación puede pedir una segunda opinión: un modelo servido con QVAC interroga al motor con herramientas y devuelve objeciones y una mejora. La IA no calcula ni decide.
Pruebas: `cargo test` y `cargo clippy --all-targets` (motor y app), `npm run types:check` y `npm test` en `app/`. Cierre: jueves 10 de diciembre, 4:30 p. m.; congelar a las 3:00 p. m.

## Specs

- **S1** Pedido del líder (2026-12-10): «un segundo reto es utilizar su modelo de IA como SDK, pero ellos brindan un token para conectarse por el SDK a su servidor que estan compartiendo, sin embargo no sabria en que implementar la IA, me gustaria ayudar en la pleneacion y ejecucion de plan para identificar con IA posibles riesgos o posibles mejoras con eso». Sobre el documento de su compañero: «lo veo tan generico para un reto, no estamos imnovando tanto en el modelo, ya que debemos usar el modelo para algo sorprendente».
- **S2** Sin modelo local: «no vamos a correr ningun modelo local en un pc, ellos nos van a brindar unos servidores que ya corren el modelo y ya nos dieron el token».
- **S3** Encendido y apagado: «como esto es un reto aparte me gustaria tener un encendido y apagado rapido en la interfaz».
- **S4** Lo elegido por el líder: «Segunda opinión antes de aprobar (recomendado)», presentado así: «El modelo interroga al motor con herramientas y ataca la estrategia elegida: objeciones y una mejora, con cifras verificadas por código. Es lo menos genérico y va directo a la planeación.»
- **S5** Servidor de IA. API compatible con OpenAI por HTTP, con token Bearer y llamadas a herramientas.
  - La convocatoria nombra `https://64.226.114.64/v1/chat/completions` y el modelo «Qwen3.8-27B-Q4_K_M». Comprobado sin token (2026-12-10): responde 401 en `/v1/models` y `/v1/chat/completions`, y su certificado TLS es válido.
  - Configuración por variables de entorno del servidor: `QVAC_URL` (base, termina en `/v1`), `QVAC_API_KEY` (secreta) y `QVAC_MODELO` (opcional; si falta se toma el primero de `GET /v1/models`). El token nunca va al repo, a los registros ni al navegador.
  - La app llama al servidor directamente con su cliente HTTP, como hace con Telnyx. No hay servicio aparte.
- **S6** La app sin IA es la misma de hoy. Sin `QVAC_URL` o sin `QVAC_API_KEY`, la IA aparece como no disponible y no se llama a nadie. Con la IA apagada o caída, aprobar funciona igual: la segunda opinión nunca bloquea una decisión.
- **S7** Interruptor. Solo Planeación lo ve y lo mueve. Empieza apagado. El estado se guarda en la base y vale para toda la app.
- **S8** Privacidad. Al modelo salen solo cifras agregadas por zona. Nunca códigos de inmueble, direcciones, datos de hogares, teléfonos, notas ni textos de personas. El servidor no es del equipo, así que esto se prueba.
- **S9** Quién calcula. Toda cifra sale del motor. El modelo no escribe cifras: cita hechos por su identificador y la app pone el valor.
  - Cada herramienta devuelve hechos con identificador (`H1`, `H2`…), descripción, valor y unidad.
  - En sus textos el modelo escribe marcas como `{H3}`; la app las reemplaza por el valor del motor ya formateado.
  - Una objeción o una mejora se descarta si cita un hecho que no existe en esta consulta o si su texto trae dígitos fuera de una marca. Los códigos de zona (`ZD-01`) no cuentan como dígitos.
  - La respuesta dice cuántas se descartaron por no pasar esta verificación. Las objeciones válidas que pasan de tres se recortan sin contarse.
  - Las marcas son para cifras. Un hecho cuyo valor es texto (sí o no, una zona, un nivel, un estado) se escribe con palabras y se cita en la lista de hechos.
- **S10** Herramientas que el modelo puede llamar, todas sobre la versión de datos activa y solo con agregados por zona. Ninguna recibe un monto: todas usan el de la consulta (ver L8).
  1. `comparar_estrategias()`: para las tres estrategias, zonas financiadas, gasto, lo que sobra del monto, críticos después y personas protegidas.
  2. `robustez_de_zonas(zonas)`: por zona, críticos, cuántos son firmes y la estabilidad más baja, con el análisis de `riesgo::robustez`.
  3. `calidad_de_datos(zonas)`: por zona, viviendas con dato rellenado, pendientes de visita, dentro del polígono de otra amenaza, con amenaza distinta a su polígono y construcciones de 2026 sin visita.
  4. `condicion_de_hoy()`: zonas que hoy no están en condición normal por lluvia o clima, con su nivel.
  5. `siguiente_zona(criterio)`: la primera zona que quedó sin financiar, su costo, cuánto dinero adicional al monto hace falta para incluirla y cuántos críticos bajaría.
  6. `intervenciones_actuales()`: zonas con intervención aprobada, en ejecución o verificada.
- **S11** Encargo al modelo. Hace de contralor del plan: no justifica la decisión, la ataca. Devuelve hasta tres objeciones, ordenadas por gravedad (`alta`, `media`, `baja`), y a lo sumo una mejora concreta. Cada una con título, explicación en español sencillo y los hechos que la sostienen. Un veredicto: `aprobar`, `aprobar_con_reservas` o `revisar`. Sin hechos suficientes responde que no tiene objeciones y no inventa.
- **S12** Límites de la consulta. Hasta 6 rondas de herramientas y 12 llamadas en total; 60 segundos por petición al modelo y 120 en total. Si se agota, se responde con lo que haya o con un error claro. El servidor es compartido y a veces responde 503 «The server is busy, try again later»: cada petición se reintenta hasta 5 veces, con unos segundos de espera, dentro del tiempo total. `POST /api/segunda-opinion`: 6 por minuto.
- **S13** Registro. Cada opinión se guarda y solo se agrega: versión de datos, criterio, monto, contenido, modelo, origen, milisegundos, quién la pidió y cuándo.
- **S14** Contrato. Montos en miles de pesos, enteros, y criterios como en la decisión del plan.

  `GET /api/ia` → 200, solo Planeación (otros 403):

  ```json
  { "disponible": true, "encendida": false, "modelo": "nombre-del-modelo", "origen": "Servidor del reto" }
  ```

  `origen` sale de `QVAC_ORIGEN` (por defecto «Servidor del reto»). `modelo` es `null` si no está disponible.

  `POST /api/ia` con `{ "encendida": true }` → 200 con la misma forma. Encender sin estar disponible: 422 en `errors.encendida`.

  `POST /api/segunda-opinion` con `{ "monto": 45000000, "criterio": "criticos" }` → 200:

  ```json
  {
    "id": 1,
    "veredicto": "aprobar_con_reservas",
    "objeciones": [
      { "titulo": "…", "gravedad": "alta", "texto": "De los 14 críticos de ZD-01, 5 no son firmes.", "hechos": ["H3", "H4"] }
    ],
    "mejora": { "titulo": "…", "texto": "…", "hechos": ["H9"] },
    "hechos": [{ "id": "H3", "texto": "Críticos de ZD-01", "valor": "14", "herramienta": "robustez_de_zonas" }],
    "consultas": ["comparar_estrategias", "robustez_de_zonas"],
    "descartadas": 0,
    "modelo": "nombre-del-modelo",
    "origen": "Servidor del reto",
    "ms": 18400
  }
  ```

  `texto` llega ya con los valores puestos. `hechos` trae solo los citados. `mejora` puede ser `null`. Los números del ejemplo son ilustrativos.

  Errores, con mensaje en español: IA apagada o no disponible, 422 en `errors.ia`; monto o criterio inválidos, 422 como en `/api/estrategias`; el servidor de IA no responde o responde mal, 503 con `message`; Campo, Público y sin sesión, 403.
- **S15** Interfaz, en la hoja Plan y con el estilo «Plancha», dentro de `DecisionesPlan.tsx` o en archivos propios:
  - interruptor «IA» con el modelo y el origen, visible solo si está disponible;
  - botón «Pedir segunda opinión» junto a «Aprobar esta estrategia», para la estrategia y el monto elegidos; mientras espera lo dice y no bloquea aprobar;
  - resultado: veredicto, objeciones con su gravedad y sus hechos, la mejora, qué consultó, cuántas se descartaron, y la leyenda «Cifras del motor. La decisión es de Planeación.»;
  - con la IA apagada o no disponible no se muestra nada de esto.

## Tasks

| ID | Specs | Ruta | Commit |
|---|---|---|---|
| T1 | S5–S14 | Servidor: configuración, interruptor, herramientas sobre el motor, consulta con herramientas, verificación de hechos, registro y pruebas con un servidor de IA falso | 5ed2bfa |
| T2 | S3, S6, S15 | Interfaz: interruptor, botón y resultado en la hoja Plan; tipos y helpers con pruebas | 5ed2bfa |
| T3 | S5, S8 | Prueba con el servidor real y documentación (`docs/arquitectura-ia.md`, README) | 5ed2bfa |

Risk: item 2 (credencial de un servicio externo, rutas nuevas con permisos y datos que salen a un servidor que no es del equipo).

## Log

- **L1** (2026-12-10) Pedido del líder, reproducido en S1 a S3; eligió la opción de S4.
- **L2** Lo que dice la documentación de QVAC (v0.26 del SDK, v0.22 del CLI): el SDK corre modelos en el propio equipo; la inferencia delegada entre pares se quitó en la v0.19; lo que encaja con «servidor que ya corre el modelo y un token» es el servidor HTTP (`qvac serve --openai --api-key`), con `/v1/chat/completions`, herramientas y `response_format`. En ese servidor no se pueden pedir a la vez herramientas y salida con esquema, y el contexto por defecto es de 1.024 tokens salvo que el servidor lo configure. Fuentes: `docs.qvac.tether.io/cli/http-server`, `docs.qvac.tether.io/sdk/p2p-capabilities/rpc-servers`, `qvac.tether.io/changelog/sdk-v0-19-0`.
- **L3** La convocatoria (Tether Caribe Hack 2026), leída desde el índice de un buscador porque la página respondió 403: pide que la inferencia corra con QVAC en el dispositivo o en un dispositivo propio con QVAC Fabric expuesto por API, y ofrece el servidor de la organización con token. Criterios del premio de Tether: problema 25 %, QVAC local 25 %, diseño 15 %, Pears 10 %, creatividad 10 %, presentación en hardware local 10 %, arquitectura 5 %. Queda por confirmar con los organizadores si usar solo su servidor cuenta como local.
- **L4** El servidor nombrado responde 404 en `/openapi.json`, que `qvac serve` siempre publica; puede ser otro servidor compatible. Por eso la consulta no depende de `response_format`: pide JSON en el mensaje, valida y reintenta una vez.
- **L5** Prueba con el token real (2026-12-10), contra `https://64.226.114.64/v1`:
  - `GET /v1/models` → 200; hay un modelo, `qwen4-mtp` (`owned_by: llamacpp`).
  - Chat corto: 200 en 1,5 s. El modelo razona aparte (`reasoning_content`) y ese razonamiento gasta tokens de la respuesta: con `max_tokens` 80 el texto salió cortado. Hay que dar margen (del orden de 1.000 a 1.500). `chat_template_kwargs: {enable_thinking: false}` no lo apagó.
  - Herramientas: con dos funciones ofrecidas, pidió las dos en la misma respuesta, con argumentos correctos (`finish_reason: tool_calls`).
  - Segunda ronda con el resultado de las herramientas: 200 en 5,5 s; devolvió el JSON pedido, con veredicto y objeciones, citando los hechos como `{H1}` sin escribir números.
  - Entrada de 5.232 tokens: aceptada. `response_format: {type: json_object}`: funciona.
  - `/v1/embeddings`, `/v1/decisions` y `/v1/audio/transcriptions`: 404. Es un servidor solo de chat.
  - Dos de seis peticiones de chat respondieron 503 por servidor ocupado y pasaron al reintentar.
- **L6** (2026-12-10) El líder informó la respuesta de los organizadores a la duda de L3: «ellos mencionaron que si podemos usar un servidor de ellos». Se sigue con el servidor del reto por HTTP, sin modelo local.
- **L7** Decisiones de T1 que los Specs no fijan (2026-12-10):
  - `valor` de un hecho va sin unidad (`"14"`, `"44.830.900"`); la unidad viaja aparte y el modelo la escribe después de la marca. La respuesta trae también `unidad` en cada hecho. Desde plan-amplio (L3 de `odd/tasks/plan-amplio.md`) cada hecho trae además `tipo`, `sujeto` y `medida`, y cada objeción y la mejora, `partes`.
  - Se descarta también la objeción o mejora que no cita ningún hecho (S11 pide que cada una tenga los suyos), la que no trae título o gravedad válida, y las objeciones válidas pasadas de tres; todas suman en `descartadas`.
  - Códigos de zona permitidos: `Z` + una o dos mayúsculas + `-` + uno a tres dígitos, como palabra suelta. Cuenta como dígito cualquier carácter numérico Unicode, también en el título.
  - Límites: al pasar 6 rondas o 12 llamadas se pide la respuesta final con `tool_choice: "none"`; las llamadas pedidas después de la 12.ª reciben un mensaje de límite para que cada `tool_call_id` tenga respuesta.
  - 503: 5 intentos en total por petición, 3 s entre ellos, dentro de lo que quede de los 120 s; solo se reintenta el 503. Otros errores (401, 500, conexión) dan 503 al cliente sin reintentar; el registro solo anota el estado HTTP, nunca el cuerpo.
  - `max_tokens` 3.000 (L5 sugería 1.000 a 1.500; el JSON final con tres objeciones más el razonamiento necesita margen).
  - Robustez: el motor de la versión guarda `pesos` y `calidad` y calcula `riesgo::robustez::analizar` la primera vez que una consulta lo pide (`OnceLock`), no en cada petición del panel. No se tocó `crates/riesgo`.
  - Interruptor en la tabla `ia_interruptor`, que solo se agrega: manda la última fila; sin filas, apagado. Sin configuración, `GET /api/ia` informa `encendida: false` aunque haya una fila encendida.
  - `robustez_de_zonas` y `calidad_de_datos` sin zonas válidas usan las que financia la estrategia elegida (a lo sumo 10). «Dentro del polígono de otra amenaza» es la marca `multiamenaza` del motor; «dato rellenado», `dato_imputado`; «pendiente de visita», `requiere_visita`.
- **L8** Prueba de punta a punta (2026-12-10): imagen de la app + PostgreSQL 16 + el servidor real, tres consultas, entre 6 y 8 s cada una; el token no aparece en respuestas, base ni registros.
  - Fallo encontrado: con «criticos» y 45.000.000, el modelo llamó a las herramientas con otro monto (los hechos salieron como si fueran 45.000 miles: gasto 0, ninguna zona financiada, faltan 39.254.500 para ZI-05) y objetó que «el monto no financia ninguna zona», que es falso. Las cifras eran del motor, pero de otra pregunta. Por eso S10 ya no deja que el modelo elija el monto.
  - Lectura torpe de hechos de texto: «no se puede aprobar no», «condición de atención atencion», «zonas no financiadas ninguna».
  - El modelo leyó «dato rellenado» como algo bueno («solo 3 tienen dato rellenado») y razonó mal sobre «lo que falta» frente a lo que sobra del monto. Se aclaran las descripciones y se agregan el sobrante y el costo de la zona.
  - En dos de tres consultas se descartó una objeción; la descripción «Construcciones de 2026 sin visita» invita a escribir un año, que la verificación rechaza. Se quita el año de las descripciones.
- **L9** Correcciones tras L8 (T1, 2026-12-10):
  - `comparar_estrategias` y `siguiente_zona` no tienen parámetro `monto`; si el modelo lo manda, se ignora. Se quitaron `otro_monto` y su prueba.
  - Hechos nuevos: «Lo que sobra del monto con «X»» (monto − gasto) y «Costo de {zona}». Renombrados: «Dinero adicional al monto para incluir {zona}», «Personas que salen del riesgo crítico con «X»», «Viviendas con datos faltantes rellenados por estimación en {zona}», «Construcciones nuevas sin visita en {zona}». La descripción de `calidad_de_datos` dice que cada conteo es una debilidad. Ningún texto de hecho ni de herramienta lleva años.
  - Condición de hoy: el nivel sale con tilde («atención»). En Rust no había etiquetas de nivel reutilizables (solo en `resources/js/lib/clima.ts`), así que se agregó un `match` en `herramientas.rs` que traduce solo `atencion`.
  - Prompt: marcas solo para números con la unidad después (`{H1} %`, `{H2} miles de pesos`); hechos de texto con palabras y citados en `hechos`; leer cada descripción al pie de la letra; no pasar ni convertir montos. 1.755 bytes. `temperature` 0,2.
  - `descartadas` cuenta solo fallos de verificación; las válidas de más de tres se recortan sin contarse. Cada descarte se registra con `tracing::info!` y un motivo fijo: «forma inválida», «hecho inexistente», «cifra suelta», «sin hechos».
  - Interfaz: `nombresConsultas` (nombres legibles, sin repetir, desconocidos tal cual) y `textoDescartadas` en `lib/ia.ts`, usados en `SegundaOpinion.tsx`.
- **L10** Segunda pasada de punta a punta tras los ajustes (2026-12-10), misma imagen + PostgreSQL 16 + servidor real: tres consultas de 6, 8 y 16 s.
  - «criticos» con 45.000.000: los hechos ya son los del monto elegido (ZI-05, ZD-01 y ZD-03; gasto 44.830.900; sobran 169.100; quedan 58 críticos; 236 personas). El modelo objetó que «Mejor costo-beneficio» deja 50 críticos y saca a 292 personas con el mismo monto, que es lo que dice el motor.
  - Los hechos de texto se leen bien («está en atención», «56 %»).
  - Un descarte en tres consultas, anotado como «cifra suelta».
  - Token: 0 apariciones en respuestas, base y registros. Campo y sin sesión: 403. Aprobar con la IA encendida: 201.
  - Sin prueba automática de navegador en el repo: el recorrido de la interfaz se hizo con un navegador sin cabeza fuera del repo.
- **L11** Cierre de hallazgos del verificador y la revisión (2026-12-10):
  - Una marca `{Hn}` debe ir suelta: se descarta como «cifra suelta» si toca una letra, un dígito u otra marca (`{` o `}`), si lleva `-` justo delante, o si un `.` o una `,` la une directamente a un dígito o a otra marca. Valen `{H1}.`, `{H1}, {H2}`, `({H1})`, `{H1} %`, `{H1}%`, `«{H1}»` y `de {H1} a {H2}`.
  - Un código de zona solo vale si es una zona del plan de la versión activa (`Contexto::zonas_del_plan`, que `verificar` recibe); `ZD-450`, `ZZ-999` o `ZDX-01` son cifras sueltas.
  - Las dos peticiones salientes no siguen redirecciones (`configure_transport(|t| t.redirect(Policy::none()))`, API confirmada en `laravel-rust-client` 0.3).
  - Cotas: más de 24 llamadas a herramientas en una respuesta es una respuesta ilegible (503); título de más de 160 caracteres o texto de más de 1.200 se descarta como «forma inválida».
  - `zonas()` quita repetidas aunque no estén juntas, conservando el primer orden.
  - `GET /api/ia` 60 por minuto (cubeta `ia-estado`) y `POST /api/ia` 20 por minuto (cubeta `ia-interruptor`).
  - Interfaz: un 503 muestra el `message` del servidor y solo sin él cae en `IA_OCUPADA`; el botón de reintento sigue para todo error.
  - Tras nueve consultas reales: `comparar_estrategias` agrega «Número de zonas que financia «X»» (unidad `zonas`) tras la lista, para que el modelo no cuente zonas a mano.
  - Una cita entre paréntesis con solo ids (`(H19)`, `(H1, H2)`, `(H1 y H2)`, `H` mayúscula, sin espacios junto a los paréntesis) se quita del texto con el espacio de antes y sus ids cuentan como citados; un id inexistente descarta con «hecho inexistente». Un id suelto en la frase, `(h1)`, `( H1 )` o `(H1 14)` siguen siendo cifras sueltas.
  - Prompt: regla nueva «No escribas identificadores de hechos en la frase»; 1.864 caracteres.
  - Se entrega en un solo PR (#64) aunque pasa de 400 líneas: servidor, interfaz y pruebas no sirven por separado.
- **L12** Verificación, revisión y pasadas finales con el servidor real (2026-12-10):
  - Revisión nativa (riesgo y fiabilidad) sobre 5ed2bfa..f22a24c: aprobada, con seis observaciones no bloqueantes. Verificador independiente: pasa con hallazgos; el principal, que dos marcas pegadas formaban una cifra que no es del motor (`{H1}{H2}` → «145»). Se cerraron los de S9, las redirecciones, los tamaños, las zonas repetidas, el límite de `/api/ia` y el mensaje del 503 en la interfaz.
  - Tercera pasada, con la regla estricta: 4 descartes en 3 consultas. Un diagnóstico con una copia de construcción que anotaba el trozo descartado (no está en el repo) mostró que la regla estricta no descartó nada: el modelo contaba él mismo las zonas («financia solo 3 zonas») y citaba el id a secas («(H19)»). Por eso existen el hecho «Número de zonas que financia» y la cita entre paréntesis.
  - Cuarta pasada: 7 consultas reales de 10 a 18 s, 1 descarte (el modelo escribió «58» en un título). La objeción que compara con «Mejor costo-beneficio» vuelve a salir: 3 zonas y 58 críticos frente a 8 zonas, 50 críticos y 292 personas. Token: 0 apariciones en respuestas, base y registros.
  - No se hizo: pruebas de los tiempos de espera de 60 y 120 s, del 429 y de la interfaz en un navegador dentro del repo. Sin `QVAC_MODELO`, cada lectura de `/api/ia` consulta `/models`; en producción se fija la variable.
- **L13** (2026-12-10) El líder aportó el PDF oficial del reto («[Tether Caribe Hack 2026] QVAC challenge_final»). Corrige a L3, que salía del índice de un buscador:
  - Criterios reales: problema e impacto 25 %, implementación de QVAC 25 %, diseño y experiencia 15 %, creatividad y originalidad 15 %, presentación 15 %, arquitectura técnica 5 %. No hay criterio de Pears.
  - Permite usar «el servidor de inferencia que ponemos a disposición de los hackers» si el equipo no tiene cómputo para inferencia local. Prohíbe nubes de inferencia y APIs de pago.
  - Sus ejemplos (`curl` a `https://64.226.114.64/v1/chat/completions` con `Authorization: Bearer`, `tools` con funciones y `tool_choice` en «auto»; respuesta con `tool_calls`, `content: null` y `reasoning_content`) coinciden con lo que hace la app.
  - Pide repositorio abierto, desglose de la ruta de datos e inferencia, pasos de configuración y demostración en vivo. Faltaba mencionar el reto en el README; se agrega con esta entrada.
