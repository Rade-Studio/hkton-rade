# Condición de hoy con Open-Meteo y NASA POWER

Capa «condición de hoy» por zona con datos externos (actuales y pronóstico), fuentes que se encienden y apagan, y origen visible de cada dato.
Rama `feat/condicion-clima` (motor y guía); el diseño va en `docs/diseno` (PR #1).

## Specs

- **S1** «Necesito incluirle mucho mas datos para actuales y estimaciones a futuro, en Openmeteo y NASApower»
- **S2** «poder implementar las integraciones de esas api para tener mucho mas capacidad»
- **S3** «que pueda encender y apagar esas implementaciones»
- **S4** «tambien pueda entender de donde vienen los datos»
- **S5** «que la interfaz sea sencilla de entender, ya que las personas son especializadas, pero no en sistemas los software se complican»
- **S6** Decisiones del líder (2026-12-09):
  - Usos: «Ladera saturada (deslizamiento)», «Condición de incendio».
  - Modelo: «Capa aparte: «condición de hoy»»: el puntaje y el plan no cambian.
  - Encender y apagar: «Pantalla «Fuentes de datos»».
  - Orden: «Diseño y motor en paralelo».
- **S7** «deberia de haber una caja negra (simulador de escenarios) de los datos que saquemos de api contra los datos reales que se carguen por archivos». Decisión: «Simulador «¿qué pasaría si?»»: la entrada se elige (Archivo, API o Manual, por ejemplo «Lluvia 24 h: [ 60 mm ]  Zona: [ZD-01]») y el resultado dice qué zonas se alertan, inmuebles, personas y hogares que reciben mensaje.
- **S8** «La app en base al modelo diga que escenario puedes suceder en un futuro en base a una inversion de una persona, que puede pasar segun la inversion». Decisión: «Sí, dentro de Plan por zona».
- **S10** «no se si incluiste suficiente informacion sobre las api para los datos que deberiamos trabajar para poder entender los planes o si yo seleccione algo diferente». Decisión: «Inundación en Condición de hoy» y «Calendario de lluvias en el Plan».
- **S9** «me diste en todas las propuestas con mapas de punto, como podemos hacer con mapas de calor es viable». Decisión: «Botón «Puntos / Calor»».

- **S11** «en la vista de escenario no coloques archivo del reto, coloca otro dato, desde datos locales, y apis no me deja reproducir y saber como seria la prediccion». Decisiones del líder: «Both, as two separate inputs» (Estaciones propias, cargadas en Cargar datos, e Historial guardado de las APIs) y «Hour-by-hour forecast for the next 72 h»; confirmado: «Entradas: Estaciones propias · Historial guardado · Pronóstico 72 h (reproducible) · Lo escribo yo».
- **S12** «me pasaron este archivo de investigacion, no se si nos sirva de algo con respecto a la aplicacion». Decisión: «Guardarlo en docs/ y usarlo en integración y pitch».

## Tasks

| ID | Specs | Ruta | Commit |
|---|---|---|---|
| T1 | S1, S2, S6 | `crates/clima`: catálogo de fuentes, lectura de Open-Meteo y NASA POWER, indicadores de ladera e incendio, pruebas con respuestas reales guardadas | f23cf36 |
| T2 | S1, S2, S4 | CLI `clima`: consulta las APIs, guarda las respuestas crudas con URL y hora, escribe `salidas/condicion.json` | f23cf36 |
| T3 | S3, S4, S5 | Diseño: pestañas «Condición de hoy» y «Fuentes de datos» con interruptores y la etiqueta «¿De dónde sale?» en las 3 propuestas | e757f4f (rama docs/diseno, PR #1) |
| T5 | S7 | `crates/clima`: reglas compartidas entre condición de hoy y escenarios; `simular` con entrada Archivo (estaciones del sample), API (Open-Meteo + NASA) o Manual; inmuebles, personas, críticos y hogares con consentimiento por zona | eb09b71 |
| T6 | S7, S8, S9 | Diseño: pestaña «Escenarios», presupuesto en Plan por zona y botón «Puntos / Calor» en las 3 propuestas (junto con T3) | e757f4f (rama docs/diseno, PR #1) |
| T7 | S10 | `crates/clima`: condición de inundación (lluvia por hora esperada en 72 h contra el umbral de cada zona) y temporada mensual de NASA POWER (seca, transición, lluvias) | 91cf0e3 |
| T8 | S10 | Diseño: inundación en Condición de hoy y calendario de lluvias con ventana para obras en Plan por zona | PR #3 (unido a main) |
| T4 | S2, S3, S4 | Guía para conectarlo en la app (tarea programada, tabla de fuentes, endpoints) y citas de las fuentes | 326ed2c |
| T9 | S6, S7 | Correcciones de la revisión RDD del PR #2: (a) `clima escenario` rechaza opciones que la entrada no usa y zonas desconocidas; (b) el suelo de NASA POWER solo cuenta con lluvia (≥ 10 mm), igual que el de Open-Meteo (L5); (c) respuesta guardada de Open-Meteo recortada a la ventana que usa el cálculo, para que la revisión quepa | e24bfa1, d918782 |
| T10 | S11, S7 | Motor + diseño: Escenarios con 4 entradas («Estaciones propias», «Historial guardado», «Pronóstico 72 h» reproducible hora a hora, «Lo escribo yo»); el motor exporta la serie por hora de las próximas 72 h y de los días pasados por zona; el lienzo reproduce con ▶ y deslizador | 1b23922 y los 2 siguientes |
| T11 | S12 | `docs/investigacion-contexto.md` con el documento tal cual y su uso: cada módulo conectado con los procesos de la Ley 1523 y con los sistemas existentes, en la demo y el pitch | (este commit) |

## Log

- **L1** (2026-12-09) Pedido original: «Necesito incluirle mucho mas datos para actuales y estimaciones a futuro, en Openmeteo y NASApower, poder implementar las integraciones de esas api para tener mucho mas capacidad, que pueda encender y apagar esas implementaciones y tambien pueda entender de donde vienen los datos, me comentan varias cosas que la interfaz sea sencilla de entender, ya que las personas son especializadas, pero no en sistemas los software se complican»
- **L2** Evidencia (consulta en vivo, 10.97, -74.80):
  - Open-Meteo pronóstico: 16 días horarios, celda de unos 10 km, máximo 1,1 mm/h (temporada seca).
  - Open-Meteo caudal (GloFAS): 0,02 m³/s, no resuelve arroyos urbanos; se descarta.
  - Open-Meteo archivo ERA5: responde.
  - NASA POWER diario y climatología: responden; la lluvia pico es octubre (7,09 mm/día) y la temporada seca va de diciembre a marzo.
- **L3** Decisiones del líder: ver S6.
- **L4** Pregunta del líder: «me diste en todas las propuestas con mapas de punto, como podemos hacer con mapas de calor es viable o porque tomaste esa decision?»
- **L5** Corrección con datos reales (2026-12-09): con suelo al 46 % y 2 mm de lluvia en 3 días, 4 laderas salían en «Atención». En suelos arcillosos un suelo húmedo sin lluvia es normal: la humedad del suelo ahora solo cuenta junto con lluvia (≥ 10 mm). Prueba `ladera_con_suelo_humedo_pero_sin_lluvia_es_normal`.
- **L6** Verificado: 16 pruebas de `clima` y 6 de `riesgo` pasan; clippy sin avisos; consulta real con todo encendido, sin Open-Meteo, sin NASA y sin ambas (avisos correctos en cada caso). Open-Meteo devuelve 3 celdas distintas para las 7 zonas.
- **L7** Pedido del líder antes de continuar con T3: «antes de continuar me mencionan que deberia de haber una caja negra (simulador de escenarios) de los datos que saquemos de api contra los datos reales que se carguen por archivos»
- **L8** Pregunta del líder: «La app en base al modelo diga que escenario puedes suceder en un futuro en base a una inversion de una persona, que puede pasar segun la inversion»
- **L9** Decisiones del líder: S7, S8 y S9. El plan por zona todavía no está en el motor (sus reglas esperan aprobación); el presupuesto se simula en el diseño hasta entonces.
- **L10** T5 verificado: 23 pruebas de `clima` (reglas, escenarios y respuestas reales con las 14 zonas) y clippy sin avisos. Las reglas de ladera e incendio son las mismas funciones (`regla_ladera`, `condiciones_incendio`, `nivel_fuego`) en la condición de hoy y en el simulador. Archivo del 2026-09-20 13:00: alertas ZI-06 y ZI-07, 118 hogares con mensaje (coincide con la pestaña Alertas del diseño).
- **L11** T3+T6 verificado en el lienzo: 27 pantallas sin errores de consola; clics reales (calor, apagar Open-Meteo, presupuesto de 5 mil M → críticos 88 → 74, escenario manual, «¿De dónde sale?»); 02 y 03 sin desborde a 390 y 768 px. Alertas pasó a ser la entrada «Archivo» de Escenarios.
- **L12** Preguntas del líder durante T3: «Como vamos a realizar el dibujado del mapa? con que libreria o ya laravel react tiene eso?» y «Porque en las imagenes del dise;o me muestras una ciudad con mapas de calor + puntos y en el dise;o de gentle-shell me muestras solo puntos y sin mapa de ciudad»
- **L13** RDD: assess marcó revisión nativa obligatoria (ítem 5, dependencias y red) más verificador independiente. Ninguno está disponible en esta sesión: «Session Git authority or lifecycle changed» (la sesión de Pi arrancó cuando la carpeta estaba dentro del repo de /home/ahernand). Autoverificación: si una variable de la API llega vacía o corta, el cálculo ya no corta fuera de rango (prueba `series_vacias_o_cortas_no_rompen_el_calculo`); la biblioteca compila sin la función `red`. Pendiente: revisión nativa y verificador desde una sesión nueva abierta en el repo.
- **L14** Decisiones del líder: «Sí, calles de OpenStreetMap» en el lienzo (hecho en docs/diseno, con atribución ODbL) y «Primero críticos atendidos» para el orden del plan (hecho en el generador del diseño y en docs/diseno.md; el plan aún no está en el motor).
- **L15** Decisiones del líder: esperar la revisión nativa del PR #2 en una sesión nueva; agregar S10. PR #1 unido a main (assess: riesgo medio, revisión no requerida).
- **L16** T7 verificado: 27 pruebas (umbral de inundación a favor y en contra, ventana de 72 h, días, fuente apagada, calendario con la climatología real), clippy limpio. Con datos reales del 2026-12-09 las 7 zonas de inundación salen Normal (ZI-05: hasta 2 mm/h, umbral 20). Calendario: ene–mar seca, abr y dic transición, may–nov lluvias. La regla de inundación (`regla_inundacion`) es la misma en condición y escenarios.
- **L17** T8 verificado en el navegador (10 pestañas sin errores, NASA apagada) y unido a main en PR #3 (assess: riesgo medio, revisión no requerida).
- **L18** Pedido del líder (2026-12-09): «Necesito que hagas los rdd para aprobar el PR que esta pendiente». Revisión nativa (lineage review-5886c4d6cdc796ae, riesgo alto, lentes risk/resilience/reliability) pidió corrección: `R3-cli-escenario-ignora-opciones` (la CLI acepta y descarta en silencio --zona, --hora y las opciones de clima que la entrada no usa; zona desconocida da resultado vacío con salida 0) y `R3-fixtures-reales-ausentes` (las respuestas guardadas no cabían en el candidato: open_meteo.json pesa 386 KB y excede el presupuesto de la revisión). Verificador independiente: 27 pruebas y clippy limpios, sin red en la librería; defecto bloqueante: el suelo satelital de NASA (≥ 0,70) sube la ladera a «Atención» sin lluvia, contra L5. Se abre T9.
- **L19** T9 verificado: 33 pruebas (CLI 5, escenarios 7, reglas 20, respuestas reales 1), clippy y fmt limpios; recorte de open_meteo.json 386 → 129 KB con resultados idénticos. El PR se reordenó en docs → código → respuestas guardadas para que cada parte quepa en la revisión, y se publicó en la rama feat/condicion-clima-revisada (reemplaza al PR #2). Revisión nativa del código (e24bfa1): aprobada, lineage review-b196249755b2b01b, autoridad consumida. Commit de respuestas guardadas: riesgo medio, revisión no requerida. Hallazgos no bloqueantes para después: `dias_secos` entra en pánico si la serie diaria llega vacía; `escenario api` sin datos sale 0 con zonas vacías; la entrada API usa 24 h para inundación y Condición de hoy 72 h; error HTTP sin razón y crudos viejos; NASA todo o nada; pruebas de CLI sin `required-features = ["red"]`. Causa del bloqueo anterior: `~/.pi/gentle-ai/dev-binary.json` apuntaba a un gentle-ai 4.0.1 viejo; se renombró a `.bak-20261209`.
- **L20** Pedido del líder (2026-12-09): «tambien te pregunto, en la vista de escenario no coloques archivo del reto, coloca otro dato, desde datos locales, y apis no me deja reproducir y saber como seria la prediccion o algo asi? o no estoy entendiendo algo?». Diagnóstico: solo la entrada Archivo es reproducible; «APIs de hoy» es una foto fija por zona (hoy seco → todo Normal); Open-Meteo ya trae 30 días atrás y 7 adelante por hora pero el motor lo resume a un valor por zona. Se abren T10 y T11 (S11, S12). PR #4 unido a main (reemplaza a #2).
- **L21** T10 verificado: 35 pruebas (2 nuevas de la serie horaria, RED por import inexistente → GREEN), clippy y fmt limpios; datos del lienzo regenerados con el CLI real (888 horas, ahora 2026-12-09T13:00) y compactados (490 → 173 KB, HTML idéntico); lienzo probado en Chromium sin errores con las 4 entradas. «Historial guardado» sigue disponible con Open-Meteo apagada porque son datos ya guardados. El CLI conserva `escenario archivo|api|manual`; los nombres nuevos (estaciones, historial, pronostico) son del cuerpo de POST /api/escenarios en la app, aún sin construir. Pitch con la Ley 1523 en docs/demo.md §6.1 (T11).
