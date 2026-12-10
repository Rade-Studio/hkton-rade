import type { Accion } from './boletines';
import { xsrf } from './clima';

export { textoDe, urlSegura } from './boletines';

/** Contrato de S8 y S9 (odd/tasks/ia-biblioteca.md). */
export type EstadoExplicacion = 'borrador' | 'aprobada' | 'retirada';
export type EstadoGeneracion = 'generada' | 'plantilla' | 'pendiente';

export interface TextosExplicacion {
    resumen: string;
    por_que: string[];
}

export interface Explicacion {
    id: number;
    clave: string;
    amenaza: string;
    nivel: string;
    medida: string;
    estado: EstadoExplicacion;
    texto_de: 'ia' | 'plantilla';
    motivo_plantilla: string | null;
    plantilla?: TextosExplicacion & { guias?: string[] };
    ejemplo?: TextosExplicacion & { acciones?: Accion[] };
    marcadores?: { nombre: string; que_es: string }[];
    modelo?: string | null;
    ms?: number | null;
    creada_en?: string;
    aprobada_en?: string | null;
}

export interface ResultadoClave {
    clave: string;
    estado: EstadoGeneracion;
}

export interface Tanda {
    resultado: ResultadoClave[];
    pendientes: number;
    explicaciones: Explicacion[];
}

/** `explicacion` de `POST /api/vivienda`, con los marcadores ya llenos por el servidor. */
export interface ExplicacionVivienda {
    resumen: string;
    por_que: string[];
    acciones: Accion[];
    con_ia: boolean;
}

export const ESTADOS_EXPLICACION: Record<EstadoExplicacion, string> = {
    borrador: 'Borrador',
    aprobada: 'Aprobada',
    retirada: 'Retirada',
};

export const ESTADOS_GENERACION: Record<EstadoGeneracion, string> = {
    generada: 'Lista con IA',
    plantilla: 'Lista con la plantilla fija',
    pendiente: 'Pendiente',
};

export const MARCA_IA_EXPLICACION = 'Texto redactado con IA y revisado por Planeación';

/** Límite del servidor para generar (S7). */
export const POR_MINUTO = 2;

const pl = (n: number, uno: string, varios: string) => `${n} ${n === 1 ? uno : varios}`;

/** Texto del progreso con lo que ya respondió el servidor y cuántas quedan. */
export function progresoGeneracion(resultado: ResultadoClave[], pendientes: number): string {
    const ia = resultado.filter((r) => r.estado === 'generada').length;
    const fija = resultado.filter((r) => r.estado === 'plantilla').length;
    const listas = ia + fija;
    const total = listas + pendientes;
    const quedan =
        pendientes === 0
            ? 'No queda ninguna pendiente.'
            : `${pendientes === 1 ? 'Queda' : 'Quedan'} ${pl(pendientes, 'pendiente', 'pendientes')}.`;
    return `${listas} de ${pl(total, 'combinación lista', 'combinaciones listas')}: ${ia} con IA y ${fija} con la plantilla fija. ${quedan}`;
}

export const listaParaAprobar = (e: Pick<Explicacion, 'estado'>) => e.estado === 'borrador';

/** «Aprobar las revisadas»: ids marcados como leídos que siguen en borrador, en el orden de la lista. */
export const aprobables = (lista: Pick<Explicacion, 'id' | 'estado'>[], marcadas: ReadonlySet<number>) =>
    lista.filter((e) => marcadas.has(e.id) && listaParaAprobar(e)).map((e) => e.id);

export function resumenAprobacion(ok: string[], fallas: { clave: string; motivo: string }[]): string {
    const a = ok.length === 1 ? 'Se aprobó 1 explicación.' : `Se aprobaron ${ok.length} explicaciones.`;
    if (!fallas.length) return a;
    const verbo = fallas.length === 1 ? 'No se pudo aprobar' : 'No se pudieron aprobar';
    return `${a} ${verbo} ${fallas.length}: ${fallas.map((f) => `${f.clave} (${f.motivo})`).join('; ')}.`;
}

/** Milisegundos que faltan para poder enviar otra tanda sin pasar de 2 por minuto. */
export function esperaMs(envios: number[], ahora: number): number {
    const recientes = envios.filter((t) => ahora - t < 60_000);
    if (recientes.length < POR_MINUTO) return 0;
    return recientes[recientes.length - POR_MINUTO] + 60_000 - ahora;
}

const txt = (x: unknown) => (typeof x === 'string' ? x : '');
const lista = (x: unknown): unknown[] => (Array.isArray(x) ? x : []);

