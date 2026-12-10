import { describe, expect, test } from 'vite-plus/test';

import { coincide, revisarVisita } from './visitas';

const inm = { id: 'INM-00042', dir: 'Calle 45B # 12-30', b: 'La Chinita' };

describe('coincide', () => {
    test('busca por código, dirección o barrio sin tildes ni mayúsculas', () => {
        expect(coincide(inm, '')).toBe(true);
        expect(coincide(inm, 'inm-00042')).toBe(true);
        expect(coincide(inm, '45b')).toBe(true);
        expect(coincide(inm, 'chínita')).toBe(true);
        expect(coincide(inm, 'Rebolo')).toBe(false);
    });
});

describe('revisarVisita', () => {
    test('con personas pide cuántas, de 1 a 30', () => {
        expect(revisarVisita({ hay_personas: true, personas: null, hogares: 1 })).toBe(
            'Escribe cuántas personas hay en la vivienda.',
        );
        expect(revisarVisita({ hay_personas: true, personas: NaN, hogares: 1 })).toBe(
            'Escribe cuántas personas hay en la vivienda.',
        );
        expect(revisarVisita({ hay_personas: true, personas: 0, hogares: 1 })).toBe(
            'El número de personas va de 1 a 30.',
        );
        expect(revisarVisita({ hay_personas: true, personas: 31, hogares: 1 })).toBe(
            'El número de personas va de 1 a 30.',
        );
        expect(revisarVisita({ hay_personas: true, personas: 4, hogares: 1 })).toBeNull();
    });

    test('sin personas no mira el conteo, pero sí los hogares', () => {
        expect(revisarVisita({ hay_personas: false, personas: null, hogares: 0 })).toBeNull();
        expect(revisarVisita({ hay_personas: false, personas: null, hogares: NaN })).toBe(
            'Escribe el número de hogares, de 0 en adelante.',
        );
    });
});
