# Decisión del plan

Planeación escoge una estrategia con un presupuesto, la aprueba y cada zona avanza hasta que Campo la verifica. Aprobar no cambia ningún puntaje ni nivel: solo hay «riesgo esperado» y un riesgo cuenta como resuelto cuando Campo lo verifica.

## Flujo

1. Planeación fija el monto (miles de pesos, de 1 a 2.000.000.000) y ve tres estrategias con ese mismo monto:
   - **Más críticos primero** (`criticos`): el orden del plan.
   - **Más vulnerables primero** (`vulnerables`): menores de 5, adultos mayores y discapacidad en críticos (`va`).
   - **Mejor costo-beneficio** (`costo_beneficio`): beneficio por millón (`ratio`).
2. El servidor reordena con `riesgo::reordenar` las zonas que no están en un plan vigente y llama a `riesgo::presupuesto` sin cambios: financia cada zona completa que quepa, en ese orden. Si el monto no cubre la primera zona, la estrategia no se puede aprobar.
3. Al aprobar se guardan la decisión, una intervención `aprobada` por zona financiada y su evento de creación. Se pueden aprobar varios planes: una zona con intervención aprobada, en ejecución o verificada ya está en un plan y no entra en el cálculo de los siguientes, así que cada plan nuevo financia las zonas que quedan. «Críticos antes» descuenta lo que ya bajarían los planes vigentes. Una zona cancelada vuelve a estar disponible. Cuando no queda ninguna zona, ninguna estrategia se puede aprobar (422).
4. Todo va atado a la versión de datos activa (`version`): al activar otra, sus intervenciones dejan de verse; vuelven al reactivarla.

## Rutas

| Ruta | Quién | Límite |
|---|---|---|
| `GET /api/estrategias?monto=` | Planeación | 60 por minuto |
| `POST /api/decisiones` `{ monto, criterio, nota? }` | Planeación | 6 por minuto |
| `GET /api/intervenciones` | Planeación (todo) y Campo (zona, medida y estado de las aprobadas o en ejecución) | — |
| `POST /api/intervenciones/{id}/avanzar` `{ a, nota? }` | Según la tabla de estados | 20 por minuto |

Público y sin sesión reciben 403 en todas. El contrato exacto está en `odd/tasks/decision-plan.md` (S10.11).

## Estados

| De | A | Quién | Nota |
|---|---|---|---|
| `aprobada` | `en_ejecucion` | Planeación | opcional |
| `aprobada` | `cancelada` | Planeación | opcional |
| `en_ejecucion` | `verificada` | Campo | obligatoria |

Primero se valida la transición (otra cualquiera: 422) y después el rol (403). Decisiones y eventos no se editan ni se borran.

Las tres cifras de `GET /api/intervenciones` (`resumen`) suman, por zona, los críticos que bajan con el plan (`ca − cd`): esperados (no canceladas), en intervención (`en_ejecucion`) y verificados.

## Qué ve el público

En `/api/panel`, solo `zonas[id].estado` (`aprobada`, `en_ejecucion` o `verificada`) cuando la última intervención de la zona no está cancelada. Nunca montos, notas, decisiones, viviendas ni hogares. Sin intervenciones, la respuesta es la misma de antes.

## Límites

La regla de una sola intervención por zona se apoya en un candado dentro del proceso del servidor: es correcta con la única instancia que se despliega hoy, pero con varias instancias haría falta una protección en la base de datos. Si la consulta de estados falla, `/api/panel` se sirve sin el estado de las zonas (como antes de esta función) y el error queda reportado.
