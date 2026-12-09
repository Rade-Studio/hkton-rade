# Diseño de Territorio Previene — para aprobación

Este documento define **qué se construye, cómo fluye, qué algoritmos usa y cómo se ve**.
Lo que se apruebe aquí es la referencia de dev1 y dev2: las maquetas dan la intención visual; los **tokens, textos y reglas de este documento mandan** cuando haya diferencias.

> El lienzo de `design/panel-funcionario/` usa como mapa base calles, ríos y costa reales de **© OpenStreetMap contributors (licencia ODbL)**, descargados una vez con `scripts/design/descargar_osm.py`. En la app, el mapa base lo pone MapLibre con OpenFreeMap (también datos de OpenStreetMap).

> Las maquetas de `docs/diseno/*.png` son conceptos generados con IA. Sus cifras (por ejemplo «88 → 21») y algunos textos son de relleno; las cifras reales salen del motor.

---

## 1. Flujos

### 1.1 Flujo de datos (de los CSV al plan)

```mermaid
flowchart LR
    subgraph Entrada["docs/sample_datos_reto_prevencion"]
        I[inmuebles.csv]
        H[hogares.csv]
        Z[zonas_amenaza.geojson]
        E[eventos_historicos.csv]
        L[lluvia_horaria + estaciones]
        C[costos_referencia.csv]
    end
    subgraph Motor["crates/riesgo (Rust puro)"]
        LI[1 Limpieza<br/>11 reglas + reporte]
        PU[2 Puntaje 0-100<br/>A × VF/VS × E]
        EX[3 Explicación<br/>aporte por variable]
        PR[4 Priorización]
        PL[5 Plan por zona<br/>tabla de decisión]
        ME[6 Meta de reducción<br/>re-puntuar con medida]
        CO[7 Costeo y orden<br/>críticos primero]
    end
    subgraph App["app/ Laravel Rust (mismo binario)"]
        API[API REST + GeoJSON]
        AL[Tarea programada<br/>lluvia vs umbral]
        NO[Notificaciones<br/>correo y SMS]
    end
    I & H & Z & E --> LI --> PU --> EX --> PR --> PL --> ME --> CO
    C --> CO
    CO --> API
    L --> AL --> NO
    H -. solo acepta_notificaciones .-> NO
    API --> F[Funcionario<br/>detalle completo]
    API --> P[Público<br/>solo agregados]
```

### 1.2 Recorrido del funcionario (es también el guion de la demo de 5 minutos)

```mermaid
flowchart TD
    A[Entra como funcionario] --> B[Mapa: 115 críticos, 672 personas<br/>niños, mayores, discapacidad]
    B --> C[Filtra por zona o tipo de amenaza]
    C --> D[Abre un inmueble crítico:<br/>¿qué subió su puntaje?]
    D --> E[Plan por zona:<br/>orden, medida, regla, costo]
    E --> F[Cortina Hoy ↔ Con el plan:<br/>críticos que bajan de nivel]
    F --> G[Alertas: repite la lluvia de septiembre<br/>zona supera umbral → mensajes]
    G --> H[Cambia a vista pública:<br/>solo agregados por barrio]
    H --> I[Ficha imprimible para la familia]
```

| Minuto | Pantalla | Mensaje para el jurado |
|---|---|---|
| 0:00–0:40 | Calidad de datos | «Detectamos los 5 errores anunciados y 7 que no estaban anunciados» |
| 0:40–1:40 | Mapa + explicación | «Cada puntaje se explica variable por variable» |
| 1:40–3:00 | Plan + cortina | «Atiendan primero estas zonas; así baja el riesgo crítico, sobre todo en niños y mayores» |
| 3:00–4:00 | Alertas | «Con la lluvia del 20 de septiembre, ZI-06 supera su umbral y se avisa solo a quien aceptó» |
| 4:00–5:00 | Vista pública + ficha | «Lo público no expone hogares; la familia recibe qué hacer» |

### 1.3 Roles y privacidad (Ley 1581)

