import { describe, expect, test } from 'vite-plus/test';

import type { Inmueble, PanelDatos, Zona } from '../types/panel';
import { barriosFeatures, estFeatures, limites, puntosFeatures, zonasFeatures } from './mapa';
import { SIN_FILTROS } from './panel';

const zona = (geo?: Zona['geo']) => ({ coro: '#abcdef', geo }) as Zona;
const poligono = (nivel: 'alta' | 'media', c: number[][]) => ({
    type: 'Feature' as const,
    properties: { elemento: 'zona' as const, nivel },
    geometry: { type: 'Polygon' as const, coordinates: [c] },
});
const cauce = {
    type: 'Feature' as const,
    properties: { elemento: 'cauce' as const },
    geometry: {
        type: 'LineString' as const,
        coordinates: [
            [-74.9, 10.9],
            [-74.7, 11.1],
        ],
    },
};
const media = poligono('media', [
    [-74.8, 10.9],
    [-74.7, 10.9],
    [-74.7, 11],
    [-74.8, 10.9],
]);
const alta = poligono('alta', [
    [-74.79, 10.91],
    [-74.78, 10.91],
    [-74.78, 10.92],
    [-74.79, 10.91],
]);
const inm = (o: Partial<Inmueble>) =>
    ({ n: 'alto', p: 80, z: 'Z1', t: 'inundacion', b: 'B', l: 'L', ...o }) as Inmueble;

const datos = (o: Partial<PanelDatos> = {}): PanelDatos =>
    ({
        zonas: {
            Z1: zona({ type: 'FeatureCollection', features: [media, alta, cauce] }),
            Z2: zona(),
        },
        inm: [inm({ lon: -74.75, lat: 10.95 }), inm({}), inm({ lon: -74.76, lat: 10.96, z: 'Z2', n: 'critico' })],
        od: [0, 1, 2],
        barrios: [],
        est: [],
        ...o,
    }) as PanelDatos;

describe('limites', () => {
    test('encuadra todos los polígonos y cauces', () => {
        expect(limites(datos())).toEqual([-74.9, 10.9, -74.7, 11.1]);
    });

    test('sin geo usa viviendas y barrios con coordenadas', () => {
        const d = datos({ zonas: { Z2: zona() } });
        expect(limites(d)).toEqual([-74.76, 10.95, -74.75, 10.96]);
    });

    test('sin nada con coordenadas no hay encuadre', () => {
        expect(limites(datos({ zonas: {}, inm: [] }))).toBeNull();
    });
});

describe('zonasFeatures', () => {
    test('en amenaza dibuja alta encima de media, el cauce y cuenta las zonas sin geo', () => {
        const r = zonasFeatures(datos(), { modo: 'amenaza', elegida: '', etq: true });
        expect(r.zonas.map((f) => f.properties?.orden ?? 'cauce')).toEqual([0, 1, 'cauce']);
        expect(r.zonas[0].properties?.fill).toBe('#fb923c');
        expect(r.etq).toHaveLength(1);
        expect(r.etq[0].properties).toEqual({ t: 'Z1' });
        expect(r.omitidas).toBe(1);
    });

    test('otros modos omiten la amenaza alta y la zona elegida se marca', () => {
        const r = zonasFeatures(datos(), { modo: 'estado', niv: { Z1: 'alerta' }, elegida: 'Z1', etq: false });
        const p = r.zonas.filter((f) => f.geometry.type === 'Polygon');
        expect(p).toHaveLength(1);
        expect(p[0].properties).toMatchObject({ fill: '#991b1b', line: '#0f172a', lw: 3, dash: false });
        expect(r.etq).toEqual([]);
    });

    test('plan pinta financiadas y no financiadas', () => {
        const fin = zonasFeatures(datos(), { modo: 'plan', fin: new Set(['Z1']), elegida: '', etq: false });
        const no = zonasFeatures(datos(), { modo: 'plan', fin: new Set(), elegida: '', etq: false });
        expect(fin.zonas[0].properties?.fill).toBe('#059669');
        expect(no.zonas[0].properties).toMatchObject({ fill: '#94a3b8', dash: true });
    });
});

describe('puntosFeatures', () => {
    test('omite y cuenta viviendas sin lon/lat; marca las que no pasan el filtro', () => {
        const r = puntosFeatures(datos(), { ...SIN_FILTROS, z: 'Z1' }, {});
        expect(r.omitidas).toBe(1);
        expect(r.features.map((f) => [f.properties?.k, f.properties?.ok])).toEqual([
            [0, true],
            [2, false],
        ]);
        expect(r.features[1].properties?.c).toBe('#991b1b');
    });

    test('el calor deja fuera lo filtrado; nivel, mejora y solo se respetan', () => {
        expect(puntosFeatures(datos(), { ...SIN_FILTROS, z: 'Z1' }, { calor: true }).features).toHaveLength(1);
        const r = puntosFeatures(datos(), SIN_FILTROS, {
            nivel: () => 'bajo',
            mejora: () => true,
            solo: (_i, k) => k === 2,
        });
        expect(r.features).toHaveLength(1);
        expect(r.features[0].properties).toMatchObject({ k: 2, c: '#0d9488', mej: true });
        expect(r.omitidas).toBe(0);
    });
});

describe('barriosFeatures y estFeatures', () => {
    test('solo barrios publicados (5 o más) con centroide; cuenta los publicados sin él', () => {
        const d = datos({
            barrios: [
                { b: 'A', n: 9, pca: 50, z: [], loc: null, lon: -74.8, lat: 10.9 },
                { b: 'B', n: null, pca: null, z: [], loc: null, lon: -74.8, lat: 10.9 },
                { b: 'C', n: 7, pca: 10, z: [], loc: null },
            ],
        });
        const r = barriosFeatures(d);
        expect(r.features.map((f) => f.properties?.w)).toEqual([0.5]);
        expect(r.omitidas).toBe(1);
    });

    test('estaciones con coordenadas', () => {
        const d = datos({
            est: [
                { id: 'E1', nom: 'a', x: 0, y: 0, lon: -74.8, lat: 10.9 },
                { id: 'E2', nom: 'b', x: 0, y: 0 },
            ],
        });
        expect(estFeatures(d)).toMatchObject({ features: [{ properties: { t: 'E1' } }], omitidas: 1 });
    });
});
