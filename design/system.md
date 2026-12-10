# Sistema de diseño — Territorio Previene

Sincronizado de nuevo el 2026-12-09 (rama design/login) desde `app/resources/css/app.css` (Tailwind v4 `@theme static` y `:root`).

- **Encontrado en el proyecto**: `app/resources/css/app.css` ya declara la tipografía y los tokens claros de este documento (riesgo, mapa, medida, neutros, tonos de apoyo, radio, sombras y movimiento) con los mismos valores; las secciones marcadas «(propuesta)» que coinciden con `app.css` ya son tokens del proyecto. Alias del lienzo en `:root`: `--fondo`, `--superficie`, `--borde`, `--texto`, `--texto-suave`, `--hover`, `--mapa-fondo`, `--t-critico`…`--t-comunicar`, `--radio`, `--sombra-sm`, `--sombra-panel`, `--duracion-rapida`, `--duracion-media`, `--curva`.
- **Solo en el lienzo**: el tema oscuro de alertas (salvo `--serie-EST-0x`) y la escala `--espacio-*` no están en `app.css`; siguen siendo propuesta de `docs/diseno.md` / `design/panel-funcionario`.

## Tipografía (encontrado)

| Token | Valor | Fuente |
|---|---|---|
| `--font-sans` | `ui-sans-serif, system-ui, -apple-system, 'Segoe UI', Roboto, 'Helvetica Neue', Arial, sans-serif` | `app/resources/css/app.css` |
| `--font-serif` | `'Instrument Serif', ui-serif, Georgia, serif` | `app/resources/css/app.css` |

`--font-sans` es la pila de sistema (ya no Instrument Sans): las artboards y la app usan la misma. Cifras siempre con `font-variant-numeric: tabular-nums`.

## Colores de nivel de riesgo (propuesta)

| Token | Valor | Fuente |
|---|---|---|
| `--color-riesgo-critico` | `#991B1B` | `docs/diseno.md` |
| `--color-riesgo-alto` | `#EA580C` | `docs/diseno.md` |
| `--color-riesgo-medio` | `#F59E0B` | `docs/diseno.md` |
| `--color-riesgo-bajo` | `#0D9488` | `docs/diseno.md` |

Regla: el color nunca va solo; siempre acompaña el texto del nivel («Crítico», «Alto», «Medio», «Bajo»). Sobre fondo blanco, «Medio» usa texto `#92400E` con fondo tenue, porque `#F59E0B` no alcanza contraste AA como texto.

## Colores del mapa (propuesta)

| Token | Valor | Fuente |
|---|---|---|
| `--color-amenaza-alta` | `#DC2626` (relleno al 18 %, borde 1 px) | `docs/diseno.md` |
| `--color-amenaza-media` | `#FB923C` (relleno al 14 %, borde 1 px) | `docs/diseno.md` |
| `--color-cauce` | `#0284C7` (2 px) | `docs/diseno.md` |

## Colores de medida (propuesta)

| Token | Valor | Fuente |
|---|---|---|
| `--color-medida-reubicar` | `#7C3AED` | `docs/diseno.md` |
| `--color-medida-mitigar` | `#2563EB` | `docs/diseno.md` |
| `--color-medida-vigilar` | `#64748B` | `docs/diseno.md` |
| `--color-medida-comunicar` | `#059669` | `docs/diseno.md` |

## Neutros (propuesta: escala slate de Tailwind)

| Token | Valor | Fuente |
|---|---|---|
| `--color-fondo` | `#F8FAFC` | `docs/diseno.md` (slate-50) |
| `--color-superficie` | `#FFFFFF` | `docs/diseno.md` |
| `--color-borde` | `#E2E8F0` | `docs/diseno.md` (slate-200) |
| `--color-texto-suave` | `#64748B` | `docs/diseno.md` (slate-500) |
| `--color-texto` | `#0F172A` | `docs/diseno.md` (slate-900) |
| `--color-fondo-oscuro` | `#020617` | `docs/diseno.md` (slate-950, solo pantalla de alertas) |
| `--color-superficie-oscura` | `#0F172A` | `docs/diseno.md` (slate-900) |
| `--color-foco` | `#2563EB` | `docs/diseno.md` (anillo de foco 2 px) |

## Tonos de apoyo (propuesta)

Textos oscuros de las pastillas (contraste AA sobre su fondo tenue), barras de componentes del modelo y superficies del mapa.

| Token | Valor | Fuente |
|---|---|---|
| `--color-texto-critico` | `#7F1D1D` | `design/panel-funcionario` |
| `--color-texto-alto` | `#9A3412` | `design/panel-funcionario` |
| `--color-texto-medio` | `#92400E` | `design/panel-funcionario` |
| `--color-texto-bajo` | `#115E59` | `design/panel-funcionario` |
| `--color-componente-amenaza` | `#B91C1C` | `design/panel-funcionario` |
| `--color-componente-fisica` | `#EA580C` | `design/panel-funcionario` |
| `--color-componente-social` | `#7C3AED` | `design/panel-funcionario` |
| `--color-componente-exposicion` | `#475569` | `design/panel-funcionario` |
| `--color-mapa-fondo` | `#EEF2F6` | `design/panel-funcionario` |
| `--color-texto-visita` | `#1E40AF` | `design/panel-funcionario` (pastilla «Requiere visita técnica») |
| `--color-texto-reubicar` | `#6D28D9` | `design/system.html` (texto de pastilla de medida) |
| `--color-texto-mitigar` | `#1D4ED8` | `design/system.html` |
| `--color-texto-comunicar` | `#047857` | `design/system.html` |
| `--color-neutro-300` | `#CBD5E1` | `design/panel-funcionario` (slate-300) |
| `--color-hover` | `#F1F5F9` | `design/panel-funcionario` (slate-100) |

