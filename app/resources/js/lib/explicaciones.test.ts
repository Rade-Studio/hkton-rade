import { afterEach, describe, expect, test, vi } from 'vite-plus/test';

import {
    aprobables,
    aprobarExplicacion,
    ESTADOS_EXPLICACION,
    esperaMs,
    explicacionVivienda,
    generarExplicaciones,
    listaParaAprobar,
    pasoAprobacion,
    progresoGeneracion,
    resumenAprobacion,
    textoDe,
} from './explicaciones';

afterEach(() => vi.unstubAllGlobals());

const resp = (status: number, body: unknown) =>
    vi.fn().mockImplementation(async () => new Response(JSON.stringify(body), { status }));

describe('progreso de la generación', () => {
    test('cuenta generadas, plantillas y pendientes', () => {
        expect(
            progresoGeneracion(
                [
                    { clave: 'a', estado: 'generada' },
                    { clave: 'b', estado: 'plantilla' },
                    { clave: 'c', estado: 'generada' },
                ],
                3,
            ),
        ).toBe('3 de 6 combinaciones listas: 2 con IA y 1 con la plantilla fija. Quedan 3 pendientes.');
    });
    test('sin pendientes lo dice', () => {
        expect(progresoGeneracion([{ clave: 'a', estado: 'generada' }], 0)).toBe(
            '1 de 1 combinación lista: 1 con IA y 0 con la plantilla fija. No queda ninguna pendiente.',
        );
    });
    test('las que el servidor marca pendiente no cuentan como listas', () => {
        expect(progresoGeneracion([{ clave: 'a', estado: 'pendiente' }], 1)).toBe(
            '0 de 1 combinación lista: 0 con IA y 0 con la plantilla fija. Queda 1 pendiente.',
        );
    });
});

describe('rótulos', () => {
    test('estados y origen', () => {
        expect(ESTADOS_EXPLICACION).toEqual({ borrador: 'Borrador', aprobada: 'Aprobada', retirada: 'Retirada' });
        expect(textoDe({ texto_de: 'ia', motivo_plantilla: null })).toBe('Texto de la IA');
        expect(textoDe({ texto_de: 'plantilla', motivo_plantilla: 'La IA no respondió' })).toBe(
            'Plantilla fija: La IA no respondió',
        );
    });
});

describe('aprobar', () => {
    const L = [
        { id: 1, estado: 'borrador' as const },
        { id: 2, estado: 'aprobada' as const },
        { id: 3, estado: 'retirada' as const },
        { id: 4, estado: 'borrador' as const },
    ];
    test('solo un borrador se puede aprobar', () => {
        expect(L.map(listaParaAprobar)).toEqual([true, false, false, true]);
    });
    test('las revisadas: solo las marcadas que siguen en borrador, en el orden de la lista', () => {
        expect(aprobables(L, new Set([4, 2, 1, 3, 99]))).toEqual([1, 4]);
        expect(aprobables(L, new Set())).toEqual([]);
    });
    test('resumen de lo aprobado y lo que falló', () => {
        expect(resumenAprobacion(['a|b|c', 'd|e|f'], [])).toBe('Se aprobaron 2 explicaciones.');
        expect(resumenAprobacion(['a'], [{ clave: 'x', motivo: 'Sin permiso.' }])).toBe(
            'Se aprobó 1 explicación. No se pudo aprobar 1: x (Sin permiso.).',
        );
        expect(
            resumenAprobacion(
                [],
                [
                    { clave: 'x', motivo: 'm' },
                    { clave: 'y', motivo: 'n' },
                ],
            ),
        ).toBe('Se aprobaron 0 explicaciones. No se pudieron aprobar 2: x (m); y (n).');
    });
});

describe('límite de 2 por minuto', () => {
    test('con menos de dos envíos en el último minuto no espera', () => {
        expect(esperaMs([], 1000)).toBe(0);
        expect(esperaMs([0], 1000)).toBe(0);
        expect(esperaMs([0, 10_000], 70_001)).toBe(0);
    });
    test('con dos envíos en el minuto espera a que salga el más viejo', () => {
        expect(esperaMs([0, 10_000], 30_000)).toBe(30_000);
        expect(esperaMs([5_000, 10_000, 20_000], 30_000)).toBe(40_000);
    });
});

