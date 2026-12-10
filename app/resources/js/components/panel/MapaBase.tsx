import {
    AttributionControl,
    Map as MapaGL,
    type ExpressionSpecification,
    type FilterSpecification,
    type GeoJSONSource,
    type LineLayerSpecification,
    type LngLatBoundsLike,
    type Map as Mapa,
    type MapGeoJSONFeature,
    setWorkerUrl,
} from 'maplibre-gl';
import trabajador from 'maplibre-gl/dist/maplibre-gl-worker.mjs?worker&url';
import 'maplibre-gl/dist/maplibre-gl.css';
import type { Feature, FeatureCollection, GeoJsonProperties } from 'geojson';
import { useEffect, useRef, useState } from 'react';

import { pasa } from '../../lib/panel';
import type { Inmueble, Nivel, NivelClima, PanelDatos } from '../../types/panel';
import { useEstado } from './estado';

// El bundle no trae el worker junto al módulo: Vite lo empaqueta aparte y le damos su URL.
setWorkerUrl(trabajador);

/** Mapa base vectorial de OpenFreeMap: sin claves (S3). */
const ESTILO = 'https://tiles.openfreemap.org/styles/positron';
const ATRIBUCION =
    '<a href="https://www.openstreetmap.org/copyright" target="_blank" rel="noopener">© OpenStreetMap</a> · <a href="https://openfreemap.org" target="_blank" rel="noopener">OpenFreeMap</a>';
/** Barranquilla, por si los datos no traen coordenadas */
const CENTRO: [number, number] = [-74.8, 10.96];
const LETRA = ['Noto Sans Bold'];

/** Colores de design/system.md (MapLibre no lee variables CSS). */
const NIVEL: Record<Nivel, string> = {
    critico: '#991b1b',
    alto: '#ea580c',
    medio: '#f59e0b',
    bajo: '#0d9488',
};
interface Trazo {
    fill: string;
    fo: number;
    line: string;
    lw: number;
    dash?: boolean;
}
const AMENAZA: Record<'alta' | 'media', Trazo> = {
    alta: { fill: '#dc2626', fo: 0.18, line: '#dc262699', lw: 1 },
    media: { fill: '#fb923c', fo: 0.14, line: '#fb923c99', lw: 1 },
};
const ESTADO: Record<NivelClima | 'ninguna', Trazo> = {
    normal: { fill: '#0d9488', fo: 0.2, line: '#0d9488', lw: 1.5 },
    atencion: { fill: '#f59e0b', fo: 0.25, line: '#f59e0b', lw: 1.5 },
    alerta: { fill: '#991b1b', fo: 0.33, line: '#991b1b', lw: 2.5 },
    sin_datos: { fill: '#64748b', fo: 0.2, line: '#64748b', lw: 1.5, dash: true },
    ninguna: { fill: '#e2e8f0', fo: 0.6, line: '#cbd5e1', lw: 1 },
};
const FIN: Trazo = { fill: '#059669', fo: 0.2, line: '#059669', lw: 2 };
const NOFIN: Trazo = { fill: '#94a3b8', fo: 0.15, line: '#94a3b8', lw: 1, dash: true };
const SEL = '#0f172a';
const MEJORA = '#059669';
const CALOR: ExpressionSpecification = [
    'interpolate',
    ['linear'],
    ['heatmap-density'],
    0,
    'rgba(185,28,28,0)',
    0.15,
    'rgba(185,28,28,0.12)',
    0.5,
    'rgba(185,28,28,0.45)',
    1,
    'rgba(185,28,28,0.8)',
];

