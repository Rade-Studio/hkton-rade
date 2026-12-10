import { describe, expect, test } from 'vite-plus/test';

import {
    abiertosAlAprobar,
    abiertosIniciales,
    alternarPlan,
    columnasPlan,
    contarPlanes,
    todosLosPlanes,
    nombreParte,
    parteConTecla,
    PARTES,
    recientes,
    textoEnPlan,
} from './planes';

describe('partes de la hoja Plan', () => {
    test('tres partes en orden, con la cuenta de planes en «Planes aprobados»', () => {
        expect(PARTES).toEqual(['planear', 'aprobados', 'completo']);
        expect(nombreParte('planear', 3)).toBe('Planear');
        expect(nombreParte('aprobados', 3)).toBe('Planes aprobados (3)');
        expect(nombreParte('aprobados', null)).toBe('Planes aprobados');
        expect(nombreParte('completo', 0)).toBe('Plan completo');
    });
    test('las flechas, Inicio y Fin mueven la parte activa y dan la vuelta', () => {
        expect(parteConTecla('planear', 'ArrowRight')).toBe('aprobados');
        expect(parteConTecla('completo', 'ArrowRight')).toBe('planear');
        expect(parteConTecla('planear', 'ArrowLeft')).toBe('completo');
        expect(parteConTecla('aprobados', 'Home')).toBe('planear');
        expect(parteConTecla('planear', 'End')).toBe('completo');
        expect(parteConTecla('planear', 'Enter')).toBeNull();
    });
});

describe('planes aprobados', () => {
    test('cuenta las decisiones y no cuenta nada mientras cargan o si fallaron', () => {
        expect(contarPlanes({ decisiones: [{ id: 1 }, { id: 2 }] })).toBe(2);
        expect(contarPlanes(undefined)).toBeNull();
        expect(contarPlanes(null)).toBeNull();
    });
    test('del más nuevo al más viejo sin cambiar la lista original', () => {
        const xs = [{ id: 1 }, { id: 3 }, { id: 2 }];
        expect(recientes(xs).map((x) => x.id)).toEqual([3, 2, 1]);
        expect(xs.map((x) => x.id)).toEqual([1, 3, 2]);
    });
});

describe('zonas que ya están en un plan', () => {
    test('dice cuántas no entran en el cálculo y cuántas quedan', () => {
        expect(textoEnPlan({ en_plan: [{}, {}], sin_plan: 10 })).toBe(
            '2 zonas ya están en un plan y no entran en el cálculo. Quedan 10 sin plan.',
        );
        expect(textoEnPlan({ en_plan: [{}], sin_plan: 1 })).toBe(
            '1 zona ya está en un plan y no entra en el cálculo. Queda 1 sin plan.',
        );
        expect(textoEnPlan({ en_plan: [], sin_plan: 12 })).toBe('Ninguna zona está en un plan todavía.');
        expect(textoEnPlan({ en_plan: [{}, {}] })).toBe('2 zonas ya están en un plan y no entran en el cálculo.');
    });
    test('sin los campos nuevos no dice nada', () => {
        expect(textoEnPlan({})).toBeNull();
    });
});

describe('columnasPlan', () => {
    test('dos columnas con la hoja amplia desde 1280 px, también a 1366', () => {
        expect(columnasPlan(1280, true)).toBe(2);
        expect(columnasPlan(1366, true)).toBe(2);
        expect(columnasPlan(1920, true)).toBe(2);
    });
    test('una columna con la hoja reducida o bajo 1280 px', () => {
        expect(columnasPlan(1366, false)).toBe(1);
        expect(columnasPlan(1279, true)).toBe(1);
    });
});

describe('acordeón de planes aprobados (S3)', () => {
    test('abre por defecto el plan más nuevo; con uno solo, ese', () => {
        expect([...abiertosIniciales([3, 7, 5])]).toEqual([7]);
        expect([...abiertosIniciales([4])]).toEqual([4]);
        expect(abiertosIniciales([]).size).toBe(0);
    });
    test('al aprobar uno nuevo, queda abierto solo ese', () => {
        // Al aprobar, queda abierto solo el plan nuevo: los anteriores se cierran para no alargar la lista.
        expect([...abiertosAlAprobar(new Set([2]), 9)]).toEqual([9]);
    });
    test('alternar abre y cierra sin tocar el conjunto recibido', () => {
        const a = new Set([1]);
        expect([...alternarPlan(a, 1)]).toEqual([]);
        expect([...alternarPlan(a, 2)].sort((x, y) => x - y)).toEqual([1, 2]);
        expect([...a]).toEqual([1]);
    });
    test('abrir todos y cerrar todos', () => {
        expect([...todosLosPlanes([1, 2, 3], true)]).toEqual([1, 2, 3]);
        expect(todosLosPlanes([1, 2, 3], false).size).toBe(0);
    });
});
