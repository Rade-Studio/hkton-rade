# Motor de riesgo (`crates/riesgo`)

Rust puro, sin framework. La app lo llama en memoria; el CLI genera los entregables.

```bash
cargo run --release --manifest-path crates/riesgo/Cargo.toml -- --datos docs/sample_datos_reto_prevencion --salida salidas
cargo test --manifest-path crates/riesgo/Cargo.toml
```

## Salidas (`salidas/`)

| Archivo | Uso | Público |
|---|---|---|
| `resultados_riesgo.csv` | Entregable 2: `id_inmueble,puntaje,nivel,posicion` (puntaje a 2 decimales, en orden de prioridad) | No |
| `explicabilidad_inmuebles.json` | Por inmueble: componentes, los 4 factores que más suben el puntaje y banderas (imputado, empate, 2026 sin visita, amenaza inconsistente, multiamenaza) | No (funcionario) |
| `reporte_calidad.json` | Cada regla de limpieza: conteo, ids y acción | Sí |
| `resumen_publico_zonas.json` | Inmuebles por zona y nivel; personas, menores, mayores y discapacidad con supresión «<5» primaria y complementaria | Sí |
| `inmuebles.json` | `/api/inmuebles`: puntaje, nivel, componentes, `aportes`, marcas de calidad, medida | No (funcionario) |
| `indicadores.json` | Conteos por nivel y por zona; población vulnerable en crítico | No (sin supresión) |
| `plan.json` | Entregable 3: plan por zona y meta (con banda de sensibilidad) | Sí (agregado) |
| `zonas.geojson` | Capa pública: polígonos y cauces con agregados por zona (personas suprimidas) | Sí |
| `pesos.json` | Pesos y umbrales usados | Sí |

`tests/salidas.rs` verifica las columnas, la supresión y que dos ejecuciones den archivos idénticos byte a byte.

## Limpieza

| Regla | Encontrados | Acción |
|---|---|---|
| Filas duplicadas | 5 | Se conserva la primera |
| Lat/lon invertidas (fuera del territorio y dentro al invertir) | 3 | Se intercambian |
| Barrios con otra grafía (MAYÚSCULAS) | 6 | Grafía más frecuente del barrio |
| `material_predominante` vacío | 15 | Moda de la zona y tipo de ocupación (respaldo: la zona); marca `requiere_visita` |
| `estado_estructural` vacío | 22 | Moda de la zona y tipo de ocupación (respaldo: la zona); marca `requiere_visita` |
| Empates de imputación | 3 | Gana la categoría más vulnerable: `INM-00117`, `INM-00318`, `INM-00830` |
| Construcciones 2026 / sin visita | 41 / 30 | Marca para control de ocupación / visita |
| Nivel de amenaza distinto del polígono (no anunciado) | 7 | Se conserva el declarado y se marca para verificar |
| Dentro del polígono de otra amenaza (no anunciado) | 19 | `ZD-04` y `ZI-05` se superponen; marca `multiamenaza` |
| Evento posterior al corte (no anunciado) | 1 | `EVT-0133`; se conserva y se marca |
| Inmuebles sin población (comerciales) | 23 | Exposición 0: puntaje 0 |
| Hogares huérfanos / descuadres inmueble–hogares | 0 / 0 | Verificado |

Tras limpiar: 910 inmuebles, 1.220 hogares, 4.560 personas (865 menores de 5, 431 adultos mayores, 85 con discapacidad).

## Modelo (sección 4 del plan de implementación de la Etapa 1)

`Riesgo = 100 × A^0,45 × V^0,40 × E^0,15`, con `V = 0,5·VF + 0,5·VS` (0 si E = 0)

- **A, amenaza (0–1)** = 0,5·nivel (alta 1, media 0,6, baja 0,25) + 0,3·factor físico + 0,2·recurrencia.
  Factor físico: `1 − distancia_cauce/388` (inundación), `pendiente/54,6` (deslizamiento) o `1 − distancia_vegetación/241` (incendio). Recurrencia: eventos de la zona / 15.
- **VF, vulnerabilidad física (0–1)** = 0,30·estado (malo 1, regular 0,55, bueno 0,15) + 0,25·material (recuperados 1, bahareque 0,85, madera 0,75, mixto 0,45, concreto 0,20) + 0,25·infraestructura + 0,20·historial.
  Infraestructura: promedio de informal y sin alcantarillado (en ladera, también sin muro). Historial: `min(1, eventos_previos/6 × 0,7 + 0,3 × construcción 2026 sin visita)`.
- **VS, vulnerabilidad social (0–1)** = 0,4·SISBÉN (A 1, B 0,75, sin encuesta 0,65, C 0,4, D 0,15) + 0,4·población vulnerable + 0,2·tenencia (sin título 1, familiar 0,6, arriendo 0,5, propia 0,2). SISBÉN y tenencia se ponderan por personas de cada hogar; población vulnerable = `min(1, 0,7·(menores 5 + mayores + discapacidad)/personas + 0,3·hay discapacidad)`.
- **E, exposición (0–1)** = `min(1, 0,35 + 0,65·ln(1+personas)/ln(20))`; sin población o reubicado, 0.

Niveles: **crítico ≥ 70**, alto ≥ 56, medio ≥ 42, bajo < 42. El puntaje se redondea a 2 decimales antes de clasificar.

Distribución: mín 0 · p25 49,5 · p50 57,6 · p75 65,2 · p90 71,3 · máx 82,7.

| Nivel | Inmuebles | Personas | <5 | Mayores | Discapacidad |
|---|---|---|---|---|---|
| Crítico | 115 | 672 | 136 | 75 | 18 |
| Alto | 391 | 2.022 | 390 | 196 | 42 |
| Medio | 319 | 1.588 | 289 | 132 | 22 |
| Bajo | 85 | 278 | 50 | 28 | 3 |

`tests/modelo.rs` fija estas cifras y el desglose por amenaza del informe de validación.

**Explicación por inmueble (`aportes`)**: para cada variable, cuántos puntos bajaría el puntaje si tuviera su valor de menor riesgo. Ordenados de mayor a menor.

**Prioridad**: puntaje descendente; en empate, más personas vulnerables, más personas y, al final, `id_inmueble`.

## Plan por zona y simulador (sección 4.4 del plan)

Cada intervención modifica atributos y se recalcula el modelo completo (`Pesos::intervenir`):

| Intervención | Efecto |
|---|---|
| Obra de mitigación | ΔA = 0,45 (canalización), 0,40 y `tiene_muro = true` (muro y drenaje) o 0,45 (franja cortafuego) |
| Mejoramiento | Estado Bueno y material Bloque/concreto |
| Reubicación | Exposición 0; se costea por hogar |
| Vigilar, comunicar, visita técnica | No cambian el puntaje |

Sobre los 115 críticos (`tests/simulador.rs`): solo obra deja 0, solo mejoramiento 21, obra y mejoramiento 0; con ΔA de 0,15 / 0,25 / 0,30 quedan 43 / 10 / 1. La meta trae `banda`: críticos que quedarían si las obras solo lograran ΔA = 0,15 (13).

Todos los valores están en `Pesos::default()` (`src/modelo.rs`) y se publican en `salidas/pesos.json`.
