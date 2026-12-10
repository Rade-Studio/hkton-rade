# planes: varios planes de ejecución y una hoja Plan ordenada

Rama `feat/planes`, desde `main` (96ac83d). Planeación puede aprobar varios planes, cada uno sobre las zonas que aún no tienen uno, y la hoja Plan separa planear, aprobar y ejecutar.
Pruebas: `DB_CONNECTION=sqlite cargo test` y `cargo clippy --all-targets -- -D warnings` en `app/`; `npm run check`, `npm run types:check` y `npm test` en `app/`; recorrido real en navegador. Congelar a las 3:00 p. m. del 10 de diciembre.

## Specs

- **S1** Pedido del líder (2026-12-10, 12:33): «utiliza las cinco guias y tambien me gustaria un loading de background cuando se le pregunta la IA en planeacion, toca mejorar lo de planeacion, aprobado de planeacion y ejecucion, el flujo es confuso y todo esta revuelto. Tambien validar que se puedan varios planes de ejecucion y validar si un plan que esta en pendiente de ejeuccion o ya ejecutado no lo tenga encuenta zonas que ya estan en un plan aprobado o pendiente, porque ni si quiera me deja atacar otras zonas con otros planes, o crear planes diferentes de la misma zona porque hay mas presupuesto, etc. Me estas limitando a un unico plan, necesito mejorar un poco como mostramos, lo de la IA, aun no veo lo de 2 columnas, si quieres borrame el plan que realice, restableceme la bd como estaba en la mañana». Antes había preguntado: «ese seguimiento donde lo encuentro?».
- **S2** Varios planes. Hoy una decisión se rechaza entera si alguna de sus zonas ya tiene una intervención no cancelada, y como toda estrategia empieza por las mismas zonas, solo cabe un plan. Regla nueva:
  - Una zona con intervención aprobada, en ejecución o verificada ya está en un plan. Las estrategias de un presupuesto nuevo no la cuentan: se ordenan y se financian solo las zonas sin plan vigente.
  - Cancelar la intervención de una zona la devuelve a las zonas sin plan.
  - Se pueden aprobar tantos planes como zonas sin plan queden. Una zona sigue teniendo a lo sumo una intervención vigente.
  - Con más presupuesto para una zona que ya está en un plan no se crea otra intervención sobre ella: el presupuesto nuevo va a las zonas siguientes. Si se quiere replantear esa zona, se cancela su intervención y vuelve a entrar.
  - «Críticos antes» de una estrategia nueva son los críticos esperados hoy, descontando lo que ya bajarían los planes vigentes; «después», lo que quedaría al sumar el plan nuevo. Ningún puntaje, peso ni umbral del motor cambia; la app solo decide qué zonas le pasa.
  - `GET /api/estrategias` agrega `en_plan` (las zonas con plan vigente, con su estado) y `sin_plan` (cuántas quedan); si no queda ninguna, lo dice en `motivo` de cada estrategia. Lo demás del contrato no cambia. La segunda opinión, los boletines y el acta siguen esa misma regla porque usan el mismo cálculo.
- **S3** Hoja Plan en tres partes, con un selector arriba y una sola a la vista:
  1. **Planear**: presupuesto, las tres estrategias sobre las zonas sin plan, qué zonas financia la elegida, la segunda opinión de la IA al lado, y «Aprobar este plan» con su confirmación. Dice cuántas zonas ya están en un plan y no entran en el cálculo.
  2. **Planes aprobados**: las tres cifras (críticos esperados, en intervención, verificados) y una tarjeta por plan, del más nuevo al más viejo: cuándo, estrategia, monto y gasto, críticos antes y después esperados, y sus zonas con estado y acciones (iniciar ejecución, cancelar). En cada plan, sus boletines y su acta. Es el «seguimiento» que el líder no encontraba.
  3. **Plan completo**: la lista de referencia de todas las zonas con su medida y su costo, que hoy encabeza la hoja y la alarga.
  - Al aprobar, la hoja pasa a «Planes aprobados» con el plan nuevo a la vista. El selector muestra cuántos planes hay.
- **S4** Ancho. La hoja Plan amplia pasa a ocupar todo el ancho disponible junto a las pestañas (pantalla completa de trabajo), no el 70 %; el control «Reducir hoja» la devuelve al ancho de siempre y se recuerda. Así las dos columnas de «Planear» (decisión e IA) se ven también en un portátil de 1366 px. El rótulo de arriba a la izquierda y «Salir» siguen accesibles.
- **S5** Espera de la IA. Mientras se pide la segunda opinión:
  - la columna de la IA muestra una espera visible y animada (no solo una frase), con el tiempo transcurrido y sin prometer un avance que no se conoce; respeta `prefers-reduced-motion`;
  - la consulta sigue en segundo plano: cambiar de parte de la hoja, o salir de la hoja Plan y volver, no la cancela ni pierde su resultado; mientras corre, la pestaña Plan lo indica;
  - lo mismo para «Redactar boletines» y «Redactar acta» en lo que comparten.
