# Historial de cambios

Todos los cambios relevantes del proyecto se registran en este archivo.

El formato sigue [Keep a Changelog](https://keepachangelog.com/es-ES/1.1.0/) y el proyecto usa [versionado semántico](https://semver.org/lang/es/).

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

[0.1.0]: https://github.com/Rade-Studio/hkton-rade/releases/tag/v0.1.0
