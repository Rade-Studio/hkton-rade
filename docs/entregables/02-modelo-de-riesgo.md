# Entregable 2. Modelo de clasificación del riesgo

## 1. Enfoque

La Ley 1523 de 2012 define el riesgo de desastres como la combinación de la amenaza y la vulnerabilidad de los elementos expuestos. El modelo sigue la base que propone el reto, una fórmula ponderada explicable:

```
Riesgo = 100 × A × (0,55 · VF + 0,45 · VS) × E
```

| Símbolo | Componente | Rango |
|---|---|---|
| A | Amenaza en el sitio del inmueble | 0–1 |
| VF | Vulnerabilidad física de la vivienda | 0–1 |
| VS | Vulnerabilidad social del hogar | 0–1 |
| E | Exposición: personas en el inmueble | 0–1 |

La forma multiplicativa tiene dos consecuencias buscadas:

- Sin amenaza no hay riesgo, aunque la vivienda sea frágil.
- Un inmueble sin personas expuestas pesa menos que una vivienda habitada en la misma condición.

Las tres amenazas del reto (inundación, deslizamiento e incendio forestal) usan el mismo modelo. Solo cambia la variable de intensidad.

## 2. Variables y pesos

### Amenaza (A)

`A = 0,50 · nivel del sitio + 0,35 · intensidad + 0,15 · historial de la zona`

| Término | Definición |
|---|---|
| Nivel del sitio | Nivel declarado: alta 1, media 0,6, baja 0,3 |
| Intensidad (inundación) | Distancia al cauce: ≤ 25 m → 1; ≥ 300 m → 0,2; lineal entre ambos |
| Intensidad (deslizamiento) | Pendiente: ≥ 40 % → 1; ≤ 5 % → 0,2. Se multiplica por 0,7 si hay muro de contención |
| Intensidad (incendio) | Distancia a la vegetación: ≤ 20 m → 1; ≥ 250 m → 0,2 |
| Historial | Viviendas afectadas + 3 × destruidas en los eventos de la zona, normalizado por la zona más afectada |

El nivel declarado proviene de la cartografía oficial y por eso tiene el mayor peso. La intensidad diferencia inmuebles dentro de un mismo polígono. El historial pesa poco de forma deliberada: en el sample, el daño registrado por zona no sigue a la amenaza declarada (correlación de Pearson −0,52 sobre las 14 zonas), así que no se usa como validación (ver sección 5).

### Vulnerabilidad física (VF)

| Variable | Peso | Escala |
|---|---|---|
| Material predominante | 0,35 | De concreto (0,2) a materiales recuperados (1) |
| Estado estructural | 0,35 | Bueno 0,1 · regular 0,5 · malo 1 |
| Ocupación informal | 0,15 | Sí 1 · no 0 |
| Eventos previos en el inmueble | 0,10 | Proporcional, con tope en 4 eventos |
| Sin alcantarillado | 0,05 | Solo para inundación |

El resultado se normaliza por la suma de los pesos que aplican a cada tipo de amenaza.

### Vulnerabilidad social (VS)

| Variable | Peso |
|---|---|
| Hay menores de 5 años | 0,25 |
| Hay adultos mayores | 0,20 |
| Hay personas con discapacidad | 0,20 |
| Proporción de hogares en SISBÉN A o B | 0,20 |
| Tenencia sin título o en arriendo | 0,15 |

### Exposición (E)

`E = 0,5 + 0,5 · min(personas / 8, 1)`. Un inmueble sin población (comercial) recibe 0,3, que representa la exposición de bienes. Un inmueble reubicado recibe 0.

### Balance entre lo físico y lo social

Los pesos 0,55 y 0,45 son una decisión del equipo, no una derivación externa. Dan algo más de peso a la condición física, que es lo que una obra o un mejoramiento pueden cambiar. La sección 4 muestra que la clasificación de los inmuebles críticos se sostiene con el peso físico en cualquier valor entre 0,45 y 0,65.

Todos los pesos y umbrales están en `Pesos::default()` ([`crates/riesgo/src/modelo.rs`](../../crates/riesgo/src/modelo.rs)) y se publican en [`salidas/pesos.json`](../../salidas/pesos.json).

## 3. Niveles y resultados

