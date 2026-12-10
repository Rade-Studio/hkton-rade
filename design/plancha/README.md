# Territorio Previene: diseño con Impeccable

Material de diseño de la dirección «Plancha del POT»: maquetas, sistema de diseño y el plano real de Barranquilla.

Lienzo publicado: https://claude.ai/artifact/4DqzcmFeAbXBAX4AEYx3vM

**Para revisar sin el lienzo, abre la carpeta `capturas/`**: hay una imagen por pantalla y por pestaña. Los archivos de `maquetas/` son el código fuente y solo funcionan dentro del lienzo de diseño.

## Contenido

| Ruta | Qué es |
|---|---|
| `PRODUCT.md` | Contexto del producto: usuarios, propósito y tono (`/impeccable init`). |
| `DESIGN.md` | Sistema de diseño «La Plancha del POT»: colores, tipografía, componentes y reglas. |
| `.impeccable/design.json` | Archivo complementario de `DESIGN.md` con rampas de color y componentes en HTML/CSS. |
| `.impeccable/surfaces/` | Contrato de dirección de las maquetas. |
| `decision/` | Brief y direcciones visuales propuestas; la elegida fue «Plancha del POT». |
| `maquetas/` | Las 4 pantallas del lienzo (`.dc.html`) y su índice `canvas.json`. |
| `capturas/` | 24 capturas a 1440 × 900: ingreso, planeación, campo y ciudadanía, con cada pestaña abierta. |
| `recursos/` | Plano de Barranquilla en SVG y datos sintéticos que usan las maquetas. |
| `herramientas/` | Consulta de Overpass y scripts de Python que generan el plano desde OpenStreetMap. |

## Pantallas

- `Login.dc.html`: ingreso. La cuenta define la vista (`campo…` → Campo, `publico…` → Ciudadano, otra → Planeación).
- `Main.dc.html`: vista de planeación.
- `Campo.dc.html`: vista de campo.
- `Ciudadano.dc.html`: vista pública, solo con agregados por zona.

## Notas

- Las maquetas cargan el plano y los datos desde los assets del lienzo (`/_blob/…`). Fuera del lienzo hay que cambiar esas rutas por las de `recursos/`.
- Proyección del plano: `x = 10214.783·lon + 764762.534`, `y = −10404.872·lat + 115020.022`. Error de ajuste: 0,57 px.
- Mapa base © colaboradores de OpenStreetMap (ODbL). Los datos de las maquetas son sintéticos, del reto.
- Para regenerar el plano: descargar la consulta de `herramientas/consulta-overpass.txt` desde Overpass y luego correr `construir_base.py` (requiere shapely) y `dibujar_plano.py`.
