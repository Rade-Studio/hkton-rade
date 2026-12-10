import {
    AttributionControl,
    Map as MapaGL,
    type ExpressionSpecification,
    type FilterSpecification,
    type GeoJSONSource,
    type LineLayerSpecification,
    type Map as Mapa,
    type MapGeoJSONFeature,
    Marker,
    type StyleSpecification,
    setWorkerUrl,
} from 'maplibre-gl';
import trabajador from 'maplibre-gl/dist/maplibre-gl-worker.mjs?worker&url';
import 'maplibre-gl/dist/maplibre-gl.css';
import type { Feature } from 'geojson';
import { useEffect, useMemo, useRef, useState } from 'react';

import {
    barriosFeatures,
    coleccion,
    estFeatures,
    limites,
    puntosFeatures,
    SEL,
    tieneLL,
    zonasFeatures,
} from '../../lib/mapa';
import type { Inmueble, Nivel, NivelClima } from '../../types/panel';
import {
    ENCUADRE,
    capasPlancha,
    marcasEstaciones,
    pintarCalor,
    pintarPlancha,
    repintarBase,
    rotulosZonas,
} from '../../lib/plancha/capas';
import { CLIMA_PL, PL } from '../../lib/plancha/mapa';
import { useEstado } from './estado';

/*
 * Modo opcional `estilo="plancha"` (design/plancha, S2): repinta la base positron con los tokens,
 * zonas con tramas `fill-pattern`, calor por zona desenfocado con halo verde, puntos de radio fijo,
 * rótulos Barlow y estaciones en triángulo. Props de ese modo:
 * - `modo`: 'riesgo' (tramas y calor por puntaje) o 'clima' (sin tramas, borde por nivel de `climaZona`).
 * - `climaZona`: nivel de clima por zona (lo calcula el motor).
 * - `calorZonas`: puntaje medio por zona (`mp`) para el calor; sin él no hay calor.
 * - `estacionesMm`: lluvia de 24 h por estación; si viene, se dibujan las estaciones con «Nombre · N mm».
 * La cámara del diseño (volarA, acercar, escalaBarra) está en lib/plancha/capas.ts.
 */

// El bundle no trae el worker junto al módulo: Vite lo empaqueta aparte y le damos su URL.
setWorkerUrl(trabajador);

/** Mapa base vectorial de OpenFreeMap: sin claves (S3). */
const ESTILO = 'https://tiles.openfreemap.org/styles/positron';
const ATRIBUCION =
    '<a href="https://www.openstreetmap.org/copyright" target="_blank" rel="noopener">© OpenStreetMap</a> · <a href="https://openfreemap.org" target="_blank" rel="noopener">OpenFreeMap</a>';
/** Barranquilla, por si los datos no traen coordenadas */
const CENTRO: [number, number] = [-74.8, 10.96];
const LETRA = ['Noto Sans Bold'];

const MEJORA = '#059669';
/** Si el mapa base no responde en este tiempo, se dibuja sin él. */
const ESPERA_BASE = 6000;
/** Estilo local sin fuentes remotas: solo el fondo de design/system.md (--color-fondo). */
const estiloLocal = (fondo: string): StyleSpecification => ({
    version: 8,
    sources: {},
    layers: [{ id: 'fondo', type: 'background', paint: { 'background-color': fondo } }],
});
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
    /** aspecto «Plancha del POT»; ver el comentario de arriba */
    estilo?: 'plancha';
    modo?: 'riesgo' | 'clima';
    climaZona?: Record<string, NivelClima>;
    calorZonas?: Record<string, number>;
    estacionesMm?: Record<string, number>;
}

const quieto = () => matchMedia('(prefers-reduced-motion: reduce)').matches;
const MARGEN = 28;
const vacio = { features: [] as Feature[], omitidas: 0 };

