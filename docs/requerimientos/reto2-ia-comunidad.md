# Requerimiento de mejora — Reto 2: la IA que defiende la decisión y la explica a la comunidad

Documento del líder del equipo (2026-12-10), reproducido tal como lo entregó.

Base: `main` con la segunda opinión (`services/segunda_opinion`, `config/ia.rs`, `docs/arquitectura-ia.md`) y la decisión del plan ya implementadas.

## 1. Objetivo

Hoy la IA solo sirve a Planeación: cuestiona la estrategia antes de aprobar. Esta mejora cierra el ciclo con la comunidad **sin cambiar el motor ni arriesgar el reto 1**:

- **A. Boletín por zona:** lo que se decidió, explicado en lenguaje claro, revisado y publicado por Planeación.
- **B. Biblioteca de explicaciones** para «Mi vivienda», generada de antemano, revisada y aprobada.
- **C. Última opinión guardada:** la demo no depende de la latencia del servidor.
- **D. Acta de la decisión:** el documento interno que se firma.
- **E. Capacidades opcionales** del servidor (embeddings, voz), solo si existen.

## 2. Principios (obligatorios)

1. El motor calcula; la IA solo redacta o cuestiona.
2. Toda cifra pasa por marcas `{H#}` y por la **misma verificación** de `segunda_opinion`. Se generaliza esa tubería; no se copia.
3. Nada generado llega a la comunidad sin revisión y publicación explícita de Planeación.
4. Las **acciones de seguridad no las escribe el modelo**: solo elige ids de una base de guías verificadas (`app/data/guias.json`) y el código pone el texto.
5. La app funciona sin IA. Lo ya publicado o aprobado sigue visible aunque la IA esté apagada o caída.
6. Si el modelo falla o no pasa la verificación, hay una **plantilla fija determinista** (sin IA) que produce un texto aceptable.
7. Aprobar y verificar intervenciones nunca dependen de la IA.
8. Todo respeta el interruptor `POST /api/ia`.

## 3. Qué puede salir al modelo

| Función | Sale | No sale nunca |
|---|---|---|
| Boletín | código y tipo de amenaza de la zona, medida, críticos que bajan, nivel agregado, estado; ids y textos de guías | montos, notas, decisiones internas, viviendas, hogares, teléfonos, direcciones, barrios con menos de 5 (`MINIMO_PUBLICO`) |
| Biblioteca | combinación genérica (amenaza, nivel, medida) y guías | cualquier vivienda o persona |
| Acta (interna) | lo del boletín más monto, gasto, estrategia, conteos de población protegida y resumen de la última segunda opinión | notas, personas, inmuebles |

Una prueba captura cada petición al servidor falso y lo comprueba, como en `tests/segunda_opinion.rs`.

## 4. Requerimientos funcionales

### A. Boletín por zona

- **RF-A1** En cada decisión con intervenciones activas, botón «Redactar boletines» (solo Planeación, IA encendida). Genera un borrador por zona financiada. **No** ocurre al aprobar: aprobar nunca espera a la IA.
- **RF-A2** Salida JSON estricta (sin herramientas, con `json_schema`): `titulo` (≤ 80), `resumen` (≤ 280), `que_haremos` (≤ 3 ítems de ≤ 120), `guias` (≤ 3 ids) y `sms` (≤ 160). «Qué hacer mientras» se arma con los textos de las guías elegidas; «cuándo llamar» es plantilla fija (Línea 195).
- **RF-A3** Verificación: cifras solo con marcas `{H#}` verificadas; ids de guía existentes y de la amenaza de la zona; sin montos, fechas prometidas ni zonas ajenas al plan. Si falla: un reintento y luego plantilla fija.
- **RF-A4** Estados `borrador → publicado → retirado`. Planeación edita el borrador (validando longitudes), publica y retira. Si la intervención de la zona se cancela, el boletín se retira solo.
- **RF-A5** Público: `zonas[id].boletin` dentro de `/api/panel`, solo si está publicado (`titulo`, `resumen`, `que_haremos`, acciones con su fuente, `publicado_en`). **No** crear clave de primer nivel (`CLAVES_PUBLICO` es una lista cerrada).
- **RF-A6** Interfaz: lista de boletines con estado y editor en la hoja Plan; tarjeta del boletín en la ficha pública de la zona y en «Mi vivienda» de esa zona.
- **RF-A7** «Usar como aviso» abre el flujo manual de Avisos con el `sms` precargado. Nunca envía solo.

