import { describe, expect, test } from 'vite-plus/test';

import { claveEnvio, puedeEnviar, resumenEnvio } from './avisos';

describe('reglas de «Avisar a N hogares»', () => {
    test('solo datos de hoy o del pronóstico permiten el envío real', () => {
        expect(puedeEnviar('sep')).toBe(true);
        expect(puedeEnviar('pron')).toBe(true);
        expect(puedeEnviar('hist')).toBe(false);
        expect(puedeEnviar('manual')).toBe(false);
    });

    test('la clave no depende del orden de las zonas y sí de la hora', () => {
        expect(claveEnvio(['Z2', 'Z1'], 'h1')).toBe(claveEnvio(['Z1', 'Z2'], 'h1'));
        expect(claveEnvio(['Z1'], 'h1')).not.toBe(claveEnvio(['Z1'], 'h2'));
    });

    test('el resumen separa enviados, registro y errores', () => {
        const r = resumenEnvio(
            [
                { estado: 'enviado', envios: [{ estado: 'enviado' }, { estado: 'error' }] },
                { estado: 'registro', envios: [] },
                { estado: 'error', envios: [{ estado: 'error' }] },
                'No se pudo enviar.',
            ],
            4,
        );
        expect(r).toBe(
            '3 de 4 zonas registradas · 1 con SMS enviado (1 SMS) · 1 solo registro · 1 con error · No se pudo enviar.',
        );
    });

    test('todo en registro no menciona SMS enviados', () => {
        expect(resumenEnvio([{ estado: 'registro', envios: [] }], 1)).toBe(
            '1 de 1 zonas registradas · 1 solo registro: no salió ningún SMS.',
        );
    });
});
