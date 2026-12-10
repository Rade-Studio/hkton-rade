# paridad-maestro: chequeos de limpieza y pruebas del modelo que pide el documento maestro

Rama `feat/calidad-auditor`, sobre `main` (el PR #35 ya está fusionado). Sale de comparar `documento_maestro.md` (guía en Python, fuera del repo) con el motor en Rust.
Pruebas: `cargo test` y `cargo clippy --all-targets` (motor y app) y `npm run types:check` en `app/`.

## Specs

- **S1** Pedido del líder (2026-12-09): «hagamos lo recomendado, ten en cuenta que el PR 35 igual tiene conflictos, debes solucionarlos». Lo recomendado, tal como se le presentó:
  - «Completar los chequeos de limpieza. Un inmueble con una zona que no existe hoy se salta sin avisar. Tampoco se reportan los puntos que caen en otra zona o fuera del territorio, ni las geometrías inválidas.»
  - «Tres pruebas baratas del modelo: que el puntaje máximo sea 100, que con amenaza 0 el puntaje sea 0 y que todo inmueble tenga explicación.»
  - «Si sobra tiempo, completar el historial por zona: personas afectadas, último evento y lluvia en los eventos. Los datos ya se leen; solo falta mostrarlos.»
- **S2** Regla `zona_inexistente`: inmuebles cuyo `id_zona` no está en el GeoJSON. Se listan y se marcan; no se borran.
- **S3** Regla `fuera_del_territorio`: inmuebles cuyas coordenadas, después de corregir las invertidas, siguen fuera de la caja del territorio (la misma caja y margen que ya usa `corregir_coordenadas`).
- **S4** Regla `en_poligono_de_otra_zona`: inmuebles dentro del polígono de amenaza alta o media de una zona distinta de la suya y con el **mismo** tipo de amenaza. El caso de otro tipo de amenaza sigue en `multiamenaza`.
- **S5** Regla `geometria_invalida`: zonas del GeoJSON cuya geometría no sirve: falta el polígono de amenaza alta o el de media, un anillo tiene menos de 4 posiciones o no cierra, o hay coordenadas no finitas o fuera de rango. Lista ids de zona. No se revisa si un polígono se cruza consigo mismo.
- **S6** Las cuatro reglas solo marcan y reportan. No cambian datos de origen, la fórmula, los pesos, los umbrales ni el plan. Con el sample, los niveles siguen en 88 / 245 / 311 / 266. Los conteos del sample se miden y quedan fijados en las pruebas.
- **S7** Las reglas se ven en la pantalla Calidad con su título. Una regla con casos en el sample se muestra como «no anunciada». `salidas/` y el lienzo se regeneran y pasan `crates/riesgo/tests/plan.rs` y `app/tests/panel.rs`.
- **S8** Pruebas del modelo, por la interfaz pública del motor y sin cambiar código de producción:
  - con todas las variables en su peor valor el puntaje es 100;
  - con amenaza 0 el puntaje es 0;
  - los 910 inmuebles del sample tienen explicación (al menos un aporte).
- **S9** Historial por zona en la ficha de la zona: personas afectadas, fecha del último evento y lluvia en los eventos. Solo si sobra tiempo.

## Tasks

| ID | Specs | Ruta | Commit |
|---|---|---|---|
| T1 | S2–S7 | Cuatro reglas del auditor en `limpieza.rs`, títulos en Calidad, `salidas/` y lienzo regenerados, pruebas | 592237e y 1463cc5 |
| T2 | S8 | Tres pruebas del modelo en un archivo de pruebas propio | 7f42028 |
| T3 | S9 | Historial por zona en la ficha de la zona | pendiente (si sobra tiempo) |

## Log

- **L1** (2026-12-09) «hagamos lo recomendado, ten en cuenta que el PR 35 igual tiene conflictos, debes solucionarlos»
- **L2** Estado antes de empezar: `verificar_amenaza_geometrica` salta con `continue` el inmueble cuya zona no existe; la caja del territorio solo se usa para decidir el intercambio de latitud y longitud; `multiamenaza` solo mira zonas con otro tipo de amenaza.
- **L3** La amenaza del modelo es `0,5·nivel + 0,35·intensidad + 0,15·historial`, con mínimos mayores que cero. Si «amenaza 0» no se puede alcanzar por la interfaz pública, se anota aquí y no se cambia el código de producción para forzarlo.
- **L4** (2026-12-09) T1 y T2 implementadas. Conteos del sample: `zona_inexistente` 0, `fuera_del_territorio` 0, `en_poligono_de_otra_zona` 0, `geometria_invalida` 0; por eso ninguna entra en «no anunciadas» (S7). Niveles siguen en 88 / 245 / 311 / 266 y `salidas/resultados.csv` es idéntico byte a byte. Interpretaciones: (a) la carga ya no aborta si un polígono de zona no trae coordenadas: deja la zona sin ese polígono y la limpieza la reporta; el resto del parseo no cambia. (b) `geometria_invalida` revisa el GeoJSON original: falta `alta` o `media`, tipo distinto de `Polygon`, algún anillo (exterior o hueco) con menos de 4 posiciones, que no cierra o con una posición que no es un par numérico finito con longitud en [-180, 180] y latitud en [-90, 90]. (c) `fuera_del_territorio` usa `caja_territorio` (misma caja y margen de 0,1°) y corre justo después de `corregir_coordenadas`. (d) S8 «amenaza 0»: con `Pesos::default()` la amenaza mínima es mayor que 0 (L3); la prueba la anula con los pesos públicos `a_nivel`, `a_intensidad` y `a_historial` en 0, y además fija que con los pesos por defecto la amenaza mínima es > 0. Los 910 inmuebles del sample tienen al menos un aporte.
- **L5** (2026-12-09) Dos observaciones de la revisión. (1) `direccion_repetida`: una dirección vacía o solo con espacios ya no cuenta como repetida (antes la clave vacía marcaba a dos inmuebles sin dirección de barrios distintos). Pruebas sintéticas: espacios sobrantes en otro barrio sí se repite; mismo barrio no; vacía nunca. El sample sigue en INM-00001 e INM-00469. (2) El título de `jefe_mayor_sin_adultos_mayores` pasa a «Jefe de 60 años o más sin adultos mayores» en `armado.rs` y en el generador, para que el panel no publique `60+`; `app/tests/privacidad.rs` lo fija (conteo 148, sin ids, sin `60+` en la respuesta). `salidas/resultados.csv` sigue idéntico.
- **L6** Verificación (2026-12-10), sobre `main` con el PR #35 fusionado (`4df6316`): motor `cargo test` 30 de 30 y `cargo clippy --all-targets` sin advertencias; app `cargo test` 101 de 101 con `DB_CONNECTION=sqlite` como variable de entorno, `cargo clippy --all-targets` sin advertencias y `npm run types:check` sin errores. Volver a generar `salidas/` y el lienzo no deja diferencias, y `salidas/resultados.csv` es igual al de `main`. La rama se movió con rebase sobre `main` porque el #35 se fusionó como un solo commit.
- **L7** (2026-12-10) Chequeo diferencial del cargador de zonas, `main` contra la rama, con un GeoJSON donde el polígono de amenaza media de `ZF-02` no trae coordenadas. `main` detiene la carga con «polígono sin coordenadas». La versión de L4, que omitía ese polígono, cargaba y dejaba el plan de `ZF-02` con costo negativo (−17,2 millones): `plan.rs` calcula las hectáreas del cortafuego como el área del polígono medio menos la del alto. Nadie pidió ese cambio, así que el cargador vuelve a quedar como en `main` (`datos.rs` sin diferencias) y se quita la prueba `la_carga_tolera_un_poligono_sin_coordenadas`. `geometria_invalida` sigue cubriendo lo que sí carga: falta un polígono, anillo corto o abierto y coordenadas fuera de rango.
- **L8** (2026-12-10) Hallazgo aparte, que ya está en `main` y este trabajo no corrige: si a una zona de incendio le falta la feature del polígono de amenaza media, la carga pasa y el plan le pone costo negativo (`ZF-02`: −17,2 millones, y el costo total de la meta baja). Con esta rama la zona queda reportada en `geometria_invalida`, pero el costo sigue saliendo negativo. Corregirlo toca `plan.rs` y hay que decidir qué costo mostrar cuando no se puede calcular; queda para decisión del líder.
- **L9** (2026-12-10) Verificación final, con la rama sobre `main` (`c787bd4`; el #43 solo agregó documentos de diseño). Motor: 29 de 29 y `clippy` sin advertencias. App: `clippy` sin advertencias y `types:check` sin errores; `cargo test` en dos corridas completas dio 100 de 101 cada vez, con una prueba distinta caída en cada una (`vivienda.rs` y luego `avisos.rs`) por el mismo pánico al arrancar («the SQLite database is locked by another connection's write»). Entre las dos corridas las 101 pruebas pasaron al menos una vez. Otra sesión corría pruebas de la app en la misma máquina (carga 9 sobre 12 núcleos). Los hashes de L4 a L7 son anteriores al rebase.
- **L10** Tamaño: tres commits y unas 630 líneas, de las cuales unas 375 son pruebas. Va en un solo PR porque las reglas, sus títulos en Calidad y el lienzo regenerado tienen que entrar juntos para que pase `app/tests/panel.rs`.
