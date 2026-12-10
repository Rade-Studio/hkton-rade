import { describe, expect, test } from 'vite-plus/test';

import { crearConsultas } from './consulta';

interface P {
    criterio: string;
    monto: number;
}
const clave = (p: P) => `${p.criterio}:${p.monto}`;

/** Promesa que se resuelve a mano. */
function diferida<T>() {
    let resolver!: (v: T) => void;
    const promesa = new Promise<T>((r) => (resolver = r));
    return { promesa, resolver };
}

describe('consultas en segundo plano', () => {
    test('guarda la espera con su inicio y luego el resultado, y avisa a quien escucha', async () => {
        const c = crearConsultas<P, string>(clave);
        const d = diferida<string | { error: string }>();
        let avisos = 0;
        const quitar = c.suscribir(() => avisos++);
        const fin = c.pedir({ criterio: 'criticos', monto: 5 }, () => d.promesa, 1000);
        expect(c.leer().ultima).toMatchObject({ estado: 'esperando', inicio: 1000, pedido: { monto: 5 } });
        expect(c.leer().enCurso).toBe(true);
        d.resolver('opinión');
        await fin;
        expect(c.leer().ultima).toMatchObject({ estado: 'lista', valor: 'opinión' });
        expect(c.leer().enCurso).toBe(false);
        expect(avisos).toBe(2);
        quitar();
    });
    test('el resultado sigue ahí aunque nadie escuche (salir de la hoja y volver)', async () => {
        const c = crearConsultas<P, string>(clave);
        const d = diferida<string | { error: string }>();
        const quitar = c.suscribir(() => {});
        const fin = c.pedir({ criterio: 'vulnerables', monto: 3 }, () => d.promesa);
        quitar();
        d.resolver('tarde');
        await fin;
        expect(c.leer().ultima).toMatchObject({ estado: 'lista', valor: 'tarde', pedido: { criterio: 'vulnerables' } });
    });
    test('un error queda guardado con su mensaje', async () => {
        const c = crearConsultas<P, string>(clave);
        await c.pedir({ criterio: 'criticos', monto: 1 }, async () => ({ error: 'IA ocupada' }));
        expect(c.leer().ultima).toMatchObject({ estado: 'error', msg: 'IA ocupada' });
    });
    test('pedir de nuevo la misma clave en curso no lanza otra consulta', async () => {
        const c = crearConsultas<P, string>(clave);
        const d = diferida<string | { error: string }>();
        let llamadas = 0;
        const f = () => {
            llamadas++;
            return d.promesa;
        };
        const a = c.pedir({ criterio: 'criticos', monto: 5 }, f);
        const b = c.pedir({ criterio: 'criticos', monto: 5 }, f);
        d.resolver('una');
        await Promise.all([a, b]);
        expect(llamadas).toBe(1);
    });
    test('guarda cada clave aparte y muestra la última pedida', async () => {
        const c = crearConsultas<P, string>(clave);
        await c.pedir({ criterio: 'criticos', monto: 5 }, async () => 'a');
        await c.pedir({ criterio: 'criticos', monto: 6 }, async () => 'b');
        expect(c.leer().ultima).toMatchObject({ valor: 'b' });
        expect(c.de({ criterio: 'criticos', monto: 5 })).toMatchObject({ valor: 'a' });
    });
    test('la foto no cambia si nada cambió', () => {
        const c = crearConsultas<P, string>(clave);
        expect(c.leer()).toBe(c.leer());
    });

    test('vaciar olvida lo pedido y descarta el resultado de la consulta que corría', async () => {
        const c = crearConsultas<P, string>(clave);
        const d = diferida<string | { error: string }>();
        const pedido = { criterio: 'criticos', monto: 5 };
        const corriendo = c.pedir(pedido, () => d.promesa, 1000);
        expect(c.leer().enCurso).toBe(true);

        c.vaciar();
        expect(c.leer()).toEqual({ ultima: null, enCurso: false });
        expect(c.de(pedido)).toBeNull();

        d.resolver('opinión sobre las zonas de antes');
        await corriendo;
        expect(c.leer()).toEqual({ ultima: null, enCurso: false });
        expect(c.de(pedido)).toBeNull();
    });
});
