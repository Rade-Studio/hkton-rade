import { afterEach, describe, expect, test, vi } from 'vite-plus/test';

import { type Acta, leerActa, nombreArchivo, origenActa, redactarActa, urlMarkdown } from './actas';

afterEach(() => vi.unstubAllGlobals());

const ACTA = {
    id: 2,
    decision_id: 3,
    texto_de: 'ia',
    motivo_plantilla: null,
    titulo: 'Acta de la decisión 3',
    secciones: [{ titulo: 'Contexto', tipo: 'prosa', texto: 'Texto.' }],
    aviso: 'Las cifras de riesgo de esta acta son esperadas.',
    markdown: '# Acta de la decisión 3\n',
    modelo: 'qwen4-mtp',
    origen: 'Servidor del reto',
    ms: 5200,
    creada_en: '2026-12-10T10:00:00Z',
} as Acta;

describe('helpers', () => {
    test('nombre del archivo', () => {
        expect(nombreArchivo(3)).toBe('acta-decision-3.md');
    });

    test('de dónde salió la prosa', () => {
        expect(origenActa({ texto_de: 'ia', motivo_plantilla: null })).toBe('Prosa redactada con IA');
        expect(origenActa({ texto_de: 'plantilla', motivo_plantilla: 'La IA está apagada' })).toBe(
            'Prosa de la plantilla fija: La IA está apagada',
        );
        expect(origenActa({ texto_de: 'plantilla', motivo_plantilla: null })).toBe('Prosa de la plantilla fija');
    });

    test('el markdown se vuelve un Blob descargable', async () => {
        const crear = vi.fn().mockReturnValue('blob:x');
        vi.stubGlobal('URL', { createObjectURL: crear });
        expect(urlMarkdown('# Hola')).toBe('blob:x');
        const b = crear.mock.calls[0][0] as Blob;
        expect(b.type).toBe('text/markdown;charset=utf-8');
        expect(await b.text()).toBe('# Hola');
    });
});

describe('llamadas', () => {
    const resp = (status: number, body: unknown) =>
        vi.fn().mockResolvedValue(new Response(JSON.stringify(body), { status }));
    const doc = () => vi.stubGlobal('document', { cookie: 'XSRF-TOKEN=abc' });

    test('leer la última acta', async () => {
        const f = resp(200, ACTA);
        vi.stubGlobal('fetch', f);
        expect(await leerActa(3)).toEqual(ACTA);
        expect(f.mock.calls[0][0]).toBe('/api/decisiones/3/acta');
    });

    test('sin acta todavía es null', async () => {
        vi.stubGlobal('fetch', resp(404, { message: 'Esta decisión no tiene acta.' }));
        expect(await leerActa(3)).toBeNull();
    });

    test('redactar hace POST y devuelve el acta', async () => {
        doc();
        const f = resp(200, ACTA);
        vi.stubGlobal('fetch', f);
        expect(await redactarActa(3)).toEqual(ACTA);
        expect(f.mock.calls[0][0]).toBe('/api/decisiones/3/acta');
        expect(f.mock.calls[0][1].method).toBe('POST');
    });

    test('429 pide esperar', async () => {
        doc();
        vi.stubGlobal('fetch', resp(429, {}));
        expect(await redactarActa(3)).toBe('Demasiadas actas seguidas. Espera un minuto y vuelve a intentar.');
    });

    test('otro error devuelve el mensaje del servidor', async () => {
        doc();
        vi.stubGlobal('fetch', resp(500, { message: 'Falló.' }));
        expect(await redactarActa(3)).toBe('Falló.');
    });
});
