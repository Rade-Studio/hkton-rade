# Entregable 5. Pitch con demostración en vivo

Duración: 5 minutos de presentación con la aplicación en vivo y 5 minutos de preguntas. La demostración sigue a un solo hogar, el de la vivienda INM-00291, de principio a fin. Los datos son sintéticos y no se muestran datos personales.

El guion paso a paso, con pantallas y cifras de apoyo, está en [../demo.md](../demo.md).

## Estructura

| Tiempo | Bloque | Pantalla | Mensaje |
|---|---|---|---|
| 0:00 | Problema | Mapa | La Ley 1523 de 2012 pide prevenir, pero la inspección suele llegar después del evento. Los datos de amenaza, predio y hogar existen, pero no se cruzan por vivienda |
| 0:30 | Puntaje explicado | Mapa, vivienda INM-00291 | 83,7 puntos, nivel crítico. Cada punto se explica por variable, y en 200 corridas de robustez ningún crítico baja de alto |
| 1:10 | Calidad de datos | Calidad de datos | Se detectan y tratan los errores del sample sin borrar registros. Cada regla informa qué encontró y qué hizo |
| 1:40 | Plan por zona | Plan | ZI-05 es la primera zona: canalización de 2.132 m de cauce y 6 reubicaciones. El orden prioriza críticos y población vulnerable |
| 2:20 | Alerta por lluvia | Escenarios | Una lluvia de 31,9 mm en una hora supera el umbral de 20 mm de ZI-05. El aviso llega solo a los hogares que aceptaron recibirlo |
| 3:10 | Campo y familia | Visitas, «Mi vivienda» | La visita técnica entrega una clave. Con ella el hogar consulta su nivel y su medida, sin datos de las personas |
| 3:50 | IA local con QVAC | Plan, segunda opinión | El modelo consulta al motor con herramientas y cuestiona la estrategia. No calcula ni decide |
| 4:20 | Meta y cierre | Plan, meta | Inmuebles críticos de 88 a 2, personas en riesgo crítico de 711 a 19, menores de 5 años de 138 a 3 |

## Respuestas a preguntas previsibles

| Pregunta | Respuesta |
|---|---|
| ¿Por qué esos pesos? | La fórmula es la base que propone el reto. Los pesos se publican en `salidas/pesos.json`, y la robustez muestra que la clasificación se sostiene con el peso físico entre 0,45 y 0,65 |
| ¿Por qué el nivel crítico empieza en 45? | Coincide con el percentil 90: el nivel crítico es el 10 % de inmuebles con mayor riesgo (88 de 910) |
| ¿El historial de emergencias valida el modelo? | No, y no se presenta así. En el sample, el daño registrado no sigue a la amenaza declarada (correlación −0,52). Por eso el historial pesa 0,15 dentro de la amenaza |
| ¿Cómo se integra con la Alcaldía? | Con GeoJSON y una API REST con control por roles para POT, Catastro y SISBÉN ([../integracion.md](../integracion.md)) |
| ¿Cuánto cuesta operarlo? | Un único ejecutable en un contenedor Docker con PostgreSQL. Lo puede operar un equipo técnico pequeño |
| ¿Cómo se protege la privacidad? | Según la Ley 1581 de 2012: la vista pública solo muestra agregados por zona o barrio, los conteos menores de 5 se ocultan, los accesos están separados por rol y los mensajes se envían solo a quien aceptó |

## Plan de contingencia

Si falla la conexión a internet, la demostración continúa con datos móviles compartidos o con un video grabado de la aplicación.
