import { afterEach, describe, expect, test, vi } from 'vite-plus/test';

import {
    type Boletin,
    boletinPublico,
    conValores,
    editarBoletin,
    enviarAvisoBoletin,
    ESTADOS_BOLETIN,
    largo,
    listarBoletines,
    redactarBoletines,
    resumenRedaccion,
    revisarBorrador,
    textoDe,
    urlSegura,
    vistaPrevia,
} from './boletines';

const H = [
    {
        id: 'H1',
        texto: 'Inmuebles en riesgo crítico que bajarían de nivel en la zona',
        valor: '12',
        unidad: 'inmuebles',
    },
];
const G = [
    { id: 'a', texto: 'Vigila grietas', fuente: 'UNGRD', url: 'https://u.gov.co', amenaza: 'deslizamiento' },
    { id: 'b', texto: 'Ten un plan', fuente: 'Cruz Roja', url: 'https://c.org', amenaza: 'general' },
];
const P = {
    titulo: 'Obra en la zona',
    resumen: 'Bajan {H1} inmuebles',
    que_haremos: ['Muro'],
    guias: ['a'],
    sms: 'Hola',
};

afterEach(() => vi.unstubAllGlobals());

describe('marcas y longitudes', () => {
    test('reemplaza {H1} por su valor y mide sobre el texto final', () => {
        expect(conValores('Bajan {H1} inmuebles', H)).toBe('Bajan 12 inmuebles');
        expect(largo('{H1}', H)).toBe(2);
        expect(largo('ñandú', [])).toBe(5);
    });
});

describe('rótulos', () => {
    test('estados y origen del texto', () => {
        expect(ESTADOS_BOLETIN).toEqual({ borrador: 'Borrador', publicado: 'Publicado', retirado: 'Retirado' });
        expect(textoDe({ texto_de: 'ia', motivo_plantilla: null })).toBe('Texto de la IA');
        expect(textoDe({ texto_de: 'plantilla', motivo_plantilla: 'La IA estaba apagada' })).toBe(
            'Plantilla fija: La IA estaba apagada',
        );
        expect(textoDe({ texto_de: 'plantilla', motivo_plantilla: null })).toBe('Plantilla fija');
    });

    test('resumen de la redacción', () => {
        expect(resumenRedaccion(2, 1)).toBe('3 boletines en borrador: 2 redactados con IA y 1 con la plantilla fija.');
        expect(resumenRedaccion(1, 0)).toBe('1 boletín en borrador: 1 redactado con IA y 0 con la plantilla fija.');
    });
});

describe('revisión local del borrador', () => {
    test('un borrador válido no tiene errores', () => {
        expect(revisarBorrador(P, H)).toEqual({});
    });

    test('demasiado largo, con la cifra ya reemplazada', () => {
        const e = revisarBorrador({ ...P, titulo: 'x'.repeat(79) + '{H1}', sms: 'y'.repeat(161) }, H);
        expect(e.titulo).toBe('El título pasa de 80 caracteres.');
        expect(e.sms).toBe('El SMS pasa de 160 caracteres.');
        expect(revisarBorrador({ ...P, titulo: 'x'.repeat(78) + '{H1}' }, H)).toEqual({});
    });

    test('una cifra fuera de {H1}', () => {
        expect(revisarBorrador({ ...P, resumen: 'Bajan 12 inmuebles' }, H).resumen).toBe(
            'Escribe las cifras solo con {H1}.',
        );
        expect(revisarBorrador({ ...P, resumen: 'Bajan {H2}' }, H).resumen).toBe('Escribe las cifras solo con {H1}.');
        expect(revisarBorrador({ ...P, resumen: 'Bajan {H1}' }, []).resumen).toBe(
            'Esta zona no tiene cifra publicable: quita {H1}.',
        );
    });

    test('más de tres guías o acciones', () => {
        expect(revisarBorrador({ ...P, guias: ['a', 'b', 'c', 'd'] }, H).guias).toBe('Elige como máximo tres guías.');
        expect(revisarBorrador({ ...P, que_haremos: ['a', 'b', 'c', 'd'] }, H).que_haremos).toBe(
            'Escribe como máximo tres acciones en «Qué haremos».',
        );
        expect(revisarBorrador({ ...P, que_haremos: ['z'.repeat(121)] }, H).que_haremos).toBe(
            'Cada acción de «Qué haremos» llega hasta 120 caracteres.',
        );
    });
});