## Tema oscuro de alertas (propuesta)

| Token | Valor | Fuente |
|---|---|---|
| `--oscuro-borde` | `#1E293B` | `design/panel-funcionario` (slate-800) |
| `--oscuro-borde-fuerte` | `#334155` | `design/panel-funcionario` (slate-700) |
| `--oscuro-texto` | `#E2E8F0` | `design/panel-funcionario` (slate-200) |
| `--oscuro-texto-suave` | `#94A3B8` | `design/panel-funcionario` (slate-400) |
| `--oscuro-alerta` | `#F87171` | `design/panel-funcionario` (borde de zona en alerta) |
| `--oscuro-alerta-texto` | `#FCA5A5` | `design/panel-funcionario` |
| `--oscuro-canal-fondo` | `#1E3A8A` | `design/panel-funcionario` |
| `--oscuro-canal-texto` | `#BFDBFE` | `design/panel-funcionario` |
| `--estacion` | `#0EA5E9` | `design/panel-funcionario` |
| `--estacion-texto` | `#BAE6FD` | `design/panel-funcionario` |
| `--estacion-borde` | `#E0F2FE` | `design/panel-funcionario` |
| `--oscuro-texto-alto` | `#FDBA74` | `design/panel-funcionario` (pastilla «Alto» en tema oscuro) |
| `--oscuro-texto-medio` | `#FCD34D` | `design/panel-funcionario` (pastilla «Medio» en tema oscuro) |
| `--oscuro-texto-bajo` | `#5EEAD4` | `design/panel-funcionario` (pastilla «Bajo» en tema oscuro) |
| `--oscuro-texto-reubicar` | `#C4B5FD` | `design/panel-funcionario` |
| `--oscuro-texto-mitigar` | `#93C5FD` | `design/panel-funcionario` |
| `--oscuro-texto-comunicar` | `#6EE7B7` | `design/panel-funcionario` |
| `--oscuro-foco` | `#60A5FA` | `design/panel-funcionario` (anillo de foco en tema oscuro) |
| `--serie-est-01` | `#38BDF8` | `design/panel-funcionario` |
| `--serie-est-02` | `#A78BFA` | `design/panel-funcionario` |
| `--serie-est-03` | `#34D399` | `design/panel-funcionario` |
| `--serie-est-04` | `#FBBF24` | `design/panel-funcionario` |

## Espaciado (propuesta)

| Token | Valor | Fuente |
|---|---|---|
| `--espacio-1` | `4px` | `docs/diseno.md` (escala Tailwind) |
| `--espacio-2` | `8px` | `docs/diseno.md` |
| `--espacio-3` | `12px` | `docs/diseno.md` |
| `--espacio-4` | `16px` | `docs/diseno.md` |
| `--espacio-6` | `24px` | `docs/diseno.md` |

## Radio (propuesta)

| Token | Valor | Fuente |
|---|---|---|
| `--radio` | `8px` | `docs/diseno.md` |
| `--radio-pastilla` | `999px` | `docs/diseno.md` |

## Sombras (propuesta)

| Token | Valor | Fuente |
|---|---|---|
| `--sombra-sm` | `0 1px 2px 0 rgb(0 0 0 / 0.05)` | `docs/diseno.md` (shadow-sm) |
| `--sombra-panel` | `0 4px 16px -4px rgb(15 23 42 / 0.12)` | `docs/diseno.md` (paneles flotantes sobre el mapa) |

## Movimiento (propuesta)

| Token | Valor | Fuente |
|---|---|---|
| `--duracion-rapida` | `150ms` | `app/resources/css/app.css` (`:root`) |
| `--duracion-media` | `250ms` | `docs/diseno.md` |
| `--curva` | `cubic-bezier(0.2, 0, 0, 1)` | `docs/diseno.md` |

Con `prefers-reduced-motion: reduce`: sin pulsos ni transiciones de cortina; los cambios son instantáneos.

## Componentes (propuesta)

- **Indicador**: tarjeta blanca, número grande con `tabular-nums`, etiqueta arriba en texto suave; desglose de población vulnerable debajo.
- **Pastilla de nivel**: fondo del color al 12 %, punto del color, texto del nivel en el tono oscuro.
- **Pastilla de medida**: igual, con los colores de medida.
- **Barra de aporte**: etiqueta en texto, barra con el color del componente (amenaza rojo, física naranja, social violeta, exposición slate) y los puntos al final.
- **Panel lateral**: superficie blanca, borde slate-200, radio 8 px; en el mapa, flotante con `--sombra-panel`.
- **Foco visible**: anillo de 2 px `--color-foco` con 2 px de separación en todo control (`:focus-visible` en `app.css`).
- **Botón**: `.btn` borde `--borde`, radio 6 px, peso 600; `.btn.prim` fondo `--texto` y texto `--superficie`; deshabilitado al 45 % (`app.css`).
- **Marca**: escudo (`M12 2 4 5v6c0 5 3.4 9.4 8 11 4.6-1.6 8-6 8-11V5z`) relleno `--texto` con chulo en `--superficie`, y «Territorio Previene» en 700 / 16 px (`.marca` en `app.css`).
