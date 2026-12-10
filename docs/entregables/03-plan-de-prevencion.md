# Entregable 3. Plan de prevención por zona y meta de reducción

## 1. Reglas de asignación de medidas

Cada inmueble recibe una medida según su nivel de riesgo y la causa que domina su puntaje ([`crates/riesgo/src/plan.rs`](../../crates/riesgo/src/plan.rs)):

| Medida | Cuándo se asigna | Efecto en el modelo |
|---|---|---|
| **Reubicar** | Inmueble crítico, en amenaza alta, con intensidad ≥ 0,85, vivienda frágil y con personas: sitio no mitigable | La exposición pasa a 0 |
| **Mitigar con obra** de la zona | Inmueble crítico o alto en el que domina la amenaza | Se recalcula la amenaza con la obra |
| **Mejoramiento** de vivienda | Inmueble crítico o alto en el que domina la fragilidad de la vivienda | Se retiran los aportes de material y estado |
| **Vigilar y controlar ocupación** | Construcción de 2026, o informal sin visita técnica, en amenaza alta | Visita técnica y control urbano |
| **Comunicar** | Resto de inmuebles | Información de preparación para el hogar |

La obra de mitigación depende del tipo de amenaza de la zona:

- **Inundación:** canalización de cauce.
- **Deslizamiento:** muro de contención y drenaje.
- **Incendio forestal:** franja cortafuego.

## 2. Orden de intervención

Las zonas se ordenan con los siguientes criterios, en este orden:

1. Inmuebles críticos atendidos por el plan.
2. Personas vulnerables (menores de 5 años, adultos mayores y personas con discapacidad) en riesgo crítico atendidas.
3. Total de personas atendidas.
4. Menor costo.

Así se prioriza la reducción del riesgo donde más importa y la protección de la población vulnerable, y el costo solo desempata.

## 3. Plan por zona

Costos en millones de pesos, calculados con los costos de referencia del sample (`costos_referencia.csv`), que son ficticios.

| Orden | Zona | Obra de mitigación | Reubicar | Obra | Mejoramiento | Vigilar | Críticos (antes → después) | Personas en crítico | Vulnerables en crítico | Costo |
|---|---|---|---|---|---|---|---|---|---|---|
| 1 | ZI-05 Villa Paraíso - El Porvenir | Canalización, 2.132 m | 6 | 35 | 4 | 1 | 13 → 0 | 106 → 0 | 38 → 0 | 39.299,5 |
| 2 | ZI-01 San Isidro - La Esperanza | Canalización, 2.113 m | 10 | 30 | 3 | 1 | 13 → 0 | 117 → 0 | 37 → 0 | 39.467,5 |
| 3 | ZD-01 Ladera Alto Bonito | Muro y drenaje, 476 m | 7 | 16 | 3 | 3 | 12 → 1 | 104 → 9 | 37 → 5 | 2.864,5 |
| 4 | ZI-07 Ribereña Las Garzas | Canalización, 1.559 m | 6 | 20 | 3 | 1 | 9 → 0 | 80 → 0 | 29 → 0 | 28.949,8 |
| 5 | ZI-04 Los Almendros - Brisas del Sur | Canalización, 2.136 m | 5 | 26 | 4 | 1 | 9 → 0 | 79 → 0 | 25 → 0 | 39.238,0 |
| 6 | ZD-03 Ladera Los Pinos - La Colina | Muro y drenaje, 564 m | 2 | 14 | 8 | 3 | 6 → 0 | 35 → 0 | 16 → 0 | 2.666,9 |
| 7 | ZI-02 El Carmen - El Centro | Canalización, 2.195 m | 4 | 9 | 5 | 1 | 5 → 0 | 30 → 0 | 12 → 0 | 40.190,0 |
| 8 | ZI-03 Santa Inés - San Rafael | Canalización, 1.860 m | 2 | 16 | 4 | 1 | 5 → 0 | 39 → 0 | 11 → 0 | 33.869,3 |
| 9 | ZD-04 Ladera Nueva Vida - El Mirador | Muro y drenaje, 501 m | 2 | 12 | 9 | 3 | 4 → 0 | 31 → 0 | 9 → 0 | 2.453,4 |
| 10 | ZD-02 Ladera Loma Verde | Muro y drenaje, 527 m | 2 | 7 | 7 | 5 | 4 → 0 | 23 → 0 | 6 → 0 | 2.494,9 |
| 11 | ZF-01 Cobertura vegetal Villa Linda | Franja cortafuego, 51,6 ha | 1 | 8 | 1 | 0 | 3 → 1 | 23 → 10 | 8 → 2 | 395,4 |
| 12 | ZI-06 Puerto Nuevo | Canalización, 2.026 m | 1 | 22 | 0 | 0 | 3 → 0 | 29 → 0 | 7 → 0 | 36.599,5 |
| 13 | ZF-02 Cobertura vegetal Humedal Norte | Franja cortafuego, 67,5 ha | 0 | 6 | 3 | 0 | 1 → 0 | 5 → 0 | 3 → 0 | 387,6 |
| 14 | ZD-05 Ladera Las Palmas | Muro y drenaje, 439 m | 1 | 6 | 3 | 1 | 1 → 0 | 10 → 0 | 2 → 0 | 1.908,2 |

Cada zona incluye en el plan la regla que justifica su medida. Por ejemplo, para ZI-05:

> 6 reubicaciones: viviendas críticas en amenaza alta, sitio no mitigable y vivienda frágil; canalización de cauce (2.132 m): la amenaza domina en 35 inmuebles críticos o altos; 4 mejoramientos: domina la fragilidad de la vivienda; 1 visita de control de ocupación (construcciones 2026 o informales sin visita).

El resto de los inmuebles de cada zona recibe la medida «comunicar». Las reglas de todas las zonas están en [`salidas/plan.json`](../../salidas/plan.json) y en la hoja Plan de la aplicación.

## 4. Meta de reducción

La meta se calcula recalculando el puntaje de cada inmueble con su medida aplicada. No es una estimación aparte.

| Indicador | Situación actual | Con el plan ejecutado | Reducción |
|---|---|---|---|
| Inmuebles en riesgo crítico | 88 | 2 | 86 (98 %) |
| Personas en riesgo crítico | 711 | 19 | 692 (97 %) |
| Menores de 5 años en riesgo crítico | 138 | 3 | 135 |
| Adultos mayores en riesgo crítico | 85 | 3 | 82 |
| Personas con discapacidad en riesgo crítico | 17 | 1 | 16 |
| Inmuebles en riesgo alto | 245 | 46 | 199 |
| Personas en riesgo alto | 1.435 | 383 | 1.052 |

- **Medidas asignadas:** 49 reubicaciones, 227 inmuebles cubiertos por obras de mitigación, 57 mejoramientos, 21 controles de ocupación y 556 inmuebles con comunicación del riesgo.
- **Costo total estimado:** 270.784,5 millones de pesos.
- **Críticos que quedan:** 2 inmuebles, uno en ZD-01 y otro en ZF-01.

## 5. Uso por la entidad

El plan es un punto de partida para la planeación, no una decisión automática:

- **Elegir la estrategia:** Planeación fija un presupuesto y compara tres estrategias con el mismo monto: más críticos primero, más vulnerables primero y mejor costo-beneficio. Cada una financia zonas completas en su orden.
- **Aprobar:** una persona aprueba la estrategia. Aprobar no cambia ningún puntaje.
- **Verificar:** cada intervención avanza por estados hasta que Campo la verifica. Solo entonces el riesgo cuenta como resuelto.

Detalle del flujo: [../decision-del-plan.md](../decision-del-plan.md).
