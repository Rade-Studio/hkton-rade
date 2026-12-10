# Documento de integración — Territorio Previene

Entregable 4 del reto. Describe cómo **se conectaría** Territorio Previene con los sistemas institucionales. La integración real con esos sistemas está fuera del alcance del reto: hoy el prototipo trabaja con el sample del organizador (`docs/sample_datos_reto_prevencion/`). Lo que no existe todavía se marca como **previsto**.

| Pregunta del reto | Sección |
|---|---|
| ¿Con qué sistemas institucionales se conectaría? | 1 |
| ¿Qué formatos y estándares usa? | 2 |
| ¿Cómo se actualizan los datos? | 3 |
| ¿Cómo se conectan los canales de notificación? | 4 |
| ¿Cómo se protegen los datos personales? | 5 |

## 1. Conexión con sistemas institucionales

El motor (`crates/riesgo`) recibe los mismos archivos que el sample. Cada sistema institucional entraría reemplazando uno de esos archivos, sin cambiar el modelo.

| Sistema | Qué tomamos o damos | Llave de unión | Formato | Frecuencia |
|---|---|---|---|---|
| Catastro (gestor catastral) | Tomamos ubicación y atributos del predio (`inmuebles.csv`) | `codigo_predial` | CSV UTF-8 | Cada actualización catastral |
| SISBÉN | Tomamos grupo, tenencia y población vulnerable del hogar (`hogares.csv`) | `id_inmueble` (el hogar se une a su inmueble) | CSV UTF-8 | Cada corte de la base |
| POT y estudios de amenaza (SGC) | Tomamos polígonos de amenaza y cauces (`zonas_amenaza.geojson`) | `id_zona` | GeoJSON EPSG:4326 | Cada revisión del POT o estudio nuevo |
| Atención de emergencias (SNIGRD, consolidados locales, EDAN) | Tomamos eventos históricos (`eventos_historicos.csv`); damos el plan y los avisos por zona | `id_zona` | CSV UTF-8; JSON por HTTP | Tras cada evento |

**Predios sin código catastral.** En el sample, 380 de 915 inmuebles no tienen `codigo_predial`, y son justamente los de ocupación informal. Para ellos la llave es `id_inmueble`, apoyada en las coordenadas y la dirección aproximada. La limpieza marca las direcciones repetidas para revisarlas en campo. Al cruzar con Catastro, el `codigo_predial` uniría los predios formales; los informales seguirían identificados por `id_inmueble` hasta que la visita de campo o el gestor catastral les asigne código (**previsto**).

Fuentes de los sistemas: `docs/investigacion-contexto.md`, sección 2 (UNGRD, SGC, IDEAM, POT de Barranquilla, Ley 1581 de 2012).

## 2. Formatos y estándares

| Qué | Formato |
|---|---|
| Entrada de datos | CSV con coma, UTF-8, mismas columnas del reto; el Excel no se procesa |
| Geometrías | GeoJSON en EPSG:4326 (WGS84) |
| Salidas del motor (`salidas/`) | `resultados.csv`, `plan.json`, `indicadores.json`, `calidad.json`, `inmuebles.json`, `pesos.json`, `robustez.json`, `zonas.geojson` |
| Servicio web | JSON por HTTP; sesión con roles `planeacion`, `campo` y `publico` |
| Clima (`crates/clima`) | Open-Meteo y NASA POWER (fuentes y licencias en `docs/integracion-clima.md`) |

Contrato de la API (rutas reales de `app/src/routes/web.rs` y `app/src/routes/api.rs`):

