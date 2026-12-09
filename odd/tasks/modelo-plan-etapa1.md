# modelo-plan-etapa1: motor alineado con el plan de implementación de la Etapa 1 y su informe de validación

Rama `Ntest`. Entrega: `ask-on-risk`. Pruebas: `cargo test` (motor, clima y app) y `npm run types:check`.
Referencias (fuera del repo, en Descargas): `plan_implementacion_etapa1_territorio_previene.md` (el «plan») e `informe.md` (el «informe»).

## Specs

- **S1** Modelo del plan (sección 4.1–4.2), brechas B1 y B6:
  - «A_sample = 0.50·Nivel + 0.30·Físico + 0.20·Recurrencia», «Vf = 0.30·Estado + 0.25·Material + 0.25·Infra + 0.20·Historial», «Vs = 0.40·SISBÉN + 0.40·PobVulnerable + 0.20·Tenencia (ponderado por personas)», «E = min(1, 0.35 + 0.65·ln(1+personas)/ln(20)) (0 si no hay personas)», «V = 0.50·Vf + 0.50·Vs», «Riesgo_base = 100 · A_sample^0.45 · V^0.40 · E^0.15 (0 si E = 0)».
  - Niveles: Crítico «[70, 100]», Alto «[56, 70)», Medio «[42, 56)», Bajo «[0, 42)»; el puntaje se redondea a 2 decimales antes de clasificar.
  - Resultado esperado del informe: «115 / 391 / 319 / 85», por amenaza (inundación / deslizamiento / incendio) 80/32/3, 236/130/25, 138/138/43, 26/40/19; «En nivel crítico hay 672 personas: 136 menores de 5 años, 75 adultos mayores y 18 personas con discapacidad, en 171 hogares»; `INM-00612` «55,9995 → 56,00, Alto».
  - Imputación: moda por `(id_zona, tipo_ocupacion)`, respaldo `id_zona`, desempate conservador (gana la categoría más vulnerable): `INM-00117` → Materiales recuperados; `INM-00318` e `INM-00830` → Regular.
  - Ranking: puntaje, población vulnerable, `num_personas` y al final `id_inmueble`.
- **S2** Simulador y plan por zona (sección 4.4), brechas B5 y B7:
  - Cada intervención modifica atributos y se recalcula el modelo completo: obra `ΔA` (inundación 0,45; muro 0,40 y `tiene_muro_contencion = true`; cortafuego 0,45); mejoramiento: «estado_estructural = Bueno y material_predominante = Bloque/concreto»; reubicación: `E = 0`; visita, vigilar y comunicar: no cambian el puntaje.
  - Reubicación costeada por hogar (`unidad_reubicacion`, por defecto `hogar`).
  - Verificación del informe sobre los 115 críticos: «Solo obra de mitigación … 0 / 115», «Solo mejoramiento estructural 21 / 115», «Obra + mejoramiento 0 / 115», «Solo una reducción de amenaza de 0,15 / 0,25 / 0,30 → 43 / 10 / 1».
  - Se conservan las reglas de asignación de medida aprobadas por el líder (reubicar, obra donde domina la amenaza, mejoramiento donde domina la fragilidad, vigilar, comunicar) y el orden del plan por críticos atendidos.
- **S3** El lienzo es el contrato de la app: `scripts/design/generar_artboards.py` simula el mismo plan; se regenera el lienzo y el motor y la app lo igualan (`crates/riesgo/tests/plan.rs`, `app/tests/panel.rs`).
- **S4** Exportables y pruebas de la sección 5 (brecha B3): `resultados_riesgo.csv` con «id_inmueble,puntaje,nivel,posicion», `explicabilidad_inmuebles.json`, `reporte_calidad.json`, `resumen_publico_zonas.json` con supresión primaria y complementaria de conteos de personas (3.1.1), y prueba de determinismo por hash.
- **S5** Clima (sección 3.2, brecha B4): `F_clima` solo en escenarios del simulador, contraste con IDEAM y escenario CMIP6.
- **S6** Volver a lanzar la app y contrastar el resultado con el plan y el informe.

## Tasks

| ID | Specs | Tarea | Ruta | Estado |
|---|---|---|---|---|
| T0 | — | B8 y B9 (evento posterior al corte, multiamenaza) con el lienzo regenerado | inline | en curso |
| T1 | S1 | Modelo del plan en `crates/riesgo/src/modelo.rs` y `limpieza.rs`, prueba de regresión 115/391/319/85 | inline | pendiente |
| T2 | S2, S3 | Simulador y plan por zona en `plan.rs` y en `generar_artboards.py`; regenerar lienzo y `esperado_lienzo.json` | inline | pendiente |
| T3 | S4 | Exportables oficiales, resumen público con supresión y prueba de determinismo | inline | pendiente |
| T4 | S5 | Clima: `F_clima` por estación en escenarios, IDEAM y CMIP6 | inline | pendiente |
| T5 | S6 | Relanzar la app y contrastar con el plan y el informe; actualizar la sección 7 del plan | inline | pendiente |

Ruta: todo inline; no hay unidades paralelas con superficies disjuntas que justifiquen un escritor delegado.

## Log

- **L1** (2026-12-09) «Haz todas las correciones que falten y vuelve a lanzar, contrasta con el plan y informe para asegurar su correcta implementacion»
- **L2** Una réplica independiente en Python del modelo del plan (`/tmp/.../scratchpad/replica_plan.py`) reproduce exactamente 115/391/319/85, el desglose por amenaza, los 3 empates de imputación e `INM-00612` = 56,00 Alto.
- **L3** `app/tests/panel.rs` compara `/api/panel` con el lienzo: B8 y B9 dan 59 diferencias (las marcas nuevas) hasta regenerar el lienzo. El generador lee `salidas/` del motor y simula el plan por su cuenta.
