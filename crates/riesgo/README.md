# Motor de riesgo (`crates/riesgo`) — v0

Rust puro, sin framework. La app lo llama en memoria; el CLI genera los entregables.

```bash
cargo run --release --manifest-path crates/riesgo/Cargo.toml -- --datos docs/sample_datos_reto_prevencion --salida salidas
cargo test --manifest-path crates/riesgo/Cargo.toml
```

## Salidas (`salidas/`)

| Archivo | Uso | Público |
|---|---|---|
| `resultados.csv` | Entregable 2: `id_inmueble, puntaje, nivel, prioridad` (+ zona, tipo, personas) | No |
| `inmuebles.json` | Detalle por inmueble (la app lo sirve a los funcionarios en `/api/panel`): puntaje, nivel, componentes, `aportes` (explicación), marcas de calidad | No (funcionario) |
| `calidad.json` | Pantalla de calidad de datos: cada regla, conteo, ids y acción | Sí |
| `indicadores.json` | Conteos por nivel y por zona; población vulnerable en crítico | Sí (agregado) |
| `zonas.geojson` | Capa pública: polígonos y cauces con agregados por zona | Sí |
| `pesos.json` | Pesos y umbrales usados | Sí |
| `robustez.json` | Robustez del nivel: semilla, corridas, rangos; total y firmes por nivel base; por inmueble `estabilidad` y `rango_nivel`. Solo lo genera el CLI | No (funcionario) |

## Limpieza

| Regla | Encontrados | Acción |
|---|---|---|
| Filas duplicadas | 5 | Se conserva la primera |
| Lat/lon invertidas (fuera del territorio y dentro al invertir) | 3 | Se intercambian |
| Barrios con otra grafía (MAYÚSCULAS) | 6 | Grafía más frecuente del barrio |
| `material_predominante` vacío | 15 | Moda de la zona y tipo de ocupación; marca `requiere_visita` |
| `estado_estructural` vacío | 22 | Moda del material y tipo de ocupación; marca `requiere_visita` |
| Relleno con empate en la moda (`imputacion_con_empate`) | 1 | Gana la categoría más vulnerable según la escala del modelo |
| Vacío sin grupo para rellenar (`vacio_sin_imputar`) | 0 | Queda vacío, sin `dato_imputado`; marca `requiere_visita` |
| Construcciones 2026 / sin visita | 41 / 30 | Marca para control de ocupación / visita |
| Nivel de amenaza distinto del polígono (no anunciado) | 7 | Se conserva el declarado y se marca para verificar |
| Dentro del polígono de otra amenaza (`multiamenaza`, no anunciado) | 19 | Se marca para revisar las dos amenazas |
| `id_zona` que no está en el GeoJSON (`zona_inexistente`) | 0 | Se conserva y se marca |
| Fuera del territorio después de corregir invertidas (`fuera_del_territorio`) | 0 | Se conserva y se marca para verificar la ubicación |
| Dentro del polígono de otra zona del mismo tipo (`en_poligono_de_otra_zona`) | 0 | Se conserva su zona y se marca |
| Zona sin polígono alto o medio, anillo corto o abierto, coordenadas fuera de rango (`geometria_invalida`) | 0 | Se listan las zonas; no se revisan autointersecciones |
| Fecha que no se lee como `AAAA-MM-DD` (`fecha_invalida`) | 0 | No se compara con el corte ni con el año de construcción |
| Evento posterior al corte 2026-12-09 (no anunciado) | 1 | Se conserva y se marca |
| Visita anterior al año de construcción (no anunciado) | 27 | Se marca para verificar |
| Último evento anterior al año de construcción (no anunciado) | 85 | Se marca para verificar |
| Jefe de hogar de 60 años o más con 0 adultos mayores (no anunciado) | 148 | Solo el total, sin ids ni marcas (privacidad) |
| Misma dirección en dos barrios (`direccion_repetida`, no anunciado) | 2 | Se marcan para verificar |
| Inmuebles sin población (comerciales) | 23 | Exposición de bienes (0,3) |
| Hogares huérfanos / descuadres inmueble–hogares | 0 / 0 | Verificado |

Tras limpiar: 910 inmuebles, 1.220 hogares, 4.560 personas (865 menores de 5, 431 adultos mayores, 85 con discapacidad).

## Modelo

`Riesgo = 100 × A × (0,55·VF + 0,45·VS) × E`

- **A, amenaza (0–1)** = 0,5·nivel del sitio (alta 1, media 0,6, baja 0,3) + 0,35·intensidad + 0,15·historial de la zona.
  Intensidad según el tipo: distancia al cauce (≤25 m → 1, ≥300 m → 0,2), pendiente (≥40 % → 1, ≤5 % → 0,2; ×0,7 con muro de contención) o distancia a la vegetación (≤20 m → 1, ≥250 m → 0,2).
  Historial: viviendas afectadas + 3 × destruidas en los eventos de la zona, normalizado por la zona más golpeada.