/** `explicacion` leída con tolerancia: sin resumen no hay explicación. */
export function explicacionVivienda(x: unknown): ExplicacionVivienda | null {
    if (!x || typeof x !== 'object') return null;
    const e = x as Record<string, unknown>;
    if (typeof e.resumen !== 'string') return null;
    return {
        resumen: e.resumen,
        por_que: lista(e.por_que).filter((t): t is string => typeof t === 'string'),
        acciones: lista(e.acciones)
            .filter(
                (a): a is Record<string, unknown> =>
                    !!a && typeof a === 'object' && typeof (a as { texto?: unknown }).texto === 'string',
            )
            .map((a) => ({ texto: txt(a.texto), fuente: txt(a.fuente), url: txt(a.url) })),
        con_ia: e.con_ia === true,
    };
}

const JSON_H = { Accept: 'application/json' };
const ESCRIBIR = () => ({ ...JSON_H, 'Content-Type': 'application/json', 'X-XSRF-TOKEN': xsrf() });
const SIN_CONEXION = 'No se pudo conectar con el servidor.';

async function mensaje(r: Response, otro: string): Promise<string> {
    if (r.status === 403) return 'Solo Planeación puede trabajar con explicaciones.';
    if (r.status === 429) return 'Demasiadas solicitudes seguidas. Espera un minuto y vuelve a intentar.';
    const c = (await r.json().catch(() => null)) as { errors?: Record<string, string[]>; message?: string } | null;
    return c?.errors?.ia?.[0] || Object.values(c?.errors ?? {})[0]?.[0] || c?.message || otro;
}

/** GET /api/explicaciones. */
export async function listarExplicaciones(): Promise<Explicacion[] | string> {
    const r = await fetch('/api/explicaciones', { headers: JSON_H }).catch(() => null);
    if (!r) return SIN_CONEXION;
    if (!r.ok) return mensaje(r, 'No se pudieron leer las explicaciones.');
    const c = (await r.json().catch(() => null)) as { explicaciones?: unknown } | null;
    return Array.isArray(c?.explicaciones)
        ? (c.explicaciones as Explicacion[])
        : 'La lista de explicaciones llegó incompleta.';
}

/** POST /api/explicaciones/generar: una tanda. `{ esperar: true }` ante 429. */
export async function generarExplicaciones(signal?: AbortSignal): Promise<Tanda | { esperar: true } | string> {
    const r = await fetch('/api/explicaciones/generar', { method: 'POST', headers: ESCRIBIR(), signal }).catch(
        () => null,
    );
    if (!r) return signal?.aborted ? 'Cancelaste la generación.' : SIN_CONEXION;
    if (r.status === 429) return { esperar: true };
    if (!r.ok) return mensaje(r, 'No se pudo generar la biblioteca.');
    const c = (await r.json().catch(() => null)) as Partial<Tanda> | null;
    return c && Array.isArray(c.resultado)
        ? {
              resultado: c.resultado,
              pendientes: typeof c.pendientes === 'number' ? c.pendientes : 0,
              explicaciones: Array.isArray(c.explicaciones) ? c.explicaciones : [],
          }
        : 'La respuesta llegó incompleta.';
}

/** Respuesta 429 de aprobar: segundos de `Retry-After`, o `null` si no vino. */
export type Esperar = { esperar: number | null };

/** POST /api/explicaciones/{id}/aprobar. Funciona con la IA apagada. */
export async function aprobarExplicacion(id: number): Promise<Explicacion | Esperar | string> {
    const r = await fetch(`/api/explicaciones/${id}/aprobar`, { method: 'POST', headers: ESCRIBIR() }).catch(
        () => null,
    );
    if (!r) return SIN_CONEXION;
    if (r.status === 429) {
        const s = Number(r.headers.get('Retry-After'));
        return { esperar: r.headers.get('Retry-After') !== null && Number.isFinite(s) && s >= 0 ? s : null };
    }
    if (!r.ok) return mensaje(r, 'No se pudo aprobar.');
    return ((await r.json().catch(() => null)) as Explicacion | null) ?? 'La respuesta llegó incompleta.';
}

export type Paso =
    | { paso: 'siguiente' }
    | { paso: 'esperar'; ms: number }
    | { paso: 'falla'; motivo: string }
    | { paso: 'parar' };

/** Qué hacer tras aprobar una: seguir, esperar el límite y reintentar la misma, anotar la falla o parar. */
export function pasoAprobacion(r: Explicacion | Esperar | string, cancelado: boolean, ahora: number): Paso {
    if (cancelado) return { paso: 'parar' };
    if (typeof r === 'string') return { paso: 'falla', motivo: r };
    if ('esperar' in r)
        return { paso: 'esperar', ms: r.esperar !== null ? r.esperar * 1000 : 60_000 - (ahora % 60_000) };
    return { paso: 'siguiente' };
}