interface Props {
    label: string;
    /** cómo se pintan las zonas: amenaza alta/media (por defecto), coroplético, estado del clima o plan */
    zonas?: 'amenaza' | 'coro' | 'estado' | 'plan';
    /** marca la zona elegida */
    selz?: boolean;
    /** nivel de clima por zona (zonas="estado") */
    niv?: Record<string, NivelClima>;
    /** zonas que alcanza el presupuesto (zonas="plan") */
    fin?: Set<string>;
    puntos?: boolean;
    /** calor de las viviendas, pesado por puntaje */
    calor?: boolean;
    /** calor de los barrios publicados, pesado por su % en riesgo alto o crítico */
    calorBarrios?: boolean;
    r?: number;
    /** nivel con que se colorea cada inmueble (por defecto el de hoy) */
    nivel?: (i: Inmueble) => Nivel;
    /** vivienda que baja de nivel con el plan */
    mejora?: (i: Inmueble) => boolean;
    solo?: (i: Inmueble, k: number) => boolean;
    etq?: boolean;
    /** capa de estaciones */
    est?: boolean;
    /** centra el mapa en una vivienda con cámara propia (ubicador) */
    ubicar?: number;
    onPunto?: (k: number) => void;
    onZona?: (id: string) => void;
}

type Coleccion = FeatureCollection;
const coleccion = (features: Feature[]): Coleccion => ({ type: 'FeatureCollection', features });
const punto = (lon: number, lat: number, properties: GeoJsonProperties): Feature => ({
    type: 'Feature',
    properties,
    geometry: { type: 'Point', coordinates: [lon, lat] },
});
const tieneLL = <T extends { lon?: number; lat?: number }>(x: T): x is T & { lon: number; lat: number } =>
    typeof x.lon === 'number' && typeof x.lat === 'number';

/** Encuadre de todas las zonas (o de lo que traiga coordenadas). */
export function limites(d: PanelDatos): LngLatBoundsLike | null {
    let x0 = Infinity,
        y0 = Infinity,
        x1 = -Infinity,
        y1 = -Infinity;
    const suma = (c: number[]) => {
        x0 = Math.min(x0, c[0]);
        y0 = Math.min(y0, c[1]);
        x1 = Math.max(x1, c[0]);
        y1 = Math.max(y1, c[1]);
    };
    for (const z of Object.values(d.zonas))
        for (const f of z.geo?.features ?? [])
            if (f.geometry.type === 'Polygon') f.geometry.coordinates.forEach((a) => a.forEach(suma));
            else f.geometry.coordinates.forEach(suma);
    if (x0 === Infinity) for (const x of [...(d.inm ?? []), ...(d.barrios ?? [])]) if (tieneLL(x)) suma([x.lon, x.lat]);
    return x0 === Infinity ? null : [x0, y0, x1, y1];
}

const quieto = () => matchMedia('(prefers-reduced-motion: reduce)').matches;
const MARGEN = 28;

/** Centro de la zona para su etiqueta: promedio del polígono de amenaza media. */
function centro(f: Feature[]): number[] | null {
    const g = f.find((x) => x.geometry.type === 'Polygon' && x.properties?.nivel === 'media') ?? f[0];
    if (!g) return null;
    const cs =
        g.geometry.type === 'Polygon'
            ? g.geometry.coordinates[0].slice(0, -1)
            : g.geometry.type === 'LineString'
              ? g.geometry.coordinates
              : [];
    if (!cs.length) return null;
    return [cs.reduce((s, c) => s + c[0], 0) / cs.length, cs.reduce((s, c) => s + c[1], 0) / cs.length];
}

