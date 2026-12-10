---
name: Jiala
description: Cada vista es una plancha de planeación sobre la Barranquilla real, con el riesgo en tramas y calor.
colors:
  marca: "#03a79a"
  tinta: "#033b37"
  tinta-secundaria: "#2c4f4b"
  tinta-suave: "#4e6a66"
  trazo-campo: "#8a9099"
  filete: "#d6d8db"
  filete-suave: "#ecece7"
  papel: "#ffffff"
  plano: "#f3f3f0"
  hover: "#f1f1ec"
  seleccion: "#ebebe4"
  agua: "#cbdde6"
  agua-rotulo: "#4a7387"
  cauce: "#2b6f8e"
  parque: "#e1eadb"
  calle-menor: "#d4d4cd"
  via-principal: "#97978f"
  amenaza-alta: "#a61b1b"
  amenaza-media: "#dd5a12"
  riesgo-critico: "#a61b1b"
  riesgo-alto: "#dd5a12"
  riesgo-medio: "#e3a008"
  riesgo-bajo: "#2a8c80"
  calor-reposo: "#5ea86a"
  calor-medio: "#e2c45c"
  calor-alto: "#ec8a3c"
  calor-maximo: "#cf342e"
  clima-normal: "#3d7f4f"
  clima-atencion: "#9a6f0b"
  clima-alerta: "#c62f2f"
  medida-reubicar: "#6b3fa0"
  medida-mitigar: "#1f5fbf"
  medida-vigilar: "#4e6a66"
  medida-comunicar: "#2f7d4a"
  aviso-fondo: "#fdf1d6"
  aviso-texto: "#7a4a00"
  foco: "#02756c"
typography:
  cifra:
    fontFamily: "'Barlow', system-ui, sans-serif"
    fontSize: "40px"
    fontWeight: 600
    lineHeight: 1
    letterSpacing: "-0.02em"
    fontFeature: "'tnum'"
  titulo:
    fontFamily: "'Barlow', system-ui, sans-serif"
    fontSize: "18px"
    fontWeight: 700
    lineHeight: 1.25
    letterSpacing: "-0.01em"
  cuerpo:
    fontFamily: "'Barlow', system-ui, sans-serif"
    fontSize: "14px"
    fontWeight: 400
    lineHeight: 1.4
    fontFeature: "'tnum'"
  cuerpo-ciudadano:
    fontFamily: "'Barlow', system-ui, sans-serif"
    fontSize: "15px"
    fontWeight: 400
    lineHeight: 1.45
  etiqueta:
    fontFamily: "'Barlow', system-ui, sans-serif"
    fontSize: "12px"
    fontWeight: 600
    lineHeight: 1.3
  rotulo-plano:
    fontFamily: "'Barlow Semi Condensed', sans-serif"
    fontSize: "13px"
    fontWeight: 600
    lineHeight: 1.2
    letterSpacing: "0.02em"
rounded:
  plancha: "2px"
  punto: "50%"
spacing:
  "1": "4px"
  "2": "8px"
  "3": "12px"
  "4": "16px"
  "6": "24px"
