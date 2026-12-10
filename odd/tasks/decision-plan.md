# decision-plan: decisión y ejecución del plan (reto 1)

Rama `feat/decision-plan`, desde `main`. Planeación escoge una estrategia, aprueba el presupuesto y la decisión avanza y queda registrada.
Pruebas: `cargo test` y `cargo clippy --all-targets` (motor y app), `npm run types:check` y `npm test` en `app/`. Cierre del reto: jueves 10 de diciembre, 4:30 p. m.; congelar a las 3:00 p. m.

## Specs

Las S1 a S9 son el documento del líder, tal cual. La S10 son decisiones de esta tarea: dónde el código actual obliga a apartarse del documento y el contrato exacto de la API.

### S1 Objetivo

«Base: `main` (ca72baa). Hoy la sección Plan calcula (medida, costo y orden por zona; presupuesto → zonas financiadas), pero nadie decide y nada se guarda: el presupuesto vive solo en el navegador (`lib/presupuesto.ts`, `Plan.tsx`).»

«**Objetivo:** que Planeación vea el plan, escoja una estrategia con un botón, apruebe el presupuesto y la decisión avance y quede registrada.»

### S2 Flujo

«1. Planeación fija el presupuesto en Plan.
2. Ve tres estrategias lado a lado con el mismo monto y escoge una.
3. Pulsa **Aprobar esta estrategia**: confirmación con monto, gasto, zonas, críticos antes → después, personas y vulnerables protegidos, más una nota. Rótulo: «Presupuesto simulado, no compromete recursos».
4. Se crea una decisión y una intervención por zona en estado `aprobada`.
5. Planeación mueve cada zona: `aprobada → en_ejecucion` (o `cancelada`). Campo la cierra como `verificada` desde Visitas, con nota.
6. El panel muestra tres cifras separadas: críticos **esperados**, **en intervención** y **verificados**.

Otra transición cualquiera → 422.»

### S3 Estrategias

«Estrategias (mismo presupuesto, distinto orden de zonas)

| Estrategia | Orden | Campo del plan |
|---|---|---|
| Más críticos primero (por defecto) | el del plan | `orden` |
| Más vulnerables primero | menores de 5, adultos mayores, discapacidad en críticos | `va` |
| Mejor costo-beneficio | beneficio por millón | `ratio` |

El servidor reordena una copia de `plan.zonas` y llama a `riesgo::presupuesto` sin cambios; si hace falta, una función pequeña en `crates/riesgo`, nunca en la app. El cliente puede previsualizar igual, pero se guarda lo que calcula el servidor.»

### S4 Reglas

«- **Aprobar no cambia ningún puntaje ni nivel.** Solo hay «riesgo esperado»; lo real baja con la verificación en campo.
- **La app no reimplementa el modelo** (AGENTS.md). El cliente manda solo `monto`, `criterio` y `nota`.
- Solo Planeación decide; campo solo verifica. Decisiones y eventos son append-only.
- Una sola intervención activa por zona (validar dentro de la transacción, sin índice parcial).
- Público: solo el estado por zona (por ejemplo «ZI-05: en ejecución»); sin viviendas, hogares, montos ni notas. Campo ve zonas aprobadas o en ejecución y sus viviendas críticas.
- No envía SMS solo; si la medida es «comunicar», ofrece el botón del flujo manual de avisos.»

### S5 Datos

«- `decisiones`: id, `version_datos_id`, `criterio`, `monto` (miles de pesos, entero), `gasto`, `criticos_antes`, `criticos_despues`, `personas`, `menores_5`, `adultos_mayores`, `discapacidad`, `nota`, `user_id`, timestamps.
- `intervenciones`: id, `decision_id`, `zona` (index), `medida`, `costo`, `estado`, timestamps.
- `intervencion_eventos`: id, `intervencion_id`, `de`, `a`, `nota`, `user_id`, `created_at`.»

### S6 API

«API (grupo web, patrón de `/api/avisos`, con `Throttle`)