```mermaid
flowchart LR
    U{Rol} -->|funcionario| F1[Mapa de inmuebles, explicación,<br/>plan, alertas, envío de mensajes]
    U -->|publico| P1[Mapa por zona o barrio,<br/>indicadores agregados, ficha genérica]
    F1 -. nunca muestra .-> X[teléfono, canal, sexo,<br/>edad del jefe de hogar]
    P1 -. nunca muestra .-> Y[inmuebles ni hogares individuales<br/>celdas con menos de 5 inmuebles]
```

---

## 2. Algoritmos

| # | Paso | Algoritmo | Por qué este y no otro |
|---|---|---|---|
| 1 | Duplicados | Huella de la fila completa en un conjunto hash, O(n) | Exacto y explicable; luego se verifica unicidad del id |
| 2 | Coordenadas invertidas | Caja envolvente del territorio (GeoJSON ± 0,1°): si el punto está fuera y al invertirlo cae dentro, se invierte | No depende de ids fijos; sirve para cualquier ciudad |
| 3 | Barrios inconsistentes | Agrupar por minúsculas (*casefold*) y elegir la grafía más frecuente | Corrige MAYÚSCULAS sin diccionario externo |
| 4 | Vacíos | Imputación por **moda condicional**: material por (zona, ocupación); estado por (material, ocupación). Marca `requiere_visita` | Conservador y trazable; el dato imputado no se esconde, genera visita |
| 5 | Amenaza vs. polígono | **Punto en polígono** (*ray casting*) contra los polígonos alta ⊂ media | Encontró 7 inconsistencias que el organizador no anunció |
| 6 | Puntaje | **Índice ponderado multiplicativo** de la Ley 1523: `100 × A × (0,55·VF + 0,45·VS) × E`, con funciones rampa para distancias y pendientes | Multiplicativo: sin amenaza o sin exposición no hay riesgo; reubicar (E = 0) lleva el riesgo a 0 |
| 7 | Explicación | **Contrafactual de una variable**: aporte = puntaje − puntaje con esa variable en su mejor valor | Exacto, determinista y entendible por un funcionario; idea similar a SHAP sin cajas negras |
| 8 | Priorización | Orden por puntaje; desempate por personas vulnerables (menores de 5, mayores, discapacidad); luego id | Prioriza a la población que más pesa en el criterio de impacto (25 %) |
| 9 | Medida por inmueble y zona | **Tabla de decisión** (sección 2.1) según tipo de amenaza, nivel y qué componente domina | Cada medida queda con su regla escrita: lo que pide el jurado |
| 10 | Meta de reducción | **Simulación contrafactual**: aplicar la medida a las variables y re-puntuar | Lo sugiere el enunciado; la cortina lo hace visible |
| 11 | Orden de intervención | **Críticos primero**: zonas ordenadas por inmuebles críticos; en empate, personas vulnerables en crítico (menores de 5, mayores, discapacidad) y personas en crítico. Con presupuesto: se atienden en ese orden hasta agotar el dinero, saltando las que no alcanzan | Decisión del líder: costo-efectividad dejaba al final las zonas de inundación (canalizar ~2 km cuesta ~36 mil millones) aunque son las de más críticos. El costo se muestra, no ordena |
| 12 | Alerta por lluvia | Serie horaria por estación → zonas cubiertas; alerta al superar `umbral_lluvia_mm_h`, con **histéresis** (se cierra tras 3 h bajo el umbral) | Evita alertas repetidas en la misma tormenta |
| 13 | Notificaciones | Filtro de consentimiento (`acepta_notificaciones`) + canal preferido; alertas generales por zona sin restricción | Cumple Ley 1581 y la regla del reto |
| 14 | Vista pública | Agregación por zona o barrio con **supresión de celdas pequeñas** (< 5 inmuebles) | Evita reidentificar hogares en barrios pequeños |

Los pasos 1 a 8 ya están implementados y probados en `crates/riesgo` (ver su README). Los pasos 9 a 14 vienen ahora.

### 2.1 Propuesta de reglas del plan (las aprueba el líder)