components:
  pestana:
    backgroundColor: "{colors.papel}"
    textColor: "{colors.tinta}"
    typography: "{typography.rotulo-plano}"
    rounded: "{rounded.plancha}"
    width: "40px"
    height: "88px"
  pestana-abierta:
    backgroundColor: "{colors.tinta}"
    textColor: "{colors.papel}"
  hoja:
    backgroundColor: "{colors.papel}"
    textColor: "{colors.tinta}"
    typography: "{typography.cuerpo}"
    rounded: "{rounded.plancha}"
    padding: "16px"
    width: "304px"
  boton-primario:
    backgroundColor: "{colors.tinta}"
    textColor: "{colors.papel}"
    rounded: "{rounded.plancha}"
    padding: "0 16px"
    height: "44px"
  boton-primario-deshabilitado:
    backgroundColor: "#c9ccd1"
    textColor: "{colors.tinta-suave}"
  segmentado:
    backgroundColor: "{colors.papel}"
    textColor: "{colors.tinta}"
    rounded: "{rounded.plancha}"
    height: "34px"
  segmentado-activo:
    backgroundColor: "{colors.tinta}"
    textColor: "{colors.papel}"
  campo:
    backgroundColor: "{colors.papel}"
    textColor: "{colors.tinta}"
    rounded: "{rounded.plancha}"
    padding: "0 12px"
    height: "44px"
  pastilla-nivel-critico:
    backgroundColor: "{colors.riesgo-critico}"
    textColor: "{colors.papel}"
    typography: "{typography.etiqueta}"
    rounded: "{rounded.plancha}"
    padding: "3px 8px"
  marca-calidad:
    backgroundColor: "{colors.aviso-fondo}"
    textColor: "{colors.aviso-texto}"
    typography: "{typography.etiqueta}"
    rounded: "{rounded.plancha}"
    padding: "2px 6px"
  fila-lista:
    backgroundColor: "transparent"
    textColor: "{colors.tinta}"
    rounded: "{rounded.plancha}"
    padding: "0 8px"
    height: "44px"
---

# Design System: Jiala

## Overview

**Creative North Star: "La Plancha del POT"**

Cada vista es una plancha oficial de planeación: el plano real de Barranquilla, tomado de OpenStreetMap, ocupa toda la pantalla en grises finos, con el río Magdalena, las ciénagas y el mar en azul acero. Sobre él se lee el riesgo como lo dibuja un plano normativo. La amenaza va en tramas rayadas: alta en rojo a 45°, media en naranja a −45° con borde punteado. Debajo, un campo de calor tiñe la ciudad de verde y se calienta hacia amarillo, naranja y rojo donde están las zonas con más riesgo.

Las herramientas son hojas blancas con filete de tinta de 1 px y esquinas casi rectas, como los recuadros de una plancha. No hay cristal, ni sombras difusas, ni degradados decorativos. El nombre de la app flota arriba a la izquierda como un rótulo, y las convenciones van abajo a la izquierda. El rótulo de plancha, con su código, la escala gráfica, el norte y los controles de acercamiento, va abajo. Las pestañas con nombre son fichas pegadas al borde derecho, en un lugar fijo.

El texto es el mínimo necesario. Las cifras hablan en Barlow con números tabulares, y las tablas se ordenan con filetes, no con cajas.

**Key Characteristics:**
- Plano real a pantalla completa, con acercamiento que viaja a la zona elegida.
- Amenaza en tramas rayadas; calor de verde a rojo debajo.
- Hojas blancas con filete de tinta de 1 px y esquinas de 2 px, sin sombras.
- Pestañas con nombre vertical en el borde derecho; la abierta se invierte a tinta.
- Rótulo de plancha con escala gráfica que cambia con el acercamiento.
- Cifras tabulares; tablas con filetes.

## Colors

Un plano en grises y agua acero; el color fuerte está reservado para la amenaza, el riesgo, el calor y el clima.

### Primary
- **Rojo de amenaza** (`amenaza-alta`) y **naranja de amenaza** (`amenaza-media`): las tramas de los polígonos de amenaza y sus bordes.
- **Escala de nivel** (`riesgo-critico` … `riesgo-bajo`): puntos de inmuebles, pastillas de nivel y barras del resumen.
- **Rampa de calor** (`calor-reposo` → `calor-maximo`): el campo desenfocado bajo las tramas. El verde es la ciudad en reposo.

### Secondary
- **Escala de clima** (`clima-normal`, `clima-atencion`, `clima-alerta`): el borde de las zonas en modo Clima y las pastillas de estado. Todos pasan contraste de texto sobre blanco.
- **Colores de medida** (`medida-*`): pastillas del plan con filete del color.

### Tertiary
- **Cauce** (`cauce`): líneas de 2 px que no escalan con el acercamiento.
- **Aviso** (`aviso-fondo`, `aviso-texto`): marcas de calidad del dato.

