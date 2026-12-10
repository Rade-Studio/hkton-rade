# paridad-maestro: chequeos de limpieza y pruebas del modelo que pide el documento maestro

Rama `feat/calidad-auditor`, apilada sobre `feat/calidad-datos` (PR #35). Sale de comparar `documento_maestro.md` (guía en Python, fuera del repo) con el motor en Rust.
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
| T1 | S2–S7 | Cuatro reglas del auditor en `limpieza.rs`, títulos en Calidad, `salidas/` y lienzo regenerados, pruebas | pendiente |
| T2 | S8 | Tres pruebas del modelo en un archivo de pruebas propio | pendiente |
| T3 | S9 | Historial por zona en la ficha de la zona | pendiente (si sobra tiempo) |

## Log

- **L1** (2026-12-09) «hagamos lo recomendado, ten en cuenta que el PR 35 igual tiene conflictos, debes solucionarlos»
- **L2** Estado antes de empezar: `verificar_amenaza_geometrica` salta con `continue` el inmueble cuya zona no existe; la caja del territorio solo se usa para decidir el intercambio de latitud y longitud; `multiamenaza` solo mira zonas con otro tipo de amenaza.
- **L3** La amenaza del modelo es `0,5·nivel + 0,35·intensidad + 0,15·historial`, con mínimos mayores que cero. Si «amenaza 0» no se puede alcanzar por la interfaz pública, se anota aquí y no se cambia el código de producción para forzarlo.
- **L4** (2026-12-09) T1 y T2 implementadas. Conteos del sample: `zona_inexistente` 0, `fuera_del_territorio` 0, `en_poligono_de_otra_zona` 0, `geometria_invalida` 0; por eso ninguna entra en «no anunciadas» (S7). Niveles siguen en 88 / 245 / 311 / 266 y `salidas/resultados.csv` es idéntico byte a byte. Interpretaciones: (a) la carga ya no aborta si un polígono de zona no trae coordenadas: deja la zona sin ese polígono y la limpieza la reporta; el resto del parseo no cambia. (b) `geometria_invalida` revisa el GeoJSON original: falta `alta` o `media`, tipo distinto de `Polygon`, algún anillo (exterior o hueco) con menos de 4 posiciones, que no cierra o con una posición que no es un par numérico finito con longitud en [-180, 180] y latitud en [-90, 90]. (c) `fuera_del_territorio` usa `caja_territorio` (misma caja y margen de 0,1°) y corre justo después de `corregir_coordenadas`. (d) S8 «amenaza 0»: con `Pesos::default()` la amenaza mínima es mayor que 0 (L3); la prueba la anula con los pesos públicos `a_nivel`, `a_intensidad` y `a_historial` en 0, y además fija que con los pesos por defecto la amenaza mínima es > 0. Los 910 inmuebles del sample tienen al menos un aporte.