### B. Biblioteca de explicaciones para «Mi vivienda»

- **RF-B1** Clave de combinación: (tipo de amenaza de la zona, nivel, medida), solo las que existen en los datos de la versión activa.
- **RF-B2** «Generar biblioteca» (Planeación): una llamada por combinación, secuencial, con estado por ítem; un fallo no detiene el lote. Salida: `resumen` (≤ 60 palabras), `por_que` (≤ 3 frases) y `guias` (≤ 3 ids).
- **RF-B3** Los textos solo pueden llevar **placeholders de una lista cerrada** definida en código a partir de los campos que ya devuelve `POST /api/vivienda`. Cualquier otro placeholder o dígito suelto invalida el texto.
- **RF-B4** Estados `borrador → aprobada`. Planeación revisa y aprueba una por una o «aprobar las revisadas».
- **RF-B5** En «Mi vivienda», si hay explicación aprobada para la combinación de la vivienda, se muestra bajo «Explícamelo» con los placeholders llenados por código y las acciones con su fuente; si no, queda el comportamiento actual (`que_hacer`).
- **RF-B6** «Mi vivienda» **nunca** llama al modelo. Marca visible: «Texto redactado con IA y revisado por Planeación».

### C. Última opinión guardada

- **RF-C1** `GET /api/segunda-opinion/ultima?criterio=&monto=` (Planeación): devuelve la última de `segundas_opiniones` de la versión activa que coincida; si no hay coincidencia exacta, la última de la versión. Marca `guardada: true` y la hora.
- **RF-C2** Botón «Ver la última guardada» en Plan, también ofrecido cuando el servidor responde ocupado o con error. No consume el cupo del modelo.

### D. Acta de la decisión

- **RF-D1** «Redactar acta» por decisión (solo Planeación).
- **RF-D2** Secciones: contexto, estrategia y criterio, zonas y medidas, monto y gasto, críticos antes y después **esperados**, población protegida (conteos), objeciones de la segunda opinión si existe, qué se verifica y quién lo verifica, quién aprobó.
- **RF-D3** Misma verificación. Descarga en Markdown. Redacción siempre como «riesgo esperado»; nunca afirma resultados.

### E. Capacidades opcionales (según `GET {QVAC_URL}/models`)

- **RF-E1** `GET /api/ia` expone `capacidades` (texto, embeddings, voz) sin exponer tokens.
- **RF-E2** Con embeddings: recuperar guías por búsqueda semántica al generar boletines y biblioteca. La verificación sigue siendo por ids.
- **RF-E3** Con síntesis de voz: botón «Escuchar» en el boletín público y en la explicación de «Mi vivienda». Solo viaja el texto público aprobado; el audio no se guarda.
- **RF-E4** Sin la capacidad, la función no aparece. Transcripción queda fuera por privacidad.
- Antes de empezar: ejecutar `GET {QVAC_URL}/models` y anotar el resultado en `docs/arquitectura-ia.md`.

## 5. Base de guías verificadas (`app/data/guias.json`)

Campos: `id`, `amenaza` (`inundacion` | `deslizamiento` | `incendio` | `general`), `texto` (≤ 140 caracteres, imperativo), `fuente` (entidad), `url`, `consultado` (fecha) y `revisado_por`. Al menos seis por amenaza, tomadas de fuentes oficiales (UNGRD, IDEAM, Oficina de Gestión del Riesgo del Distrito, Cruz Roja). Revisión humana obligatoria antes de usarlas. Cada acción que se muestra lleva su fuente.