### Marca
- **Verde Jiala** (`marca`): solo en el logo (la diana y el marcador de la «i»). Con 3:1 sobre blanco no sirve para texto ni para datos.
- **Foco** (`foco`): el verde de la marca oscurecido a 5,6:1, para el anillo de foco y los enlaces de acento.

### Neutral
- **Tinta** (`tinta`): el verde profundo del nombre «jiala». Es el color del texto, de los filetes de las hojas, del botón primario y de la pestaña abierta (12,5:1 sobre blanco).
- **Tinta secundaria y suave**: texto de apoyo y etiquetas, en la misma familia verde. `tinta-suave` es el tono más claro permitido para texto (5,9:1 sobre blanco).
- **Papel** (`papel`) y **plano** (`plano`): las hojas y el fondo de tierra del plano.
- **Filete** (`filete`, `filete-suave`): divisores internos de hojas y tablas.
- **Agua, parque, calles**: la base cartográfica, siempre por debajo del dato.

### Named Rules
**La Regla del Dato sobre el Plano.** La base cartográfica nunca compite: grises y acero pálido. Todo color saturado del plano es un dato de riesgo, amenaza o clima.

**La Regla de la Palabra.** Ningún color de nivel, clima o medida va sin su palabra.

## Typography

**Display Font:** Barlow (con `system-ui` de respaldo)
**Body Font:** Barlow
**Label/Mono Font:** Barlow Semi Condensed, para los rótulos del plano y los nombres de las pestañas

**Character:** Una grotesca técnica de rotulación vial, sobria y legible en tamaños chicos. La semicondensada rotula el plano como en una plancha; la cursiva queda solo para el agua.

### Hierarchy
- **Cifra** (600, 40px, 1, −0.02em): la cifra principal de una hoja.
- **Título** (700, 18px, 1.25): id de zona o inmueble, nombre de la app.
- **Cuerpo** (400, 14px, 1.4): hojas administrativas.
- **Cuerpo ciudadano** (400, 15px, 1.45): hojas de la vista ciudadana; campos a 16px.
- **Etiqueta** (600, 12px): etiquetas sobre cifras, campos y columnas. Nunca por debajo de 12px.
- **Rótulo del plano** (Semi Condensed 600, 13px): ids de zona y nombres de pestaña. El agua va en cursiva 500, color `agua-rotulo`.

### Named Rules
**La Regla del Rótulo Constante.** Los rótulos del plano mantienen su tamaño en pantalla con cualquier acercamiento: se dividen por la escala.

## Layout

El plano ocupa toda la pantalla y se centra con un contenedor anclado al 50 % horizontal y vertical, así funciona a cualquier ancho. Encima flotan, a 16 px de los bordes:

- **Arriba a la izquierda:** el rótulo con el nombre, el rol, la cuenta y «Salir», en celdas separadas por filetes.
- **Arriba al centro (ciudadanía):** el aviso de clima, solo si alguna zona no está en normal.
- **Abajo a la izquierda:** las convenciones (256 px).
- **Abajo, a su derecha:** el rótulo de plancha.
- **Borde derecho:** las pestañas, a partir de 16 px del borde superior, separadas 6 px. Miden 88 px en la vista administrativa y 104 px en la ciudadana.

Cada hoja se ancla a su pestaña, 48 px a su izquierda, y sube lo justo para no pasar de 16 px del borde inferior. El acercamiento tiene cinco pasos (1, 1,6, 2,6, 4 y 6). Elegir una zona viaja a ella en el paso 3 y la corre a la izquierda para que la hoja no la tape. Ritmo interno: 4, 8, 12, 16 y 24 px.

## Elevation & Depth

Plano por convicción: no hay sombras. La separación entre la interfaz y el mapa la dan el papel blanco opaco y el filete de tinta de 1 px. La única profundidad del sistema es la del dato: el calor desenfocado (`feGaussianBlur` de 30 unidades, en multiplicar) bajo las tramas nítidas.

### Named Rules
**La Regla del Filete.** Una hoja se separa del mapa con un filete de 1 px en tinta, nunca con sombra ni con transparencia.

