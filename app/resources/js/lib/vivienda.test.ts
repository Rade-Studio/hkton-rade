import { describe, expect, test } from 'vite-plus/test';

import { cuerpoVivienda, formularioVivienda } from './vivienda';

describe('formularioVivienda', () => {
    test('sin clave el botón lleva a la zona y la dirección no se ofrece', () => {
        expect(formularioVivienda('', '')).toEqual({ conClave: false, boton: 'Ver mi zona', direccionSinClave: false });
        expect(formularioVivienda('   ', '')).toEqual({
            conClave: false,
            boton: 'Ver mi zona',
            direccionSinClave: false,
        });
    });

    test('con clave el botón lleva a la vivienda', () => {
        expect(formularioVivienda('AB12CD34', '')).toEqual({
            conClave: true,
            boton: 'Ver mi vivienda',
            direccionSinClave: false,
        });
    });

    test('una dirección sin clave se avisa', () => {
        expect(formularioVivienda('', 'Calle 60 # 28-12').direccionSinClave).toBe(true);
        expect(formularioVivienda('AB12CD34', 'Calle 60 # 28-12').direccionSinClave).toBe(false);
    });
});

describe('cuerpoVivienda', () => {
    test('sin clave no envía la dirección', () => {
        expect(cuerpoVivienda({ barrio: 'Centro', direccion: 'Calle 60 # 28-12', clave: ' ', acepta: true })).toEqual({
            barrio: 'Centro',
            direccion: null,
            clave: null,
            zona: null,
            acepta: true,
        });
    });

    test('con clave envía la dirección y la clave', () => {
        expect(
            cuerpoVivienda({
                barrio: '',
                direccion: 'Calle 60 # 28-12',
                clave: 'AB12CD34',
                zona: 'ZT-01',
                acepta: false,
            }),
        ).toEqual({
            barrio: null,
            direccion: 'Calle 60 # 28-12',
            clave: 'AB12CD34',
            zona: 'ZT-01',
            acepta: false,
        });
    });
});
