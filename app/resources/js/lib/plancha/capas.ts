/** Capas MapLibre del modo «plancha»: base repintada, tramas, calor por zona, rótulos y estaciones. */
import type {
    ExpressionSpecification,
    FilterSpecification,
    ImageSource,
    LngLatBoundsLike,
    Map as Mapa,
} from 'maplibre-gl';
import { Marker } from 'maplibre-gl';

import type { NivelClima, PanelDatos } from '../../types/panel';
import { tieneLL } from '../mapa';
import {
    ajusteBase,
    calorColor,
    casco,
    CLIMA_PL,
    curva,
    DURACION,
    escala,
    M_UNIDAD,
    mercY,
    metrosPorPx,
    NIVEL_PL,
    PL,
    ZOOM_BOTON,
    zoomDePaso,
} from './mapa';

/** Capas propias del modo plancha (las demás de MapaBase se ocultan). */
export const CAPAS_PL = [
    'pl-calor',
    'pl-media',
    'pl-alta',
    'pl-borde',
    'pl-borde-dash',
    'pl-cauce',
    'pl-pts',
    'pl-pts-sel',
];

const quieto = () => matchMedia('(prefers-reduced-motion: reduce)').matches;

/** Repinta las capas del estilo positron con los tokens del diseño. */
export function repintarBase(m: Mapa) {
    for (const l of m.getStyle().layers ?? []) {
        const a = ajusteBase(l.id);
        if (a === null) m.removeLayer(l.id);
        else if (a) for (const [k, v] of Object.entries(a)) m.setPaintProperty(l.id, k as never, v as never);
        if (l.id.startsWith('water_name')) m.setLayoutProperty(l.id, 'text-font', ['Noto Sans Italic']);
    }
}

/** Trama rayada: líneas de `ancho` px cada `paso` px a ±45°, como los `pattern` de la maqueta. */
function trama(paso: number, color: string, ancho: number, giro: 1 | -1): ImageData {
    const r = 2;
    const n = paso * r;
    const c = document.createElement('canvas');
    c.width = c.height = n;
    const x = c.getContext('2d')!;
    x.strokeStyle = color;
    x.lineWidth = ancho * r;
    // tres diagonales para que la trama empalme entre baldosas
    for (const k of [-n, 0, n]) {
        x.beginPath();
        if (giro === 1) {
            x.moveTo(k, n);
            x.lineTo(k + n, 0);
        } else {
            x.moveTo(k, 0);
            x.lineTo(k + n, n);
        }
        x.stroke();
    }
    return x.getImageData(0, 0, n, n);
}

/** `match` sobre una propiedad; sin pares queda el valor por defecto (MapLibre no acepta un match vacío). */
function segun(prop: string, colores: Record<string, string>, otro: string): ExpressionSpecification | string {
    const pares = Object.entries(colores).flat();
    return pares.length ? (['match', ['get', prop], ...pares, otro] as unknown as ExpressionSpecification) : otro;
}
const esAlta = (p: unknown) => (p as { nivel?: string } | null)?.nivel === 'alta';

const poligono: ExpressionSpecification = ['==', ['geometry-type'], 'Polygon'];
const filtro = (x: unknown) => x as FilterSpecification;
const VACIA =
    'data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNkYPhfDwAChwGA60e6kgAAAABJRU5ErkJggg==';