/** Mapa MapLibre sobre OpenFreeMap: zonas, cauces, viviendas, calor, estaciones y etiquetas. */
export function MapaBase(o: Props) {
    const { d, f, sel, zona, vista, mapas } = useEstado();
    const caja = useRef<HTMLDivElement>(null);
    const mapa = useRef<Mapa | null>(null);
    const [listo, setListo] = useState(false);
    /** sin mapa base (OpenFreeMap no respondió): estilo local */
    const [local, setLocal] = useState(false);
    /** el navegador no pudo abrir el mapa (sin WebGL) */
    const [fallo, setFallo] = useState(false);
    const props = useRef(o);
    props.current = o;
    const avisado = useRef(false);

    useEffect(() => {
        const c = caja.current;
        if (!c) return;
        const sincro = props.current.ubicar == null;
        const i = props.current.ubicar != null ? d.inm[props.current.ubicar] : undefined;
        const caja0 = limites(d);
        let m: Mapa;
        try {
            m = new MapaGL({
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
                        ? {
                              bounds: caja0,
                              fitBoundsOptions: { padding: props.current.estilo === 'plancha' ? ENCUADRE : MARGEN },
                          }
                        : { center: CENTRO, zoom: 11.5 }),
            });
        } catch (e) {
            console.warn('No se pudo abrir el mapa (WebGL no disponible):', e);
            setFallo(true);
            return;
        }
        m.touchZoomRotate.disableRotation();
        m.keyboard.disableRotation();
        // En la plancha la barra ya dice «Base: OpenStreetMap»: el crédito completo queda plegado en la «i».
        const pl0 = props.current.estilo === 'plancha';
        m.addControl(new AttributionControl({ customAttribution: ATRIBUCION, compact: pl0 || undefined }));
        if (pl0)
            m.once('load', () =>
                c.querySelector('.maplibregl-ctrl-attrib')?.classList.remove('maplibregl-compact-show'),
            );
        m.getCanvas().setAttribute('aria-label', props.current.label);
        mapa.current = m;

        let montado = false,
            cayo = false;
        const montar = (sinBase: boolean) => {
            if (montado) return;
            montado = true;
            clearTimeout(espera);
            capas(m, sinBase);
            if (props.current.estilo === 'plancha') {
                if (!sinBase) repintarBase(m);
                capasPlancha(m, caja0);
            }
            setLocal(sinBase);
            setListo(true);
        };
        // Si OpenFreeMap falla o tarda, las capas propias se dibujan sobre un fondo local.
        const caer = () => {
            if (montado || cayo) return;
            cayo = true;
            clearTimeout(espera);
            m.once('style.load', () => montar(true));
            m.setStyle(estiloLocal(props.current.estilo === 'plancha' ? PL.plano : '#f8fafc'));
        };
        const espera = setTimeout(caer, ESPERA_BASE);
        m.on('load', () => {
            if (!cayo) montar(false);
        });
        m.on('error', (e) => {
            if (!montado) caer();
            else console.warn('Mapa base:', e.error?.message ?? e);
        });

        const interactivas = ['pts', 'pl-pts', 'z-fill'];
        const esPunto = (x: MapGeoJSONFeature) => x.layer.id === 'pts' || x.layer.id === 'pl-pts';
        m.on('click', (e) => {
            const fs = m.queryRenderedFeatures(e.point, { layers: interactivas.filter((l) => m.getLayer(l)) });
            const p = fs.find((x: MapGeoJSONFeature) => esPunto(x) && x.properties.ok);
            if (p) return props.current.onPunto?.(Number(p.properties.k));
            const z = fs.find((x: MapGeoJSONFeature) => x.layer.id === 'z-fill');
            if (z) props.current.onZona?.(String(z.properties.zona));
        });
        m.on('mousemove', (e) => {
            const ls = interactivas.filter((l) => m.getLayer(l));
            const fs = ls.length ? m.queryRenderedFeatures(e.point, { layers: ls }) : [];
            const hay = fs.some((x) => (esPunto(x) ? x.properties.ok : !!props.current.onZona));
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
            clearTimeout(espera);
            ro.disconnect();
            mapas.current.delete(m);
            mapa.current = null;
            m.remove();
        };
        // el mapa se crea una vez; los datos se cambian abajo
        // eslint-disable-next-line react-hooks/exhaustive-deps
    }, []);

    // Colecciones memoizadas por sus entradas reales: mover la cortina no las reconstruye.
    const pl = o.estilo === 'plancha';
    // la plancha necesita los polígonos alta/media de cada zona: siempre en modo amenaza
    const modo = pl ? 'amenaza' : (o.zonas ?? 'amenaza');
    const elegida = o.selz ? zona : '';
    const etq = !!o.etq;
    const zs = useMemo(
        () => zonasFeatures(d, { modo, niv: o.niv, fin: o.fin, elegida, etq }),
        [d, modo, o.niv, o.fin, elegida, etq],
    );
    const conPuntos = !!(o.puntos || o.calor);
    const ps = useMemo(
        () =>
            conPuntos
                ? puntosFeatures(d, f, { calor: o.calor, nivel: o.nivel, mejora: o.mejora, solo: o.solo })
                : vacio,
        [d, f, conPuntos, o.calor, o.nivel, o.mejora, o.solo],
    );
    const bs = useMemo(() => (o.calorBarrios ? barriosFeatures(d) : vacio), [d, o.calorBarrios]);
    const es = useMemo(() => (o.est ? estFeatures(d) : vacio), [d, o.est]);

    useEffect(() => {
        const n = ps.omitidas + bs.omitidas + es.omitidas + zs.omitidas;
        if (n && !avisado.current) {
            avisado.current = true;
            console.warn(`Mapa «${props.current.label}»: ${n} elementos sin coordenadas no se dibujan.`);
        }
    }, [zs, ps, bs, es]);

    const poner = (id: string, fs: Feature[]) => {
        const m = mapa.current;
        if (!m || !listo) return;
        void (m.getSource(id) as GeoJSONSource | undefined)?.setData(coleccion(fs));
    };
    useEffect(() => poner('zonas', zs.zonas), [listo, zs]);
    useEffect(() => poner('etq', zs.etq), [listo, zs]);
    useEffect(() => poner('inm', ps.features), [listo, ps]);
    useEffect(() => poner('barrios', bs.features), [listo, bs]);
    useEffect(() => poner('est', es.features), [listo, es]);

    // Sin mapa base no hay glifos: etiquetas de zonas y estaciones como marcadores HTML.
    useEffect(() => {
        const m = mapa.current;
        if (!m || !listo || !local || pl) return;
        const ms = [
            ...zs.etq.map((x) => etiqueta(x, 'mapa-etq')),
            ...es.features.map((x) => etiqueta(x, 'mapa-etq est')),
        ].map((x) => x.addTo(m));
        return () => ms.forEach((x) => x.remove());
    }, [listo, local, pl, zs, es]);

    const r = o.r ?? 4;
    const ubicar = o.ubicar;
    useEffect(() => {
        const m = mapa.current;
        if (!m || !listo) return;
        const ver = (id: string, si: boolean | undefined) =>
            m.setLayoutProperty(id, 'visibility', si ? 'visible' : 'none');
        ver('pts', o.puntos && !pl);
        ver('pts-sel', o.puntos && !pl);
        ver('calor', o.calor && !pl);
        if (pl) {
            ver('pl-pts', o.puntos);
            ver('pl-pts-sel', o.puntos);
        }
        m.setPaintProperty('pts', 'circle-radius', ['interpolate', ['linear'], ['zoom'], 11, r * 0.8, 16, r * 2]);
        m.setPaintProperty('pts-sel', 'circle-radius', ['interpolate', ['linear'], ['zoom'], 11, r * 1.4, 16, r * 3.2]);
        m.setFilter('pts-sel', ['==', ['get', 'k'], ubicar ?? sel ?? -1]);
    }, [listo, pl, o.puntos, o.calor, r, ubicar, sel]);

    const modoPl = o.modo ?? 'riesgo';
    useEffect(() => {
        const m = mapa.current;
        if (!m || !listo || !pl) return;
        // las capas propias de la plancha reemplazan a las de siempre; z-fill queda invisible para los clics
        for (const id of ['z-line', 'z-line-dash', 'cauce', 'calor-b', 'est', 'etq-t', 'est-t'])
            if (m.getLayer(id)) m.setLayoutProperty(id, 'visibility', 'none');
        m.setPaintProperty('z-fill', 'fill-opacity', 0);
        pintarPlancha(m, { modo: modoPl, elegida, climaZona: o.climaZona, sel: ubicar ?? sel ?? -1 });
    }, [listo, pl, modoPl, elegida, o.climaZona, ubicar, sel]);

    useEffect(() => {
        const m = mapa.current;
        const caja0 = limites(d);
        if (!m || !listo || !pl || !caja0) return;
        m.setLayoutProperty('pl-calor', 'visibility', o.calorZonas ? 'visible' : 'none');
        if (!o.calorZonas) return;
        const cz = o.climaZona;
        pintarCalor(
            m,
            d,
            caja0,
            o.calorZonas,
            modoPl === 'clima' ? (z) => CLIMA_PL[cz?.[z] ?? 'sin_datos'] : undefined,
        );
    }, [listo, pl, d, o.calorZonas, o.climaZona, modoPl]);

    const mm = o.estacionesMm;
    useEffect(() => {
        const m = mapa.current;
        if (!m || !listo || !pl) return;
        const ms = [...rotulosZonas(d), ...(mm ? marcasEstaciones(d, mm) : [])].map((x) => x.addTo(m));
        return () => ms.forEach((x) => x.remove());
    }, [listo, pl, d, mm]);

    // El ubicador sigue a la vivienda elegida aunque el mapa ya esté abierto.
    useEffect(() => {
        const m = mapa.current;
        const i = ubicar != null ? d.inm[ubicar] : undefined;
        if (m && i && tieneLL(i)) m.jumpTo({ center: [i.lon, i.lat], zoom: 16 });
    }, [ubicar, d]);

    return (
        <>
            <div ref={caja} className="mapa-gl" role="region" aria-label={o.label} />
            {fallo && (
                <div className="mapa-fallo" role="status">
                    Este navegador no puede mostrar el mapa (necesita WebGL). El resto de la sección sigue disponible.
                </div>
            )}
            {local && (
                <p className="mapa-nota" role="status">
                    Mapa base no disponible: se muestran solo las zonas y viviendas
                </p>
            )}
        </>
    );
}

function etiqueta(x: Feature, clase: string): Marker {
    const el = document.createElement('span');
    el.className = clase;
    el.textContent = String(x.properties?.t ?? '');
    const [lon, lat] = (x.geometry as { coordinates: number[] }).coordinates;
    return new Marker({ element: el }).setLngLat([lon, lat]);
}

let moviendo = false;

function capas(m: Mapa, local: boolean) {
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
    // sin mapa base no hay glifos: las etiquetas van como marcadores HTML
    if (local) return;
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
