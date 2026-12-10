import { afterEach, describe, expect, test, vi } from 'vite-plus/test';

import {
    cambiarIa,
    GRAVEDADES,
    hechosCitados,
    IA_OCUPADA,
    leerIa,
    nombresConsultas,
    type Objecion,
    ordenarObjeciones,
    pedirSegundaOpinion,
    textoDescartadas,
    textoInterruptor,
    VEREDICTOS,
} from './ia';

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
            textoInterruptor({ disponible: true, encendida: false, modelo: 'qwen4-mtp', origen: 'Servidor del reto' }),
        ).toBe('Apagada · qwen4-mtp · Servidor del reto');
        expect(textoInterruptor({ disponible: true, encendida: true, modelo: null, origen: 'Servidor del reto' })).toBe(
            'Encendida · Servidor del reto',
        );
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
        const no = { disponible: false, encendida: false, modelo: null, origen: 'Servidor del reto' };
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
