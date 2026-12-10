# rework-plancha: la app con el diseño «Plancha del POT»

Rediseño completo de la app según el paquete `design/plancha/`, copiado del original del líder en Descargas. Lo componen DESIGN.md, PRODUCT.md, las maquetas `Login`/`Main`/`Campo` (`.dc.html`) y 17 capturas a 1440 × 900.
Mapa a pantalla completa con hojas flotantes, pestañas verticales a la derecha, barra inferior «Plancha …» y Convenciones.

## Specs

- **S1** Pedido del líder (2026-12-10): «Necesito hacer un rework del diseño esta en C:\Users\Admin\Downloads\territorio-previene-impeccable quiero que sea tal cual, no quiero ninguna modificacion a menos que haya algo que afecte el responsive design».
- **S2** «igual ten en cuenta que no quiero SVG, quiero el mapa de openstreetmap, solo eso te dire».
  - Se mantiene MapLibre con OpenFreeMap; no se usa el plano SVG del paquete.
  - Se reproduce su aspecto: tonos de plano, agua, parques y calles; tramas de amenaza; calor por zona; puntos de radio fijo; estaciones en triángulo; escala, norte y zoom.
- **S3** Funciones de la app que el diseño no trae: «consevermosla, pero intenta hacer tambien el rework para que no parezca otro diseño».
  - Se rehacen con el mismo sistema (hojas, pestañas, segmentados, Barlow, radio 2 px, sin sombras): Escenarios (pronóstico 72 h y manual), formulario completo de visita, Cargar con revisión y versiones, detalle de Calidad y Fuentes, envío real de avisos con su registro, cortina y calendario del Plan.
- **S4** Vista ciudadana: «Lo hacemos despues, se esta generando apenas esas visuales aparte».
  - La vista pública y Mi vivienda no se tocan en este rework.
- **S5** Reglas que no cambian:
  - Privacidad (Ley 1581): lo público solo agregados; Campo no recibe datos de personas más allá de los conteos ya decididos.
  - SMS reales solo a teléfonos de prueba.
  - La app no reimplementa el modelo: los niveles de clima salen del motor, no del JS del diseño. El diseño compara lluvia de 24 h con un umbral por hora y muestra «umbral null» como Alerta en incendio; eso no se copia.
  - Excepción permitida: ajustes para que funcione en tablet y celular, porque el diseño no trae reglas responsive.
- **S6** Vista ciudadana (2026-12-10): «ya agregue a la carpeta los diseños que faltaban». Llegan maquetas/Ciudadano.dc.html, CiudadanoMovil.dc.html y capturas 18–31. S4 queda levantada: la vista pública y Mi vivienda se rehacen tal cual (S1), con S2 y S5.
- **S7** «hay diseños que solo la tarjetica que aparece no es suficiente, debes hacerl la ventana mucho mas grande para que se aprecie mas el detalle».
  - Hojas elegidas: Zona e Inmueble, Plan, Clima y Datos.
  - Tamaño elegido: «Panel ancho a la derecha» (≈45–50 % del ancho, el mapa sigue visible a la izquierda).
  - Despliegue: «Esperar todo junto».
- **S8** «Necesito cambiar estos tabs, para que se vean apilados en la misma lateral derecha, pero los textos horizontales para mejor visibilidad» (captura: pestañas verticales de 40×88 al borde derecho —Resumen, Filtros, Prioridad, Plan, Clima, Datos— con el texto girado).
- **S9** «Necesito que el usuario de campo, tenga algunos botones mas intuitivos para poder realizar la visita, ya que no tiene como buscar una zona, y cuando le da click a una zona no le sale ningun boton para realizar la visita y llenar los datos, tambien no veo un campo para que digiten cuantas personas hay cuando dicen que si hay personas».

- **S10** Pregunta: «actualmente al de campo por defecto cuando ingresa por primera vez no le salen los menus de zona e inmueble hasta que los busca, despues ya le aparecen. Es normal?». Decisión: «si, se muestran desde que entran». Campo ve Zona e Inmueble desde el inicio; sin selección, cada hoja pide elegir. Planeación no cambia.

## Tasks

