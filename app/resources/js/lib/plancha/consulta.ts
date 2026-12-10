/**
 * Consultas largas que siguen en segundo plano (S5 de odd/tasks/planes.md): viven fuera del árbol de React, así
 * que cambiar de parte o salir de la hoja y volver no las cancela ni pierde su resultado. Una entrada por clave.
 */
export type Entrada<P, T> =
    | { estado: 'esperando'; pedido: P; inicio: number }
    | { estado: 'lista'; pedido: P; inicio: number; valor: T }
    | { estado: 'error'; pedido: P; inicio: number; msg: string };

export interface Foto<P, T> {
    /** la última consulta pedida */
    ultima: Entrada<P, T> | null;
    /** alguna consulta sigue esperando */
    enCurso: boolean;
}

export function crearConsultas<P, T>(clave: (p: P) => string) {
    const entradas = new Map<string, Entrada<P, T>>();
    const enVuelo = new Map<string, Promise<void>>();
    const oyentes = new Set<() => void>();
    let ultima: string | null = null;
    // Cambia al vaciar: el resultado de una consulta lanzada antes ya no se guarda.
    let tanda = 0;
    let foto: Foto<P, T> = { ultima: null, enCurso: false };

    const cambiar = () => {
        foto = {
            ultima: ultima === null ? null : (entradas.get(ultima) ?? null),
            enCurso: [...entradas.values()].some((e) => e.estado === 'esperando'),
        };
        oyentes.forEach((f) => f());
    };

    return {
        /** Lanza la consulta (o se une a la que ya corre con la misma clave). `{ error }` la deja como error. */
        pedir: (pedido: P, f: (p: P) => Promise<T | { error: string }>, ahora = Date.now()): Promise<void> => {
            const k = clave(pedido);
            ultima = k;
            const ya = enVuelo.get(k);
            if (ya) {
                cambiar();
                return ya;
            }
            entradas.set(k, { estado: 'esperando', pedido, inicio: ahora });
            cambiar();
            const lanzada = tanda;
            const p = f(pedido).then((r) => {
                if (lanzada !== tanda) return;
                enVuelo.delete(k);
                const e =
                    r && typeof r === 'object' && 'error' in r && typeof r.error === 'string'
                        ? ({ estado: 'error', pedido, inicio: ahora, msg: r.error } as const)
                        : { estado: 'lista' as const, pedido, inicio: ahora, valor: r as T };
                entradas.set(k, e);
                cambiar();
            });
            enVuelo.set(k, p);
            return p;
        },
        de: (pedido: P) => entradas.get(clave(pedido)) ?? null,
        /** Olvida todo, también lo que corre: lo pedido antes ya no corresponde a lo que hay ahora. */
        vaciar: () => {
            tanda += 1;
            entradas.clear();
            enVuelo.clear();
            ultima = null;
            cambiar();
        },
        leer: () => foto,
        suscribir: (f: () => void) => {
            oyentes.add(f);
            return () => void oyentes.delete(f);
        },
    };
}
