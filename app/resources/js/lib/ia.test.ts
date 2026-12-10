import { afterEach, describe, expect, test, vi } from 'vite-plus/test';

import {
    agruparEvidencia,
    cambiarIa,
    GRAVEDADES,
    type Hecho,
    hechosCitados,
    IA_OCUPADA,
    leerIa,
    leerUltimaGuardada,
    SIN_GUARDADA,
    textoGuardada,
    nombresConsultas,
    type Objecion,
    ordenarObjeciones,
    partesDe,
    pedirSegundaOpinion,
    resumenOpinion,
    textoDescartadas,
    textoCapacidades,
    textoInterruptor,
    VEREDICTOS,
} from './ia';

const SOLO_TEXTO = { texto: true, embeddings: false, voz: false };

const obj = (titulo: string, gravedad: Objecion['gravedad']): Objecion => ({ titulo, gravedad, texto: '', hechos: [] });

describe('rótulos', () => {
    test('veredicto y gravedad en español', () => {
        expect(VEREDICTOS).toEqual({
            aprobar: 'Aprobar',
            aprobar_con_reservas: 'Aprobar con reservas',
            revisar: 'Revisar antes de aprobar',
        });
        expect(GRAVEDADES.alta).toBe('Gravedad alta');
        expect(GRAVEDADES.media).toBe('Gravedad media');
        expect(GRAVEDADES.baja).toBe('Gravedad baja');
    });

    test('texto del interruptor con modelo y origen', () => {
        expect(
            textoInterruptor({
                disponible: true,
                encendida: false,
                modelo: 'qwen4-mtp',
                origen: 'Servidor del reto',
                capacidades: SOLO_TEXTO,
            }),
        ).toBe('Apagada · qwen4-mtp · Servidor del reto');
        expect(
            textoInterruptor({
                disponible: true,
                encendida: true,
                modelo: null,
                origen: 'Servidor del reto',
                capacidades: SOLO_TEXTO,
            }),
        ).toBe('Encendida · Servidor del reto');
    });
});

describe('capacidades del servidor', () => {
    test('una línea con lo que hay, en orden fijo', () => {
        expect(textoCapacidades(SOLO_TEXTO)).toBe('Capacidades: texto');
        expect(textoCapacidades({ texto: true, embeddings: true, voz: true })).toBe(
            'Capacidades: texto, embeddings, voz',
        );
        expect(textoCapacidades({ texto: false, embeddings: false, voz: false })).toBe('Capacidades: ninguna');
    });
});

describe('consultas y descartes', () => {
    test('nombres legibles, sin repetir, y desconocidos tal cual', () => {
        expect(
            nombresConsultas([
                'comparar_estrategias',
                'robustez_de_zonas',
                'calidad_de_datos',
                'condicion_de_hoy',
                'siguiente_zona',
                'intervenciones_actuales',
                'robustez_de_zonas',
                'otra_cosa',
            ]),
        ).toEqual([
            'estrategias',
            'robustez',
            'calidad de datos',
            'condición de hoy',
            'zona siguiente',
            'intervenciones',
            'otra_cosa',
        ]);
        expect(nombresConsultas([])).toEqual([]);
    });

    test('singular y plural de los descartes', () => {
        expect(textoDescartadas(1)).toBe('1 objeción descartada por no pasar la verificación de cifras');
        expect(textoDescartadas(2)).toBe('2 objeciones descartadas por no pasar la verificación de cifras');
    });
});

describe('objeciones', () => {
    test('ordena por gravedad, estable, y deja tres', () => {
        const r = ordenarObjeciones([obj('a', 'baja'), obj('b', 'alta'), obj('c', 'media'), obj('d', 'alta')]);
        expect(r.map((o) => o.titulo)).toEqual(['b', 'd', 'c']);
    });

    test('hechos citados en su orden, sin los que faltan', () => {
        const hechos = [
            { id: 'H3', texto: 'Críticos de ZD-01', valor: '14', herramienta: 'robustez_de_zonas' },
            { id: 'H4', texto: 'Firmes de ZD-01', valor: '9', herramienta: 'robustez_de_zonas' },
        ];
        expect(hechosCitados(['H4', 'H9', 'H3'], hechos).map((h) => h.valor)).toEqual(['9', '14']);
    });
});