- `GET /api/estrategias?monto=` — Planeación: las tres estrategias calculadas en el servidor.
- `POST /api/decisiones` — Planeación. `{ monto, criterio, nota? }`. Calcula, guarda decisión e intervenciones. 201. Monto que no cubre la primera zona → 422.
- `GET /api/intervenciones` — Planeación: todo. Campo: zona, medida y estado de las activas.
- `POST /api/intervenciones/{id}/avanzar` — `{ a, nota? }`. Valida transición y rol.
- `/api/panel`: estado por zona dentro de `zonas[id]`; para Público solo `estado`. No crear clave nueva de primer nivel (`CLAVES_PUBLICO` en `tests/privacidad.rs` es una lista cerrada).»

### S7 Interfaz

«- `Plan.tsx`: tarjetas de estrategia, botón de aprobar con confirmación, pastillas de estado por zona y botón del siguiente paso; bloque «Decisiones» con cronología; tres KPI (esperados / en intervención / verificados).
- `Visitas.tsx`: viviendas críticas de zonas aprobadas o en ejecución primero y marcadas; «Confirmar ejecución» por zona.
- Público: pastilla de estado por zona.
- Tipos en `types/panel.ts`; helpers puros con pruebas en `lib/`.»

### S8 Pruebas de aceptación

«1. Aprobar un monto → 201; zonas = prefijo del orden de la estrategia; `gasto <= monto`; con `criticos` coincide con `riesgo::presupuesto`.
2. Monto 0 o insuficiente, y criterio desconocido → 422.
3. Campo y Público no aprueban → 403.
4. Aprobar dos veces la misma zona → 422.
5. Transiciones válidas funcionan; saltos (aprobada → verificada) dan 422.
6. `/api/panel` público: solo `estado` por zona; las pruebas de `privacidad.rs` siguen verdes.
7. Aprobar no cambia puntajes ni niveles.
8. La decisión conserva su `version_datos` aunque se active otra versión.»

### S9 Frase para el pitch

««Del dato a la decisión: con X millones escogemos la estrategia, bajan los críticos de 88 a Y esperados, y solo contamos un riesgo como resuelto cuando campo lo verifica.» (Cifras reales desde `POST /api/decisiones`.)»

### S10 Decisiones de esta tarea y contrato

El documento parte de `ca72baa`; `main` ya trae el rediseño «Plancha», la calidad de datos y las visitas guardadas. Donde el código actual difiere, vale esto:

1. **Dónde va la interfaz.** `Plan.tsx` y `Visitas.tsx` ya no son los componentes que se muestran. El Plan de Planeación es la función `Plan` de `components/plancha/Hojas.tsx`; las visitas de Campo son `components/plancha/VisitasHoja.tsx`; las zonas públicas están en `components/ciudadania/` (`Pasos.tsx`, `Ciudad.tsx`). Lo nuevo va en archivos propios con el estilo «Plancha» y se monta ahí con el cambio mínimo. El CSS va en `resources/css/decisiones.css`, importado desde el componente. No se tocan `Plancha.tsx`, `app.css` ni `lib/plancha/mapa.ts`: los está cambiando otra sesión.
2. **Versión de datos.** La columna es `version` (el número `v` de la versión activa), igual que en `visitas`, y no `version_datos_id`: los datos del reto no tienen fila en `versiones_datos` hasta la primera publicación. Todo se mira por la versión activa: la decisión conserva su `version`, y sus intervenciones dejan de verse al activar otra y vuelven al reactivarla.
3. **Tipos del motor en el servidor.** Hoy cada versión guarda solo JSON. Para llamar a `riesgo::presupuesto`, la versión conserva también el `Plan` y los resultados del motor. El orden de cada estrategia lo da una función pequeña en `crates/riesgo`; en empate se conserva el orden del plan.
4. **Zonas financiadas.** `riesgo::presupuesto` se llama sin cambios sobre la copia reordenada: financia cada zona completa que quepa, en ese orden, y salta la que no cabe. Por eso las zonas aprobadas respetan el orden de la estrategia y son un prefijo siempre que no se salte ninguna. Si el monto no cubre la primera zona del orden, la respuesta es 422.
5. **Unidades.** El motor trabaja en millones de pesos con decimales. La API y las tablas usan miles de pesos, enteros: `millones = miles / 1000` al llamar al motor, y `miles = redondear(millones × 1000)` al guardar. `monto` va de 1 a 2.000.000.000.
6. **Estados y quién mueve cada uno.**

   | De | A | Quién | Nota |
   |---|---|---|---|
   | `aprobada` | `en_ejecucion` | Planeación | opcional |
   | `aprobada` | `cancelada` | Planeación | opcional |
   | `en_ejecucion` | `verificada` | Campo | obligatoria |

   Primero se valida la transición (si no existe, 422) y después el rol (si no le corresponde, 403). Público y sin sesión: 403 siempre. Intervención inexistente o de otra versión: 404.
