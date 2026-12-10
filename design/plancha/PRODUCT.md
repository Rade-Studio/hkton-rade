# Product

<!-- impeccable:product-schema 1 -->

## Platform

web

## Users

- **Principal: el equipo de planeación** de la oficina de gestión del riesgo de una alcaldía. Trabaja en escritorio y decide qué zonas se atienden primero, con qué medida, en qué orden y con qué presupuesto.
- **Secundarios:**
  - **Funcionarios de campo**, que hacen las visitas técnicas a las viviendas.
  - **La ciudadanía**, que consulta el riesgo de su barrio o de su vivienda y qué hacer.
- Cada usuario entra con su cuenta, y la cuenta define la vista que ve (planeación, campo o ciudadanía).

## Product Purpose

Jiala responde en minutos dos preguntas:

- «¿Qué zonas atiendo primero, con qué medida y por qué?»
- «¿Cuántos inmuebles críticos bajarían de nivel si se ejecuta el plan?»

Para eso cruza tres cosas en un puntaje de 0 a 100 explicable, con un nivel (crítico, alto, medio o bajo):

- la amenaza del sitio (inundación, deslizamiento o incendio forestal);
- la vulnerabilidad física del inmueble;
- la vulnerabilidad social del hogar.

Con ese puntaje arma un plan por zona y fija una meta de reducción. El éxito es que planeación decida y justifique el plan sin cruzar hojas de cálculo a mano.

## Positioning

El flujo municipal actual es reactivo: la inspección llega después del evento, las fichas no están geocodificadas y no hay un cruce periódico de los datos. Jiala hace ese cruce antes del evento y lo repite cada vez que se cargan datos nuevos. Además:

- **Un solo modelo para las tres amenazas.** Solo cambia la variable de intensidad.
- **El puntaje se explica.** Cada inmueble muestra qué variables lo subieron.
- **El plan se simula con el mismo modelo.** Cada medida cambia atributos del inmueble y se vuelve a calcular el puntaje: la obra reduce la amenaza, el mejoramiento cambia el estado y el material, la reubicación deja la exposición en cero.

## Operating Context

- **Reto:** Hackatón Territorios Inteligentes, reto «Prevención del Riesgo en el Territorio». La entrega es el 2026-12-10.
- **Marco legal:**
  - Ley 1523 de 2012: conocimiento del riesgo, reducción y manejo de desastres.
  - Ley 1581 de 2012: protección de datos personales.
- **Planeación:**
  - Revisa el mapa, la lista priorizada, la explicación por inmueble, el plan por zona con su costo y el presupuesto.
  - Ve la condición del clima de hoy y los escenarios de lluvia.
  - Avisa a los hogares cuando la lluvia supera el umbral de su zona.
- **Campo:** visita los inmuebles pendientes y entrega a cada familia una clave de visita.
- **Ciudadanía:**
  - Consulta su barrio por zona, solo con datos agregados.
  - Ve su vivienda con dirección más la clave de la visita.
  - Consulta qué hacer según la amenaza.
  - Se inscribe para recibir alertas.
- **Demo:** guion de 5 minutos en `docs/demo.md`.

## Capabilities and Constraints

- **Pipeline del motor** (`crates/riesgo`):
  - Limpieza de datos: duplicados, coordenadas invertidas, barrios inconsistentes, vacíos, construcciones de 2026.
  - Puntaje y explicación por inmueble, plan por zona y meta de reducción.
  - Salidas oficiales en `salidas/`.
- **App:** Laravel Rust (Axum), Inertia, React, TypeScript y SQLite. Llama al motor en memoria, en un solo binario. El modelo no se reimplementa dentro de la app.
- **Las 4 medidas del plan:**
  - mitigar con obra o con mejoramiento de la vivienda;
  - reubicar;
  - vigilar y controlar la ocupación;
  - comunicar.
- **Bonus del reto:**
  - avisos por correo y SMS, solo a hogares que aceptan notificaciones;
  - alerta cuando la lluvia supera el umbral de la zona;
  - costeo de mitigar frente a reubicar;
  - ficha imprimible para la familia.
- **Privacidad (Ley 1581):**
  - La vista pública muestra solo agregados por zona o barrio, nunca hogares ni inmuebles individuales.
  - Los conteos de personas entre 1 y 4 se publican como «<5», con supresión complementaria.
  - Nunca se exponen teléfono, canal, sexo ni edad del jefe de hogar.
- **Destinatarios reales de los avisos:** solo correos y teléfonos del propio equipo.
- **Idioma:** español en la interfaz.
- **Sin decidir:**
  - El nombre del producto es provisional.
  - Cómo se genera y se valida la clave de la visita en el servidor (tarea T8).

## Brand Commitments

La marca es **Jiala**: una diana verde (`#03a79a`) junto al nombre en verde profundo (`#033b37`), con un marcador de mapa sobre la «i». El verde profundo es la tinta de la interfaz; el verde claro queda en el logo. Los colores de riesgo, amenaza, clima y medida no cambian con la marca.

## Evidence on Hand

- **Datos sintéticos del organizador** (`docs/sample_datos_reto_prevencion/`):
  - 910 inmuebles, 1.220 hogares y 4.560 personas;
  - 14 zonas de amenaza;
  - eventos históricos;
  - lluvia horaria de septiembre de 2026;
  - costos de referencia.
- **Cifras del motor:**
  - por nivel: 115 críticos, 391 altos, 319 medios y 85 bajos;
  - 672 personas en nivel crítico;
  - con el plan, los críticos bajan de 115 a 0 (13 si la obra rinde menos de lo previsto).
- **Contexto normativo e institucional:** `docs/investigacion-contexto.md`.
- **No hay** clientes, testimonios, pilotos ni datos oficiales reales. No se deben inventar.

## Product Principles

1. **Decidir y justificar.** Cada pantalla de planeación lleva a una decisión (zona, medida, orden, presupuesto) y muestra la regla o las variables que la sostienen.
2. **Explicable antes que preciso.** Cada número se puede rastrear hasta sus datos y su regla. Lo imputado o inconsistente se marca, no se esconde.
3. **La privacidad es parte del producto.** Lo público solo muestra agregados, cada rol ve lo que necesita y los avisos llegan solo con consentimiento.
4. **El mínimo texto necesario.** Se escribe más solo cuando una cifra o una regla necesita precisión.
5. **Un mismo modelo para todo.** El puntaje, el plan, el simulador y las salidas salen del motor, nunca de reglas paralelas.

## Accessibility & Inclusion

WCAG 2.2 AA en todas las vistas:

- contraste suficiente;
- uso completo con teclado y lector de pantalla;
- respeto de movimiento y transparencia reducidos.

Los niveles de riesgo nunca se distinguen solo por el color.