| ID | Specs | Ruta | Commit |
|---|---|---|---|
| T1 | S1, S5 | Cascarón y sistema:<br>- tokens de DESIGN.md en app.css;<br>- Barlow y Barlow Semi Condensed servidas por la app, no desde Google;<br>- mapa a pantalla completa;<br>- rótulo arriba a la izquierda con rol, cuenta y Salir;<br>- pestañas verticales de 40×88, una sola hoja abierta, hojas de 304/344 px;<br>- barra «Plancha» con código y nombre, escala viva, norte, −/+/ajustar y atribución;<br>- Convenciones con Riesgo/Clima;<br>- Login como Login.dc.html;<br>- logo cuadrado con trama;<br>- reglas responsive. | feat/rework-cascaron |
| T2 | S2 | Mapa MapLibre con el aspecto del diseño:<br>- pintura del estilo positron con los tokens;<br>- tramas `fill-pattern` alta/media;<br>- calor por zona con el puntaje medio y desenfoque, más el halo verde;<br>- puntos de radio fijo con selección negra;<br>- rótulos Barlow;<br>- estaciones en triángulo con «mm 24 h»;<br>- modo Clima con bordes por nivel;<br>- `flyTo` con desplazamiento. | feat/rework-mapa |
| T3 | S1, S5 | Datos del servidor:<br>- `mp` (puntaje medio) por zona;<br>- Campo con clima por zona y los campos de la ficha del diseño (`ap`, `c`, `np`, `pp`).<br>Pruebas de privacidad. | feat/rework-datos |
| T4 | S1, S3 | Hojas de Planeación como el diseño:<br>- Resumen, Filtros, Prioridad;<br>- Plan, con presupuesto y además cortina y calendario;<br>- Clima: Hoy/Septiembre con «Avisar a N hogares» conectado al envío real, y Escenarios;<br>- Datos: Calidad, Fuentes y Cargar con versiones;<br>- hojas de Zona e Inmueble. | feat/rework-hojas |
| T5 | S1, S3 | Campo como el diseño: Filtros, Prioridad, Visitas (pendientes/hechas) y Zona/Inmueble con la clave. «Realizar visita» abre el formulario completo con el estilo nuevo. | feat/rework-campo |
| T6 | S6, S1, S2, S5 | Vista ciudadana como Ciudadano.dc.html y CiudadanoMovil.dc.html: inicio, pasos 1–5, fin, reporte y ciudad (capturas 18–31), con los datos públicos agregados y la clave de visita actuales. | feat/rework-ciudadania (hecho) |
| T7 | S7 | Panel ancho a la derecha (≈45–50 %) para Zona, Inmueble, Plan, Clima y Datos, con el contenido reorganizado para aprovechar el ancho; el resto de hojas sigue en 304 px. | feat/rework-panel-ancho |
| T8 | S8 | Pestañas apiladas a la derecha con texto horizontal:<br>- 128×44 px, rótulo a la izquierda y chevron, activa invertida;<br>- mismo orden y reglas de visibilidad;<br>- hojas y panel ancho abren a la izquierda (`right: 136px`), `anchoPanel` y cámara con `MARGEN_PEST`;<br>- 720–1099 px: panel de `min(100vw − 296px, 560px)`; bajo 720 px sigue la barra inferior. | feat/pestanas-horizontales |
| T9 | S9, S3, S5 | Campo más fácil de visitar:<br>- en Visitas, selector «Zona» (con «Todas») y búsqueda por código, dirección o barrio; elegir zona filtra la lista y vuela el mapa;<br>- «Realizar visita» en la hoja Inmueble y, en la hoja Zona, «Ver visitas de esta zona» con sus pendientes; la fila dice «Realizar visita» en vez de «Marcar hecha»;<br>- «¿Cuántas personas?» (1–30) obligatorio si hay personas: columna `personas` nueva, validada en el servidor y devuelta en `GET /api/visitas`. | feat/campo-visita-facil |

## Log

- **L1** Exploración del paquete:
  - Campo.dc.html es Main.dc.html con rol «campo».
  - Ciudadano.dc.html y las capturas 18–24 no vienen.
  - El diseño no tiene media queries y usa alturas fijas (900 px).
  - Usa Google Fonts.
  - El calor se colorea por zona según el puntaje medio; no es densidad.
  - Faltan en la API: `mp` y, para Campo, clima y campos de la ficha.
  - Brechas: Escenarios, formulario de visita, Cargar con versiones, detalle de Calidad/Fuentes, envío real, cortina y calendario.
- **L2** Decisiones del líder: S2 (OpenStreetMap, no SVG), S3 (conservar y rehacer con el estilo nuevo), S4 (ciudadana después).
- **L3** No se copian: `recursos/` (plano SVG y datos sintéticos) y `herramientas/` (scripts). El mapa es OpenStreetMap y los datos salen de la API.
- **L4** T3 verificado: 102 pruebas. `mp` por zona en los tres roles (nulo en público salvo con ≥5 viviendas conocidas); Campo recibe clima por zona y ap/c/np/pp, sin datos personales. Revisiones nativas aprobadas: review-7ed9977c3616ee15 y review-658e87f3ed772863.
- **L5** T2 verificado: 47 pruebas de cliente; modo `estilo="plancha"` de MapaBase comparado con las capturas 02 y 06.
  - Diferencias conocidas:
    - Sin mezcla «multiply»: el calor queda bajo las vías principales.
    - Las tramas tienen tamaño fijo en pantalla.
    - Sin rótulos propios de la ciénaga y el río a escala ciudad.
  - Decisión técnica: el calor usa el rango real de los datos (los puntajes medios reales van de 21 a 31, no de 48 a 63 como en los datos sintéticos del diseño), como dice su leyenda «Menor → Mayor».
  - RDD: riesgo medio.