/** Mapa MapLibre sobre OpenFreeMap: zonas, cauces, viviendas, calor, estaciones y etiquetas. */
export function MapaBase(o: Props) {
    const { d, f, sel, zona, vista, mapas } = useEstado();
    const caja = useRef<HTMLDivElement>(null);
    const mapa = useRef<Mapa | null>(null);
    const [listo, setListo] = useState(false);
    const props = useRef(o);
    props.current = o;
    const ultimo = useRef<Record<string, string>>({});

    useEffect(() => {
        const c = caja.current;
        if (!c) return;
        const sincro = props.current.ubicar == null;
        const i = props.current.ubicar != null ? d.inm[props.current.ubicar] : undefined;
        const caja0 = limites(d);
        const m = new MapaGL({
            container: c,
            style: ESTILO,
            attributionControl: false,
            dragRotate: false,
            pitchWithRotate: false,
            maxZoom: 18,
            minZoom: 8,
            fadeDuration: quieto() ? 0 : 300,
            ...(i && tieneLL(i)
                ? { center: [i.lon, i.lat] as [number, number], zoom: 16 }
                : sincro && vista.current
                  ? vista.current
                  : caja0
                    ? { bounds: caja0, fitBoundsOptions: { padding: MARGEN } }
                    : { center: CENTRO, zoom: 11.5 }),
        });
        m.touchZoomRotate.disableRotation();
        m.keyboard.disableRotation();
        m.addControl(new AttributionControl({ customAttribution: ATRIBUCION }));
        m.getCanvas().setAttribute('aria-label', props.current.label);
        mapa.current = m;

        m.on('load', () => {
            capas(m);
            setListo(true);
        });

        const interactivas = ['pts', 'z-fill'];
        m.on('click', (e) => {
            const fs = m.queryRenderedFeatures(e.point, { layers: interactivas.filter((l) => m.getLayer(l)) });
            const p = fs.find((x: MapGeoJSONFeature) => x.layer.id === 'pts' && x.properties.ok);
            if (p) return props.current.onPunto?.(Number(p.properties.k));
            const z = fs.find((x: MapGeoJSONFeature) => x.layer.id === 'z-fill');
            if (z) props.current.onZona?.(String(z.properties.zona));
        });
        m.on('mousemove', (e) => {
            const ls = interactivas.filter((l) => m.getLayer(l));
            const fs = ls.length ? m.queryRenderedFeatures(e.point, { layers: ls }) : [];
            const hay = fs.some((x) => (x.layer.id === 'pts' ? x.properties.ok : !!props.current.onZona));
            m.getCanvas().style.cursor = hay ? 'pointer' : '';
        });

        if (sincro) {
            mapas.current.add(m);
            m.on('move', () => {
                if (moviendo) return;
                moviendo = true;
                for (const x of mapas.current) if (x !== m) x.jumpTo({ center: m.getCenter(), zoom: m.getZoom() });
                moviendo = false;
            });
            m.on('moveend', () => {
                const ce = m.getCenter();
                vista.current = { center: [ce.lng, ce.lat], zoom: m.getZoom() };
            });
        }
        const ro = new ResizeObserver(() => m.resize());
        ro.observe(c);
        return () => {
            ro.disconnect();
            mapas.current.delete(m);
            mapa.current = null;
            m.remove();
        };
        // el mapa se crea una vez; los datos se cambian abajo
        // eslint-disable-next-line react-hooks/exhaustive-deps
    }, []);

    // Datos de las capas: se recalculan en cada render y solo se envían si cambiaron.
    useEffect(() => {
        const m = mapa.current;
        if (!m || !listo) return;
        const lv = o.nivel ?? ((i: Inmueble) => i.n);
        const modo = o.zonas ?? 'amenaza';
        const zf: Feature[] = [],
            et: Feature[] = [];
        for (const [id, z] of Object.entries(d.zonas)) {
            const fs = (z.geo?.features ?? []) as Feature[];
            const t: Trazo =
                modo === 'coro'
                    ? { fill: z.coro, fo: 1, line: '#7f1d1d66', lw: 1 }
                    : modo === 'estado'
                      ? ESTADO[o.niv?.[id] ?? 'ninguna']
                      : modo === 'plan'
                        ? o.fin?.has(id)
                            ? FIN
                            : NOFIN
                        : AMENAZA.media;
            const elegida = o.selz && zona === id;
            for (const g of fs) {
                if (g.geometry.type === 'LineString') {
                    zf.push({ ...g, properties: { zona: id, cauce: true } });
                    continue;
                }
                const nv = g.properties?.nivel === 'alta' ? 'alta' : 'media';
                if (modo !== 'amenaza' && nv === 'alta') continue;
                const s = modo === 'amenaza' ? AMENAZA[nv] : t;
                zf.push({
                    ...g,
                    properties: {
                        zona: id,
                        orden: nv === 'alta' ? 1 : 0,
                        fill: s.fill,
                        fo: s.fo,
                        line: elegida ? SEL : s.line,
                        lw: elegida ? 3 : s.lw,
                        dash: !!s.dash && !elegida,
                    },
                });
            }
            const ce = o.etq ? centro(fs) : null;
            if (ce) et.push(punto(ce[0], ce[1], { t: id }));
        }
        zf.sort((a, b) => Number(a.properties?.orden ?? 2) - Number(b.properties?.orden ?? 2));

        const pf: Feature[] = [];
        if (o.puntos || o.calor)
            for (const k of d.od ?? []) {
                const i = d.inm[k];
                if (!i || !tieneLL(i) || (o.solo && !o.solo(i, k))) continue;
                const ok = pasa(f, i);
                if (o.calor && !ok) continue;
                pf.push(
                    punto(i.lon, i.lat, {
                        k,
                        ok,
                        c: NIVEL[lv(i)],
                        mej: !!o.mejora?.(i),
                        w: (i.p / 100) ** 1.5,
                    }),
                );
            }
        const bf: Feature[] = o.calorBarrios
            ? (d.barrios ?? [])
                  .filter((b) => b.n != null && b.n >= 5 && b.pca != null)
                  .filter(tieneLL)
                  .map((b) => punto(b.lon, b.lat, { w: (b.pca ?? 0) / 100 }))
            : [];
        const ef: Feature[] = o.est ? (d.est ?? []).filter(tieneLL).map((e) => punto(e.lon, e.lat, { t: e.id })) : [];

        const poner = (id: string, fs: Feature[]) => {
            const txt = JSON.stringify(fs);
            if (ultimo.current[id] === txt) return;
            ultimo.current[id] = txt;
            void (m.getSource(id) as GeoJSONSource | undefined)?.setData(coleccion(fs));
        };
        poner('zonas', zf);
        poner('etq', et);
        poner('inm', pf);
        poner('barrios', bf);
        poner('est', ef);

        const r = o.r ?? 4;
        m.setLayoutProperty('pts', 'visibility', o.puntos ? 'visible' : 'none');
        m.setLayoutProperty('pts-sel', 'visibility', o.puntos ? 'visible' : 'none');
        m.setLayoutProperty('calor', 'visibility', o.calor ? 'visible' : 'none');
        m.setPaintProperty('pts', 'circle-radius', ['interpolate', ['linear'], ['zoom'], 11, r * 0.8, 16, r * 2]);
        m.setPaintProperty('pts-sel', 'circle-radius', ['interpolate', ['linear'], ['zoom'], 11, r * 1.4, 16, r * 3.2]);
        m.setFilter('pts-sel', ['==', ['get', 'k'], o.ubicar ?? sel ?? -1]);
    });

    return <div ref={caja} className="mapa-gl" role="region" aria-label={o.label} />;
}

