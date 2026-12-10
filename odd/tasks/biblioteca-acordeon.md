# biblioteca-acordeon: filas de la biblioteca ordenadas y planes en acordeón

Rama `feat/biblioteca-y-acordeon`, sobre `fix/favicon-y-logo` (que contiene el PR #85, marca Jiala). Solo interfaz.
Pruebas: `npm run check`, `npm run types:check` y `npm test` en `app/`; recorrido real en navegador. Congelar a las 3:00 p. m. del 10 de diciembre.

## Specs

- **S1** Pedido del líder (2026-12-10, 14:36), con una captura de la pestaña «Biblioteca de explicaciones» de la hoja Datos a 1366 px: «mira que el diseño esta mal en bibliotecas para aprobar, ayudame a que se corrija el diseño y tenga responsive, los planes cuando son mas de uno, deria tener un acordion o algo para ir pasando entre planes».
- **S2** Biblioteca. En la captura cada fila tiene el título de la combinación con su estado y origen, y debajo tres controles desalineados: un botón secundario enorme «Ver como la vería un residente», la casilla «La revisé» pegada arriba y el botón negro «Aprobar». Se corrige:
  - cada fila es una unidad clara: título de la combinación (amenaza · nivel · medida) con su estado y su origen en una línea, y las acciones agrupadas en otra o a la derecha, alineadas al centro y con el mismo alto;
  - «Ver como la vería un residente» es un control secundario discreto (botón de texto o pequeño), no del tamaño de la acción principal;
  - «La revisé» queda junto a «Aprobar», centrada verticalmente, con su etiqueta clicable; el orden lógico es ver → revisar → aprobar;
  - una fila aprobada no muestra controles de aprobar;
  - responsive: desde la hoja estrecha hasta la amplia, y en un celular, las acciones se acomodan debajo del título sin desbordar ni cortarse; nada se superpone;
  - no cambia el comportamiento: mismas llamadas, mismo límite de aprobaciones, mismos selectores `.exp-generar`, `.exp-fila`, `.exp-aprobar-revisadas`, `.exp-casa`, `.exp-espera`, `.exp-cancelar-aprobar`.
- **S3** Planes aprobados en acordeón. Con más de un plan, cada tarjeta `.plan-tarjeta#plan-{id}` tiene una cabecera que se abre y se cierra (botón con `aria-expanded` y `aria-controls`):
  - la cabecera cerrada resume el plan: número, estrategia, fecha, monto y gasto, críticos esperados antes → después, cuántas zonas y en qué estados;
  - abierto por defecto: el plan más nuevo; al aprobar uno nuevo, ese se abre y queda a la vista; con un solo plan, abierto;
  - el contenido cerrado se oculta sin desmontarse (los boletines y el acta pueden estar redactándose);
  - un control «Abrir todos / Cerrar todos» cuando hay más de un plan;
  - las tres cifras de arriba no cambian.
- **S4** No cambia: servidor, rutas, permisos, textos de la IA, colores de riesgo.

## Tasks

| ID | Specs | Ruta | Commit |
|---|---|---|---|
| T1 | S2, S3, S4 | Biblioteca ordenada y responsive; planes en acordeón; lógica pura en lib/ con pruebas | pendiente |
| T2 | S2, S3 | Recorrido real a 1366, 1440 y 390 px | pendiente |

## Log