7. **Una sola intervención por zona.** Una decisión se rechaza entera (422, sin guardar nada) si alguna de sus zonas ya tiene, en la versión activa, una intervención `aprobada`, `en_ejecucion` o `verificada`. Una zona con su intervención `cancelada` se puede volver a aprobar. Se valida dentro de la misma transacción que guarda.
8. **Las tres cifras.** Para las intervenciones de la versión activa, con «bajan» = críticos antes − críticos después de la zona en el plan (`ca − cd`):
   - `bajan_esperados`: suma de las que no están canceladas;
   - `bajan_en_ejecucion`: suma de las que están `en_ejecucion`;
   - `bajan_verificados`: suma de las `verificada`;
   - `criticos_hoy`: críticos de la versión activa; `criticos_esperados` = `criticos_hoy − bajan_esperados`.
   En pantalla: «Críticos esperados», «En intervención» y «Verificados».
9. **Estado en `/api/panel`.** `zonas[id].estado` aparece solo si la última intervención de esa zona en la versión activa no está cancelada, y vale `aprobada`, `en_ejecucion` o `verificada`. Se agrega al responder, con una sola función en `services/panel` que solo inserta uno de esos tres valores; la vista pública sigue pasando por `vista_publico` y no recibe nada más. Sin intervenciones la respuesta es idéntica a la de hoy.
10. **Límites.** `POST /api/decisiones`: 6 por minuto. `POST /api/intervenciones/{id}/avanzar`: 20 por minuto. `GET /api/estrategias`: 60 por minuto. `GET /api/intervenciones`: sin límite, como `GET /api/avisos`.
11. **Contrato.** Montos y costos en miles de pesos, enteros. Criterios: `criticos`, `vulnerables`, `costo_beneficio`.

    `GET /api/estrategias?monto=5000000` → 200 (Planeación; otros 403; monto inválido 422)

    ```json
    {
      "version": 1,
      "monto": 5000000,
      "criticos_antes": 88,
      "estrategias": [
        {
          "criterio": "criticos",
          "nombre": "Más críticos primero",
          "aprobable": true,
          "motivo": null,
          "gasto": 4781300,
          "zonas": [{ "zona": "ZD-01", "medida": "obra", "costo": 1908200, "bajan": 12 }],
          "criticos_despues": 74,
          "personas": 113,
          "menores_5": 26,
          "adultos_mayores": 9,
          "discapacidad": 3
        }
      ]
    }
    ```

    Siempre trae las tres estrategias, en el orden de la tabla de S3. `aprobable` es `false`, con `motivo` en español, si el monto no cubre la primera zona o si alguna zona ya tiene intervención. Los números del ejemplo son ilustrativos.

    `POST /api/decisiones` con `{ "monto": 5000000, "criterio": "criticos", "nota": "…" }` → 201

    ```json
    {
      "decision": { "id": 1, "version": 1, "criterio": "criticos", "monto": 5000000, "gasto": 4781300, "criticos_antes": 88, "criticos_despues": 74, "personas": 113, "menores_5": 26, "adultos_mayores": 9, "discapacidad": 3, "nota": "…", "user_id": 1, "created_at": "2026-12-10T05:00:00Z" },
      "intervenciones": [{ "id": 1, "zona": "ZD-01", "medida": "obra", "costo": 1908200, "estado": "aprobada" }]
    }
    ```

    422 con `errors.monto` o `errors.criterio` en español. `nota`: opcional, hasta 500 caracteres.

    `GET /api/intervenciones` → 200. Planeación:

    ```json
    {
      "version": 1,
      "resumen": { "criticos_hoy": 88, "criticos_esperados": 74, "bajan_esperados": 14, "bajan_en_ejecucion": 0, "bajan_verificados": 0 },
      "decisiones": [
        {
          "id": 1, "criterio": "criticos", "monto": 5000000, "gasto": 4781300, "criticos_antes": 88, "criticos_despues": 74, "personas": 113, "menores_5": 26, "adultos_mayores": 9, "discapacidad": 3, "nota": "…", "user_id": 1, "created_at": "…",
          "intervenciones": [
            { "id": 1, "zona": "ZD-01", "medida": "obra", "costo": 1908200, "estado": "aprobada", "bajan": 12,
              "eventos": [{ "de": null, "a": "aprobada", "nota": null, "user_id": 1, "created_at": "…" }] }
          ]
        }
      ]
    }
    ```

    Campo recibe solo `{ "version": 1, "intervenciones": [{ "id": 1, "zona": "ZD-01", "medida": "obra", "estado": "aprobada" }] }`, con las `aprobada` y `en_ejecucion`. Sin costos, notas ni decisiones.

    `POST /api/intervenciones/{id}/avanzar` con `{ "a": "en_ejecucion", "nota": null }` → 200 con `{ "id": 1, "zona": "ZD-01", "medida": "obra", "estado": "en_ejecucion" }`.