let moviendo = false;

function capas(m: Mapa) {
    for (const id of ['zonas', 'etq', 'inm', 'barrios', 'est'])
        m.addSource(id, { type: 'geojson', data: coleccion([]) });
    const poligono: FilterSpecification = ['==', ['geometry-type'], 'Polygon'];
    m.addLayer({
        id: 'z-fill',
        type: 'fill',
        source: 'zonas',
        filter: poligono,
        paint: { 'fill-color': ['get', 'fill'], 'fill-opacity': ['get', 'fo'] },
    });
    const borde: LineLayerSpecification['paint'] = {
        'line-color': ['get', 'line'],
        'line-width': ['get', 'lw'],
    };
    m.addLayer({
        id: 'z-line',
        type: 'line',
        source: 'zonas',
        filter: ['all', poligono, ['!', ['get', 'dash']]],
        paint: borde,
    });
    m.addLayer({
        id: 'z-line-dash',
        type: 'line',
        source: 'zonas',
        filter: ['all', poligono, ['get', 'dash']],
        paint: { ...borde, 'line-dasharray': [3, 2] },
    });
    m.addLayer({
        id: 'cauce',
        type: 'line',
        source: 'zonas',
        filter: ['==', ['geometry-type'], 'LineString'],
        layout: { 'line-cap': 'round', 'line-join': 'round' },
        paint: { 'line-color': '#0284c7', 'line-width': ['interpolate', ['linear'], ['zoom'], 11, 2, 16, 4] },
    });
    const calor = (id: string, source: string, radio: number) =>
        m.addLayer({
            id,
            type: 'heatmap',
            source,
            paint: {
                'heatmap-weight': ['get', 'w'],
                'heatmap-radius': ['interpolate', ['exponential', 2], ['zoom'], 11, radio, 16, radio * 12],
                'heatmap-intensity': ['interpolate', ['linear'], ['zoom'], 11, 0.8, 16, 2],
                'heatmap-color': CALOR,
                'heatmap-opacity': 0.9,
            },
        });
    calor('calor', 'inm', 14);
    calor('calor-b', 'barrios', 40);
    m.addLayer({
        id: 'pts',
        type: 'circle',
        source: 'inm',
        paint: {
            'circle-color': ['get', 'c'],
            'circle-opacity': ['case', ['get', 'ok'], 1, 0.07],
            'circle-stroke-opacity': ['case', ['get', 'ok'], 1, 0.07],
            'circle-stroke-color': ['case', ['get', 'mej'], MEJORA, '#ffffff'],
            'circle-stroke-width': ['case', ['get', 'mej'], 2.5, 1],
        },
    });
    m.addLayer({
        id: 'pts-sel',
        type: 'circle',
        source: 'inm',
        filter: ['==', ['get', 'k'], -1],
        paint: { 'circle-color': ['get', 'c'], 'circle-stroke-color': SEL, 'circle-stroke-width': 3 },
    });
    m.addLayer({
        id: 'est',
        type: 'circle',
        source: 'est',
        paint: {
            'circle-color': '#0ea5e9',
            'circle-radius': 8,
            'circle-stroke-color': '#e0f2fe',
            'circle-stroke-width': 2,
        },
    });
    const texto = (id: string, source: string, tam: number, off: [number, number]) =>
        m.addLayer({
            id,
            type: 'symbol',
            source,
            layout: {
                'text-field': ['get', 't'],
                'text-font': LETRA,
                'text-size': tam,
                'text-offset': off,
                'text-allow-overlap': true,
            },
            paint: { 'text-color': SEL, 'text-halo-color': '#ffffff', 'text-halo-width': 2 },
        });
    texto('etq-t', 'etq', 13, [0, 0]);
    texto('est-t', 'est', 12, [0, 1.6]);
}

/** Botones de zoom (+, −, ver todo) del mapa abierto; la cortina mueve sus dos mapas a la vez. */
export function ZoomCtl() {
    const { d, mapas } = useEstado();
    const con = (fn: (m: Mapa) => void) => () => {
        const m = mapas.current.values().next().value;
        if (m) fn(m);
    };
    return (
        <div className="zoom" role="group" aria-label="Acercar o alejar el mapa">
            <button aria-label="Acercar" title="Acercar" onClick={con((m) => m.zoomIn({ animate: !quieto() }))}>
                +
            </button>
            <button aria-label="Alejar" title="Alejar" onClick={con((m) => m.zoomOut({ animate: !quieto() }))}>
                −
            </button>
            <button
                aria-label="Ver todo el territorio"
                title="Ver todo"
                onClick={con((m) => {
                    const b = limites(d);
                    if (b) m.fitBounds(b, { padding: MARGEN, animate: !quieto() });
                    else m.jumpTo({ center: CENTRO, zoom: 11.5 });
                })}
            >
                ⟲
            </button>
        </div>
    );
}
