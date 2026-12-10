# calidad-datos: reglas de calidad tomadas de Ntest, corregidas, y tres hallazgos no anunciados

Rama `feat/calidad-datos`, desde `main`. La rama `Ntest` no se toca.
Pruebas: `cargo test` y `cargo clippy --all-targets` (motor y app) y `npm run types:check` en `app/`.

El reto evalúa «Detectó y trató los errores del sample». Esta tarea trae a `main` la parte de calidad de datos de `Ntest`, sin su fórmula de puntaje, y agrega tres hallazgos que el organizador no anunció.

## Specs

- **S1** Pedido del líder (2026-12-09): «entonces puedes trabajarlos tu y prepara el PR para main con lo que recomendaste». Alcance confirmado: las mejoras de `Ntest` «sin la fórmula nueva».
- **S2** No cambian la fórmula, los pesos, los umbrales ni el plan (`Pesos`, `modelo.rs`, `plan.rs`). Las reglas de calidad solo marcan y reportan: no borran filas ni cambian datos de origen.
- **S3** Fecha de corte.
  - `FECHA_CORTE` = 2026-12-09: el día en que se entregó el sample, según la agenda del reto. Es una suposición del equipo; el README del sample solo dice «2015–2026».
  - Las fechas se leen como fecha `AAAA-MM-DD` y se comparan como fecha, nunca como texto.
  - Una fecha que no se puede leer queda en la regla `fecha_invalida` (eventos e inmuebles) y no se evalúa contra el corte.
  - `EVT-0133` sigue marcado y los 140 eventos se conservan.
- **S4** Relleno de vacíos de material y estado.
  - Se conserva el agrupamiento de `main`: material por zona y ocupación; estado por material y ocupación.
  - Si dos categorías empatan en frecuencia, gana la más vulnerable según la escala del modelo. Los empates quedan en la regla `imputacion_con_empate`.
  - `material_vacio` y `estado_estructural_vacio` siguen contando todos los vacíos (15 y 22).
  - La marca `dato_imputado` se pone solo si se asignó un valor. El vacío que no se pudo rellenar queda en la regla `vacio_sin_imputar`, con `requiere_visita`.
- **S5** Tres hallazgos no anunciados, elegidos por el líder: «Fechas antes del año de construcción», «Jefe 60+ sin adultos mayores» y «Dirección repetida en dos barrios».
  - `visita_anterior_a_construccion`: `fecha_ultima_visita` con año menor que `anio_construccion_aprox`. En el sample: 27 inmuebles.
  - `evento_anterior_a_construccion`: `fecha_ultimo_evento` con año menor que `anio_construccion_aprox`. En el sample: 85 inmuebles.
  - `direccion_repetida`: la misma `direccion_aprox` en inmuebles de barrios distintos. En el sample: `INM-00001` e `INM-00469`.
  - `jefe_mayor_sin_adultos_mayores`: hogares con jefe en el rango `60+` y `adultos_mayores = 0`. En el sample: 148 hogares.
  - Privacidad (AGENTS.md: nunca se expone la edad del jefe de hogar): la regla del jefe publica solo el total. No lista hogares ni inmuebles y no pone marcas.
- **S6** Las reglas nuevas se ven en la pantalla Calidad con su título y como «no anunciadas». El lienzo es el contrato de la app: se regeneran `salidas/` y `design/`, y pasan `crates/riesgo/tests/plan.rs` y `app/tests/panel.rs`.

## Tasks

| ID | Specs | Ruta | Commit |
|---|---|---|---|
| T1 | S1, S2 | Reglas `multiamenaza` y `evento_posterior_al_corte` tomadas del commit `424f1c9` de `Ntest` (autor: LuisNunez3182), con `salidas/` y el lienzo regenerados sobre `main` | 0cd23c5 |
| T2 | S2–S6 | Fecha leída como fecha y regla `fecha_invalida`; relleno de vacíos con desempate conservador y `vacio_sin_imputar`; las cuatro reglas de S5; títulos en Calidad; `salidas/` y lienzo regenerados | a6a041a |

## Log

- **L1** Auditoría del sample (2026-12-09), sobre los 910 inmuebles únicos: 27 visitas y 85 eventos con año anterior al de construcción; 148 de los 205 hogares con jefe `60+` registran 0 adultos mayores; una dirección repetida en dos barrios. Las 140 fechas de eventos tienen el formato `AAAA-MM-DD` y solo `EVT-0133` (2026-12-13) pasa del corte.
- **L2** La agenda del reto (`docs/Hackaton Territorios Inteligentes - Reto Prevencion del Riesgo v3 (1).docx`) fija la «entrega del sample» en el primer día. Los datos de inmuebles llegan hasta octubre de 2026.
- **L3** El rango `60+` incluye 60 años exactos y `adultos_mayores` cuenta «mayores de 60», así que algunos de los 148 casos pueden ser correctos. Por eso se reporta y no se corrige.
- **L4** Efecto del desempate conservador (T2): un solo empate en el sample, `INM-00117` (material, ZI-02 informal) pasa de Bloque/concreto a Materiales recuperados (empate 5 a 5): puntaje 28,4 → 37,2, medio → alto, prioridad 361 → 187; 174 inmuebles bajan un puesto de prioridad y ningún otro cambia de puntaje o nivel. Niveles: 88 / 245 / 311 / 266 (antes 88 / 244 / 312 / 266); críticos sin cambio. Cambia la medida de `INM-00117` (vigilar → obra) y el beneficio de una zona del plan, así que `tests/esperado_lienzo.json` queda desactualizado frente al lienzo regenerado.
- **L5** Verificación de T2 (2026-12-09), en el worktree `calidad-datos`:
  - Motor: `cargo test` 18 de 18 (sample 10, plan 5, calidad_sintetica 3) y `cargo clippy --all-targets` sin advertencias.
  - App: `cargo test` con `DB_CONNECTION=sqlite` como variable de entorno (el worktree no tiene archivo de entorno propio), `cargo clippy --all-targets` sin advertencias y `npm run types:check` sin errores.
  - `tests/vivienda.rs` falló una vez en la corrida completa (`una_direccion_en_dos_zonas_con_la_clave_da_esa_vivienda`, pánico al arrancar la aplicación en `boot_or_panic`) y pasó 27 de 27 en tres corridas seguidas. Es una falla intermitente del arranque, no de este cambio.
  - `esperado_lienzo.json` se actualizó desde `DATA` del lienzo regenerado: cambian solo el plan y la meta (línea 1) e `INM-00117`.
- **L6** Tamaño del PR: dos commits (`0cd23c5` y `a6a041a`). El código y las pruebas escritos a mano suman unas 500 líneas; el resto del diff son archivos generados (`salidas/`, `design/` y `esperado_lienzo.json`). Va como un solo PR porque las reglas, sus títulos en Calidad y el lienzo regenerado tienen que entrar juntos para que pasen `tests/plan.rs` y `app/tests/panel.rs`.