| Nivel | Rango del puntaje | Inmuebles | Personas | Menores de 5 | Adultos mayores | Discapacidad |
|---|---|---|---|---|---|---|
| Crítico | ≥ 45 | 88 | 711 | 138 | 85 | 17 |
| Alto | 30 a < 45 | 245 | 1.435 | 299 | 138 | 25 |
| Medio | 18 a < 30 | 311 | 1.517 | 280 | 143 | 28 |
| Bajo | < 18 | 266 | 897 | 148 | 65 | 15 |

- **Umbral crítico:** 45 coincide con el percentil 90 de la distribución (44,1). El nivel crítico corresponde al 10 % de inmuebles con mayor riesgo.
- **Distribución del puntaje:** mínimo 1,2; mediana 23,9; percentil 75 en 34,5; máximo 83,7.
- **Prioridad:** puntaje descendente. En empate, primero el inmueble con más personas vulnerables.
- **Archivo de resultados:** [`salidas/resultados.csv`](../../salidas/resultados.csv), con las columnas `id_inmueble, puntaje, nivel, prioridad`, más zona, tipo de amenaza y personas. Tiene 910 filas.

### Explicación por inmueble

Para cada variable se calcula cuántos puntos bajaría el puntaje si esa variable tuviera su valor de menor riesgo. Los aportes se muestran de mayor a menor en la ficha del inmueble.

Ejemplo: la vivienda INM-00291 (zona ZI-05, 8 personas) tiene 83,7 puntos y nivel crítico. Las personas expuestas aportan 36,6 puntos; la amenaza alta, 30,4; la distancia de 61 m al cauce, 21,1; y el mal estado de la vivienda, 16,7.

## 4. Robustez

Se hicieron 200 corridas con semilla fija ([`crates/riesgo/src/robustez.rs`](../../crates/riesgo/src/robustez.rs)). En cada corrida:

- El peso físico varía entre 0,45 y 0,65.
- Los pesos internos de la amenaza cambian ±20 %.
- Los umbrales cambian ±10 %.
- Cada dato imputado en la limpieza toma su valor más y menos favorable.

| Nivel base | Inmuebles | Firmes (mismo nivel en al menos el 90 % de las corridas) |
|---|---|---|
| Crítico | 88 | 68 |
| Alto | 245 | 133 |
| Medio | 311 | 193 |
| Bajo | 266 | 224 |

Ninguno de los 88 inmuebles críticos baja de alto en ninguna corrida. Este análisis mide la sensibilidad del nivel a los supuestos del modelo; no es una validación externa.

## 5. Calidad de los datos de entrada

La limpieza conserva los registros y los marca; solo descarta duplicados exactos. Las reglas, sus conteos y los identificadores afectados se publican en [`salidas/calidad.json`](../../salidas/calidad.json).

| Error esperado por el reto | Encontrados | Tratamiento |
|---|---|---|
| Inmuebles duplicados | 5 | Se conserva la primera aparición |
| Latitud y longitud invertidas | 3 | Se intercambian cuando el punto cae dentro del territorio al invertirlo |
| Barrios con otra grafía | 6 | Se usa la grafía más frecuente del barrio |
| Material o estado estructural vacío | 37 (15 + 22) | Se imputa la moda del grupo comparable y se marca para visita técnica |
| Construcciones de 2026 en zona de amenaza | 41 (30 sin visita) | Se conservan y pasan a la medida «vigilar y controlar ocupación» |

Hallazgos adicionales:

- 7 inmuebles con un nivel de amenaza declarado distinto del polígono donde caen.
- 19 inmuebles dentro del polígono de otra amenaza.
- 23 inmuebles sin población.
- 1 evento histórico con fecha posterior al corte de los datos, que se conserva y se marca.
- Inconsistencias de fechas entre visitas, eventos y año de construcción.

Tras la limpieza quedan 910 inmuebles, 1.220 hogares y 4.560 personas.

**Historial frente a amenaza.** Al comparar por zona la amenaza (sin el término de historial) con el daño registrado por inmueble, la correlación es −0,52. Las dos zonas de incendio tienen la amenaza calculada más baja y el mayor daño por inmueble. Con 14 zonas ninguna cifra prueba una relación. Por eso el historial pesa solo 0,15 dentro de la amenaza, y estas zonas se recomiendan para revisión.

Detalle técnico completo: [`crates/riesgo/README.md`](../../crates/riesgo/README.md).