/** Agrega fuentes y capas del modo plancha sobre las fuentes `zonas` e `inm` de MapaBase. */
export function capasPlancha(m: Mapa, caja: [number, number, number, number] | null) {
    if (!m.hasImage('h-alta')) m.addImage('h-alta', trama(7, PL.alta, 1.5, 1), { pixelRatio: 2 });
    if (!m.hasImage('h-media')) m.addImage('h-media', trama(9, PL.media, 1.2, -1), { pixelRatio: 2 });
    const b = caja ?? [-74.9, 10.9, -74.7, 11.1];
    m.addSource('pl-calor', {
        type: 'image',
        url: VACIA,
        coordinates: [
            [b[0], b[3]],
            [b[2], b[3]],
            [b[2], b[1]],
            [b[0], b[1]],
        ],
    });
    // el calor va bajo las vías principales: se leen a través de él, como el `multiply` de la maqueta
    const calles = m.getStyle().layers.find((l) => l.id.startsWith('highway_major'));
    const antes = calles?.id ?? (m.getLayer('z-fill') ? 'z-fill' : undefined);
    m.addLayer({ id: 'pl-calor', type: 'raster', source: 'pl-calor', paint: { 'raster-fade-duration': 0 } }, antes);
    m.addLayer({
        id: 'pl-media',
        type: 'fill',
        source: 'zonas',
        filter: filtro(['all', poligono, ['==', ['get', 'orden'], 0]]),
        paint: { 'fill-pattern': 'h-media' },
    });
    m.addLayer({
        id: 'pl-alta',
        type: 'fill',
        source: 'zonas',
        filter: filtro(['all', poligono, ['==', ['get', 'orden'], 1]]),
        paint: { 'fill-pattern': 'h-alta' },
    });
    m.addLayer({
        id: 'pl-borde-dash',
        type: 'line',
        source: 'zonas',
        filter: ['==', ['get', 'zona'], ''],
        paint: { 'line-dasharray': [4, 3] },
    });
    m.addLayer({ id: 'pl-borde', type: 'line', source: 'zonas', filter: ['==', ['get', 'zona'], ''] });
    m.addLayer({
        id: 'pl-cauce',
        type: 'line',
        source: 'zonas',
        filter: ['==', ['geometry-type'], 'LineString'],
        layout: { 'line-cap': 'round', 'line-join': 'round' },
        paint: { 'line-color': PL.cauce, 'line-width': 2 },
    });
    const nivel = segun('n', NIVEL_PL, '#8a9099');
    m.addLayer({
        id: 'pl-pts',
        type: 'circle',
        source: 'inm',
        paint: {
            'circle-color': nivel,
            'circle-radius': 3.1,
            'circle-stroke-color': '#ffffff',
            'circle-stroke-width': 0.7,
        },
    });
    m.addLayer({
        id: 'pl-pts-sel',
        type: 'circle',
        source: 'inm',
        filter: ['==', ['get', 'k'], -1],
        paint: {
            'circle-color': nivel,
            'circle-radius': 5.6,
            'circle-stroke-color': PL.tinta,
            'circle-stroke-width': 2.5,
        },
    });
}

export interface EstadoPlancha {
    modo: 'riesgo' | 'clima';
    elegida: string;
    climaZona?: Record<string, NivelClima>;
    /** inmueble marcado o -1 */
    sel: number;
}

/** Tramas, bordes y puntos según el modo (riesgo o clima) y la zona elegida. */
export function pintarPlancha(m: Mapa, e: EstadoPlancha) {
    const riesgo = e.modo === 'riesgo';
    const vis = (id: string, si: boolean) => m.setLayoutProperty(id, 'visibility', si ? 'visible' : 'none');
    vis('pl-media', riesgo);
    vis('pl-alta', riesgo);
    const media = filtro(['all', poligono, ['==', ['get', 'orden'], 0]]);
    const esElegida: ExpressionSpecification = ['==', ['get', 'zona'], e.elegida];
    // borde punteado: amenaza media no elegida, solo en riesgo
    m.setFilter('pl-borde-dash', filtro(riesgo ? ['all', media, ['!', esElegida]] : ['==', ['get', 'zona'], '']));
    m.setPaintProperty('pl-borde-dash', 'line-color', PL.media);
    m.setPaintProperty('pl-borde-dash', 'line-width', 1);
    // borde continuo: amenaza alta (riesgo), zona elegida o clima
    m.setFilter(
        'pl-borde',
        riesgo
            ? filtro([
                  'all',
                  poligono,
                  ['any', ['==', ['get', 'orden'], 1], ['all', ['==', ['get', 'orden'], 0], esElegida]],
              ])
            : media,
    );
    const clima = segun(
        'zona',
        Object.fromEntries(Object.entries(e.climaZona ?? {}).map(([z, n]) => [z, CLIMA_PL[n]])),
        CLIMA_PL.sin_datos,
    );
    m.setPaintProperty('pl-borde', 'line-color', ['case', esElegida, PL.tinta, riesgo ? PL.alta : clima]);
    m.setPaintProperty('pl-borde', 'line-width', ['case', esElegida, 2.5, riesgo ? 1 : 2]);
    const tenue: ExpressionSpecification = riesgo ? ['case', ['get', 'ok'], 1, 0.12] : ['literal', 0.12];
    m.setPaintProperty('pl-pts', 'circle-opacity', tenue);
    m.setPaintProperty('pl-pts', 'circle-stroke-opacity', tenue);
    m.setFilter('pl-pts-sel', ['==', ['get', 'k'], e.sel]);
    m.setPaintProperty('pl-calor', 'raster-opacity', riesgo ? 0.9 : 0.75);
}

