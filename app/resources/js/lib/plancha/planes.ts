/** Hoja Plan en tres partes (S3 de odd/tasks/planes.md) y su reparto en columnas (S4). */
import { DESDE_PLAN_AMPLIO } from './mapa';

export type Parte = 'planear' | 'aprobados' | 'completo';

export const PARTES: Parte[] = ['planear', 'aprobados', 'completo'];

/** Nombre de la pestaña; «Planes aprobados» lleva la cuenta de planes cuando se conoce. */
export function nombreParte(p: Parte, planes: number | null): string {
    if (p === 'planear') return 'Planear';
    if (p === 'completo') return 'Plan completo';
    return planes == null ? 'Planes aprobados' : `Planes aprobados (${planes})`;
}

/** Parte a la que lleva una tecla del selector (flechas con vuelta, Inicio y Fin); `null` si la tecla no mueve. */
export function parteConTecla(actual: Parte, tecla: string): Parte | null {
    const i = PARTES.indexOf(actual);
    const n = PARTES.length;
    if (tecla === 'ArrowRight') return PARTES[(i + 1) % n];
    if (tecla === 'ArrowLeft') return PARTES[(i + n - 1) % n];
    if (tecla === 'Home') return PARTES[0];
    if (tecla === 'End') return PARTES[n - 1];
    return null;
}

/** Cuántos planes (decisiones) hay; `null` mientras cargan o si falló la lectura. */
export const contarPlanes = (datos: { decisiones: unknown[] } | null | undefined): number | null =>
    datos ? datos.decisiones.length : null;

/** Del más nuevo al más viejo, sin tocar la lista recibida. */
export const recientes = <T extends { id: number }>(xs: T[]): T[] => [...xs].sort((a, b) => b.id - a.id);

/** Frase de las zonas que ya están en un plan (`en_plan`, `sin_plan` de GET /api/estrategias); `null` sin esos campos. */
export function textoEnPlan(e: { en_plan?: unknown[]; sin_plan?: number }): string | null {
    if (!Array.isArray(e.en_plan)) return null;
    const n = e.en_plan.length;
    if (n === 0) return 'Ninguna zona está en un plan todavía.';
    const base =
        n === 1
            ? '1 zona ya está en un plan y no entra en el cálculo.'
            : `${n} zonas ya están en un plan y no entran en el cálculo.`;
    if (typeof e.sin_plan !== 'number') return base;
    return `${base} ${e.sin_plan === 1 ? 'Queda 1 sin plan.' : `Quedan ${e.sin_plan} sin plan.`}`;
}

/** «Planear» va en dos columnas (decisión e IA) con la hoja amplia, que solo existe desde 1280 px. */
export const columnasPlan = (vw: number, amplio: boolean): 1 | 2 => (amplio && vw >= DESDE_PLAN_AMPLIO ? 2 : 1);

/** Acordeón de «Planes aprobados» (S3 de odd/tasks/biblioteca-acordeon.md): abierto por defecto el más nuevo. */
export const abiertosIniciales = (ids: number[]): Set<number> => new Set(ids.length ? [Math.max(...ids)] : []);

/** Al aprobar un plan queda abierto solo ese; los anteriores se cierran para no alargar la lista. */
export const abiertosAlAprobar = (_abiertos: Set<number>, id: number): Set<number> => new Set([id]);

/** Abre o cierra un plan, sin tocar el conjunto recibido. */
export function alternarPlan(abiertos: Set<number>, id: number): Set<number> {
    const n = new Set(abiertos);
    if (n.has(id)) n.delete(id);
    else n.add(id);
    return n;
}

/** «Abrir todos» (todos los ids) o «Cerrar todos» (ninguno). */
export const todosLosPlanes = (ids: number[], abrir: boolean): Set<number> => new Set(abrir ? ids : []);