- **VF, vulnerabilidad física (0–1)**: material 0,35 (concreto 0,2 … materiales recuperados 1), estado 0,35 (bueno 0,1, regular 0,5, malo 1), informal 0,15, eventos previos 0,10 (tope 4), sin alcantarillado 0,05 (solo inundación). Se normaliza por los pesos que aplican.
- **VS, vulnerabilidad social (0–1)**: hay menores de 5 (0,25), adultos mayores (0,20), discapacidad (0,20), proporción de hogares SISBÉN A/B (0,20), tenencia sin título o arriendo (0,15).
- **E, exposición (0–1)** = 0,5 + 0,5·min(personas/8, 1); sin población 0,3; reubicado 0.

Niveles: **crítico ≥ 45**, alto ≥ 30, medio ≥ 18, bajo < 18. El nivel sale del puntaje publicado (1 decimal).

Distribución v0: mín 1,2 · p25 16,4 · p50 23,9 · p75 34,5 · p90 44,1 · máx 83,7.

| Nivel | Inmuebles | Personas | <5 | Mayores | Discapacidad |
|---|---|---|---|---|---|
| Crítico | 88 | 711 | 138 | 85 | 17 |
| Alto | 245 | 1.435 | 299 | 138 | 25 |
| Medio | 311 | 1.517 | 280 | 143 | 28 |
| Bajo | 266 | 897 | 148 | 65 | 15 |

**Explicación por inmueble (`aportes`)**: para cada variable, cuántos puntos bajaría el puntaje si tuviera su valor de menor riesgo (por ejemplo, «A 12 m del cauce: 18,4 puntos»). Ordenados de mayor a menor.

**Prioridad**: puntaje descendente; en empate, más personas vulnerables primero.

Todos los valores están en `Pesos::default()` (`src/modelo.rs`) y se publican en `salidas/pesos.json`.

## Robustez del puntaje (`robustez.json`)

Método (`src/robustez.rs`): 200 corridas con semilla fija (20261209) y generador propio. En cada corrida se sortea, uniforme e independiente, `w_fisica` en [0,45; 0,65] con `w_social` = 1 − `w_fisica`; cada peso interno de la amenaza por un factor en [0,8; 1,2], renormalizados a su suma original; cada umbral por un factor en [0,9; 1,1]; y cada material o estado imputado por la limpieza toma su mejor o su peor categoría. El nivel se calcula con el mismo `puntaje` y `nivel` del modelo. `estabilidad` es la fracción de corridas con el nivel base (el de `resultados.csv`); un inmueble es «firme» si la mantiene en al menos el 90 %. La app no lo calcula: solo el CLI.

Resultado sobre el sample:

| Nivel base | Inmuebles | Firmes |
|---|---|---|
| Crítico | 88 | 68 |
| Alto | 245 | 133 |
| Medio | 311 | 193 |
| Bajo | 266 | 224 |

Los 88 críticos nunca bajan de alto en ninguna corrida; la estabilidad más baja de un crítico es 0,42.

Límite: mide la sensibilidad del nivel a pesos, umbrales y datos imputados; no es una validación externa del modelo.

## Historial contra amenaza (hallazgo, no validación)

Se comparó, por zona, la amenaza sin historial (promedio de (amenaza − 0,15 · historial) / 0,85) con el daño registrado ((viviendas afectadas + 3 × destruidas) / inmuebles de la zona). Cifras verificadas con las salidas del motor (2026-12-09):

| Conjunto | Correlación de Pearson |
|---|---|
| Las 14 zonas | −0,52 |
| Las 14 zonas sin el evento EVT-0133 | −0,48 |
| Solo inundación (7 zonas) | −0,46 |
| Solo deslizamiento (5 zonas) | +0,27 |

| Zona | Amenaza sin historial | Daño por inmueble |
|---|---|---|
| ZF-02 | 0,59 | 2,8 (2,3 sin EVT-0133) |
| ZF-01 | 0,67 | 2,4 |
| ZI-06 | 0,79 | 2,1 |
| ZI-03 | 0,80 | 0,5 |

Lectura: las dos zonas de incendio tienen la amenaza calculada más baja y el daño por inmueble más alto. Con tan pocas zonas ninguna cifra prueba una relación. Por eso el historial pesa solo 0,15 de la amenaza. No debe presentarse como validación del modelo.

## Pendiente

Nada del plan inicial: el plan por zona, la meta de reducción y el costeo con `costos_referencia.csv` ya están en `src/plan.rs` (`planear`, `presupuesto`).