/** Calor por zona: polígonos teñidos por puntaje medio (o clima), desenfocados ~320 m, sobre el halo verde. */
export function pintarCalor(
    m: Mapa,
    d: PanelDatos,
    caja: [number, number, number, number],
    calorZonas: Record<string, number>,
    color?: (zona: string) => string,
) {
    const src = m.getSource('pl-calor') as ImageSource | undefined;
    if (!src) return;
    // margen para que el desenfoque y el halo no se corten en el borde de la imagen
    const mx = (caja[2] - caja[0]) * 0.25,
        my = (caja[3] - caja[1]) * 0.25;
    const [w0, s0, e0, n0] = [caja[0] - mx, caja[1] - my, caja[2] + mx, caja[3] + my];
    const W = 1024;
    const y0 = mercY(n0),
        y1 = mercY(s0);
    const anchoRad = ((e0 - w0) * Math.PI) / 180;
    const H = Math.max(1, Math.round((W * (y0 - y1)) / anchoRad));
    const xy = (lon: number, lat: number): [number, number] => [
        ((lon - w0) / (e0 - w0)) * W,
        ((y0 - mercY(lat)) / (y0 - y1)) * H,
    ];
    const latc = (s0 + n0) / 2;
    // metros de terreno por píxel del lienzo
    const mpx = (anchoRad * 6378137 * Math.cos((latc * Math.PI) / 180)) / W;
    const u = (unidades: number) => (unidades * M_UNIDAD) / mpx;

    const capa = document.createElement('canvas');
    capa.width = W;
    capa.height = H;
    const g = capa.getContext('2d')!;
    g.lineJoin = 'round';
    const trazar = (cs: number[][], fill: string, ancho: number, alfa: number) => {
        g.globalAlpha = alfa;
        g.beginPath();
        cs.forEach(([lon, lat], k) => {
            const [x, y] = xy(lon, lat);
            if (k) g.lineTo(x, y);
            else g.moveTo(x, y);
        });
        g.closePath();
        g.fillStyle = g.strokeStyle = fill;
        g.lineWidth = ancho;
        g.fill();
        g.stroke();
    };
    const ps = (d.inm ?? []).filter(tieneLL).map((i) => [i.lon, i.lat] as [number, number]);
    if (ps.length >= 3) trazar(casco(ps), PL.calorReposo, u(60), 0.4);
    const valores = Object.values(calorZonas).filter((v): v is number => typeof v === 'number');
    const [min, max] = valores.length > 1 ? [Math.min(...valores), Math.max(...valores)] : [48, 63];
    for (const [id, z] of Object.entries(d.zonas)) {
        const c = color?.(id) ?? calorColor(calorZonas[id] ?? min, min, max);
        for (const f of z.geo?.features ?? []) {
            if (f.geometry.type !== 'Polygon') continue;
            const alta = esAlta(f.properties);
            trazar(f.geometry.coordinates[0], c, u(alta ? 16 : 28), alta ? 1 : 0.8);
        }
    }
    const out = document.createElement('canvas');
    out.width = W;
    out.height = H;
    const o = out.getContext('2d')!;
    o.filter = `blur(${u(30)}px)`;
    o.drawImage(capa, 0, 0);
    src.updateImage({
        url: out.toDataURL(),
        coordinates: [
            [w0, n0],
            [e0, n0],
            [e0, s0],
            [w0, s0],
        ],
    });
}

const HALO = '0 0 3px #fff, 0 0 2px #fff, 1px 1px 0 #fff, -1px -1px 0 #fff, 1px -1px 0 #fff, -1px 1px 0 #fff';
const ROTULO = `font:600 11.5px 'Barlow Semi Condensed', sans-serif;color:${PL.tinta};text-shadow:${HALO};pointer-events:none;white-space:nowrap`;

