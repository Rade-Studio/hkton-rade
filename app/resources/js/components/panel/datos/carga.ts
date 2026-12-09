import { useSyncExternalStore } from 'react';

import { ESPERADOS, tipoDe } from '../../../lib/datos';
import type { PanelDatos } from '../../../types/panel';

export interface Archivo {
    nombre: string;
    n: number | null;
    ok: boolean;
}
export interface Version {
    v: number;
    fecha: string;
    nota: string;
    inm: number;
    crit: number;
    activa: boolean;
}
export interface Carga {
    paso: 1 | 2 | 3;
    arch: Record<string, Archivo>;
    propios: boolean;
    vers: Version[];
}

/** `ST.carga` del lienzo: vive fuera de la pestaña para que cambiar de pestaña no borre lo subido. */
let carga: Carga | null = null;
const oyentes = new Set<() => void>();

export function useCarga(d: PanelDatos): [Carga, (c: Carga) => void] {
    carga ??= {
        paso: 1,
        arch: {},
        propios: false,
        vers: [
            {
                v: 1,
                fecha: '2026-12-09T15:00:00',
                nota: 'Datos del reto (organizador)',
                inm: d.inm.length,
                crit: d.meta.antes.crit,
                activa: true,
            },
        ],
    };
    const c = useSyncExternalStore(
        (f) => {
            oyentes.add(f);
            return () => oyentes.delete(f);
        },
        () => carga!,
    );
    return [c, poner];
}

function poner(c: Carga) {
    carga = c;
    oyentes.forEach((f) => f());
}

/** Lee los archivos en el navegador: cuenta filas (CSV) o elementos (GeoJSON) como en el lienzo. */
export async function leerArchivos(c: Carga, files: File[]): Promise<Carga> {
    const arch = { ...c.arch };
    let propios = c.propios;
    for (const f of files) {
        const t = tipoDe(f.name);
        if (!t) continue;
        let n: number | null;
        try {
            const txt = await f.text();
            n = t.endsWith('.geojson')
                ? (JSON.parse(txt) as { features: unknown[] }).features.length
                : txt.trim().split(/\r?\n/).length - 1;
        } catch {
            n = null;
        }
        arch[t] = { nombre: f.name, n, ok: n != null };
        propios = true;
    }
    return { ...c, arch, propios };
}

export const conSample = (c: Carga): Carga => ({
    ...c,
    arch: Object.fromEntries(ESPERADOS.map(([n, , , k]) => [n, { nombre: n, n: k, ok: true }])),
    propios: false,
});

/**
 * Publicar la carga revisada. HOY ES SOLO DEL NAVEGADOR, como en el lienzo: agrega la versión a la tabla
 * sin tocar el servidor. T6 la reemplaza por `POST /api/cargas/{n}/publicar` (docs/carga-de-datos.md).
 */
export function publicarVersion(c: Carga, d: PanelDatos): Carga {
    const vers = c.vers.map((x) => ({ ...x, activa: false }));
    vers.push({
        v: vers.length + 1,
        fecha: new Date().toISOString(),
        nota: c.propios ? 'Archivos subidos por Planeación' : 'Datos del reto (prueba de carga)',
        inm: d.cal.tot.inmuebles,
        crit: d.meta.antes.crit,
        activa: true,
    });
    return { ...c, vers, paso: 3, arch: {} };
}

/** «Volver a esta versión». T6: `POST /api/versiones/{v}/activar`. */
export const activarVersion = (c: Carga, v: number): Carga => ({
    ...c,
    vers: c.vers.map((x) => ({ ...x, activa: x.v === v })),
});