12. **Creación.** Al aprobar se guarda, por cada intervención, un evento con `de` vacío y `a` = `aprobada`.

## Tasks

| ID | Specs | Ruta | Commit |
|---|---|---|---|
| T1 | S3–S6, S8, S10 | Servidor: orden de estrategias en el motor, tablas y modelos, las cuatro rutas con permisos y límites, `estado` por zona en `/api/panel`, pruebas de aceptación y documentación | pendiente |
| T2 | S2, S4, S7, S10 | Interfaz: estrategias y aprobar en Plan, estados y siguiente paso, cronología y las tres cifras; confirmar ejecución en Visitas de Campo; pastilla pública; tipos y helpers con pruebas | pendiente |
| T3 | S8, S9 | Prueba de punta a punta con la imagen y Postgres, y cifras reales para la frase del pitch | pendiente |

Risk: item 2 (rutas nuevas de escritura con permisos por rol y un dato nuevo en la vista pública).

## Log

- **L1** (2026-12-10) Pedido del líder: «Necesito ir implementando esto de rapidez para ya terminar el reto 1, es lo que nos falta, ten cuidado que el otro orquestador tambien esta cambiando unas cosas de diseño», seguido del documento «Decisión y ejecución del plan — Territorio Previene (reto 1)», reproducido en S1 a S9.
- **L2** «A verificar antes de empezar», con lo que hay en `main` (3079712):
  - «Si `Version` en `services/panel` guarda `Plan` y `Resultado` tipados o solo JSON.» Solo JSON (`app/src/services/panel/mod.rs:34-43`); `armar` descarta los tipos (`armado.rs:55-90`).
  - «Qué persiste hoy Visitas, para enganchar «Confirmar ejecución».» La tabla `visitas`, por versión de datos, con `GET` y `POST /api/visitas` para Campo y Planeación.
  - «Si `PanelPolicy` necesita capacidades nuevas o basta con `Rol`.» Tiene `ver`, `cargar`, `avisar` y `visitar`; decidir es de Planeación y verificar de Campo, así que hace falta distinguirlas.
  - «Unidades de `costo` (millones, con decimales) y su conversión a miles enteros.» Millones de pesos con un decimal (`crates/riesgo/src/plan.rs:14`, `:529`); `ratio` usa el costo sin redondear.
  - «Fusionar antes `feat/calidad-datos`: cambia 1 inmueble de medio a alto y las cifras del pitch.» Ya está en `main` (#35): niveles 88 / 245 / 311 / 266.
- **L3** Coordinación con la sesión del rediseño (2026-12-10): `Hojas.tsx`, `VisitasHoja.tsx` y `components/ciudadania/*` están quietos; su único trabajo en curso toca `app.css`, `Plancha.tsx` y `lib/plancha/mapa.ts`. Lugares acordados: en Plan, debajo de la tabla por zona y antes de `PlanExtras` (panel de unos 690 px, caben tres tarjetas en fila); en Visitas, arriba de la lista; en ciudadanía, junto al nivel de la zona en `Paso2` y en la tabla de `Ciudad.tsx`. Esa sesión despliega una sola vez antes de las 3:00 p. m.
- **L4** `riesgo::presupuesto(plan, resultados, monto)` recorre `plan.zonas` en el orden que recibe y salta la zona que no cabe (`plan.rs:572-578`). Las pruebas de `app/tests/panel.rs` comparan `/api/panel` con el lienzo: una clave nueva en cada zona las rompería, por eso `estado` solo aparece cuando hay intervención.
- **L5** (T1, 2026-12-10) Decisiones del servidor que S10 no fija:
  - Motor: `riesgo::reordenar(plan: &Plan, criterio: riesgo::Criterio) -> Plan` (`crates/riesgo/src/plan.rs`), con `sort_by` estable; la copia conserva `orden` y `meta`. La versión guarda `Motor { plan, resultados }` (`services/panel/armado.rs`), que `armar` devuelve junto al JSON; el JSON no cambia (`json!` ahora toma `&plan.zonas` y `&plan.meta`).
  - Si el monto no cubre la primera zona, `riesgo::presupuesto` igual financia zonas más baratas que siguen: `GET /api/estrategias` las muestra con `aprobable: false` y `POST` da 422 en `errors.monto`. Una zona ocupada da 422 en `errors.criterio` («La zona ZI-05 ya tiene una intervención aprobada.»). Si pasan las dos cosas, manda el monto.
  - `POST /api/decisiones` toma `panel.cambio` (el mismo candado de publicar y activar) mientras valida y guarda: así no cambia la versión a mitad de camino y dos aprobaciones no pasan a la vez la regla de S10.7, cosa que en PostgreSQL (READ COMMITTED) la transacción sola no impide.
  - `avanzar`: orden de respuestas 403 (público o sin sesión, en el `authorize` de la entrada) → 422 de forma del cuerpo → 404 → 422 de transición (`errors.a`; un `a` desconocido también) → 403 de rol → 422 sin nota al verificar (`errors.nota`). La tabla es estricta: Campo no cancela y Planeación no verifica. El cambio de estado es un `update` condicionado al estado anterior; si otra petición ganó, 422.
  - `estado` se agrega en `/api/panel` a la vista de los tres roles, no solo a la pública.
  - `user_id` es nulo si se borra el usuario (como `visitas`); los eventos llevan solo `created_at`, puesto a mano. En la lista de Planeación cada decisión omite `version` (va arriba), como el ejemplo del contrato.
  - Las columnas de montos son `integer` (en PostgreSQL, hasta 2.147.483.647; el tope de `monto` es 2.000.000.000).
  - Con 5.000.000 (miles de pesos) en el sample: «Más críticos primero» y «Más vulnerables primero» no son aprobables (ZI-05 cuesta 39.299.500); «Mejor costo-beneficio» financia ZD-01, ZF-01 y ZF-02, gasto 3.647.500, críticos 88 → 74, 113 personas (26 menores de 5, 12 adultos mayores, 3 con discapacidad).
- **L6** (T1, revisión, 2026-12-10) Correcciones tras la revisión y la verificación:
  - `/api/panel`: si falla la consulta de estados, se reporta con `laravel::report` y el panel sale sin `estado`, igual que antes de esta función. El framework no ofrece cómo hacer fallar esa consulta en una prueba; se prueba la unidad que mezcla (`agregar_estados` con un mapa vacío deja la vista igual).
  - Versión sin el plan tipado del motor (`Panel::desde`): `GET /api/estrategias` y `POST /api/decisiones` responden 422 con `errors.monto` = «Los datos en uso todavía no tienen el plan calculado.». La lista de Planeación trae las decisiones, intervenciones y eventos guardados, con `mensaje` igual a ese texto; como sin el plan no se sabe cuántos críticos baja cada zona ni cuántos hay hoy, las cinco cifras de `resumen` y el `bajan` de cada intervención van en `null` (no se inventa un cero).
  - `avanzar` toma `panel.cambio` antes de revisar la versión de la intervención y lo suelta después de guardar: la revisión y el cambio ven la misma versión activa. El orden de respuestas de S10.6 no cambia.