/** Ids de zona encima de cada zona: marcadores HTML para usar Barlow sin glifos remotos. */
export function rotulosZonas(d: PanelDatos): Marker[] {
    const ms: Marker[] = [];
    for (const [id, z] of Object.entries(d.zonas)) {
        const pol = (z.geo?.features ?? []).filter((f) => f.geometry.type === 'Polygon');
        const g = pol.find((f) => !esAlta(f.properties)) ?? pol[0];
        if (!g || g.geometry.type !== 'Polygon') continue;
        const tope = g.geometry.coordinates[0].reduce((a, c) => (c[1] > a[1] ? c : a));
        const cs = g.geometry.coordinates[0];
        const lon = cs.reduce((s, c) => s + c[0], 0) / cs.length;
        const el = document.createElement('span');
        el.style.cssText = ROTULO;
        el.textContent = id;
        ms.push(new Marker({ element: el, anchor: 'bottom', offset: [0, -4] }).setLngLat([lon, tope[1]]));
    }
    return ms;
}

/** Estaciones: triángulo negro con filete blanco y «Nombre · N mm». */
export function marcasEstaciones(d: PanelDatos, mm: Record<string, number>): Marker[] {
    return (d.est ?? []).filter(tieneLL).map((e) => {
        const el = document.createElement('div');
        el.style.cssText = 'display:flex;flex-direction:column;align-items:center;pointer-events:none';
        el.innerHTML =
            '<svg width="16" height="14" viewBox="0 0 16 14" aria-hidden="true"><path d="M8 1 L15 13 H1 Z" fill="#033b37" stroke="#fff" stroke-width="1.5" stroke-linejoin="round"/></svg>';
        const t = document.createElement('span');
        t.style.cssText = ROTULO;
        t.textContent = mm[e.id] != null ? `${e.nom} · ${Math.round(mm[e.id])} mm` : e.nom;
        el.append(t);
        // el triángulo queda sobre la estación; el rótulo, debajo
        return new Marker({ element: el, anchor: 'top', offset: [0, -7] }).setLngLat([e.lon, e.lat]);
    });
}

/** Zoom de encuadre de unos límites (base de los cinco pasos). */
/** Margen del encuadre de la ciudad: deja libres el rótulo de arriba, la barra de abajo y las pestañas (captura 02). */
export const ENCUADRE = { top: 56, bottom: 110, left: 28, right: 88 };

export function zoomAjuste(m: Mapa, b: LngLatBoundsLike, padding: number | typeof ENCUADRE = ENCUADRE): number {
    return m.cameraForBounds(b, { padding })?.zoom ?? m.getZoom();
}

/**
 * Viaja a un punto o a unos límites en el paso `zoomPaso` (0–4) sobre el encuadre `ajuste`
 * (por defecto, el de los límites, o el zoom actual para un punto), sin alejar nunca, y corre el
 * destino `offsetX` px (negativo = a la izquierda, para que la hoja no lo tape).
 */
export function volarA(
    m: Mapa,
    destino: { lon: number; lat: number } | [number, number, number, number],
    zoomPaso: number,
    offsetX = 0,
    ajuste?: number,
) {
    const esCaja = Array.isArray(destino);
    const centro: [number, number] = esCaja
        ? [(destino[0] + destino[2]) / 2, (destino[1] + destino[3]) / 2]
        : [destino.lon, destino.lat];
    const base = ajuste ?? (esCaja ? zoomAjuste(m, destino) : m.getZoom());
    m.easeTo({
        center: centro,
        zoom: Math.max(m.getZoom(), zoomDePaso(base, zoomPaso)),
        offset: [offsetX, 0],
        duration: quieto() ? 0 : DURACION,
        easing: curva,
    });
}

/** Botones −/+ del rótulo de plancha: dividen o multiplican la escala por 1,6. */
export function acercar(m: Mapa, dir: 1 | -1) {
    m.easeTo({ zoom: m.getZoom() + dir * ZOOM_BOTON, duration: quieto() ? 0 : DURACION, easing: curva });
}

/** Barra de escala viva para el rótulo de plancha. */
export function escalaBarra(m: Mapa): { px: number; etiqueta: string } {
    return escala(metrosPorPx(m.getCenter().lat, m.getZoom()));
}
