import { describe, expect, test } from 'vite-plus/test';

import { CLAVE_PLAN, guardarPlanReducida, leerPlanReducida } from './preferencia';

const memoria = () => {
    const m = new Map<string, string>();
    return { getItem: (k: string) => m.get(k) ?? null, setItem: (k: string, v: string) => void m.set(k, v), m };
};
const roto = {
    getItem: () => {
        throw new Error('bloqueado');
    },
    setItem: () => {
        throw new Error('lleno');
    },
};

describe('elección reducir / ampliar de la hoja Plan', () => {
    test('se guarda y se lee en plancha.plan-reducida', () => {
        const a = memoria();
        expect(leerPlanReducida(a)).toBe(false);
        guardarPlanReducida(a, true);
        expect(a.m.get(CLAVE_PLAN)).toBe('1');
        expect(CLAVE_PLAN).toBe('plancha.plan-reducida');
        expect(leerPlanReducida(a)).toBe(true);
        guardarPlanReducida(a, false);
        expect(leerPlanReducida(a)).toBe(false);
    });
    test('sin almacenamiento o con error queda ampliada y no falla', () => {
        expect(leerPlanReducida(null)).toBe(false);
        expect(leerPlanReducida(roto)).toBe(false);
        expect(() => guardarPlanReducida(roto, true)).not.toThrow();
        expect(() => guardarPlanReducida(null, true)).not.toThrow();
    });
});