const est = (id: string, sujeto: string, medida: string, valor: string, unidad = 'zonas'): Hecho => ({
    id,
    texto: `${medida} «${sujeto}»`,
    valor,
    unidad,
    herramienta: 'comparar_estrategias',
    tipo: 'estrategia',
    sujeto,
    medida,
});
const zon = (id: string, sujeto: string, medida: string, valor: string): Hecho => ({
    id,
    texto: `${medida} de ${sujeto}`,
    valor,
    unidad: 'inmuebles',
    herramienta: 'robustez_de_zonas',
    tipo: 'zona',
    sujeto,
    medida,
});

describe('partes del texto', () => {
    const texto = 'Financia 3 zonas y deja 58.';
    test('usa las partes cuando unidas dan el texto', () => {
        const partes = [
            { t: 'Financia ' },
            { h: 'H2', v: '3' },
            { t: ' zonas y deja ' },
            { h: 'H5', v: '58' },
            { t: '.' },
        ];
        const r = partesDe({ texto, partes });
        expect(r).toEqual(partes);
        expect(r.map((p) => ('h' in p ? p.v : p.t)).join('')).toBe(texto);
    });
    test('sin partes, o si no cuadran con el texto, queda el texto llano', () => {
        expect(partesDe({ texto })).toEqual([{ t: texto }]);
        expect(partesDe({ texto, partes: [{ t: 'Otro ' }, { h: 'H2', v: '3' }] })).toEqual([{ t: texto }]);
        expect(partesDe({ texto, partes: 'x' as unknown as [] })).toEqual([{ t: texto }]);
    });
});

describe('evidencia agrupada', () => {
    test('estrategias en tabla con la elegida primero y celdas que faltan', () => {
        const r = agruparEvidencia(
            [
                est('H14', 'Mejor costo-beneficio', 'Zonas que financia', '8'),
                est('H2', 'Más críticos primero', 'Zonas que financia', '3'),
                est('H5', 'Más críticos primero', 'Críticos que quedan', '58', 'inmuebles'),
            ],
            'Más críticos primero',
        );
        expect(r.estrategias?.sujetos).toEqual(['Más críticos primero', 'Mejor costo-beneficio']);
        expect(r.estrategias?.medidas).toEqual(['Zonas que financia', 'Críticos que quedan']);
        expect(r.estrategias?.celda('Zonas que financia', 'Mejor costo-beneficio')?.id).toBe('H14');
        expect(r.estrategias?.celda('Críticos que quedan', 'Mejor costo-beneficio')).toBeUndefined();
        expect(r.estrategias?.unidad('Zonas que financia')).toBe('zonas');
        expect(r.estrategias?.unidad('Críticos que quedan')).toBe('inmuebles');
        expect(r.zonas).toEqual([]);
        expect(r.generales).toEqual([]);
    });
    test('sin unidad común en la fila, la unidad queda en cada celda', () => {
        const r = agruparEvidencia(
            [
                est('H1', 'A', 'Gasto', '3', 'zonas'),
                est('H2', 'B', 'Gasto', '4', 'miles de pesos'),
                est('H3', 'A', 'Otro', '1', ''),
            ],
            'A',
        );
        expect(r.estrategias?.unidad('Gasto')).toBeUndefined();
        expect(r.estrategias?.unidad('Otro')).toBeUndefined();
    });
    test('zonas agrupadas por sujeto en orden de aparición', () => {
        const a = zon('H21', 'ZI-05', 'Críticos', '13');
        const b = zon('H30', 'ZD-01', 'Críticos', '4');
        const c = zon('H22', 'ZI-05', 'Críticos firmes', '8');
        const r = agruparEvidencia([a, b, c], 'Más críticos primero');
        expect(r.estrategias).toBeNull();
        expect(r.zonas).toEqual([
            { sujeto: 'ZI-05', hechos: [a, c] },
            { sujeto: 'ZD-01', hechos: [b] },
        ]);
    });
    test('sin los campos nuevos o generales, todo queda en lista', () => {
        const viejo: Hecho = { id: 'H3', texto: 'Críticos de ZD-01', valor: '14', herramienta: 'robustez_de_zonas' };
        const general: Hecho = { ...viejo, id: 'H9', tipo: 'general', sujeto: null, medida: 'Pendientes' };
        const r = agruparEvidencia([viejo, general], 'Más críticos primero');
        expect(r).toEqual({ estrategias: null, zonas: [], generales: [viejo, general] });
    });
});

