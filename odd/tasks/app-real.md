# app-real: la app de Territorio Previene, igual al diseño aprobado

Implementar en `app/` (Laravel Rust 0.3 + Inertia + React + TypeScript + Tailwind, SQLite) el diseño elegido en gentle-design, `design/panel-funcionario/01-mapa-al-centro.html`, que genera `scripts/design/generar_artboards.py`.
El motor (`crates/riesgo`, `crates/clima`) hace todos los cálculos; la app no reimplementa el modelo.

## Specs

- **S1** «listo, hagamosla, que sea tal cual con el diseño que se aprobo en gentle-design, no quiero ver nada diferente, porque todo me gusto, implementemos y ve agregando lso comentarios al gentle-design»
  - La app se ve y se comporta igual que el lienzo: barra superior, menú en grupos Riesgo (Mapa, Plan) · Clima (Condición de hoy, Escenarios) · Datos (Cargar, Calidad, Fuentes), «Ver como» Planeación / Campo / Ciudadanía, y todas sus pestañas, paneles, textos, colores (`design/system.md`) e interacciones (Puntos / Calor, zoom y desplazamiento, cortina Hoy / Con el plan, presupuesto, ▶ y deslizador en Escenarios, ficha de la familia).
  - El mapa es el mismo del lienzo: SVG con las calles reales de OpenStreetMap (`design/panel-funcionario/datos/osm.json`, ODbL), no MapLibre.
  - Cada avance se reporta en gentle-design con `handoff` (comentario en el lienzo).
- **S2** Obligatorio del reto (AGENTS.md):
  1. Cargar y limpiar el sample.
  2. Mapa interactivo con amenazas, cauces e inmuebles por nivel.
  3. Puntaje 0–100 y nivel.
  4. Lista priorizada con filtros por localidad, barrio, zona y tipo de amenaza.
  5. Explicación por inmueble.
  6. Plan por zona con medida, cubiertos, orden y regla.
  7. Indicadores y meta de reducción.
- **S3** Privacidad (Ley 1581):
  - La vista pública muestra solo agregados por zona o barrio, nunca hogares ni inmuebles individuales.
  - Mínimo dos roles, `funcionario` y `publico`. El servidor no envía datos individuales al rol público.
  - Nunca se exponen teléfono, canal, sexo ni edad del jefe de hogar.
- **S4** Decisiones previas del líder:
  - El clima es una capa aparte: no cambia el puntaje ni el plan.
  - El plan se ordena primero por críticos atendidos.
  - La carga de datos se revisa antes de publicar, sin reiniciar.
  - Escenarios tiene las entradas Estaciones propias, Historial guardado, Pronóstico 72 h y Lo escribo yo (condicion-clima S11).
- **S5** Decisiones del líder (2026-12-09), tras las pestañas de T4:
  - Mi vivienda: «Realmente estabamos pensando por direccion, pero no se que recomiendas tu» → «Dirección + clave de la visita». Con dirección y clave la familia ve su casa (nivel, medida, qué hacer). Solo con dirección ve el riesgo de su zona.
  - Texto de incendio en Escenarios: «Texto corto, como el lienzo».
