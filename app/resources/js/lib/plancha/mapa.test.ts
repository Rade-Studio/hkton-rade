import { describe, expect, test } from 'vite-plus/test';

import {
    ajusteBase,
    anchoPanel,
    calorColor,
    casco,
    curva,
    escala,
    horaCorta,
    metrosPorPx,
    ZOOM_BOTON,
    ZOOM_PASOS,
    zoomDePaso,
} from './mapa';

describe('calorColor', () => {
    test('recorre la rampa de 48 a 63 y se satura fuera de ella', () => {
        expect(calorColor(48)).toBe('rgb(94,168,106)');
        expect(calorColor(40)).toBe('rgb(94,168,106)');
        expect(calorColor(53)).toBe('rgb(226,196,92)');
        expect(calorColor(58)).toBe('rgb(236,138,60)');
        expect(calorColor(63)).toBe('rgb(207,52,46)');
        expect(calorColor(90)).toBe('rgb(207,52,46)');
        expect(calorColor(50.5)).toBe('rgb(160,182,99)');
        // Con el rango real de los datos (menor → mayor) el extremo alto queda rojo.
        expect(calorColor(21, 21, 31)).toBe('rgb(94,168,106)');
        expect(calorColor(31, 21, 31)).toBe('rgb(207,52,46)');
    });
});

describe('escala', () => {
    test('elige el mayor valor redondo que cabe en 94 px', () => {
        expect(escala(10)).toEqual({ px: 50, etiqueta: '500 m' });
        expect(escala(20)).toEqual({ px: 50, etiqueta: '1 km' });
        expect(escala(25)).toEqual({ px: 80, etiqueta: '2 km' });
        expect(escala(1)).toEqual({ px: 50, etiqueta: '50 m' });
        expect(escala(100)).toEqual({ px: 50, etiqueta: '5 km' });
    });
    test('si ni 50 m caben, queda en 50 m', () => {
        expect(escala(0.5)).toEqual({ px: 100, etiqueta: '50 m' });
    });
    test('2,5 km con coma decimal', () => {
        expect(escala(27).etiqueta).toBe('2,5 km');
    });
    test('metros por píxel en el ecuador a zoom 0', () => {
        expect(metrosPorPx(0, 0)).toBeCloseTo(78271.5, 0);
    });
});

describe('zoom', () => {
    test('cinco pasos ×1, 1,6, 2,6, 4 y 6 sobre el encuadre', () => {
        expect(ZOOM_PASOS).toEqual([0, 0.68, 1.38, 2, 2.58]);
        expect(zoomDePaso(11, 2)).toBeCloseTo(12.38);
        expect(zoomDePaso(11, 9)).toBeCloseTo(13.58);
        expect(2 ** ZOOM_BOTON).toBeCloseTo(1.6);
    });
    test('curva cubic-bezier(.2,0,0,1)', () => {
        expect(curva(0)).toBe(0);
        expect(curva(1)).toBe(1);
        expect(curva(0.5)).toBeGreaterThan(0.8);
    });
});

describe('casco y base', () => {
    test('casco convexo agrandado ×1.06 desde su centro', () => {
        const h = casco([
            [0, 0],
            [2, 0],
            [2, 2],
            [0, 2],
            [1, 1],
        ]);
        expect(h).toHaveLength(4);
        expect(h[0][0]).toBeCloseTo(-0.06);
        expect(h[0][1]).toBeCloseTo(-0.06);
    });
    test('pinta agua y plano, oculta escudos y rótulos', () => {
        expect(ajusteBase('water')).toEqual({ 'fill-color': '#cbdde6' });
        expect(ajusteBase('background')).toEqual({ 'background-color': '#f3f3f0' });
        expect(ajusteBase('highway-shield-non-us')).toBeNull();
        expect(ajusteBase('label_city')).toBeNull();
        expect(ajusteBase('highway_major_inner')).toMatchObject({ 'line-color': '#97978f' });
        expect(ajusteBase('water_name_point_label')).toMatchObject({ 'text-color': '#4a7387' });
        expect(ajusteBase('railway')).toBeUndefined();
    });
});

describe('horaCorta', () => {
    test('da «día mes · hora» como la maqueta', () => {
        expect(horaCorta('2026-09-20 13:00')).toBe('20 sep · 13:00');
        expect(horaCorta('2026-12-09T07:00:00')).toBe('9 dic · 07:00');
    });
    test('deja igual un texto que no es fecha', () => {
        expect(horaCorta('')).toBe('');
    });
});

describe('anchoPanel', () => {
    test('ocupa el 48 % del ancho entre 560 y 820 px desde 1100 px', () => {
        expect(anchoPanel(1440)).toBe(691);
        expect(anchoPanel(1100)).toBe(560);
        expect(anchoPanel(2000)).toBe(820);
    });
    test('bajo 1100 px queda en 560 px sin tapar el rótulo y deja 160 px de mapa', () => {
        expect(anchoPanel(1024)).toBe(560);
        expect(anchoPanel(720)).toBe(424);
    });
    test('la hoja Plan ampliada ocupa todo el ancho junto a las pestañas desde 1280 px', () => {
        expect(anchoPanel(1280, true)).toBe(1128);
        expect(anchoPanel(1366, true)).toBe(1214);
        expect(anchoPanel(1440, true)).toBe(1288);
        expect(anchoPanel(1920, true)).toBe(1768);
        expect(anchoPanel(1279, true)).toBe(anchoPanel(1279));
    });
});
