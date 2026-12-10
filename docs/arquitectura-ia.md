# Segunda opinión con IA

Antes de aprobar un presupuesto, Planeación puede pedir una segunda opinión: un modelo de lenguaje ataca la estrategia elegida y devuelve hasta tres objeciones y una mejora. La IA no calcula ni decide: toda cifra sale del motor (`crates/riesgo`) y aprobar nunca depende de ella.

## Dónde corre el modelo

El modelo corre en un servidor QVAC de los organizadores del reto, no en la app ni en un equipo del grupo. La app lo llama directamente con su cliente HTTP, por la API compatible con OpenAI de ese servidor (`POST {QVAC_URL}/chat/completions`, con herramientas). No hay servicio aparte.

## Variables

| Variable | Qué es |
|---|---|
| `QVAC_URL` | Base de la API, termina en `/v1` |
| `QVAC_API_KEY` | Token (secreto). Solo se lee de la configuración del servidor y solo viaja en el encabezado `Authorization` hacia `QVAC_URL`; nunca va a registros, respuestas al navegador ni la base |
| `QVAC_MODELO` | Opcional; si falta, el primero de `GET {QVAC_URL}/models` |
| `QVAC_ORIGEN` | Texto que se muestra junto al modelo; por defecto «Servidor del reto» |

Sin `QVAC_URL` o sin `QVAC_API_KEY` la IA aparece como no disponible y no se llama a nadie. El interruptor (`POST /api/ia`) empieza apagado, se guarda en la base y vale para toda la app.

## Ruta de una consulta

1. Planeación pide `POST /api/segunda-opinion` con monto (miles de pesos) y criterio.
2. La app manda al modelo un encargo (contralor del plan), la estrategia y el monto, y las seis herramientas: `comparar_estrategias`, `robustez_de_zonas`, `calidad_de_datos`, `condicion_de_hoy`, `siguiente_zona` e `intervenciones_actuales`.
3. Ninguna herramienta recibe un monto: todas usan el de la consulta, aunque el modelo mande otro (Log L8). El modelo pide herramientas; la app las corre en memoria sobre la versión de datos activa y responde con hechos numerados (`H1`, `H2`…), cada uno con descripción, valor y unidad. La robustez usa `riesgo::robustez::analizar` (semilla, corridas y rangos por defecto), calculada una vez por versión.
4. El modelo responde un JSON con veredicto, objeciones y mejora. Las marcas `{H3}` son solo para números (la unidad la escribe el modelo después); un hecho de texto (sí o no, zonas, nivel, estado) se dice con palabras y se cita en la lista de hechos. Las descripciones de los hechos dicen lo que sobra del monto, el costo de la zona siguiente y el dinero adicional para incluirla, y que los conteos de calidad son debilidades de los datos; ninguna lleva años.
5. La app verifica: pone el valor del motor en cada marca y descarta toda objeción o mejora que cite un hecho inexistente, que no cite ninguno o que traiga dígitos fuera de una marca (los códigos de zona como `ZD-01` se permiten). La respuesta dice cuántas se descartaron por no pasar esta verificación (las válidas de más de tres se recortan sin contarse) y trae solo los hechos citados. Cada descarte se registra solo con un motivo fijo, nunca con el texto del modelo.
6. La opinión se guarda en `segundas_opiniones` (solo se agrega) con versión, criterio, monto, contenido, modelo, origen, milisegundos y quién la pidió.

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
