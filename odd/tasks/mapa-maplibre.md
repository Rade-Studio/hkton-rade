# mapa-maplibre: mapa profesional con MapLibre, clima y calor en la consulta pública

Pasar todos los mapas de la app de SVG a MapLibre, con un mapa base de verdad.
La consulta pública gana la capa «Riesgo / Clima de hoy» y un mapa de calor por barrio. Todo lo público sigue siendo solo agregado.

## Specs

- **S1** Pedido del líder (2026-12-10), con captura de la Consulta pública: «esto en consulta publica solo sale datos agregados, no puedo cambiar con los datos de las apis encendidas … tambien no veo el mapa de forma profesional, mapa de clima y mapa de calor y esta confirmado que todo esta bien dibujado los poligonos en el mapa?»
- **S2** Decisiones del líder:
  - «Sí, capa «Riesgo / Clima de hoy»». Un selector en el mapa público entre riesgo de la zona y condición de hoy (normal, atención, alerta) con su razón y hora; datos por zona, sin viviendas.
  - «Mapa real con MapLibre». Mapa base con teselas (calles, barrios, ríos, zoom fluido) y encima zonas, puntos, calor y clima, en todos los mapas de la app.
  - «También en público, por barrio». Calor suavizado por barrio o zona, agregado y sin casas.
- **S3** Reglas que no cambian:
  - Privacidad (Ley 1581): lo público nunca recibe viviendas ni coordenadas de viviendas, y los barrios ocultos (menos de 5) no aparecen en el calor.
  - Mapa base sin claves secretas: OpenFreeMap, con atribución © OpenStreetMap.
  - El resto del diseño aprobado no cambia.

## Tasks

| ID | Specs | Ruta | Commit |
|---|---|---|---|
| T1 | S2, S3 | Servidor: coordenadas reales en /api/panel. `lon`/`lat` por vivienda (planeación y campo), `geo` por zona (GeoJSON de amenaza alta, media y cauce), `lon`/`lat` por barrio publicado (centroide) y `clima` por zona para público (nivel, razón y hora por variante de fuentes). Pruebas de privacidad. | feat/mapa-datos |
| T2 | S2, S3 | Frontend: componente de mapa MapLibre que reemplaza a MapaSvg en todas las secciones (Mapa con puntos y calor, Plan con cortina, Condición de hoy, Escenarios, Público con capas Riesgo / Clima de hoy / Calor por barrio, Visitas y ubicador). Selección, zoom y leyendas como hoy. | pendiente |
| T3 | S2 | Lienzo de gentle-design alineado con el nuevo mapa | pendiente |

## Log

- **L1** Verificación de polígonos (2026-12-10):
  - 753 de las 763 viviendas con amenaza alta o media caen en el polígono correcto de su zona. Las 10 restantes son las 7 inconsistencias que detecta la limpieza y las 3 con lat/lon invertidas.
  - Las 152 de amenaza baja quedan fuera de los polígonos, como corresponde.
  - Cada cauce corre por su corredor de amenaza alta.
- **L2** T1 verificado: 10 pruebas de privacidad y 3 de panel. Revisiones nativas (ítem 2) aprobadas: review-5b7f4a271164b99a y review-1eb13549cc86f620. Endurecido: geo solo con polígonos y cauces, y centroide de barrio con 3 decimales (~100 m). Pendiente no bloqueante: `motivo` del clima público copia el resumen tal cual (hoy no trae conteos).