```mermaid
flowchart TD
    S[Inmueble] --> N{¿Crítico y amenaza alta<br/>y sitio no mitigable<br/>y vivienda frágil?}
    N -->|sí| R[REUBICAR<br/>exposición → 0]
    N -->|no| M{¿Crítico o alto?}
    M -->|sí, domina la amenaza| O[MITIGAR con obra<br/>inundación: canalizar o limpiar cauce<br/>deslizamiento: muro + drenaje<br/>incendio: franja cortafuego]
    M -->|sí, domina la vivienda| V[MITIGAR con mejoramiento<br/>estructural]
    M -->|no| W{¿Construcción 2026, o informal<br/>sin visita en amenaza alta?}
    W -->|sí| C[VIGILAR Y CONTROLAR OCUPACIÓN<br/>visita técnica]
    W -->|no| K[COMUNICAR a las familias]
```

Valores propuestos:
- «Sitio no mitigable»: intensidad ≥ 0,85 (a menos de unos 77 m del cauce, pendiente mayor a unos 33 % o a menos de unos 63 m de la vegetación).
- «Vivienda frágil»: vulnerabilidad física ≥ 0,6.

Efecto de cada medida en el modelo:

| Medida | Cambio en las variables | Costo (costos_referencia.csv) |
|---|---|---|
| Reubicar | `expuesto = false` | 135 M por vivienda |
| Canalizar cauce (inundación) | intensidad × 0,5 y nivel alta → media | 18 M por metro lineal (largo del cauce de la zona) |
| Muro + drenaje (deslizamiento) | `tiene_muro = true` y nivel alta → media | 3,2 M + 0,65 M por metro lineal |
| Franja cortafuego (incendio) | distancia a la vegetación + 100 m | 4,5 M por hectárea |
| Mejoramiento estructural | material → concreto, estado → bueno | 28 M por vivienda |
| Vigilar / comunicar | sin cambio de puntaje; cubre visitas y avisos | 0,35 M por visita |

La medida de la zona es la que cubre más personas en nivel crítico o alto. Cada fila del plan lleva su regla en texto.

---

## 3. Diseño visual

### 3.1 Pantallas

| Pantalla | Maqueta | Rol | Contenido |
|---|---|---|---|
| Mapa | `diseno/01-mapa-funcionario.png` | funcionario | Indicadores, filtros, lista priorizada, mapa, panel «¿Qué subió su puntaje?» |
| Plan por zona | `diseno/02-plan-por-zona.png` | funcionario | Metas antes → después, cortina Hoy / Con el plan, tabla de orden con medida, regla y costo, gráfico mitigar vs. reubicar |
| Alertas | `diseno/03-alertas-lluvia.png` | funcionario | Repetición de la lluvia de septiembre, zona que supera el umbral, bandeja de mensajes enviados |
| Calidad de datos | (sin maqueta: tabla de reglas) | funcionario | Cada regla, conteo, ids y acción |
| Consulta pública | `diseno/04-publico-y-ficha.png` (izquierda) | público | Mapa por barrio o zona, buscador, solo agregados |
| Ficha de familia | `diseno/04-publico-y-ficha.png` (derecha) | funcionario la genera e imprime | Nivel, qué hacer antes y durante, punto de encuentro, línea 123 |

![Mapa](diseno/01-mapa-funcionario.png)
![Plan](diseno/02-plan-por-zona.png)
![Alertas](diseno/03-alertas-lluvia.png)
![Público y ficha](diseno/04-publico-y-ficha.png)

### 3.2 Tokens (se implementan tal cual en `app/resources/css/app.css`)

| Uso | Valor | Notas |
|---|---|---|
| Fuente | Inter Variable, cifras tabulares (`tabular-nums`) | Servida localmente (`@fontsource-variable/inter`), sin CDN |
| Neutros | escala `slate` de Tailwind; fondo `slate-50`, tarjetas blancas | Tema claro institucional |
| Tema oscuro | solo en la pantalla de Alertas (`slate-950`) | Sensación de sala de monitoreo |
| Radio / sombra | 8 px / `shadow-sm` | |
| **Crítico** | `#991B1B` | Siempre con texto «Crítico», nunca solo color |
| **Alto** | `#EA580C` | |
| **Medio** | `#F59E0B` | |
| **Bajo** | `#0D9488` | Teal en vez de verde: se distingue mejor con daltonismo rojo-verde |
| Amenaza alta / media (polígonos) | rojo 600 al 18 % / naranja 400 al 14 %, borde 1 px | |
| Cauces | `#0284C7`, 2 px | |
| Reubicar / Mitigar / Vigilar / Comunicar | violeta 600 / azul 600 / slate 500 / esmeralda 600 | Pastillas de medida |