- **S7** Despliegue (2026-12-09): «usa el de radevps2», dominio «previene.radestudio.org» y «haremos con bd separada con postgresql y no sqlite».
- **S6** Comentario ew15wbyn del lienzo: «Mira como se ve el mapa en tablet y en mobile, debes ajustarlo para que por lo menos esas sidebar laterales se puedan ocultar o alguna otra cosa, no se puede ver siquiera el mapa» (resuelto en el lienzo, PR #11; falta en la app).
- **S8** Pedido del líder (2026-12-09): «Todo lo que es la vista de campo, no tiene sentido el formuilario abierto, hasta que seleccione uno y un buscador por direccion o algo asi y se voy a llenar o a realizar una visita ahi si me muestre unicamente el formulario para hacerlo, no tiene sentido mostrarlo a la derecha, cuando cierro sesion me muestra una pantalla en blanco»
- **S9** Pedido del líder (2026-12-09): «tambien en el buscador de mi vivienda no lo entiendo, la lista de elige tu zona es toda fea, colocala profesional, el buscdor de direccion deberia tener algun autocompletado y una manera que escriban rapido su direccion, hay mcuhas formas de escribirlas»
  - Límite S3: no se autocompleta la dirección completa, porque revelaría qué direcciones están en el registro (oráculo cerrado en PR #18).
  - En su lugar: constructor de dirección colombiana (tipo de vía + número # número - número, acepta abreviaturas) y autocompletado del barrio (dato público). El barrio lleva a su zona. La lista de zonas pasa a tarjetas agrupadas por amenaza.
- **S10** Comentario del líder sobre el formulario de visita (2026-12-09): «este diseño no es viable, ni si quier responsive en computador, en computador cuando le den realizar visita, sea un modal o una pagina completa profesional». Decisión técnica: página completa, porque el formulario es largo y un modal tendría scroll interno.
  - Decisión del líder: «Mostrar los conteos a Campo». El rol Campo recibe `pe`, `m5`, `ma` y `di`: solo conteos, nunca nombres ni teléfonos.
- **S11** El líder (2026-12-10), con captura de Mi vivienda con dirección y sin barrio ni clave: «me dice que necesita ambos, clave y direccion».
  - Explicación: sin clave, la dirección no puede mostrar la casa ni su zona (S3).
  - Decisión del líder: «Sí, ajusta textos y botón»:
    - el barrio va primero y destacado;
    - el botón dice «Ver mi zona» sin clave y «Ver mi vivienda» con clave;
    - la dirección se activa al escribir la clave;
    - el mensaje dice «Para ver tu zona elige tu barrio; para ver tu casa usa la clave de la visita».
  - Lienzo y app quedan iguales.

## Tasks

| ID | Specs | Ruta | Commit |
|---|---|---|---|
| T1 | S1, S2.6, S2.7 | Motor `crates/riesgo/src/plan.rs`: medida por inmueble, puntaje y nivel con plan, plan por zona, orden, costos, meta y presupuesto, portados de `generar_artboards.py:99-224` y `:830-838`; pruebas que reproducen las cifras del lienzo (88 → 2 críticos, ZI-05 y ZI-01 primeros) | 2954f73, 18f4653 |
| T2 | S1, S2, S3 | Backend `app/`: estado en memoria con `riesgo` (y `clima` sin `red`), `GET /api/panel` con la misma forma de datos que `DATA` del lienzo según el rol, roles `planeacion`/`campo`/`publico` con sesión y políticas, seeder; el rol público solo recibe agregados | fd8e544 |
| T3 | S1 | Frontend: tokens de `design/system.md` en `app.css`, cascarón (barra, menú en grupos, «Ver como»), mapa SVG con OSM (Puntos / Calor, zoom, cortina), pestañas Mapa y Plan, contra un fixture extraído de `DATA` | ea62690…acd2a4e (PR feat/app-frontend) |
| T4 | S1, S4 | Frontend: pestañas Condición de hoy, Escenarios, Cargar, Calidad, Fuentes, Campo (visitas) y Ciudadanía (público, familia) | PR #12, PR #13 |
| T5 | S1, S3 | Integración: el frontend consume `/api/panel`; comparación en el navegador contra el lienzo; `handoff` implementado con previewUrl | PR #10, handoff implementado |
| T6 | S4 | Cargar datos real: subir → revisar → publicar con versiones; vuelve a correr el motor sin reiniciar | PR #20, PR #21 |
| T7 | S1 | Despliegue en Coolify con URL pública | PR #19 + Coolify (falta DNS) |
| T8 | S5, S3 | Mi vivienda por dirección + clave de la visita: búsqueda por dirección; con clave válida, nivel, medida y qué hacer de esa casa; sin clave, solo su zona. La clave se ve en Campo › Visitas | PR #17 |
| T9 | S5 | Motor de clima: razón de alerta de incendio en Escenarios con el texto corto del lienzo | PR #15 |
| T10 | S6 | App adaptable a tablet y celular igual al lienzo (PR #11) | PR #16 |
| T11 | S8, S1 | Campo › Visitas: lista con buscador por dirección (y código o barrio) + mapa; sin formulario abierto a la derecha; al elegir una vivienda se ve su resumen y el botón «Realizar visita»; solo entonces se muestra únicamente el formulario. Lienzo y app iguales | pendiente |
| T12 | S8 | Al cerrar sesión no queda la pantalla en blanco: se ve Ciudadanía | pendiente |
| T13 | S9, S3, S5 | Mi vivienda: constructor de dirección, autocompletado de barrio que lleva a la zona, tarjetas de zonas por amenaza; dirección + clave sigue mostrando la casa. Lienzo y app iguales | pendiente |
| T14 | S10, S8 | «Realizar visita» abre una página completa profesional: encabezado con volver, ficha de la vivienda fija a la izquierda, formulario en tarjetas por sección a la derecha, barra de acciones fija; en celular una columna. Lienzo y app iguales | pendiente |
| T15 | S11, S9, S3 | Mi vivienda más clara: barrio primero, botón según haya clave, dirección habilitada con la clave, mensajes que guían; lienzo y app | pendiente |

## Log

- **L1** Pedido del líder (2026-12-09): «listo, hagamosla, que sea tal cual con el diseño que se aprobo en gentle-design, no quiero ver nada diferente, porque todo me gusto, implementemos y ve agregando lso comentarios al gentle-design».
- **L2** Exploración:
  - `app/` es el starter vacío: solo `/`, `/version` y `/up`, sin roles y sin maplibre.
  - `riesgo` expone `cargar`, `limpiar`, `puntuar`, `calcular` y `explicar`, pero no `planear` ni `meta` (`Resultado.medida`, `puntaje_con_plan` y `nivel_con_plan` siempre `None`).
  - El lienzo dibuja el mapa en SVG con OSM y calcula el plan en Python dentro del generador.
  - Decisión, por S1 («no quiero ver nada diferente»): se conserva el mapa SVG del lienzo en vez de MapLibre.
  - Contrato entre backend y frontend: la forma de `DATA` del lienzo.
- **L3** T1 verificado: 11 pruebas del motor (5 del plan contra `tests/esperado_lienzo.json`, extraído del lienzo), clippy y fmt limpios. Coinciden las 910 medidas, todos los campos del plan y la meta: 88 → 2 críticos, orden ZI-05, ZI-01, ZD-01; con 5 000 millones se financian ZD-01, ZF-01 y ZF-02 (3 647,5 M) y los críticos bajan 88 → 74. Única diferencia encontrada: el generador redondea como Python (empate al par, 26,25 → 26,2); el plan copia ese redondeo. API: `planear(&Datos, &mut [Resultado], &Pesos) -> Plan`, `presupuesto(&Plan, &[Resultado], monto) -> EfectoPresupuesto`; `escribir_todo` recibe `&Plan`. RDD: riesgo medio, revisión no requerida.
- **L4** T2 verificado: 19 pruebas de la app (con DB_CONNECTION=sqlite), clippy y fmt limpios; /api/panel de planeación coincide con DATA del lienzo en las 18 claves, incluido el plan. Revisión nativa (ítem 2, seguridad): aprobada, lineage review-25c3226f926eb50e. Pendiente antes de publicar (T7): R1-001 el seeder usa la clave «password» por defecto (exigir DEMO_CLAVE_* fuera de local); R1-002 en público, el conteo por zona menos el barrio publicado revela el barrio oculto (<5 viviendas); R3-001 las rutas por defecto dependen del directorio de trabajo. Otros: errores de la consulta del usuario tumban todas las páginas, faltan pruebas del límite de intentos y de /version. CI con Postgres ya fallaba antes (solo hay feature sqlite).
- **L5** T3 y primera parte de T5 verificadas: Mapa y Plan portados a React con las mismas clases del lienzo; con el servidor real (910 viviendas, meta 88 → 2, $270,8 mil M) las capturas a 1440×900 difieren 0,03 % (Mapa) y 0,06 % (Plan) del lienzo. Tipografía: el lienzo no carga Instrument Sans y usa la del sistema; se dejó la del sistema por S1. Visitante sin sesión → Ciudadanía, `/api/panel` sin viviendas; Ver como sin permiso → /login; «Ingresar»/«Salir» al final del menú «Ver como» (agregado, el lienzo no tiene login). Corrección: el panel fallaba con los datos recortados de Campo y Ciudadanía. Se quitó la página Welcome del starter. 25 pruebas, types, lint y build limpios. RDD: riesgo medio, revisión no requerida. Correcciones de la revisión de T2 unidas en PR #9 (revisión nativa aprobada, lineage review-75e3bf2b51d38a16); para Coolify hay que definir PANEL_DATOS, PANEL_CLIMA y PANEL_OSM.
- **L6** T4 unido: Condición de hoy y Escenarios (PR #12, revisión nativa aprobada, lineage review-6a25ef096c5a8f25; reglas desde clima vía GET/POST /api/escenarios) y Calidad, Fuentes, Cargar, Visitas, Público y Mi vivienda (PR #13, riesgo medio). Diferencias con el lienzo: Mi vivienda (por zona, 8,5 %) y el texto de incendio en Escenarios (más largo). El líder decidió S5. Se abren T8, T9 y T10.
- **L7** T9 verificado: la razón de incendio en Escenarios sale del motor igual al lienzo («Se cumplen 1 de 5 condiciones de incendio: viento 40 km/h»); Condición de hoy sin cambios. Prueba nueva con 6 casos; suites de clima y app en verde.
- **L8** T10 verificado en Chromium: sin desborde horizontal en 1440, 820 y 390 px; mapa 800×1014 (tablet) y 370×678 (celular), igual al lienzo; Mapa contra el lienzo 0,000–0,025 %; escritorio sin cambios (0,000 %).
- **L9** T8 verificado: POST /api/vivienda (público), 41 pruebas; ficha con dirección + clave a 0,43 % del lienzo; la clave se ve en Visitas y en la ficha de la familia. Revisión nativa (ítem 2): aprobada, lineage review-a079ddfd12370818. Antes de publicar (T7): sin clave, la respuesta distingue «dirección del registro» de «no encontrada» (oráculo de pertenencia, R1-001); el resumen de zona sale de la vista de planeación y no de la pública (R3-003); el límite de 5 intentos por IP detrás del proxy de Coolify sería compartido por todos (R3-002); la clave depende de APP_KEY (debe ser estable). Otros: dirección repetida en dos zonas da «ambigua» aun completa; 422 por clave larga dice «escribe la dirección»; «N» de Norte se descarta.
- **L10** Estado al cierre (2026-12-09):
  - Unidos a main: PRs #7–#21. Revisión nativa aprobada en todos los de riesgo alto: #8, #9, #12, #17, #18, #19, #20 y #21.
  - T6 Cargar datos funciona con versiones y sin reiniciar. Ajustes en PR #21: respaldo al reto, borrado de cargas no publicadas, publicar idempotente y spawn_blocking.
  - Mi vivienda sin clave: la familia elige su zona (PR #18), porque las calles del sample cruzan 4–11 zonas.
  - PostgreSQL en producción (PR #19).
  - Coolify «RADE / territorio-previene»: app con Dockerfile desde main, PostgreSQL 17 separado, volumen /app/storage/app y variables secretas en Coolify. Las claves demo están en ~/.config/coolify-rade/previene-produccion.env.
  - Verificado con --resolve en el servidor: /up 200; visitante sin `inm`; planeación con 910 viviendas y meta 88 → 2; versión v1 activa.
  - Revisión final local de las 10 pestañas: 0 errores de consola. Handoff de gentle-design: implementado, con previewUrl local.
  - Falta: registro DNS A previene → 144.126.148.178 en Cloudflare, que crea el líder.
  - Pendientes menores: dos cargas simultáneas pueden pisarse; el texto de incendio de Condición de hoy sigue largo (solo se cambió Escenarios).
- **L11** El líder pide rediseñar Campo › Visitas y corregir la pantalla en blanco al cerrar sesión (S8). Se abren T11 y T12. El lienzo se actualiza junto con la app para seguir siendo la referencia.
- **L12** El líder pide un Mi vivienda más claro (S9). Se abre T13, que respeta S3: no se autocompleta la dirección; el autocompletado es del barrio.
- **L13** El formulario de visita en escritorio se veía como una columna de celular (S10). Se abre T14: página completa.
- **L14** T14 verificado: página completa de visita a 97–99 % del lienzo en 1440, 1920 y 390 px, sin desborde y sin errores. Campo recibe los conteos de personas (prueba de privacidad actualizada: RED «falta pe» → GREEN). Arreglo del cascarón: `.subnav[hidden]` dejaba 44 px de más en los roles con una sola sección.
- **L15** El líder no entendía por qué la dirección sola no basta (S11). Se abre T15: textos, orden y botón; el cliente ya no envía la dirección sin clave y el servidor elige el mensaje según haya barrio. La regla de privacidad no cambia.
- **L16** T15 verificado: 31 pruebas de vivienda y 28 del cliente; lienzo y app iguales en los 4 estados. Revisión nativa (ítem 2): aprobada, lineage review-f5412481ff0bf77e. Al borrar la clave se muestra un solo aviso. Flake conocido: «SQLite database is locked … refreshed_database» al arrancar pruebas en paralelo; la prueba pasa al repetirla.
