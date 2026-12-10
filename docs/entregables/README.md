# Entregables

Hackatón Territorios Inteligentes · Reto Prevención del Riesgo en el Territorio · Equipo Rade Studio

**Jiala** es una herramienta web para planear la prevención del riesgo por zona. Responde dos preguntas:

- ¿Qué zonas se atienden primero, con qué medida y por qué?
- ¿Cuántos inmuebles críticos bajarían de nivel si se ejecuta el plan?

Este índice reúne los cinco entregables del reto y los del reto 2 (QVAC by Tether). Todas las cifras salen de las salidas del motor de riesgo (`salidas/`), generadas sobre el sample de datos sintéticos del reto.

## Reto principal

| # | Entregable | Documento | Evidencia |
|---|---|---|---|
| 1 | Prototipo funcional | [01-prototipo.md](01-prototipo.md) | https://previene.radestudio.org · [`app/`](../../app) |
| 2 | Modelo de clasificación y resultados | [02-modelo-de-riesgo.md](02-modelo-de-riesgo.md) | [`salidas/resultados.csv`](../../salidas/resultados.csv) · [`salidas/pesos.json`](../../salidas/pesos.json) |
| 3 | Plan de prevención por zona y meta de reducción | [03-plan-de-prevencion.md](03-plan-de-prevencion.md) | [`salidas/plan.json`](../../salidas/plan.json) · [`salidas/indicadores.json`](../../salidas/indicadores.json) |
| 4 | Documento de integración | [../integracion.md](../integracion.md) | Catastro, SISBÉN, POT, emergencias, formatos y Ley 1581 |
| 5 | Pitch con demo en vivo | [05-pitch.md](05-pitch.md) | Guion detallado de la demo: [../demo.md](../demo.md) |

## Reto 2: «Sé tu propio Centro de Datos» (QVAC by Tether)

| Entregable | Documento |
|---|---|
| Problema, uso de la IA local y cumplimiento | [reto-2-qvac.md](reto-2-qvac.md) |
| Desglose arquitectónico: ruta de datos e inferencia | [../arquitectura-ia.md](../arquitectura-ia.md) |
| Pasos de configuración | [../despliegue.md](../despliegue.md) |
| Requisitos y decisiones de la IA para la comunidad | [../requerimientos/reto2-ia-comunidad.md](../requerimientos/reto2-ia-comunidad.md) |

## Documentos de apoyo

- Contexto normativo e institucional, con fuentes: [../investigacion-contexto.md](../investigacion-contexto.md)
- Detalle técnico del motor de riesgo: [../../crates/riesgo/README.md](../../crates/riesgo/README.md)
- Arquitectura y equipo: [../arquitectura-y-equipo.md](../arquitectura-y-equipo.md)
- Decisión del plan y presupuesto: [../decision-del-plan.md](../decision-del-plan.md)
- Clima y alertas por lluvia: [../integracion-clima.md](../integracion-clima.md) · Avisos por SMS: [../avisos-sms.md](../avisos-sms.md)
- Carga de datos con versiones: [../carga-de-datos.md](../carga-de-datos.md) · Visitas de campo: [../visitas-de-campo.md](../visitas-de-campo.md)