Textos fijos: «¿Qué subió su puntaje?», «Hoy», «Con el plan», «Orden de intervención», «Solo datos agregados», niveles «Crítico, Alto, Medio, Bajo».

---

## 4. Frontend: qué usamos y por qué

| Pieza | Elección | Por qué | Descartado |
|---|---|---|---|
| Base | **Inertia 3 + React 19 + TypeScript + Tailwind 4** | Ya viene en la plantilla de Laravel Rust, con sus skills para los agentes; se sirve desde el mismo binario (un despliegue) | Next.js o SPA aparte: dos despliegues y rompe «un solo binario» |
| Componentes | **shadcn/ui** (Radix + Tailwind) | El código de cada componente se copia al repo (`resources/js/components/ui`): se ajusta a los tokens de arriba y la pantalla queda igual a lo aprobado; accesible por defecto | MUI o Ant Design: pesados y con estilo propio difícil de igualar a la maqueta |
| Mapa | **MapLibre GL JS** (vía `react-map-gl/maplibre`) + mapa base **OpenFreeMap** | Libre, sin llave ni costo; dibuja en GPU miles de puntos y GeoJSON; permite la cortina (dos mapas sincronizados) y el resaltado animado de alertas | Mapbox (exige token y cobra); Leaflet (más simple, pero sin GPU y la cortina y animaciones son más toscas) |
| Gráficos | **Recharts** (los gráficos de shadcn/ui lo usan) | Lluvia horaria con línea de umbral; costos mitigar vs. reubicar | Chart.js: estilo más difícil de unificar |
| Iconos | **lucide-react** | Los mismos que usa shadcn/ui | |
| Impresión de la ficha | CSS `@media print` | Sin librería; el navegador genera el PDF | Generar PDF en el servidor |

**Por qué esta decisión.** Con dos días, lo que más rinde es no pelear con la herramienta. La plantilla ya trae React, TypeScript y Tailwind, y sus agentes ya saben usarlos. shadcn/ui no es una caja negra: el código de los componentes queda en el repo, así que «igual a la maqueta» depende de los tokens de este documento. MapLibre es la única opción profesional de mapas libre y sin llaves, lo que también cuenta en viabilidad (costo) e interoperabilidad (GeoJSON abierto).

### 4.1 Dependencias a agregar (dev2)

```bash
cd app
npm install maplibre-gl react-map-gl recharts lucide-react @fontsource-variable/inter
npx shadcn@latest init       # estilo "new-york", color base slate, CSS variables
npx shadcn@latest add button card badge table tabs select sheet tooltip separator scroll-area slider chart
```

Estructura sugerida:

```
app/resources/js/
├─ components/ui/        shadcn (generados)
├─ components/mapa/      MapaRiesgo, CapaZonas, CapaInmuebles, Cortina, Leyenda
├─ components/riesgo/    NivelBadge, MedidaBadge, Aportes, Indicador
├─ layouts/              AppLayout (barra superior + rol), PublicoLayout
├─ pages/                Mapa, Plan, Alertas, Calidad, Publico/Index, Ficha
└─ types/riesgo.ts       tipos del contrato (Inmueble, Aporte, Zona, Plan)
```

---

## 5. Qué se aprueba

1. Flujos (sección 1) y guion de la demo.
2. Reglas del plan y efectos de cada medida (sección 2.1).
3. Pantallas y tokens (sección 3).
4. Pila de frontend (sección 4).

Los comentarios van en el PR; al aprobarlo, este documento es la referencia de implementación.
