import { describe, expect, test } from 'vite-plus/test';

import type { Barrio } from '../types/panel';
import {
    DIR_VACIA,
    escribir,
    filtrarBarrios,
    formatear,
    leerDireccion,
    mismoBarrio,
    type Direccion,
} from './direccion';

// Las mismas parejas que pinna tests/vivienda.rs contra `normalizar_direccion` en el servidor.
describe('leerDireccion y formatear', () => {
    test.each([
        ['Cra 28 No. 60-12', 'Carrera 28 # 60-12'],
        ['cl 60 28 12', 'Calle 60 # 28-12'],
        ['Carrera 72 # 48-15 Sur', 'Carrera 72 # 48-15 Sur'],
        ['Cra 72 No. 48-15 sur', 'Carrera 72 # 48-15 Sur'],
        ['Calle 60 # 28-12A', 'Calle 60 # 28-12A'],
        ['cl 60 28 12 a', 'Calle 60 # 28-12A'],
        ['Calle 5 # 3-2 N', 'Calle 5 # 3-2 Norte'],
        ['Calle 5 # 3-2 Norte', 'Calle 5 # 3-2 Norte'],
        ['Calle 5 N # 3-2', 'Calle 5 Norte # 3-2'],
        ['Calle 60A Bis Sur # 28B-12', 'Calle 60A Bis Sur # 28B-12'],
        ['Tv 4bis # 2-1', 'Transversal 4 Bis # 2-1'],
        ['Calle 60 # 28-12 Este 2', 'Calle 60 # 28-12 Este 2'],
        ['AC 80 # 20-5', 'Avenida Calle 80 # 20-5'],
    ])('%s → %s', (texto, esperada) => {
        expect(formatear(leerDireccion(texto))).toBe(esperada);
    });

    test('la letra de la placa queda en la placa, no en la vía', () => {
        expect(leerDireccion('Calle 60 # 28-12A')).toMatchObject({ letra: '', placa: '12A' });
        expect(leerDireccion('Carrera 72 # 48-15 Sur')).toMatchObject({ letra: '', placa: '15 Sur' });
    });

    test('sin número de la vía no hay dirección', () => {
        expect(formatear(DIR_VACIA)).toBe('');
    });
});

describe('escribir', () => {
    const elegida: Direccion = { via: 'Carrera', num: '', letra: 'A', cruce: '', letraCruce: '', placa: '' };

    test('pegar una dirección parcial no cambia la vía ni la letra elegidas', () => {
        const { dir, foco } = escribir(elegida, 'num', '72 # 48-15');
        expect(dir).toEqual({ ...elegida, num: '72', cruce: '48', placa: '15' });
        expect(foco).toBe('placa');
    });

    test('una dirección con vía la reemplaza entera', () => {
        const { dir } = escribir({ ...elegida, placa: '9' }, 'num', 'cl 60 28 12');
        expect(dir).toEqual({ ...DIR_VACIA, via: 'Calle', num: '60', cruce: '28', placa: '12' });
    });

    test('«#» salta al cruce sin borrar lo ya escrito (también en teclados virtuales)', () => {
        const antes = { ...elegida, num: '72', cruce: '48', placa: '15' };
        expect(escribir(antes, 'num', '72#')).toEqual({ dir: antes, foco: 'cruce' });
        expect(escribir(antes, 'letra', 'A#')).toEqual({ dir: antes, foco: 'cruce' });
    });

    test('«-» salta a la placa sin borrar lo ya escrito', () => {
        const antes = { ...elegida, num: '72', cruce: '48', placa: '15' };
        expect(escribir(antes, 'cruce', '48-')).toEqual({ dir: antes, foco: 'placa' });
        expect(escribir({ ...antes, letraCruce: 'B' }, 'letraCruce', 'B-')).toEqual({
            dir: { ...antes, letraCruce: 'B' },
            foco: 'placa',
        });
    });

    test('pegar cruce y placa en la casilla del cruce no toca el número', () => {
        const antes = { ...elegida, num: '72' };
        expect(escribir(antes, 'cruce', '48-15').dir).toEqual({ ...antes, cruce: '48', placa: '15' });
    });

    test('número con letra pasa la letra a su casilla', () => {
        expect(escribir(elegida, 'num', '60b')).toEqual({ dir: { ...elegida, num: '60', letra: 'B' }, foco: 'letra' });
    });
});

describe('barrios', () => {
    const barrios = ['San Martín', 'Martínez', 'El Carmen', 'Bello Horizonte'].map((b) => ({ b }) as Barrio);

    test('primero los que empiezan así, luego por palabra, luego los que lo contienen', () => {
        expect(filtrarBarrios(barrios, 'mart').map((b) => b.b)).toEqual(['Martínez', 'San Martín']);
        expect(filtrarBarrios(barrios, 'ar').map((b) => b.b)).toEqual(['El Carmen', 'Martínez', 'San Martín']);
        expect(filtrarBarrios(barrios, 'zzz')).toEqual([]);
    });

    test('mismoBarrio ignora mayúsculas, tildes y espacios', () => {
        expect(mismoBarrio(' san martin ', 'San Martín')).toBe(true);
        expect(mismoBarrio('San Martín', 'Martínez')).toBe(false);
    });
});