- **S6** Guías. El líder aprobó usar también las cinco de la Alcaldía de Barranquilla («utiliza las cinco guias»): pasan a `revisado_por: "ahernand53"`. Siguen con `leida_en_la_pagina: false`, porque su texto se leyó en el índice de un buscador.
- **S7** Reinicio de la demostración. `POST /api/demo/reinicio`, solo Planeación y solo si el servidor tiene `DEMO_REINICIO=true` (si no, 404): borra las decisiones con sus intervenciones, eventos, boletines y actas. No toca datos del reto, versiones, visitas, reportes, inscripciones, segundas opiniones ni la biblioteca. Responde cuántas filas borró de cada tabla. Es para ensayar la demo; sin la variable la ruta no existe.
- **S8** No cambia: el motor, la verificación de cifras, lo que sale al modelo, los permisos por rol, ni el contrato de boletines, actas y explicaciones.

## Tasks

| ID | Specs | Ruta | Commit |
|---|---|---|---|
| T1 | S2, S6, S7, S8 | Servidor: varios planes, guías y reinicio de la demostración, con pruebas | pendiente |
| T2 | S3, S4, S5 | Interfaz: hoja Plan en tres partes, ancho completo, espera de la IA en segundo plano | pendiente |
| T3 | S2–S5 | Recorrido real, despliegue por la API de Coolify y reinicio en producción | pendiente |

## Log

- **L1** (2026-12-10) El líder creó un plan en producción y no pudo crear otro: la regla de «una decisión se rechaza entera si alguna zona ya tiene intervención» (decisión de diseño del 9 de diciembre) lo limitaba a un único plan. También dijo que no ve las dos columnas: en una pantalla de 1366 px la hoja al 70 % no alcanza los 940 px que piden.
- **L2** El líder pidió además desplegar por la API de Coolify («realiza despliegues por api que es mas rapido») y que no haya video.
- **L3** (T1) Varios planes en `services/decisiones.rs`: `orden_sin_plan` quita del plan las zonas con intervención vigente antes de `riesgo::reordenar` y `riesgo::presupuesto` (el motor no cambia); `calcular`, `siguiente_zona` y lo que reusa `calcular` (segunda opinión, aprobación) pasan por ahí. «Críticos antes» y «después» salen de `riesgo::presupuesto` con monto infinito sobre las zonas vigentes, y sobre vigentes más las nuevas. Sin zonas libres, cada estrategia dice «Todas las zonas del plan ya están en un plan aprobado. Cancela una intervención para volver a planear esa zona.» y aprobar da 422 en `monto` (el error en `criterio` por zona ocupada desapareció). `en_plan` va ordenado por código de zona. Con el sample y «Mejor costo-beneficio» a 5.000.000: plan 1 ZD-01, ZF-01, ZF-02 (gasto 3.647.500, 88 → 74); plan 2 ZD-04, ZD-02 (gasto 4.948.300, 74 → 66). `POST /api/demo/reinicio` revisa primero `DEMO_REINICIO` (404 también sin sesión) y luego el rol; sin límite de frecuencia. Pruebas cambiadas: `aprobar_dos_veces_la_misma_zona_da_422_y_no_guarda_nada` pasó a `un_segundo_plan_no_repite_las_zonas_del_primero`, y el final de `estrategias_trae_las_tres_con_el_mismo_monto`; con S6 ya no hay guías sin revisar, así que se quitó el caso «guía sin revisar» de la verificación de boletines (lo cubre la prueba unitaria de `revisadas` con un archivo propio) y las de id de guía en el texto usan un id revisado.
- **L4** (entrega) La tarea pasa del corte de ~400 líneas (unas 2.000 con pruebas y estilos). Se entrega en un solo PR porque el líder la pidió entera y el cierre es a las 3:00 p. m.; los cortes quedan como commits separados y revisables por sí solos: varios planes (servidor), guías, reinicio de la demostración, interfaz y documentación. El despliegue lo dispara la fusión con la llamada a la API de Coolify del flujo; no se espera el CI del PR porque las mismas comprobaciones corrieron en local (302 pruebas de la app, clippy, formato, tipos y 149 pruebas de la interfaz) junto con el recorrido real.