## Shapes

Esquinas de 2 px en todo: hojas, pestañas, botones, campos y pastillas. Las pestañas pierden el filete del lado de la pantalla porque nacen del borde. Los únicos círculos son los puntos de inmuebles (3,1 px en pantalla, con filete blanco de 0,7 px). Las tramas usan un paso de 7 unidades (alta) y 9 (media).

## Components

### Pestaña
Una ficha blanca de 40 × 88 px con filete de tinta en tres lados, flecha de 16 px y nombre vertical en Semi Condensed 600. Abierta, se invierte a tinta con texto blanco y la flecha gira 180° en 320 ms con `cubic-bezier(.2,0,0,1)`. Tiene `aria-expanded` y nunca cambia de lugar.

### Hoja
Mide 304 px (344 la del plan) y es blanca, con filete de tinta, esquinas de 2 px y 16 px de relleno. Entra desde su pestaña con opacidad y `translateX(10px)` en 280 ms, y sale por el mismo camino. Por dentro, las tablas llevan un filete de tinta bajo el encabezado y filetes suaves entre filas; los indicadores van en columnas separadas por filetes verticales.

### Rótulo de plancha
Las celdas van en fila, separadas por filetes: código y nombre de la plancha (R-01 Riesgo por zona, C-01 Clima), escala gráfica en barra blanca y negra que se recalcula con el acercamiento, flecha de norte, los botones de acercar, alejar y ver toda la ciudad, y la fuente (OpenStreetMap; datos sintéticos).

### Botones
- **Primario:** fondo tinta, texto blanco, 44 px de alto (48 px en ciudadanía). En hover pasa a `#2c333c`. Deshabilitado es gris claro con texto suave.
- **Secundario:** blanco con filete de tinta.
- **Segmentado:** una fila de botones dentro de un filete de tinta; el activo se invierte a tinta.

### Inputs / Fields
Fondo blanco, filete de 1 px `trazo-campo`, esquinas de 2 px y 40 a 46 px de alto, con la etiqueta arriba. El foco es un anillo de 2 px `foco` con 2 px de separación, en todo control.

### Pastillas y marcas
- **Nivel:** fondo del color de nivel. El texto es blanco, salvo «Medio», que lleva texto oscuro.
- **Clima y medida:** filete y texto del color, sobre blanco.
- **Calidad:** fondo `aviso-fondo` y texto `aviso-texto`.

### Plano
De abajo arriba:
1. La base OSM en SVG (tierra, parques, agua, mar, caños y calles en cinco pesos).
2. El calor desenfocado.
3. Las tramas de amenaza y los cauces.
4. Los rótulos del agua.
5. Los puntos de inmuebles, solo en las vistas administrativas.
6. Los ids de zona sobre cada zona.

En modo Clima, las tramas se apagan, las zonas toman un borde del color de clima y aparecen las estaciones como triángulos con su lluvia de 24 h.

## Do's and Don'ts

### Do:
- **Do** usar el plano real como fondo de toda vista y mantener la base en grises.
- **Do** dibujar la amenaza con tramas y el riesgo de la zona con el calor.
- **Do** separar las hojas del mapa con un filete de tinta de 1 px.
- **Do** mantener los rótulos y los puntos a tamaño constante en pantalla al acercar.
- **Do** acompañar todo color de nivel, clima o medida con su palabra.
- **Do** citar la fuente de la base (OpenStreetMap) y marcar los datos como sintéticos.

### Don't:
- **Don't** usar cristal, desenfoque de fondo ni sombras difusas en la interfaz.
- **Don't** mover ni reordenar las pestañas cuando se abre una.
- **Don't** usar texto por debajo de 12 px ni gris más claro que `tinta-suave`.
- **Don't** mostrar puntos de inmuebles ni datos de hogares en la vista ciudadana: solo zonas, con «<5» en los conteos chicos.
- **Don't** colorear la base cartográfica con tonos que compitan con el riesgo.
