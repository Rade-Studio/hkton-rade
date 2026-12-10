# Ciudadanía: datos y funciones del servidor

Rama base: `main` después de #53. Sigue a `odd/tasks/rework-plancha.md` (Log L10: huecos de la vista ciudadana).

## Specs

- **S1** Pedido del líder (2026-12-10): «si, construye todos porque los necesitamos y recuerda que en el reto nos mencionan que ellos deben aceptar el tratado de datos por politicas de seguridad».
  - Se construyen los cuatro huecos de la vista ciudadana:
    - paso 2: conteos por nivel y personas;
    - plan público para el paso 4 y la vista de ciudad;
    - inscripción a SMS en el paso 5;
    - reportes con número y «Reporte listo».
- **S2** Inscripción a SMS: «Guardar, SMS reales solo a prueba».
  - Se guarda la inscripción con su consentimiento.
  - Los envíos reales siguen yendo solo a los teléfonos de prueba (regla de avisos-sms).
- **S3** Consentimiento (Ley 1581 de 2012): «SMS, reportes y Mi vivienda».
  - Casilla obligatoria, sin marcar por defecto, con enlace a la política de tratamiento de datos.
  - El servidor rechaza la petición sin aceptación y registra la aceptación: qué se aceptó, versión de la política y fecha. No guarda la IP completa.
  - La política se publica en una página con responsable, finalidad, derechos (conocer, actualizar, rectificar, suprimir, revocar) y canal de contacto.
  - La inscripción se puede revocar.
- **S4** Reportes: «Planeación y Campo».
  - Planeación los ve en Datos › Reportes.
  - Campo los ve en la hoja Visitas, filtrados por la zona.
- **S5** Reglas que no cambian:
  - Lo público solo recibe agregados por zona o barrio; los conteos de 1 a 4 se suprimen.
  - Nunca se publican filas de hogares ni teléfonos.
  - El celular inscrito y el contacto de un reporte solo los ven Planeación y Campo, y en las listas se muestran enmascarados.
  - Los niveles salen del motor.

## Tasks

| T | Specs | Qué | Rama |
|---|---|---|---|
| T1 | S1, S5 | Vista pública con conteos por zona: viviendas por nivel, personas, y en crítico menores de 5, adultos mayores y discapacidad. Conteos de 1 a 4 suprimidos. Pruebas de privacidad. Pasos 2 y ciudad los usan. | feat/ciudadania-datos |
| T2 | S1, S5 | Plan público por zona: orden, medida, obra y nivel después del plan, sin costos por hogar. Paso 4 y tabla de ciudad. | feat/ciudadania-datos |
| T3 | S3 | Consentimiento: tabla `consentimientos`, página «Política de tratamiento de datos», componente de casilla. Mi vivienda exige aceptar antes de consultar. | feat/ciudadania-consentimiento |
| T4 | S2, S3 | Inscripción a SMS: `POST /api/inscripciones` (celular, zona o barrio, aceptación) y baja. Paso 5. Límite de peticiones. | feat/ciudadania-consentimiento |
| T5 | S3, S4 | Reportes: `POST /api/reportes` (tipo, barrio o zona, descripción, contacto opcional, aceptación) devuelve número. «Reporte listo». `GET /api/reportes` solo para Planeación y Campo. Límite de peticiones. | feat/ciudadania-consentimiento |

## Log
- **L1** T1–T2: la vista pública recibe por zona `niv`, `pniv`, `pt`, `vc` y `plan` (`ord`, `med`, `obra`, `mez`, `np`), sin costos. 21 pruebas de privacidad.
  - Revisiones nativas (ítem 2) aprobadas: review-43ca9929522aaae2, review-5cf42c81d898af26.
  - Corregido tras la revisión:
    - las personas por nivel se ocultan con sus viviendas;
    - la vista falla cerrada si faltan datos o el total no cuadra;
    - el nivel después del plan exige 5 viviendas con puntaje.

- **L2 verificación E2E:** Playwright/Chromium en :8102, 1440×900 y 390×844: pasos 1–5 (conteos con «—», plan, alta con «Listo» y baja), Mi vivienda (error de clave), reporte R-2026-000001/2, política y vistas de Planeación/Campo pasan; sin errores de consola. La pantalla dice «Recibimos tu reporte», no «Reporte listo».
- **L3** T3–T5: revisiones nativas (ítem 2) aprobadas para inscripciones (review-964576cad4929133), reportes (review-b0634194f0c63a6d) y el endurecimiento (review-05978bb7f2c31846).
  - La revisión del consentimiento partido en tres se detuvo sin veredicto por falta de contexto (review-1f2f4f372f6cad00); se cubrió con la del endurecimiento.
  - 142 pruebas del servidor y 55 del cliente pasan.
  - Pendiente: la baja no verifica que quien la pide sea dueño del celular (hoy no hay envíos a inscritos).

