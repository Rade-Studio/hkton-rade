# Investigación: Gestión del Riesgo Territorial en Colombia y Problemáticas Urbanas

Documento de investigación de contexto para el reto **«Territorio Previene»** (*Hackatón Territorios Inteligentes*). Sintetiza el marco legal vigente, el flujo operativo real de las entidades territoriales, los sistemas de información existentes y las dificultades observadas en las zonas urbanas expuestas a inundaciones, deslizamientos e incendios de cobertura vegetal.

> **Cómo lo usa Territorio Previene** (resumen del equipo; el documento original sigue abajo sin cambios)
>
> | Proceso de la Ley 1523 | Qué hace la app | Pantalla |
> |---|---|---|
> | Conocimiento del riesgo | Cruza amenaza, estado del inmueble y vulnerabilidad social en un puntaje 0–100 explicable, con datos limpios | Mapa, Calidad de datos, Cargar datos |
> | Reducción del riesgo (prospectiva y correctiva) | Plan por zona con medida (mitigar, reubicar, vigilar y controlar ocupación, comunicar), orden, costo y meta de críticos que bajan de nivel | Plan por zona |
> | Manejo de desastres (preparación) | Condición de hoy y simulador de escenarios con Open-Meteo y NASA POWER; avisos solo a hogares con consentimiento | Condición de hoy, Escenarios |
>
> - **Brecha que cerramos:** el flujo municipal es reactivo (inspección después del evento, fichas sin geocodificar, sin cruce periódico). La app hace ese cruce antes del evento y lo vuelve a hacer cada vez que se cargan datos nuevos.
> - **Interoperabilidad:** GeoJSON/WGS84 para amenazas y cauces (POT, SGC), API REST con roles para atributos prediales y sociales (Catastro, SISBÉN), APIs climáticas abiertas. La vista pública solo muestra agregados por zona (Ley 1581).
> - **Argumentos del dataset:** las 41 construcciones de 2026 en zonas de amenaza muestran expansión informal más rápida que el control urbano; por eso «vigilar y controlar ocupación» acompaña a «reubicar» (evita la reocupación de lotes liberados).
> - **Fuentes futuras:** BAICV y Puntos de Calor del IDEAM (incendios), SIMMA del SGC (movimientos en masa), SNIGRD (emergencias históricas).

## 1. Marco normativo y proceso actual de gestión del riesgo

