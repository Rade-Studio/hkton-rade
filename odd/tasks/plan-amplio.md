# plan-amplio: la hoja Plan ocupa más pantalla y la segunda opinión se entiende mejor

Rama `feat/plan-amplio`, desde `main` (31cdb0a). La hoja Plan de Planeación pasa a ocupar cerca del 70 % de la pantalla y la segunda opinión de la IA se reparte para que se vea de qué habla cada cifra.
Pruebas: `cargo test` y `cargo clippy --all-targets` en `app/`; `npm run check`, `npm run types:check` y `npm test` en `app/`; recorrido en navegador sin cabeza con la imagen real y el servidor de IA real, a 1440×900 y 1920×1080. Cierre del reto: jueves 10 de diciembre, 4:30 p. m.; congelar a las 3:00 p. m.

## Specs

- **S1** Pedido del líder (2026-12-10): «Podemos mejorar la interfaz de plan, me gustaria que tomara mas la pantalla, algo como pantalla completa o que tome el 70% del espacio y distribuye mejor la informacion que da la IA, para que se pueda entender un poco mas hacia que se menciona.»
- **S2** Hoja Plan amplia. Con la hoja Plan abierta, en pantallas de 1280 px de ancho o más, la hoja ocupa cerca del 70 % del ancho; el mapa sigue visible y usable en el resto. Un control en la hoja permite reducirla al ancho de siempre y volver a ampliarla, y la elección se recuerda en el navegador. Por debajo de 1280 px todo queda como hoy. Las demás hojas no cambian. Se usa el mecanismo de hojas amplias que ya tiene `Plancha.tsx` (`AMPLIAS`, `anchoPanel`), no uno paralelo.
- **S3** Reparto en la hoja amplia. Dos columnas: a la izquierda la decisión (presupuesto, estrategias, aprobar, seguimiento y cronología, lo que hoy existe); a la derecha la segunda opinión. Si la IA no está disponible, no hay columna derecha y la decisión usa el ancho completo de forma ordenada (las tres estrategias en fila). «Aprobar esta estrategia» nunca se bloquea ni se mueve por la IA. En la hoja reducida todo queda en una columna, como hoy.
- **S4** Segunda opinión, de arriba abajo:
  1. Cabecera: el veredicto como banda destacada, con color propio para `aprobar`, `aprobar_con_reservas` y `revisar`; sobre qué estrategia y monto es; cuántas objeciones hay por gravedad y si trae mejora.
  2. Una tarjeta por objeción, de la más grave a la menos grave: gravedad, título y texto. En el texto, cada cifra del motor va resaltada y enlazada a su hecho: al pasar el cursor o enfocarla con el teclado se ve qué mide y se resalta su celda en la evidencia.
  3. Evidencia del motor de cada tarjeta, agrupada para que se lea de un vistazo: los hechos de estrategias como tabla comparativa (filas: medida; columnas: estrategias citadas, con la elegida marcada); los hechos de zonas agrupados por zona; los generales en lista. Cada valor con su unidad.
  4. La mejora, en una tarjeta distinta de las objeciones.
  5. Pie: qué consultó, cuántas se descartaron, modelo, origen, tiempo y la leyenda «Cifras del motor. La decisión es de Planeación.»
  6. Estados: IA apagada (una frase que diga qué hace y el interruptor); esperando (sin saltos de diseño); error con reintento; opinión de otra estrategia o monto, marcada como tal.
- **S5** Contrato: se agregan campos, no se quita ni cambia ninguno (S14 de `odd/tasks/segunda-opinion.md` sigue valiendo).
  - Cada elemento de `hechos` gana `unidad` (ya existe en el servidor), `tipo` (`"estrategia"`, `"zona"` o `"general"`), `sujeto` (el nombre de la estrategia, el código de zona o `null`) y `medida` (la descripción sin el sujeto, por ejemplo «Críticos que quedan» o «Viviendas pendientes de visita»).
  - Cada objeción y la mejora ganan `partes`: el `texto` troceado en orden, con elementos `{ "t": "texto llano" }` y `{ "h": "H7", "v": "3" }` para cada cifra puesta por la app. Unir las partes da exactamente `texto`. Las citas entre paréntesis que se quitan del texto no dejan parte.
  - `texto` de un hecho se conserva tal cual. La interfaz tolera respuestas sin los campos nuevos: muestra el texto llano y los hechos en lista.
- **S6** Las garantías no cambian: toda cifra sale del motor, la verificación de `odd/tasks/segunda-opinion.md` (S9) queda intacta, al servidor de IA salen solo agregados por zona, y el texto del modelo se muestra como texto, nunca como HTML.
- **S7** Estilo «Plancha» (`design/plancha/DESIGN.md`): mismas fuentes, colores y componentes; sin dependencias nuevas; español llano, sin emoticonos. Accesible con teclado, con contraste suficiente y sin depender solo del color para la gravedad o el veredicto.

## Tasks

| ID | Specs | Ruta | Commit |
|---|---|---|---|
| T1 | S5, S6 | Servidor: `tipo`, `sujeto` y `medida` en los hechos; `partes` en objeciones y mejora; pruebas | 0b5a759 |
| T2 | S2, S3, S4, S7 | Interfaz: hoja Plan amplia en dos columnas y segunda opinión rediseñada; tipos y helpers con pruebas | 0b5a759 |
| T3 | S2–S4 | Recorrido en navegador con el servidor real, capturas y ajustes | 0b5a759 |

## Log