## 6. Datos nuevos

Siguiendo el patrón de `segundas_opiniones` (se agrega, no se reescribe):

- `boletines`: id, `version`, `decision_id`, `zona`, `estado`, `contenido` (JSON), `modelo`, `origen`, `ms`, `creado_por`, `publicado_por`, timestamps.
- `explicaciones`: id, `clave`, `contenido`, `estado`, `modelo`, `origen`, `ms`, `aprobada_por`, timestamps.
- `actas`: id, `decision_id`, `contenido`, `modelo`, `origen`, `ms`, `creado_por`.

## 7. API (todas solo Planeación salvo lo público)

| Ruta | Límite |
|---|---|
| `POST /api/decisiones/{id}/boletines`, `GET /api/boletines` | 3 y 60 por minuto |
| `PATCH /api/boletines/{id}`, `POST /api/boletines/{id}/publicar`, `POST /api/boletines/{id}/retirar` | 20 por minuto |
| `POST /api/explicaciones/generar`, `GET /api/explicaciones`, `POST /api/explicaciones/{id}/aprobar` | 2, 60 y 20 por minuto |
| `GET /api/segunda-opinion/ultima` | 60 por minuto |
| `POST /api/decisiones/{id}/acta`, `GET /api/decisiones/{id}/acta` | 3 y 60 por minuto |

Agregar las rutas nuevas a la tabla de `docs/integracion.md` y a `docs/arquitectura-ia.md`.

## 8. Reglas de implementación

- Generalizar `services/segunda_opinion` (cliente, reintentos, verificación, límites de 60 s y 120 s, reintento ante 503) en un módulo común; no duplicar código.
- Las generaciones usan salida estructurada, **sin herramientas** (`json_schema` no se combina con herramientas).
- Descartes registrados solo con motivo fijo, nunca con el texto del modelo.
- La interfaz muestra progreso durante la espera, permite cancelar y reintentar.
- Regenerar crea un borrador nuevo; nunca pisa uno publicado o aprobado.
- Boletines y explicaciones van atados a la versión de datos y a la decisión; al activar otra versión desaparecen de la vista pública, como las intervenciones.
- Lenguaje sencillo (es-CO), texto legible y buen contraste.

## 9. Pruebas (servidor de IA falso)

1. Ninguna petición lleva montos, notas, viviendas, hogares, teléfonos ni direcciones (según la tabla de la sección 3).
2. Una cifra suelta, un id de guía inexistente o un placeholder fuera de la lista se descartan; se cae a la plantilla.
3. Con el servidor caído o ocupado, el boletín sale con plantilla y la app no falla.
4. Roles: Campo, Público y sin sesión reciben 403 en todo lo de Planeación.
5. `/api/panel` público: solo `zonas[id].boletin` publicado y sin campos internos; `privacidad.rs` sigue verde.
6. Cancelar una intervención retira su boletín.
7. «Mi vivienda» no hace ninguna llamada al modelo.
8. La última opinión guardada coincide con la guardada en base y no llama al modelo.
9. Con la IA apagada, lo publicado y lo aprobado sigue visible.
10. El acta usa solo cifras de la decisión.

## 10. Criterios de aceptación

1. Aprobar una decisión, redactar un boletín, editarlo, publicarlo y verlo en la vista pública y en «Mi vivienda».
2. Generar la biblioteca y aprobarla; una vivienda ve su explicación con números correctos y fuentes.
3. Con el servidor de IA caído, la demo muestra la última opinión guardada y los textos ya publicados.
4. Ningún texto publicado contiene una cifra que el motor no respalde.
5. Reto 1 intacto: puntajes, niveles y pruebas existentes sin cambios.

## 11. Fuera de alcance

Chat abierto, transcripción de voz, fotos, SMS entrantes, explicaciones generadas en vivo para una vivienda y cualquier cambio al motor de riesgo.
