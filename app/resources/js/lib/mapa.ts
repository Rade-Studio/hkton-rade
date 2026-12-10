import type { Feature, FeatureCollection, GeoJsonProperties } from 'geojson';

import type { Inmueble, Nivel, NivelClima, PanelDatos } from '../types/panel';
import { pasa, type Filtros } from './panel';

/** Colores de design/system.md (MapLibre no lee variables CSS). */
export const NIVEL: Record<Nivel, string> = {
    critico: '#991b1b',
    alto: '#ea580c',
    medio: '#f59e0b',
    bajo: '#0d9488',
};
export interface Trazo {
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
export const SEL = '#0f172a';

export type ModoZonas = 'amenaza' | 'coro' | 'estado' | 'plan';

export const coleccion = (features: Feature[]): FeatureCollection => ({ type: 'FeatureCollection', features });
const punto = (lon: number, lat: number, properties: GeoJsonProperties): Feature => ({
    type: 'Feature',
    properties,
    geometry: { type: 'Point', coordinates: [lon, lat] },
});
export const tieneLL = <T extends { lon?: number; lat?: number }>(x: T): x is T & { lon: number; lat: number } =>
    typeof x.lon === 'number' && typeof x.lat === 'number';

/** Encuadre [oeste, sur, este, norte] de todas las zonas (o de lo que traiga coordenadas). */
export function limites(d: PanelDatos): [number, number, number, number] | null {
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

/** Centro de la zona para su etiqueta: promedio del polígono de amenaza media. */
export function centro(f: Feature[]): number[] | null {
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

export interface OpcZonas {
    modo: ModoZonas;
    niv?: Record<string, NivelClima>;
    fin?: Set<string>;
    /** zona marcada (o '' si no se marca) */
    elegida: string;
    etq: boolean;
}

/** Polígonos y cauces de las zonas con su trazo, y las etiquetas; `omitidas` cuenta zonas sin geo. */
export function zonasFeatures(d: PanelDatos, o: OpcZonas): { zonas: Feature[]; etq: Feature[]; omitidas: number } {
    const zf: Feature[] = [],
        et: Feature[] = [];
    let omitidas = 0;
    for (const [id, z] of Object.entries(d.zonas)) {
        if (!z.geo?.features.length) omitidas++;
        const fs = (z.geo?.features ?? []) as Feature[];
        const t: Trazo =
            o.modo === 'coro'
                ? { fill: z.coro, fo: 1, line: '#7f1d1d66', lw: 1 }
                : o.modo === 'estado'
                  ? ESTADO[o.niv?.[id] ?? 'ninguna']
                  : o.modo === 'plan'
                    ? o.fin?.has(id)
                        ? FIN
                        : NOFIN
                    : AMENAZA.media;
        const elegida = o.elegida === id;
        for (const g of fs) {
            if (g.geometry.type === 'LineString') {
                zf.push({ ...g, properties: { zona: id, cauce: true } });
                continue;
            }
            const nv = g.properties?.nivel === 'alta' ? 'alta' : 'media';
            if (o.modo !== 'amenaza' && nv === 'alta') continue;
            const s = o.modo === 'amenaza' ? AMENAZA[nv] : t;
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
    return { zonas: zf, etq: et, omitidas };
}

export interface OpcPuntos {
    calor?: boolean;
    nivel?: (i: Inmueble) => Nivel;
    mejora?: (i: Inmueble) => boolean;
    solo?: (i: Inmueble, k: number) => boolean;
}

/** Viviendas en orden de prioridad; con calor solo las que pasan el filtro. `omitidas` cuenta las sin lon/lat. */
export function puntosFeatures(d: PanelDatos, f: Filtros, o: OpcPuntos): { features: Feature[]; omitidas: number } {
    const lv = o.nivel ?? ((i: Inmueble) => i.n);
    const features: Feature[] = [];
    let omitidas = 0;
    for (const k of d.od ?? []) {
        const i = d.inm[k];
        if (!i || (o.solo && !o.solo(i, k))) continue;
        if (!tieneLL(i)) {
            omitidas++;
            continue;
        }
        const ok = pasa(f, i);
        if (o.calor && !ok) continue;
        features.push(
            punto(i.lon, i.lat, { k, ok, n: lv(i), c: NIVEL[lv(i)], mej: !!o.mejora?.(i), w: (i.p / 100) ** 1.5 }),
        );
    }
    return { features, omitidas };
}

/** Calor por barrio: solo los publicados (5 o más viviendas) con centroide. */
export function barriosFeatures(d: PanelDatos): { features: Feature[]; omitidas: number } {
    const pub = (d.barrios ?? []).filter((b) => b.n != null && b.n >= 5 && b.pca != null);
    const con = pub.filter(tieneLL);
    return {
        features: con.map((b) => punto(b.lon, b.lat, { w: (b.pca ?? 0) / 100 })),
        omitidas: pub.length - con.length,
    };
}

export function estFeatures(d: PanelDatos): { features: Feature[]; omitidas: number } {
    const est = d.est ?? [];
    const con = est.filter(tieneLL);
    return { features: con.map((e) => punto(e.lon, e.lat, { t: e.id })), omitidas: est.length - con.length };
}