En Colombia, la gestión del riesgo está regulada por la [Ley 1523 de 2012](https://www.funcionpublica.gov.co/eva/gestornormativo/norma.php?i=47141), que adopta la Política Nacional de Gestión del Riesgo de Desastres y estructura el **Sistema Nacional de Gestión del Riesgo de Desastres (SNGRD)** en tres procesos permanentes ejecutados por alcaldías, gobernaciones y consejos territoriales:

1. **Conocimiento del riesgo:** identificación y caracterización de amenazas mediante estudios técnicos (geotécnicos, hidrológicos y ambientales), consolidación de emergencias históricas y visitas de inspección a predios. A escala municipal se articula en el **Plan Municipal de Gestión del Riesgo de Desastres (PMGRD)**, siguiendo la [Guía Metodológica de la UNGRD](https://portal.gestiondelriesgo.gov.co/Documents/Reduccion/Guia-Metodologica-formulacion-PMGRD.pdf), y se complementa en territorio con los [Planes Comunitarios de Gestión del Riesgo (PCGRD)](https://www.datos.gov.co/Ambiente-y-Desarrollo-Sostenible/PLANES-COMUNITARIOS-DE-GESTI-N-DEL-RIESGO-BARRANQU/9hmq-wa9y).
2. **Reducción del riesgo:** comprende la **intervención prospectiva** —evitar que se generen nuevas condiciones de riesgo mediante el ordenamiento territorial (POT), regulación constructiva y control urbano, según los [subprocesos de reducción del riesgo de la UNGRD](https://portal.gestiondelriesgo.gov.co/Paginas/subprocesos-reduccion-del-riesgo.aspx)—, la **intervención correctiva** (obras de mitigación, mejoramiento estructural y reubicación de hogares ya expuestos) y la [protección financiera](https://dipecholac.net/docs/files/783-priorizacion-de-lineas-estrategicas-y-zonas-de-intervencion-en-grd.pdf).
3. **Manejo de desastres:** ante una emergencia, el ente territorial activa su **Estrategia Municipal de Respuesta a Emergencias (EMRE)**, instala un **Puesto de Mando Unificado (PMU)** y una Sala de Crisis, y despliega equipos para levantar la **Evaluación de Daños y Análisis de Necesidades (EDAN)** y el censo de damnificados, conforme a la [Guía Metodológica de Estrategias Territoriales de la UNGRD](https://repositorio.gestiondelriesgo.gov.co/bitstream/handle/20.500.11762/27698/guia%20EMRE.pdf?sequence=6&isAllowed=y).

### Brecha operativa actual

Aunque el marco legal prioriza la prevención, en la práctica municipal el flujo sigue siendo predominantemente **reactivo**:

- Las inspecciones técnicas a viviendas suelen dispararse después de una lluvia fuerte, un derrumbe o una solicitud ciudadana.
- Los resultados de campo quedan almacenados en fichas físicas, informes PDF o planillas aisladas sin geocodificación estandarizada.
- No existe un cruce automatizado y periódico entre cartografía de amenaza, estado físico de los predios y vulnerabilidad socioeconómica de los hogares, lo que impide priorizar inversiones *antes* del desastre.

## 2. Sistemas e instrumentos institucionales en uso

La información necesaria para construir planes preventivos existe, pero opera en silos institucionales con diferentes escalas, formatos y restricciones de acceso:

| Sistema / Instrumento | Entidad responsable | Aporte principal | Limitación operativa |
| --- | --- | --- | --- |
| [SNIGRD](https://portal.gestiondelriesgo.gov.co/Paginas/Slide_home/Sistema-Nacional-de-Informacion-para-la-Gestion-del-Riesgo-de-Desastres.aspx) y consolidados de emergencias | UNGRD | Visor de reportes históricos, seguimiento nacional e insumos para conocimiento y manejo de desastres. | Escala agregada; no llega al nivel de inmueble ni caracteriza el estado estructural de cada vivienda. |
| [BAICV](https://www.ideam.gov.co/sala-de-prensa/boletines/Bolet%C3%ADn-de-Alertas-por-Pron%C3%B3stico-de-la-Amenaza-por-Incendios-de-la-Cobertura-Vegetal-%28BAICV%29) y [Puntos de Calor](https://www.ideam.gov.co/nuestra-entidad/ecosistemas-e-informacion-ambiental/incendios) | IDEAM | Alertas municipales por incendios de cobertura vegetal, pronósticos hidrometeorológicos y detección satelital de anomalías térmicas. | Resolución municipal o de píxel satelital; exige cruce local para identificar predios y familias expuestas. |
| **SIMMA** y [zonificación geotécnica](https://miig.sgc.gov.co/Paginas/Resultados.aspx?k=Zonificaci%C3%B3n+de+amenaza+por+movimientos+en+masa+de+las+laderas+occidentales+de+Barranquilla,) | SGC | Inventario de movimientos en masa y mapas semidetallados de amenaza (por ejemplo, laderas occidentales de Barranquilla a escala 1:10.000). | Estudios técnicos periódicos; no reflejan en tiempo real nuevas ocupaciones informales sobre las laderas. |
| **POT y Catastro** | Alcaldía / Gestor catastral | Polígonos de amenaza y restricciones de uso del suelo (como el [POT de Barranquilla](https://docs.upme.gov.co/PromocionSector/ConvocatoriasSTN/UPME-06-2013/Decreto_0212_2014_POT_Barranquilla.pdf)), más ubicación y atributos prediales. | Rezago frecuente frente a la expansión informal reciente y predios sin código catastral. |
| **SISBÉN** | DNP / Alcaldía | Caracterización socioeconómica del hogar (grupos A–D, menores de 5 años, adultos mayores, discapacidad y tenencia). | Contiene datos personales sensibles protegidos por la Ley 1581 de 2012; rara vez se integra a visores territoriales. |
| **SAT, EDAN y plataformas locales** | Entidades territoriales | Monitoreo local y respuesta a emergencias (referentes nacionales: [SIRE de IDIGER](https://www.sire.gov.co/) en Bogotá y [SIATA](https://dipecholac.net/docs/files/783-priorizacion-de-lineas-estrategicas-y-zonas-de-intervencion-en-grd.pdf) en el Valle de Aburrá). | Pocas ciudades cuentan con una capa integrada que conecte alertas hidrometeorológicas con priorización predial y social. |

### Implicación para el Documento de Integración del reto

La solución de **«Territorio Previene»** cierra esta brecha actuando como una capa de interoperabilidad liviana:

- Consume geometrías de amenaza y cauces en estándares abiertos (**GeoJSON** / WGS84) provenientes del POT y el SGC.
- Integra atributos prediales (Catastro) y sociales (SISBÉN) mediante **API REST** con separación estricta de tablas y control por roles, sin exponer datos personales en vistas públicas.
- Se acopla a telemetría pluviométrica local y APIs climáticas abiertas (**Open-Meteo** y **NASA POWER**) para contrastar umbrales de lluvia e incendios.

## 3. Dificultades que presentan las zonas afectadas

El comportamiento de las tres amenazas del reto refleja problemáticas concretas documentadas en ciudades del Caribe colombiano como Barranquilla (sectores del suroccidente, suroriente y ribera del río):

### Inundaciones por desbordamiento y arroyos urbanos

- La ausencia de un sistema completo de drenaje pluvial hace que las vías funcionen como cauces superficiales durante las lluvias, mientras el crecimiento de áreas impermeables aumenta progresivamente los caudales, según análisis de la [Universidad del Norte](https://www.uninorte.edu.co/web/dip/arroyos-en-barranquilla).
- En zonas bajas y caños, la descarga conjunta con el alcantarillado sanitario genera represamientos que aceleran las inundaciones; en cuencas del suroccidente y sur (como Santo Domingo, El Salao II, El Bosque y Don Juan), la alta velocidad del agua y los desechos arrastrados comprometen directamente las viviendas cercanas, como documenta [Arroyos de Barranquilla](https://www.arroyosdebarranquilla.co/efectos).

### Deslizamientos (remoción en masa) en laderas

- En las laderas del suroccidente convergen suelos geotécnicamente inestables, pendientes pronunciadas y carencia de drenaje con procesos de autoconstrucción informal. Investigaciones de la [Universidad del Norte](https://rcientificas.uninorte.edu.co/ingenieria/en/article/download/2270/1481/7175) documentan cómo estos fenómenos han dejado históricamente en situación habitacional crítica a cerca de dos mil familias de escasos recursos.

### Incendios de cobertura vegetal en borde urbano

- En temporada seca, la cercanía de viviendas a lotes con vegetación seca y zonas verdes sin franjas cortafuego expone construcciones periféricas a propagación rápida, agravada por quemas no controladas y escasez de monitoreo local continuo.

### Barreras urbanísticas, sociales y de datos

- **Expansión informal más rápida que el control urbano:** a pesar de las restricciones del POT, siguen surgiendo construcciones sin licencia ni inspección técnica (reflejado en el dataset del reto con las 41 construcciones nuevas de 2026 en zonas de amenaza). Además, los lotes liberados tras una reubicación corren riesgo de reocupación si no se combina reasentamiento con vigilancia.
- **Alta vulnerabilidad demográfica y fricción social:** las zonas críticas concentran hogares en grupos SISBÉN A y B, tenencia informal (posesión sin título), viviendas con materiales precarios y población de atención prioritaria (menores de 5 años, adultos mayores y personas con discapacidad). Reubicar enfrenta obstáculos de costo fiscal, arraigo comunitario y cercanía a fuentes de ingreso.
- **Calidad y gobernanza de datos:** registros duplicados, direcciones y nombres de barrio inconsistentes, coordenadas erróneas, predios informales sin código catastral y necesidad de respetar el consentimiento expreso (Ley 1581 de 2012) antes de enviar notificaciones dirigidas a hogares específicos.
