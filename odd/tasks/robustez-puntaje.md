# robustez-puntaje: cuánto aguanta el nivel de cada inmueble si cambian pesos, umbrales y datos imputados

Rama `feat/robustez-puntaje`, desde `main`. Solo el motor (`crates/riesgo`) y su documentación. Sale de «Observaciones y mejoras Territorio Previene.md» (documento del equipo, fuera del repo), sección 4.1.
Pruebas: `cargo test` y `cargo clippy --all-targets` del motor y de la app.

## Specs

- **S1** Pedido del líder (2026-12-09): «revisa este documento con lo que dice y dime que podemos hacer o implementar o si ya no es necesario esta en descargas Observaciones y mejoras Territorio Previene.md». De lo propuesto eligió, entre otros: «Robustez del puntaje, solo en el motor», que se le presentó así: «Unas 200 corridas con semilla fija que mueven pesos, umbrales y datos imputados. Sale en un archivo aparte con sus pruebas. No toca pantallas ni la prioridad.» También eligió «Nota del historial contra amenaza»: «Un párrafo en la documentación con las cifras ya verificadas y el matiz por tipo de amenaza, presentado como hallazgo y no como validación.»
- **S2** Método, como lo pide el documento de observaciones («Robustez del ranking»):
  - «Unas 200 corridas con semilla fija.»
  - «Perturbar `w_fisica` entre 0,45 y 0,65 (con `w_social` = 1 − `w_fisica`), los pesos internos de amenaza ±20 % renormalizados, los umbrales ±10 % y los datos imputados en su mejor y peor valor.»
  - «Por inmueble: `estabilidad` (fracción de corridas con el mismo nivel) y `rango_nivel`.»
  - «Un crítico es «firme» si mantiene el nivel en al menos el 90 % de las corridas.»
- **S3** Pruebas que pide el documento: «perturbación cero da estabilidad 1; misma semilla da el mismo resultado; los puntajes siguen entre 0 y 100.»
- **S4** Alcance acordado con el líder:
  - El resultado sale en un archivo aparte, `salidas/robustez.json`.
  - No cambian `inmuebles.json`, `indicadores.json`, `pesos.json`, `resultados.csv` ni las demás salidas. «La prioridad no cambia.»
  - No se toca `app/` ni ninguna pantalla.
  - No entra la «confianza por inmueble» del documento: no fue lo elegido.
- **S5** Decisiones técnicas de esta tarea:
  - 200 corridas. La semilla y los rangos usados quedan escritos en el archivo de salida.
  - Sin dependencias nuevas: el generador de números es propio y determinista.
  - En cada corrida, cada valor se sortea de forma uniforme e independiente: `w_fisica` en [0,45; 0,65]; cada peso interno de la amenaza por un factor en [0,8; 1,2] y luego los tres se renormalizan para que sumen lo mismo que antes; cada umbral por un factor en [0,9; 1,1].
  - Datos imputados: en cada corrida, cada material o estado que la limpieza rellenó toma su mejor o su peor categoría según la escala del modelo, con igual probabilidad. Los vacíos que no se pudieron rellenar no se tocan.
  - El nivel base de cada inmueble es el de `resultados.csv`.
- **S6** Contenido de `salidas/robustez.json`: semilla, número de corridas, rangos usados; resumen por nivel base (total y cuántos son firmes) y, para los críticos, cuántos nunca bajan de alto; y por inmueble: id, nivel base, `estabilidad` y `rango_nivel` (el nivel más bajo y el más alto que alcanzó). Sin datos de hogares. Es una salida para funcionarios, no pública.
- **S7** `crates/riesgo/README.md`: una sección corta con el método, el resultado sobre el sample y su límite (mide sensibilidad a pesos, umbrales y datos imputados; no es una validación externa). La tabla de salidas incluye el archivo nuevo.
- **S8** Nota del historial contra amenaza en `crates/riesgo/README.md`, como hallazgo y no como validación. Recomendación del documento de observaciones: «no presentarlo como validación del modelo.» Cifras verificadas con las salidas del motor (2026-12-09). Amenaza sin historial: promedio por zona de (amenaza − 0,15 · historial) / 0,85. Daño: (viviendas afectadas + 3 × destruidas) / inmuebles de la zona.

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

  Lectura: las dos zonas de incendio tienen la amenaza calculada más baja y el daño por inmueble más alto. Con tan pocas zonas ninguna cifra prueba una relación. Por eso el historial pesa solo 0,15 de la amenaza.

## Tasks

| ID | Specs | Ruta | Commit |
|---|---|---|---|
| T1 | S2–S6 | Módulo de robustez en el motor, `salidas/robustez.json` desde la CLI y pruebas | 50cb678 |
| T2 | S7, S8 | Sección de robustez y nota del historial en `crates/riesgo/README.md` | 594224b |

## Log

- **L1** (2026-12-09) «revisa este documento con lo que dice y dime que podemos hacer o implementar o si ya no es necesario esta en descargas Observaciones y mejoras Territorio Previene.md»
- **L2** Referencia ya medida, sin código nuevo: de los 88 críticos de `main`, 64 siguen críticos con la receta de la rama `Ntest` y 24 quedan altos; ninguno baja de alto. Es sensibilidad a la estructura del modelo y no entra en estas corridas.

- 2026-12-10 (T1, T2, sin commit): módulo `src/robustez.rs` (`analizar`, `perturbar`, `puntajes`, `Imputados`, `Generador` SplitMix64, `Rangos`), escrito por `salidas::escribir_robustez` solo desde el CLI; `calcular` y `escribir_todo` sin cambios. Semilla 20261209, 200 corridas. Sample: crítico 88 (68 firmes), alto 245 (133), medio 311 (193), bajo 266 (224); los 88 críticos nunca bajan de alto; estabilidad mínima de un crítico 0,42. `git status -- salidas` solo muestra `robustez.json`; dos corridas dan el archivo idéntico byte a byte. CLI: ~0,01 s antes, ~0,05 s después. Interpretaciones: «firme» se cuenta para todos los niveles base (S2 lo define para críticos); el nivel por corrida sale del puntaje redondeado a 1 decimal, como en `puntuar`; un campo es imputado si está en `material_vacio`/`estado_estructural_vacio` y quedó con valor; mejor/peor categoría = mínimo/máximo de `valor_material`/`valor_estado`. README: «Pendiente» decía plan, meta y costeo, ya hechos en `src/plan.rs`; se reemplazó.
- **Verificación** (2026-12-10): motor 35 de 35 y `clippy` sin advertencias; regenerar `salidas/` deja como único archivo nuevo `robustez.json`, y dos corridas seguidas dan el mismo archivo. App con 4 hilos de prueba: 111 de 112; cayó una prueba de `visitas.rs` por el bloqueo de SQLite al arrancar, y ese archivo pasó 9 de 9 en serie. `clippy` de la app sin advertencias.
- **Tamaño**: unas 450 líneas escritas a mano entre el módulo, las pruebas y el README; el resto del diff es `salidas/robustez.json`, que es generado (910 inmuebles). La cifra de críticos firmes se llevó al guion (`docs/demo.md`), al README y a `docs/integracion.md` en el mismo PR.
