import { useEffect, useSyncExternalStore } from 'react';

import { xsrf } from '../../../lib/clima';
import { ESPERADOS, tipoDe } from '../../../lib/datos';
import type { Calidad } from '../../../types/panel';

export interface Archivo {
    nombre: string;
    n: number | null;
    ok: boolean;
    /** el archivo elegido; los de «Probar con los archivos de muestra» no lo traen */
    file?: File;
}
export interface Version {
    v: number;
    fecha: string;
    nota: string;
    inm: number;
    crit: number;
    activa: boolean;
}
export interface Cifras {
    viviendas: number;
    criticas: number;
    personas: number;
    zonas: number;
}
/** Respuesta de `POST /api/cargas`: la limpieza y qué cambia, o lo que impide publicar. */
export interface Revision {
    n: number;
    errores: string[];
    cal: Calidad | null;
    en_uso: Cifras & { v: number };
    nueva: Cifras | null;
}
export interface Carga {
    paso: 1 | 2 | 3;
    arch: Record<string, Archivo>;
    propios: boolean;
    /** probar con los archivos del reto que están en el servidor */
    muestra: boolean;
    vers: Version[];
    rev: Revision | null;
    ocupado: boolean;
    error: string | null;
}

/** `ST.carga` del lienzo: vive fuera de la pestaña para que cambiar de pestaña no borre lo subido. */
let carga: Carga = {
    paso: 1,
    arch: {},
    propios: false,
    muestra: false,
    vers: [],
    rev: null,
    ocupado: false,
    error: null,
};
let pedidas = false;
const oyentes = new Set<() => void>();
const alCambiarDatos = new Set<() => void>();

export function useCarga(): [Carga, (c: Carga) => void] {
    const c = useSyncExternalStore(
        (f) => {
            oyentes.add(f);
            return () => oyentes.delete(f);
        },
        () => carga,
    );
    useEffect(() => {
        if (pedidas) return;
        pedidas = true;
        void versiones().then((vers) => poner({ ...carga, vers }));
    }, []);
    return [c, poner];
}

/** El layout vuelve a pedir `/api/panel` cuando se publica o se activa otra versión. */
export function alCambiarLosDatos(f: () => void) {
    alCambiarDatos.add(f);
    return () => {
        alCambiarDatos.delete(f);
    };
}

function poner(c: Carga) {
    carga = c;
    oyentes.forEach((f) => f());
}

/** Lee los archivos en el navegador: cuenta filas (CSV) o elementos (GeoJSON) como en el lienzo. */
export async function leerArchivos(c: Carga, files: File[]): Promise<Carga> {
    const arch = c.muestra ? {} : { ...c.arch };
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
        arch[t] = { nombre: f.name, n, ok: n != null, file: f };
        propios = true;
    }
    return { ...c, arch, propios, muestra: false };
}

export const conSample = (c: Carga): Carga => ({
    ...c,
    arch: Object.fromEntries(ESPERADOS.map(([n, , , k]) => [n, { nombre: n, n: k, ok: true }])),
    propios: false,
    muestra: true,
});

/** «Revisar →»: sube la carga y el motor la limpia en el servidor, sin ponerla en uso. */
export async function revisar(c: Carga): Promise<Carga> {
    const fd = new FormData();
    for (const [tipo, a] of Object.entries(c.arch)) if (a.ok && a.file) fd.append('archivos[]', a.file, tipo);
    if (c.muestra) fd.append('muestra', 'true');
    const r = await pedir('/api/cargas', fd);
    if (!r.ok) return { ...c, error: await mensaje(r) };
    return { ...c, rev: (await r.json()) as Revision, paso: 2, error: null };
}

/** Publica la carga revisada: `/api/panel` ya sirve los datos nuevos, sin reiniciar. */
export async function publicarVersion(c: Carga): Promise<Carga> {
    const r = await pedir(`/api/cargas/${c.rev!.n}/publicar`);
    if (!r.ok) return { ...c, error: await mensaje(r) };
    avisar();
    return { ...c, vers: await versiones(), paso: 3, arch: {}, propios: false, muestra: false, rev: null, error: null };
}

/** «Volver a esta versión». */
export async function activarVersion(c: Carga, v: number): Promise<Carga> {
    const r = await pedir(`/api/versiones/${v}/activar`);
    if (!r.ok) return { ...c, error: await mensaje(r) };
    avisar();
    return { ...c, vers: await versiones(), error: null };
}

function avisar() {
    alCambiarDatos.forEach((f) => f());
}

/** Si falla, deja la lista que había y la vuelve a pedir la próxima vez que se abra Cargar. */
async function versiones(): Promise<Version[]> {
    const r = await fetch('/api/versiones', { headers: { Accept: 'application/json' } }).catch(() => null);
    if (!r?.ok) {
        pedidas = false;
        return carga.vers;
    }
    const filas = (await r.json()) as {
        v: number;
        created_at: string;
        origen: string;
        viviendas: number;
        criticas: number;
        activa: boolean;
    }[];
    return filas.map((x) => ({
        v: x.v,
        fecha: x.created_at,
        nota: x.origen,
        inm: x.viviendas,
        crit: x.criticas,
        activa: x.activa,
    }));
}

const pedir = (url: string, body?: FormData) =>
    fetch(url, { method: 'POST', body, headers: { Accept: 'application/json', 'X-XSRF-TOKEN': xsrf() } });

async function mensaje(r: Response): Promise<string> {
    try {
        const j = (await r.json()) as { message?: string; errors?: Record<string, string[]> };
        return Object.values(j.errors ?? {})[0]?.[0] ?? j.message ?? `Error ${r.status}`;
    } catch {
        return `Error ${r.status}`;
    }
}
