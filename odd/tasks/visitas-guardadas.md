# visitas-guardadas: las visitas de campo se guardan en el servidor

Rama `feat/visitas-guardadas`, desde `main`. Bonus del reto: «registro de visitas de campo desde el celular».
Pruebas: `cargo test` y `cargo clippy --all-targets` en `app/`, y `npm run types:check`.

## Specs

- **S1** Pedido del líder (2026-12-09): «hagamos lo recomendado». Lo recomendado, tal como se le presentó: «Guardar las visitas de campo. Hoy «Guardar visita» solo cambia la pantalla: no hay ruta ni tabla en el servidor, así que al recargar se pierde.»
- **S2** Al pulsar «Guardar visita» se guarda en el servidor lo que el formulario ya pide hoy: si hay personas en la vivienda, material, estado estructural, señales observadas, hogares que autorizan notificaciones y observaciones. También quién la hizo y cuándo. Las fotos no se guardan.
- **S3** Después de guardar y recargar la página, el inmueble sigue apareciendo como visitado. La visita queda atada a la versión de datos activa: al activar otra versión no se arrastra.
- **S4** Acceso: solo los funcionarios con sesión que hoy pueden ver «Visitas de campo». El rol `publico` y quien no tiene sesión reciben rechazo. Los datos de una visita nunca salen en la vista pública.
- **S5** Guardar una visita no cambia el modelo, los puntajes, `salidas/` ni la respuesta de `/api/panel` (el lienzo es su contrato). Las visitas tienen sus propias rutas.
- **S6** Validación en el servidor: el inmueble existe en los datos activos; material y estado son una de las categorías del formulario; el número de hogares es un entero de 0 en adelante con tope; las observaciones tienen largo máximo. Una entrada rechazada no guarda nada.
- **S7** Si falla el guardado, el funcionario lo ve en pantalla y la visita no se marca como hecha.

## Tasks

| ID | Specs | Ruta | Commit |
|---|---|---|---|
| T1 | S2–S7 | Migración y modelo de visitas, rutas para guardar y listar con control por rol, `Visitas.tsx` conectado, pruebas y documentación | fa9f110 y 3b52ddd |

Risk: item 2 (ruta nueva de escritura con control por rol y datos de visitas a hogares).

## Log

- **L1** (2026-12-09) «hagamos lo recomendado, ten en cuenta que el PR 35 igual tiene conflictos, debes solucionarlos»
- **L2** Estado antes de empezar: `Visitas.tsx` guarda las visitas hechas en `useState` (`hechas`), los campos del formulario no están controlados y no hay ruta ni tabla de visitas. El despliegue corre `migrate --force` al arrancar (`Dockerfile`), así que una migración nueva se aplica sola.
- **L3** Tabla `visitas`: una fila por visita guardada (guardar dos veces el mismo inmueble no falla, agrega otra fila): `version`, `id_inmueble`, `hay_personas`, `material`, `estado` (texto tal como lo muestra el formulario), `senales` (JSON), `hogares`, `observaciones`, `user_id` (nullable, `null_on_delete` como en `avisos`) y `timestamps`. Índice (`version`, `id_inmueble`).
- **L4** Llave de versión: `Panel::actual().v`, la versión en memoria (1 con los datos del reto, la de `versiones_datos` activa si hay). El inmueble se valida contra `inm` de esa misma versión. `GET /api/visitas` lista solo las de esa versión; reactivar una versión vuelve a mostrar sus visitas.
- **L5** Roles: Campo y Planeación, los que pueden pedir la vista de Campo (`Rol::puede_ver(Rol::Campo)`, nuevo `Rol::hace_visitas`). Se aplica en `PanelPolicy::visitar` (GET) y en `ValidatesRequest::authorize` de `NuevaVisita` (POST). `publico` y sin sesión: `403`, igual que `/api/avisos` y `/api/cargas`.
- **L6** Topes de S6: `hogares` entre 0 y 500, `observaciones` hasta 1000 caracteres, `senales` hasta 4 y solo las del formulario. Documentado en `docs/visitas-de-campo.md`.
- **L7** Mensajes de validación de `POST /api/visitas` en español con `.message("...")` en cada regla, como `vivienda.rs`: «Elige la vivienda que visitaste.», «Elige el material de la lista.», «Elige el estado estructural: Bueno, Regular o Malo.», «Marca solo señales de la lista.», «El número de hogares no puede ser negativo.», «El número de hogares no puede pasar de 500.», «Las observaciones pueden tener hasta 1000 caracteres.» y, para un inmueble que no está, «La vivienda INM-… no está en los datos en uso.». La pantalla muestra el primer mensaje del `422` tal cual. Un número de hogares vacío no se envía: la pantalla pide «Escribe el número de hogares, de 0 en adelante.» (el error de tipo del framework saldría en inglés).
- **L8** «Hechas hoy»: `GET /api/visitas` agrega `ultimas` (código → `created_at` de la última visita, RFC 3339 UTC) y conserva `version` e `inmuebles`. La pantalla marca como visitados todos los de `ultimas` y el contador cuenta solo los de hoy en la hora local del navegador; al guardar, el inmueble entra con la hora actual.
- **L9** Revisión: tres pruebas nuevas del servidor (envío por defecto con `senales: []` y `observaciones: null`, `hogares` 0 y 500, tope de 1000 caracteres multibyte) pasaron a la primera; `max_length` cuenta caracteres, no bytes. Sin cambios en el servidor.
- **L10** Pantalla: `hechas` se actualiza con `setHechas(prev => …)` y lo que llega del GET se une al estado (`unirVisitas`, gana la fecha más reciente). Mientras se guarda, «Volver a visitas», «Cancelar» y Escape no hacen nada (`salir`). `visitados()` devuelve `null` si no se pudo leer (red, 403, 5xx o cuerpo mal formado); la lista muestra «No se pudieron cargar las visitas guardadas.» con `role="alert"` y «Reintentar», y los contadores muestran «—» en vez de 0. Sin CSS nuevo (`vacio`, `btn`). Sin prueba automática: el proyecto no tiene runner de frontend.
- **L11** (2026-12-10) Revisión nativa del primer commit (riesgo alto por el ítem 2, lentes de riesgo y confiabilidad): aprobada, con siete observaciones no bloqueantes. L9 y L10 atienden R3-001, R3-002, R3-003, R3-006 y parte de R3-005. Quedan sin atender R3-004 (no hay cómo correr pruebas de frontend) y R3-007 (consulta agrupada).
- **L12** (2026-12-10) Verificación independiente sobre `3b52ddd`, con la rama encima de `main` (`96c16b3`, que ya trae #44, #45 y #46): S2 a S7 cumplen; las dos rutas revisan el rol en el servidor; «ver como» no escala permisos; `version`, `user_id` y las fechas las pone el servidor; ningún dato de una visita llega a `/api/panel`, a la vista pública ni a Mi vivienda. `cargo test` con 4 hilos: 110 de 110; `clippy` sin advertencias; `types:check` sin errores. Hallazgos no bloqueantes: `POST /api/visitas` no tiene límite de frecuencia como avisos; las señales repetidas pasan la validación; faltan pruebas de la pantalla (S3 y S7), de que `/api/panel` no cambia (S5) y de un usuario público con cuerpo inválido (S4).
- **L13** Tamaño: dos commits, unas 700 líneas con pruebas y documentación. Va en un solo PR porque la tabla, las rutas y la pantalla tienen que entrar juntas para que el guardado funcione.