describe('explicación en Mi vivienda', () => {
    test('se lee con tolerancia y nunca como HTML', () => {
        expect(explicacionVivienda(undefined)).toBeNull();
        expect(explicacionVivienda({ por_que: [] })).toBeNull();
        expect(
            explicacionVivienda({
                resumen: 'R',
                por_que: ['a', 3],
                acciones: [{ texto: 't', fuente: 'f', url: 'u' }, { fuente: 'x' }],
                con_ia: true,
            }),
        ).toEqual({ resumen: 'R', por_que: ['a'], acciones: [{ texto: 't', fuente: 'f', url: 'u' }], con_ia: true });
        expect(explicacionVivienda({ resumen: 'R' })).toEqual({
            resumen: 'R',
            por_que: [],
            acciones: [],
            con_ia: false,
        });
    });
});

describe('llamadas', () => {
    const doc = () => vi.stubGlobal('document', { cookie: 'XSRF-TOKEN=abc' });
    test('generar: 429 pide esperar, 422 trae el mensaje de la IA', async () => {
        doc();
        vi.stubGlobal('fetch', resp(429, {}));
        expect(await generarExplicaciones()).toEqual({ esperar: true });
        vi.stubGlobal('fetch', resp(422, { errors: { ia: ['La IA está apagada.'] } }));
        expect(await generarExplicaciones()).toBe('La IA está apagada.');
    });
    test('generar: tanda completa', async () => {
        doc();
        const f = resp(200, { resultado: [{ clave: 'a', estado: 'generada' }], pendientes: 2, explicaciones: [] });
        vi.stubGlobal('fetch', f);
        expect(await generarExplicaciones()).toEqual({
            resultado: [{ clave: 'a', estado: 'generada' }],
            pendientes: 2,
            explicaciones: [],
        });
        expect(f.mock.calls[0][0]).toBe('/api/explicaciones/generar');
    });
    test('aprobar una', async () => {
        doc();
        const f = resp(200, { id: 4, estado: 'aprobada' });
        vi.stubGlobal('fetch', f);
        expect(await aprobarExplicacion(4)).toEqual({ id: 4, estado: 'aprobada' });
        expect(f.mock.calls[0][0]).toBe('/api/explicaciones/4/aprobar');
        vi.stubGlobal('fetch', resp(403, {}));
        expect(await aprobarExplicacion(4)).toBe('Solo Planeación puede trabajar con explicaciones.');
    });
});

describe('ritmo de la aprobación', () => {
    const E = { id: 1, estado: 'aprobada' } as never;
    test('tras un 200 sigue con la próxima', () => {
        expect(pasoAprobacion(E, false, 0)).toEqual({ paso: 'siguiente' });
    });
    test('un 429 con Retry-After espera esos segundos y reintenta la misma', () => {
        expect(pasoAprobacion({ esperar: 7 }, false, 0)).toEqual({ paso: 'esperar', ms: 7000 });
    });
    test('un 429 sin Retry-After espera a la próxima ventana de un minuto', () => {
        expect(pasoAprobacion({ esperar: null }, false, 125_000)).toEqual({ paso: 'esperar', ms: 55_000 });
        expect(pasoAprobacion({ esperar: null }, false, 120_000)).toEqual({ paso: 'esperar', ms: 60_000 });
    });
    test('otro error va al resumen y sigue', () => {
        expect(pasoAprobacion('No se pudo aprobar.', false, 0)).toEqual({
            paso: 'falla',
            motivo: 'No se pudo aprobar.',
        });
    });
    test('cancelar para siempre', () => {
        expect(pasoAprobacion({ esperar: 7 }, true, 0)).toEqual({ paso: 'parar' });
        expect(pasoAprobacion(E, true, 0)).toEqual({ paso: 'parar' });
    });
    test('la llamada distingue el 429 y lee Retry-After', async () => {
        vi.stubGlobal('document', { cookie: 'XSRF-TOKEN=abc' });
        vi.stubGlobal(
            'fetch',
            vi
                .fn()
                .mockImplementation(async () => new Response('{}', { status: 429, headers: { 'Retry-After': '12' } })),
        );
        expect(await aprobarExplicacion(4)).toEqual({ esperar: 12 });
        vi.stubGlobal(
            'fetch',
            vi.fn().mockImplementation(async () => new Response('{}', { status: 429 })),
        );
        expect(await aprobarExplicacion(4)).toEqual({ esperar: null });
    });
});