- **L1** (2026-12-10) Pedido del líder, reproducido en S1. Estado de partida: la hoja Plan mide unos 690 px en una pantalla de 1440 y la segunda opinión lista los hechos de cada objeción como filas sueltas «descripción — valor», hasta diez seguidas, sin decir a qué estrategia o zona pertenece cada una más que en el texto.
- **L2** La otra sesión, dueña del rediseño «Plancha», ya no está activa; esta tarea toca `Plancha.tsx`, `Hojas.tsx` y sus estilos.
- **L3** Decisiones de T1 (2026-12-10):
  - El sujeto lo fija quien crea el hecho en `herramientas.rs` (`Sujeto::Estrategia`, `Sujeto::Zona`, `Sujeto::General`); nunca se saca de la descripción. `texto` no cambió.
  - Estrategia: zonas que financia, número de zonas, «¿Se puede aprobar?», gasto, lo que sobra del monto, críticos que quedan, personas que salen del riesgo crítico, «Primera zona sin financiar» (su valor es una zona) y «Zonas sin financiar».
  - Zona: críticos, críticos firmes, estabilidad más baja, los cinco conteos de calidad, condición de hoy, intervención, costo, «Dinero adicional al monto para incluirla» y críticos que bajarían.
  - General (sujeto `null`, medida = descripción): «Zonas fuera de condición normal hoy» y «Zonas con intervención activa».
  - `partes` solo en el texto de objeciones y mejora; los títulos siguen en texto llano (las marcas del título se reemplazan igual). Una cita entre paréntesis quitada también recorta el espacio final del último trozo llano y, si queda vacío, lo quita.
  - Al modelo los hechos siguen saliendo con `id`, `descripcion`, `valor` y `unidad` (S6); la prueba de privacidad comprueba que no salen `sujeto`, `partes`, `tipo` ni `medida`, y la del contrato, las claves exactas de cada hecho enviado.
  - El handler no cambió: `contenido` se arma con las estructuras serializadas y lleva los campos nuevos.
  - Consultas reales con la pantalla nueva: el modelo marcó hechos de texto dentro de frases de cifras («…31 viviendas pendientes de visita, sí con datos rellenados por estimación y ZI-05, ZD-01, ZD-03 dentro del polígono de otra amenaza»). Causa probable: el encargo traía ids que existen (`{H1}`, `{H2}`) y el modelo los copiaba.
  - Marcas solo para cifras: `Hecho.numerico`, fijado al crear el hecho (`agregar` / `agregar_texto`), con `#[serde(skip)]`: no sale al modelo ni en la respuesta. De texto: «Zonas que financia», «¿Se puede aprobar?», «Primera zona sin financiar», «Condición de hoy» e «Intervención». Marcarlos descarta con el motivo fijo «marca de texto»; citarlos en la lista o entre paréntesis vale.
  - Lo que empieza con `{H` o `{h` y no es una marca válida descarta con «marca inválida». Antes, `{Hn}` y `{H}` pasaban como texto llano; `{H 3}` y `{h3}` caían como «cifra suelta»; los ids inexistentes siguen como «hecho inexistente».
  - Encargo: ids de ejemplo `Hx`, `Hy`, `Hz`, dichos «solo ejemplos», y la regla de tomar cada id del resultado cuya descripción dice lo mismo que la frase. Si el modelo copia `{Hx}`, la objeción se descarta.
  - La prueba `una_objecion_que_cita_un_hecho_inexistente_se_descarta_y_se_cuenta` marcaba H1 («Zonas que financia», una lista); su caso válido pasa a H2 («Número de zonas que financia»).
- **L4** (2026-12-10) Tres recorridos en navegador sin cabeza con la imagen real, PostgreSQL 16 y el servidor de IA del reto, a 1440×900, 1920×1080, 1280×800 y 1100×800.
  - Primer recorrido: funciona, con tres defectos: a 1440 la tabla de evidencia salía cortada; la hoja amplia tapaba el rótulo y el botón «Salir»; el control de reducir flotaba. Además el modelo metía en la frase la marca de un hecho de texto («…pendientes de visita, sí con datos rellenados…»), por copiar los ids `H1` y `H2` de los ejemplos de las instrucciones.
  - Segundo recorrido: corregidos los tres; apareció que la columna de la decisión, con 372 px a 1440, partía «Mitigar con obra» en tres líneas y los costos pisaban el divisor.
  - Tercer recorrido: a 1440 la hoja mide 1008 px y empieza debajo del rótulo; decisión 372 px con una línea por zona; opinión 558 px con la tabla comparativa completa y la unidad una vez por fila; estado vacío con la explicación. A 1920: 506 y 760 px. A 1280: una columna con la opinión debajo. A 1100: como antes. Sin errores de consola ni respuestas 4xx o 5xx; «Aprobar esta estrategia» no se mueve; la elección de reducir se recuerda al recargar.
  - Descartes con las reglas nuevas, en 6 consultas reales seguidas: 2 (una cifra escrita por el modelo y una marca en un hecho de texto). Todas devolvieron dos o tres objeciones y la mejora.
  - Límite que queda: si el modelo se equivoca de id y el id apunta a otro hecho numérico, la cifra se muestra; es del motor, pero de otra medida. La interfaz lo deja ver: cada cifra dice qué mide y la evidencia lo repite debajo.
- **L5** (2026-12-10) La revisión de código encontró que cambiar de ancho desmontaba la decisión y la opinión: se perdían la opinión en pantalla, una consulta en curso y el diálogo de aprobar. Ahora la hoja dibuja siempre el mismo árbol (decisión, opinión, seguimiento) y solo los estilos deciden si la opinión va al lado o debajo. Cuarto recorrido en navegador: reducir y ampliar conserva las 4 tarjetas de la misma opinión; en un portátil de 1366×768 la hoja mide 950 px, va en una columna y la opinión queda justo debajo de «Aprobar esta estrategia». La elección recordada pasa por `lib/plancha/preferencia.ts`, con pruebas.