| Método y ruta | Quién puede llamarla | Qué devuelve |
|---|---|---|
| `GET /api/panel` | Todos; los datos se recortan según el rol. `?ver=` solo hacia un rol igual o menor | Datos del panel: completos para Planeación, lo de visitas para Campo, solo agregados para el público |
| `GET /api/escenarios` | Planeación | Nivel por zona y hora según la lluvia (estaciones, historial o pronóstico) |
| `POST /api/escenarios` | Planeación | Nivel por zona con una lluvia escrita a mano |
| `POST /api/cargas` | Planeación | Revisión de la carga: reporte de calidad y qué cambia; no publica |
| `POST /api/cargas/{n}/publicar` | Planeación | Nueva versión en uso |
| `GET /api/versiones` | Planeación | Versiones de datos publicadas |
| `POST /api/versiones/{v}/activar` | Planeación | Vuelve a una versión anterior |
| `GET /api/avisos` | Planeación | Últimos avisos y estado de cada SMS |
| `POST /api/avisos` | Planeación; 6 por minuto | Aviso enviado o anotado; con `boletin_id`, el SMS es el `sms` de ese boletín publicado |
| `GET /api/visitas` | Campo y Planeación | Inmuebles visitados en la versión activa |
| `POST /api/visitas` | Campo y Planeación; 20 por minuto | Visita guardada |
| `GET /api/estrategias?monto=` | Planeación; 60 por minuto | Las tres estrategias con el mismo monto (miles de pesos) sobre las zonas sin plan vigente; `en_plan` (`[{zona, estado}]`) y `sin_plan` (cuántas quedan) |
| `POST /api/decisiones` | Planeación; 6 por minuto | Decisión y una intervención `aprobada` por zona (ver `decision-del-plan.md`) |
| `POST /api/decisiones` (varios planes) | — | Se aprueban tantos planes como zonas sin plan queden: una zona aprobada, en ejecución o verificada no entra en otro; cancelarla la devuelve. «Críticos antes» descuenta los planes vigentes |
| `POST /api/demo/reinicio` | Planeación; solo con `DEMO_REINICIO=true` (si no, 404) | Borra actas, boletines, eventos, intervenciones y decisiones; responde `{ borradas: { tabla: filas } }` |
| `GET /api/ia`, `POST /api/ia` | Planeación; 60 y 20 por minuto | Estado del interruptor de la IA; encenderla o apagarla |
| `POST /api/segunda-opinion` | Planeación, con la IA encendida; 6 por minuto | Objeciones y una mejora con cifras del motor (ver `arquitectura-ia.md`) |
| `GET /api/segunda-opinion/ultima?criterio=&monto=` | Planeación, aun con la IA apagada o sin configurar; 60 por minuto | Última opinión guardada de la versión activa, sin llamar al modelo; 404 si no hay |
| `POST /api/decisiones/{id}/boletines` | Planeación, con la IA encendida; 3 por minuto | Un borrador por zona activa (ver `arquitectura-ia.md`) |
| `GET /api/boletines?decision=` | Planeación; 60 por minuto | Boletines de la decisión |
| `PATCH /api/boletines/{id}`, `POST …/publicar`, `POST …/retirar` | Planeación, aun con la IA apagada; 20 por minuto | Borrador editado, publicado o retirado |
| `POST /api/explicaciones/generar` | Planeación, con la IA encendida; 2 por minuto | Borradores de la biblioteca de «Mi vivienda», en tandas de 90 s; estado por combinación y cuántas faltan |
| `GET /api/explicaciones`, `POST /api/explicaciones/{id}/aprobar` | Planeación, aun con la IA apagada; 60 y 20 por minuto | Explicaciones de la versión activa; aprobar una |
| `POST /api/decisiones/{id}/acta` | Planeación; 3 por minuto | Redacta y guarda un acta nueva (201); con la IA apagada, sin configurar o caída sale con plantilla (`texto_de: "plantilla"`) |
| `GET /api/decisiones/{id}/acta` | Planeación; 60 por minuto | La última acta, con `markdown` listo para descargar; 404 con `message` si no hay |
| `GET /api/intervenciones` | Planeación: todo; Campo: zona, medida y estado de las activas | Decisiones, cronología y las tres cifras |
| `POST /api/intervenciones/{id}/avanzar` | Planeación (en ejecución, cancelada); Campo (verificada, con nota); 20 por minuto | Nuevo estado |
| `POST /api/vivienda` | Todos, sin sesión; límites por IP | «Mi vivienda»: agregados del barrio o zona, y con clave de visita, la vivienda y su `explicacion` aprobada, sin llamar al modelo |
| `POST /api/telnyx/webhook` | Telnyx, con firma verificada | Estado de entrega de cada SMS |
| `GET /api/version` | Todos | Versión del framework |
| `GET /login`, `POST /login`, `POST /logout` | Sesión | Inicio y cierre de sesión |
| `GET /{seccion?}` | Todos | Página del panel según el rol |

