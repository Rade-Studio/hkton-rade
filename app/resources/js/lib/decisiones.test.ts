import { afterEach, describe, expect, test, vi } from 'vite-plus/test';

import {
    aprobarEstrategia,
    avanzarIntervencion,
    CRITERIOS,
    dinero,
    ESTADOS,
    type Estrategia,
    leerIntervenciones,
    milesAMillones,
    millonesAMiles,
    resumenConfirmacion,
    siguientesPasos,
    ultimaPorZona,
    type Decision,
} from './decisiones';

const estrategia: Estrategia = {
    criterio: 'criticos',
    nombre: 'Más críticos primero',
    aprobable: true,
    motivo: null,
    gasto: 4781300,
    zonas: [
        { zona: 'ZD-01', medida: 'obra', costo: 1908200, bajan: 12 },
        { zona: 'ZI-05', medida: 'comunicar', costo: 2873100, bajan: 2 },
    ],
    criticos_antes: 88,
    criticos_despues: 74,
    personas: 113,
    menores_5: 26,
    adultos_mayores: 9,
    discapacidad: 3,
};

describe('rótulos', () => {
    test('criterios y estados en español', () => {
        expect(CRITERIOS.criticos).toBe('Más críticos primero');
        expect(CRITERIOS.vulnerables).toBe('Más vulnerables primero');
        expect(CRITERIOS.costo_beneficio).toBe('Mejor costo-beneficio');
        expect(ESTADOS).toEqual({
            aprobada: 'Aprobada',
            en_ejecucion: 'En ejecución',
            verificada: 'Verificada',
            cancelada: 'Cancelada',
        });
    });
});

describe('siguientesPasos (S10.6)', () => {
    test('Planeación inicia o cancela una aprobada', () => {
        expect(siguientesPasos('aprobada', 'planeacion').map((p) => p.a)).toEqual(['en_ejecucion', 'cancelada']);
        expect(siguientesPasos('aprobada', 'planeacion').every((p) => !p.notaObligatoria)).toBe(true);
    });
    test('Campo verifica una en ejecución, con nota obligatoria', () => {
        expect(siguientesPasos('en_ejecucion', 'campo')).toEqual([
            { a: 'verificada', etiqueta: 'Confirmar ejecución', notaObligatoria: true },
        ]);
    });
    test('ningún otro paso', () => {
        expect(siguientesPasos('aprobada', 'campo')).toEqual([]);
        expect(siguientesPasos('en_ejecucion', 'planeacion')).toEqual([]);
        expect(siguientesPasos('verificada', 'planeacion')).toEqual([]);
        expect(siguientesPasos('cancelada', 'campo')).toEqual([]);
        expect(siguientesPasos('aprobada', 'publico')).toEqual([]);
        expect(siguientesPasos('en_ejecucion', 'publico')).toEqual([]);
    });
});

describe('unidades', () => {
    test('millones del control a miles enteros de la API', () => {
        expect(millonesAMiles(5000)).toBe(5000000);
        expect(millonesAMiles(4781.3)).toBe(4781300);
        expect(millonesAMiles(0.0004)).toBe(0);
        expect(milesAMillones(4781300)).toBe(4781.3);
    });
    test('dinero en el formato del panel', () => {
        expect(dinero(950000)).toBe('$950 M');
        expect(dinero(4781300)).toBe('$4,8 mil M');
    });
});

describe('resumenConfirmacion', () => {
    test('monto, gasto, zonas, críticos y protegidos', () => {
        expect(resumenConfirmacion(5000000, 88, estrategia)).toEqual([
            'Estrategia: Más críticos primero',
            'Monto: $5 mil M',
            'Gasto: $4,8 mil M',
            'Zonas (2): ZD-01, ZI-05',
            'Críticos: 88 → 74',
            'Personas protegidas: 113',
            'Vulnerables protegidos: 38 (26 menores de 5, 9 adultos mayores, 3 con discapacidad)',
        ]);
    });
});

describe('ultimaPorZona', () => {
    const dec = (id: number, ints: [number, string, Decision['intervenciones'][number]['estado']][]): Decision => ({
        ...estrategia,
        id,
        monto: 1,
        criticos_antes: 88,
        nota: null,
        user_id: 1,
        created_at: '',
        intervenciones: ints.map(([iid, zona, est]) => ({
            id: iid,
            zona,
            medida: 'obra',
            costo: 1,
            estado: est,
            bajan: 1,
            eventos: [],
        })),
    });
    test('la más reciente de cada zona manda', () => {
        const m = ultimaPorZona([
            dec(1, [[1, 'ZD-01', 'cancelada']]),
            dec(2, [
                [2, 'ZD-01', 'aprobada'],
                [3, 'ZI-05', 'en_ejecucion'],
            ]),
        ]);
        expect(m.get('ZD-01')?.estado).toBe('aprobada');
        expect(m.get('ZI-05')?.estado).toBe('en_ejecucion');
    });
});

describe('llamadas', () => {
    afterEach(() => {
        vi.unstubAllGlobals();
    });
    const responder = (status: number, cuerpo: unknown) =>
        vi.stubGlobal(
            'fetch',
            vi.fn(async () => new Response(JSON.stringify(cuerpo), { status })),
        );

    test('una lectura fallida es null y una vacía es una lista vacía', async () => {
        responder(500, {});
        expect(await leerIntervenciones()).toBeNull();
        responder(200, { version: 1, intervenciones: [] });
        expect(await leerIntervenciones()).toEqual({ version: 1, intervenciones: [] });
        vi.stubGlobal(
            'fetch',
            vi.fn(async () => Promise.reject(new Error('red'))),
        );
        expect(await leerIntervenciones()).toBeNull();
    });

    test('una escritura fallida devuelve el mensaje del servidor', async () => {
        vi.stubGlobal('document', { cookie: 'XSRF-TOKEN=abc' });
        responder(422, { errors: { monto: ['El monto no cubre la primera zona.'] } });
        expect(await aprobarEstrategia(1, 'criticos', null)).toBe('El monto no cubre la primera zona.');
        responder(403, {});
        expect(await aprobarEstrategia(1, 'criticos', null)).toBe('Solo Planeación puede aprobar estrategias.');
        responder(422, { errors: { a: ['Transición no permitida.'] } });
        expect(await avanzarIntervencion(1, 'verificada', null)).toBe('Transición no permitida.');
        responder(200, { id: 1, zona: 'ZD-01', medida: 'obra', estado: 'en_ejecucion' });
        expect(await avanzarIntervencion(1, 'en_ejecucion', null)).toEqual({
            id: 1,
            zona: 'ZD-01',
            medida: 'obra',
            estado: 'en_ejecucion',
        });
    });
});