describe('resumen de la opinión', () => {
    test('cuenta objeciones por gravedad y dice si trae mejora', () => {
        expect(resumenOpinion([obj('a', 'alta'), obj('b', 'media'), obj('c', 'alta')], true)).toBe(
            '3 objeciones: 2 de gravedad alta, 1 de gravedad media · con una mejora',
        );
        expect(resumenOpinion([obj('a', 'baja')], false)).toBe('1 objeción: 1 de gravedad baja · sin mejora');
        expect(resumenOpinion([], false)).toBe('Sin objeciones · sin mejora');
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

    test('no disponible se distingue de una lectura fallida', async () => {
        const no = {
            disponible: false,
            encendida: false,
            modelo: null,
            origen: 'Servidor del reto',
            capacidades: { texto: false, embeddings: false, voz: false },
        };
        responder(200, no);
        expect(await leerIa()).toEqual(no);
        responder(403, {});
        expect(await leerIa()).toBeNull();
        responder(200, { otra: 1 });
        expect(await leerIa()).toBeNull();
        vi.stubGlobal(
            'fetch',
            vi.fn(async () => Promise.reject(new Error('red'))),
        );
        expect(await leerIa()).toBeNull();
    });

    test('el interruptor envía XSRF y devuelve el mensaje del 422', async () => {
        vi.stubGlobal('document', { cookie: 'XSRF-TOKEN=abc' });
        const f = vi.fn(
            async () =>
                new Response(JSON.stringify({ errors: { encendida: ['La IA no está disponible.'] } }), { status: 422 }),
        );
        vi.stubGlobal('fetch', f);
        expect(await cambiarIa(true)).toBe('La IA no está disponible.');
        const [url, init] = f.mock.calls[0] as unknown as [string, RequestInit];
        expect(url).toBe('/api/ia');
        expect((init.headers as Record<string, string>)['X-XSRF-TOKEN']).toBe('abc');
        expect(init.body).toBe('{"encendida":true}');
    });

    test('un 503 muestra el message del servidor y, sin él, IA_OCUPADA', async () => {
        vi.stubGlobal('document', { cookie: 'XSRF-TOKEN=abc' });
        const ilegible =
            'El servidor de IA respondió algo que no se pudo leer. Intenta de nuevo; puedes aprobar sin la segunda opinión.';
        responder(503, { message: ilegible });
        expect(await pedirSegundaOpinion(45000000, 'criticos')).toBe(ilegible);
        responder(503, {});
        expect(await pedirSegundaOpinion(45000000, 'criticos')).toBe(IA_OCUPADA);
        vi.stubGlobal(
            'fetch',
            vi.fn(async () => new Response('The server is busy', { status: 503 })),
        );
        expect(await pedirSegundaOpinion(45000000, 'criticos')).toBe(IA_OCUPADA);
    });

    test('segunda opinión: 503, 422, message y éxito', async () => {
        vi.stubGlobal('document', { cookie: 'XSRF-TOKEN=abc' });
        responder(503, {});
        expect(await pedirSegundaOpinion(45000000, 'criticos')).toBe(IA_OCUPADA);
        responder(422, { errors: { ia: ['La IA está apagada.'] } });
        expect(await pedirSegundaOpinion(45000000, 'criticos')).toBe('La IA está apagada.');
        responder(500, { message: 'Error interno.' });
        expect(await pedirSegundaOpinion(45000000, 'criticos')).toBe('Error interno.');
        responder(403, {});
        expect(await pedirSegundaOpinion(1, 'criticos')).toBe('Solo Planeación puede pedir una segunda opinión.');
        const ok = {
            id: 1,
            veredicto: 'aprobar',
            objeciones: [],
            mejora: null,
            hechos: [],
            consultas: ['comparar_estrategias'],
            descartadas: 0,
            modelo: 'm',
            origen: 'Servidor del reto',
            ms: 1200,
        };
        responder(200, ok);
        expect(await pedirSegundaOpinion(45000000, 'criticos')).toEqual(ok);
    });
});

describe('última opinión guardada', () => {
    afterEach(() => {
        vi.unstubAllGlobals();
    });
    const guardada = {
        id: 7,
        veredicto: 'aprobar',
        objeciones: [],
        mejora: null,
        hechos: [],
        consultas: [],
        descartadas: 0,
        modelo: 'm',
        origen: 'Servidor del reto',
        ms: 1200,
        guardada: true,
        guardada_en: '2026-12-10T14:21:00Z',
        criterio: 'vulnerables',
        monto: 10000,
        coincide: false,
    };

    test('lee con GET y los parámetros del pedido, sin XSRF', async () => {
        const f = vi.fn(async () => new Response(JSON.stringify(guardada), { status: 200 }));
        vi.stubGlobal('fetch', f);
        expect(await leerUltimaGuardada(45000000, 'criticos')).toEqual(guardada);
        const [url, init] = f.mock.calls[0] as unknown as [string, RequestInit];
        expect(url).toBe('/api/segunda-opinion/ultima?criterio=criticos&monto=45000000');
        expect(init.method ?? 'GET').toBe('GET');
        expect((init.headers as Record<string, string>).Accept).toBe('application/json');
    });

    test('404 es SIN_GUARDADA y los fallos dan un mensaje', async () => {
        const responder = (status: number, cuerpo: unknown) =>
            vi.stubGlobal(
                'fetch',
                vi.fn(async () => new Response(JSON.stringify(cuerpo), { status })),
            );
        expect(SIN_GUARDADA).toBe('Todavía no hay una opinión guardada para esta versión de datos.');
        responder(404, { message: 'otro' });
        expect(await leerUltimaGuardada(1, 'criticos')).toBe(SIN_GUARDADA);
        responder(403, {});
        expect(await leerUltimaGuardada(1, 'criticos')).toBe('Solo Planeación puede ver la última opinión guardada.');
        responder(422, { errors: { monto: ['Escribe un monto.'] } });
        expect(await leerUltimaGuardada(0, 'criticos')).toBe('Escribe un monto.');
        responder(200, { otra: 1 });
        expect(await leerUltimaGuardada(1, 'criticos')).toBe('La opinión guardada llegó incompleta.');
        vi.stubGlobal(
            'fetch',
            vi.fn(async () => Promise.reject(new Error('red'))),
        );
        expect(await leerUltimaGuardada(1, 'criticos')).toBe('No se pudo conectar con el servidor.');
    });

    test('la banda dice cuándo se guardó y, si no coincide, sobre qué es', () => {
        const fecha = textoGuardada('2026-12-10T14:21:00Z', true, 'criticos', 45000000);
        expect(fecha).toMatch(/^Opinión guardada el 10 de diciembre de 2026 a las 9:21/);
        expect(fecha).not.toContain('Es sobre');
        const otra = textoGuardada('2026-12-10T14:21:00Z', false, 'vulnerables', 10000);
        expect(otra).toMatch(/^Opinión guardada el 10 de diciembre de 2026/);
        expect(otra).toContain('Es sobre Más vulnerables primero con');
        expect(otra).toContain('no sobre la estrategia y el monto elegidos.');
        expect(textoGuardada('no es fecha', true, 'criticos', 1)).toBe('Opinión guardada el no es fecha.');
        expect(fecha).not.toMatch(/\.\./);
    });
});
