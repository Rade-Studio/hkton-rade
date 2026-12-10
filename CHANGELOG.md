# Historial de cambios

Todos los cambios relevantes del proyecto se registran en este archivo.

El formato sigue [Keep a Changelog](https://keepachangelog.com/es-ES/1.1.0/) y el proyecto usa [versionado semántico](https://semver.org/lang/es/).

## [0.1.3] - 2026-12-10

Varios planes de ejecución y una hoja Plan ordenada.

### Añadido

- Varios planes: cada plan nuevo se calcula sobre las zonas que aún no están en un plan vigente; cancelar la intervención de una zona la devuelve a las disponibles. `GET /api/estrategias` agrega `en_plan` y `sin_plan`.
- Espera visible de la IA con el tiempo transcurrido. La segunda opinión sigue en segundo plano al cambiar de parte o de hoja, con un indicador en la pestaña Plan.
- `POST /api/demo/reinicio` para ensayar la demostración: solo Planeación y solo con `DEMO_REINICIO=true` en el servidor; borra decisiones, intervenciones, boletines y actas.

### Cambiado

- La hoja Plan se divide en tres partes: «Planear», «Planes aprobados» (el seguimiento de cada plan, con sus boletines y su acta) y «Plan completo». Al aprobar, la hoja pasa a «Planes aprobados».
- La hoja Plan amplia ocupa todo el ancho disponible; las dos columnas (decisión e IA) se ven desde 1280 px.
- «Críticos antes» de un plan nuevo descuenta lo que ya bajarían los planes vigentes.
- Las cinco guías de la Alcaldía de Barranquilla pasan a revisadas por el líder; las 36 guías quedan en uso.

### Eliminado

- La regla que rechazaba una decisión entera si alguna de sus zonas ya tenía una intervención.

### Corregido

- El reinicio de la demostración espera a que termine cualquier aprobación o cambio de estado en curso, admite 6 por minuto, y un acta o boletín que se redactaba mientras se reiniciaba responde 404 en vez de un error del servidor.

## [0.1.2] - 2026-12-10

### Cambiado

- Textos sin menciones al organizador: se quita la marca «No anunciado» de la calidad de datos y el texto «no anunciado por el organizador» de las descripciones del motor; la interfaz dice «Datos sintéticos» y «archivos de muestra», y el origen de la IA pasa a «Servidor QVAC». No cambia ningún puntaje ni nivel (#76).

### Corregido

- El acta descargada ya no admite Markdown escrito por el modelo, y lo que el código inserta se escapa (#80).
- Los números escritos en palabras se rechazan en el boletín, la biblioteca y el acta, también al editar (#80).
- El acta rechaza las formas que afirman un resultado ya logrado (#80).

## [0.1.1] - 2026-12-10

La IA que defiende la decisión y la explica a la comunidad (reto 2), más la hoja Plan amplia y las pruebas en paralelo, que entraron después del resumen de la 0.1.0.

### Agregado

- **Boletín por zona:** redacción con IA verificada, plantilla fija de respaldo, edición, publicación y retiro; tarjeta en la ficha pública de la zona y en «Mi vivienda»; aviso por SMS desde un boletín publicado (#74).
- **Biblioteca de explicaciones para «Mi vivienda»:** una por combinación de amenaza, nivel y medida, aprobada por Planeación; «Mi vivienda» nunca llama al modelo (#78).
- **Última opinión guardada:** `GET /api/segunda-opinion/ultima` y botón en la hoja Plan (#73).
- **Acta de la decisión:** con las cifras de la decisión, descargable en Markdown, también con la IA apagada (#75).
- **Capacidades del servidor de IA** en `GET /api/ia` (#77).
- **Base de guías con fuente oficial** (`app/data/guias.json`), revisadas por una persona antes de usarse (#74).
- **Hoja Plan amplia** y segunda opinión con cifras enlazadas a su hecho y evidencia agrupada (#69).
- **README** con banner, insignias, capturas reales y diagrama (#72).

### Cambiado

- El cliente de IA y la verificación de cifras pasan a un módulo común (`services/ia`) (#74).
- Las rutas lentas de IA declaran su propio límite de tiempo: el framework cortaba toda petición a los 30 s (#74).
- Las pruebas de la app corren en paralelo, con una base SQLite en memoria por prueba (#71).
- El despliegue arranca al fusionar, sin repetir las pruebas que ya pasaron en el pull request (#70).

## [0.1.0] - 2026-12-10

Primera versión entregada en la hackatón. Resume los pull requests fusionados hasta el #67 y la configuración del repositorio que acompaña a esta versión.

### Agregado

- **Diseño:** flujos, algoritmos, pantallas y frontend para aprobación; mapa adaptable, handoff, propuestas de login, diseño «Plancha del POT» y vista ciudadana «Plancha» (#1, #3, #11, #23, #40, #43, #51).
- **Motor de riesgo:** plan por zona, meta y presupuesto (#7); calidad de datos con chequeos de zona, territorio y geometría, reglas corregidas y pruebas del modelo (#35, #44); robustez del puntaje ante cambios de pesos, umbrales y datos imputados (#59).
- **Clima:** Condición de hoy y escenarios con Open-Meteo y NASA POWER, estaciones propias, historial y pronóstico de 72 h (#4, #5, #12, #15).
- **App de Planeación:** datos del panel por rol y sesión (#8); cascarón, mapa, Plan, Calidad, Fuentes, Cargar, Visitas y Público (#10, #13); carga de datos reales con versiones (#20, #21); mapa con MapLibre en todas las secciones (#36, #38, #39, #41); decisión y ejecución del plan con estrategias, aprobación e intervenciones por zona (#63).
- **Campo:** visitas guardadas en el servidor, página «Realizar visita», buscador y conteos de personas (#25, #27, #47, #49, #56, #62, #65).
- **Ciudadanía:** Mi vivienda por dirección y clave de la visita (#17, #18, #28, #29, #34, #37); conteos públicos por zona, plan público, aceptación de datos, inscripción a SMS y reportes (#55, #57, #60).
- **Avisos por SMS** con Telnyx, reintentos, revisión al arrancar y webhook firmado (#24, #26, #33).
- **Segunda opinión con IA** antes de aprobar, servida con QVAC (reto 2) (#64, #67).
- **Interfaz:** adaptable a tablet y celular (#16); rework «Plancha» del cascarón, el mapa, las hojas y el login (#42, #45, #46, #48, #50, #52, #53, #61).
- **Despliegue:** PostgreSQL, seeder idempotente e imagen para Coolify (#19).
- **Documentación:** planes de trabajo (#6, #14, #22, #30), documento de integración, README y guion de la demo (#58, #67).
- **Repositorio:** integración continua (`motor`, `app`, `web`) y despliegue automático a Coolify; releases desde etiquetas `vX.Y.Z`; README ordenado con el equipo y la licencia MIT; este historial de cambios.

### Corregido

- Privacidad y credenciales antes de publicar (#9).
- Cargas simultáneas seguras, página de visita en celular, clima sin pánicos ni datos viejos, errores visibles en Escenarios (#31, #32).
- La franja cortafuego de una zona sin polígono medio cuesta cero (#54).
- Formato de cuatro archivos para que pase `npm run check` (#66).

[0.1.3]: https://github.com/Rade-Studio/hkton-rade/releases/tag/v0.1.3
[0.1.2]: https://github.com/Rade-Studio/hkton-rade/releases/tag/v0.1.2
[0.1.1]: https://github.com/Rade-Studio/hkton-rade/releases/tag/v0.1.1
[0.1.0]: https://github.com/Rade-Studio/hkton-rade/releases/tag/v0.1.0
