# Entregable 5. Pitch con demostración en vivo

## Elevator pitch

**Jiala: anticipar para proteger.** Riesgo por zona, plan con presupuesto y aviso a cada vecino.

Una oficina de planeación con poco presupuesto tiene que decidir qué zona proteger primero y explicarlo. Jiala clasifica cada inmueble con un puntaje de riesgo explicable, compara tres estrategias con el mismo monto, deja que una persona apruebe el plan y lo comunica a la comunidad con boletines y avisos por SMS. La IA, servida con QVAC, critica la decisión antes de aprobarla y redacta los textos; toda cifra sale del motor y nada se publica sin revisión.

## Estructura del pitch (5 minutos)

| Tiempo | Qué se dice | Qué se muestra |
|---|---|---|
| 0:00 – 0:40 | El problema: las alcaldías actúan después de la lluvia y no pueden defender por qué una zona va antes que otra. | Mapa de riesgo: 910 inmuebles, 88 en nivel crítico. |
| 0:40 – 1:30 | Por qué una vivienda es crítica: amenaza del sitio, estado de la vivienda y quiénes viven ahí. | Hoja Prioridad y la explicación del inmueble INM-00291. |
| 1:30 – 2:40 | Decidir con presupuesto: con 45.000 M, «Más críticos primero» lleva los críticos de 88 a 58; «Mejor costo-beneficio», de 88 a 50. | Hoja Plan, parte «Planear», y la segunda opinión de la IA con su evidencia. |
| 2:40 – 3:30 | Aprobar y seguir la ejecución: varios planes, cada uno con las zonas que faltan; solo Campo verifica. | «Planes aprobados», con el acordeón de planes. |
| 3:30 – 4:20 | Explicarlo a la comunidad: boletín por zona revisado por Planeación y aviso por SMS en vivo. | Boletín publicado en el sitio público y SMS en el celular. |
| 4:20 – 5:00 | Cierre: datos propios, IA en infraestructura propia, privacidad por diseño y lo que sigue. | Sitio público en el celular. |

## Material de apoyo

- Guion detallado de la demo y preguntas difíciles: [docs/demo.md](../demo.md).
- Aviso por SMS desde la terminal durante la demo: `previene-avisar ZI-05` (llega a los celulares de prueba del equipo).
- Reinicio de la demostración antes de presentar: `POST /api/demo/reinicio` ([docs/integracion.md](../integracion.md)).