describe('vista previa y público', () => {
    test('arma la vista con las guías elegidas y la cifra reemplazada', () => {
        const v = vistaPrevia({ ...P, guias: ['b', 'x'] }, H, G, 'Llama al 123.');
        expect(v.resumen).toBe('Bajan 12 inmuebles');
        expect(v.acciones).toEqual([{ id: 'b', texto: 'Ten un plan', fuente: 'Cruz Roja', url: 'https://c.org' }]);
        expect(v.cuando_llamar).toBe('Llama al 123.');
    });

    test('boletín público tolerante: sin boletín o incompleto es null', () => {
        expect(boletinPublico(undefined)).toBeNull();
        expect(boletinPublico({ titulo: 1 })).toBeNull();
        const b = boletinPublico({ titulo: 'T', resumen: 'R' });
        expect(b).toEqual({
            titulo: 'T',
            resumen: 'R',
            que_haremos: [],
            acciones: [],
            cuando_llamar: '',
            publicado_en: null,
            con_ia: false,
        });
    });

    test('solo enlaces http y https', () => {
        expect(urlSegura('https://x.org')).toBe('https://x.org');
        expect(urlSegura('javascript:alert(1)')).toBeNull();
        expect(urlSegura('no es url')).toBeNull();
    });
});

describe('llamadas', () => {
    const resp = (status: number, body: unknown) =>
        vi.fn().mockResolvedValue(new Response(JSON.stringify(body), { status }));
    const doc = () => vi.stubGlobal('document', { cookie: 'XSRF-TOKEN=abc' });

    test('lista por decisión', async () => {
        const f = resp(200, [{ id: 1 }]);
        vi.stubGlobal('fetch', f);
        expect(await listarBoletines(3)).toEqual([{ id: 1 }]);
        expect(f.mock.calls[0][0]).toBe('/api/boletines?decision=3');
    });

    test('redactar con la IA apagada devuelve el mensaje del servidor', async () => {
        doc();
        vi.stubGlobal('fetch', resp(422, { message: 'La IA está apagada.' }));
        expect(await redactarBoletines(3)).toBe('La IA está apagada.');
    });

    test('editar con 422 devuelve los errores por campo', async () => {
        doc();
        vi.stubGlobal(
            'fetch',
            resp(422, { errors: { 'que_haremos.1': ['Sobra una cifra.'], sms: ['Muy largo.'] }, message: 'x' }),
        );
        expect(await editarBoletin(7, P)).toEqual({ errores: { que_haremos: 'Sobra una cifra.', sms: 'Muy largo.' } });
    });

    test('editar con éxito devuelve el boletín', async () => {
        const b = { id: 7, estado: 'borrador' } as Boletin;
        doc();
        const f = resp(200, b);
        vi.stubGlobal('fetch', f);
        expect(await editarBoletin(7, P)).toEqual(b);
        expect(f.mock.calls[0][1].method).toBe('PATCH');
    });

    test('aviso de un boletín publicado: solo zona y boletin_id, sin texto libre', async () => {
        doc();
        const f = resp(200, { id: 1 });
        vi.stubGlobal('fetch', f);
        expect(await enviarAvisoBoletin('ZD-01', 7)).toEqual({ id: 1 });
        expect(f.mock.calls[0][0]).toBe('/api/avisos');
        expect(JSON.parse(f.mock.calls[0][1].body)).toEqual({ zona: 'ZD-01', boletin_id: 7 });
    });

    test('aviso de un boletín no publicado devuelve el 422 del servidor', async () => {
        doc();
        vi.stubGlobal('fetch', resp(422, { errors: { boletin_id: ['Solo un boletín publicado.'] } }));
        expect(await enviarAvisoBoletin('ZD-01', 7)).toBe('Solo un boletín publicado.');
    });
});