- **L6** T1 verificado en Chromium a 1440×900 y 390×844 (Planeación y Campo, Riesgo y Clima, ingreso), sin errores de consola. 47 pruebas de cliente.
  - Revisiones nativas aprobadas: ingreso (ítem 2) review-6deaa24f49e1a2ec; dependencias @fontsource (ítem 5) review-a014916bea4f8664.
  - Aviso no bloqueante: el ingreso carga el mapa base de OpenFreeMap como el resto del panel (S2).
  - El servidor lee el manifiesto de Vite al arrancar: tras `npm run build` hay que reiniciarlo.
  - Pendiente para T4: encuadre inicial con margen para la barra inferior y atribución de MapLibre duplicada con la de la barra.
- **L7** T5 verificado en Chromium a 1440×900 y 390×844: visita guardada de punta a punta (314/0 → 313/1), sigue tras recargar, sin errores de consola. RDD: riesgo medio.
  - Desvíos del diseño, por el servidor de visitas:
    - «Marcar hecha» abre el formulario completo (S3).
    - Las filas hechas muestran «Otra visita» en vez de «Deshacer», porque las visitas guardadas no se borran.
    - La clave de la visita es `cl` de 8 caracteres.
    - Los textos de material, estado y señales son los que valida el servidor.
- **L8** T4 verificado en Chromium a 1440×900 contra las capturas 02–13, con 1–6 % de píxeles distintos en la franja de hojas; Zona e Inmueble difieren más porque los datos reales son otros. 390×844 se puede usar. 53 pruebas.
  - «Avisar a N hogares»: revisiones nativas aprobadas, review-906ba00bede0eba4 y review-2874c1a3bd062212.
  - Correcciones tras la revisión:
    - Solo envía con datos de hoy o del pronóstico.
    - Después de enviar muestra «Avisado a las HH:MM».
    - No envía si la fuente cambió con la confirmación abierta.
    - Las zonas que fallaron se pueden reintentar.
  - Sin hacer: «13 si las obras rinden menos», porque el servidor no da ese número.
- **L9** T7 verificado en Chromium a 1440×900 (panel de 691 px), 1024×768 (635 px) y 390×844 (hoja inferior sin cambios), sin desbordes ni errores de consola. 55 pruebas.
  - Corrige un fallo de `main`: Campo no cargaba porque no recibe `meta.costo`.
  - Pendiente menor: al cambiar de pestaña a una hoja ancha el mapa no se reencuadra solo; se reencuadra con «ajustar».
- **L10** T6 verificado en Chromium contra las capturas 18–31: 1,5–4,8 % de píxeles distintos en computador; ciudad 9 %, por los datos reales; en celular 5–12 %. Sin errores de consola.
  - Mi vivienda probada de punta a punta con la clave `cl`.
  - Revisión nativa (ítem 2) aprobada: review-1560838c2844d88d. Aviso no bloqueante: el «<5» del paso 2 se puede deducir de `inm` y `pca`, que ya eran públicos.
  - Huecos frente al diseño, porque el servidor no da esos datos ni endpoints:
    - paso 2: sin conteos por nivel ni personas;
    - paso 4 y ciudad: sin plan público, las zonas se ordenan por `pca`;
    - paso 5: sin inscripción a SMS en línea;
    - reporte: sin endpoint, «Enviar» deshabilitado con la Línea 123, y sin «Reporte listo».
- **L11** T9 verificado en Chromium a 1440×900 y 390×844 como Campo, sin errores de consola:
  - el buscador de zona filtra la lista y mueve el mapa;
  - «Realizar visita» funciona desde Visitas, Zona e Inmueble;
  - «¿Cuántas personas?» es obligatorio con Sí y queda vacío con No;
  - Planeación no cambia.
  - Revisión nativa (ítem 2) aprobada: review-984d1542318b7bf2.
  - 58 pruebas de cliente y 12 de visitas pasan.
- **L12** S10 verificado en Chromium a 1440×900 y 390×844, sin errores de consola:
  - Campo entra con Filtros, Prioridad, Visitas, Zona e Inmueble;
  - Zona sin elegir lista las 14 zonas como botones que abren su detalle;
  - Inmueble sin elegir ofrece «Ir a Visitas»;
  - Planeación no cambia.