## 3. Actualización de los datos

Los datos se actualizan sin reiniciar el servidor (`docs/carga-de-datos.md`):

1. **Subir:** Planeación sube los CSV y el GeoJSON (`POST /api/cargas`). Los archivos opcionales que falten se toman de la versión en uso.
2. **Revisar:** el motor recalcula con la misma función del CLI y devuelve el **reporte de calidad** (cada regla con su conteo e ids: duplicados, coordenadas invertidas, barrios con otra grafía, vacíos rellenados, construcciones recientes; ver `crates/riesgo/README.md`) y la comparación con la versión en uso. Un error que impide calcular bloquea la publicación.
3. **Publicar:** la carga queda como nueva versión y la app pasa a servirla (`POST /api/cargas/{n}/publicar`).
4. **Activar otra versión:** se puede volver a cualquier versión publicada (`POST /api/versiones/{v}/activar`).

Las visitas de campo se guardan por versión de datos (`docs/visitas-de-campo.md`); no cambian el puntaje. Con sistemas reales, cada corte de Catastro, SISBÉN o el POT entraría por este mismo flujo (**previsto**: carga automática programada desde esos sistemas).

## 4. Canales de notificación

| Canal | Estado |
|---|---|
| SMS por Telnyx | Existe (`docs/avisos-sms.md`) |
| Revisión automática cada hora de la condición de lluvia, con aviso por zona en Alerta | Existe |
| Correo (Resend) | **Previsto**: no hay código en `main` |
| WhatsApp u otros canales según `canal_contacto_preferido` | **Previsto** |

Cómo funciona hoy:

- El aviso se calcula para los hogares de la zona con `acepta_notificaciones = True`, pero el SMS real solo llega a los celulares de prueba del equipo (`TELNYX_DESTINOS_PRUEBA`). Los teléfonos del sample nunca se usan.
- Sin credenciales de Telnyx, la app trabaja en **modo registro**: anota el aviso y no envía nada.
- Cada aviso queda guardado con zona, nivel, motivo y quién lo envió; cada SMS con el celular enmascarado y su estado.
- Telnyx informa la entrega por webhook firmado; con el envío configurado y sin llave pública, la app rechaza los webhooks.

Para conectarlo con atención de emergencias, el mismo aviso por zona se enviaría también a la sala de crisis o al PMU (**previsto**).

## 5. Protección de datos personales (Ley 1581 de 2012)

| Control | Cómo se cumple hoy |
|---|---|
| Roles | `planeacion` ve todo; `campo` ve lo necesario para las visitas; `publico` y quien no tiene sesión ven solo agregados |
| Vista pública agregada | Solo datos por zona o barrio. Los barrios con menos de 5 viviendas se ocultan y no se pueden recuperar restando del total de la zona (`MINIMO_PUBLICO`, `app/src/services/panel/mod.rs`; pruebas en `app/tests/privacidad.rs`) |
| Mensajes a hogares | Solo hogares con `acepta_notificaciones = True`; envíos reales solo a celulares de prueba |
| Datos del hogar | Teléfono, canal de contacto, sexo y edad del jefe de hogar no salen en la API; `hogares.csv` se queda en el servidor |
| «Mi vivienda» | La familia ve su vivienda solo con la clave firmada que le deja la visita. Máximo 30 consultas y 5 claves erradas por minuto por IP |
| Trazabilidad | Cada visita y cada aviso guardan quién lo registró y cuándo |
| Secretos | Solo en las variables de entorno del servidor, nunca en el repositorio (`docs/despliegue.md`) |
| Bitácora de acceso a datos de hogares | **Previsto** |

Con datos reales de SISBÉN, el intercambio se haría bajo convenio con la entidad responsable y solo con los campos que usa el modelo (**previsto**).
