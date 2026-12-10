import type { BoletinZona } from '../types/panel';
import type { Aviso } from './avisos';
import { xsrf } from './clima';

/** Contrato de S10 y S11 (odd/tasks/ia-boletin.md). */
export type EstadoBoletin = 'borrador' | 'publicado' | 'retirado';
export type TextoDe = 'ia' | 'plantilla';

/** Lo que se edita, con marcas `{H1}`. */
export interface TextosBoletin {
    titulo: string;
    resumen: string;
    que_haremos: string[];
    guias: string[];
    sms: string;
}

export interface Accion {
    id?: string;
    texto: string;
    fuente: string;
    url: string;
}

/** Lo que verá la comunidad: cifras ya reemplazadas. */
export interface VistaBoletin {
    titulo: string;
    resumen: string;
    que_haremos: string[];
    sms: string;
    acciones: Accion[];
    cuando_llamar: string;
}

export interface HechoBoletin {
    id: string;
    texto: string;
    valor: string;
    unidad?: string;
}

export interface GuiaDisponible {
    id: string;
    texto: string;
    fuente: string;
    url: string;
    amenaza: string;
}

export interface Boletin {
    id: number;
    decision_id: number;
    zona: string;
    amenaza: string;
    medida: string;
    estado: EstadoBoletin;
    texto_de: TextoDe;
    motivo_plantilla: string | null;
    plantilla: TextosBoletin;
    vista: VistaBoletin;
    hechos: HechoBoletin[];
    guias_disponibles: GuiaDisponible[];
    modelo?: string | null;
    origen?: string | null;
    ms?: number | null;
    creado_en: string;
    publicado_en: string | null;
}

export interface Redaccion {
    boletines: Boletin[];
    con_ia: number;
    con_plantilla: number;
}

/** `zonas[id].boletin` de /api/panel (S11). */
export type BoletinPublico = BoletinZona;

export const LIMITES = { titulo: 80, resumen: 280, que_haremos: 120, sms: 160, items: 3 } as const;

export const ESTADOS_BOLETIN: Record<EstadoBoletin, string> = {
    borrador: 'Borrador',
    publicado: 'Publicado',
    retirado: 'Retirado',
};

export const MARCA_IA = 'Texto redactado con apoyo de IA y revisado por Planeación';

/** Reemplaza cada `{Hn}` conocido por su valor; las marcas desconocidas quedan tal cual. */
export const conValores = (texto: string, hechos: HechoBoletin[]) =>
    texto.replace(/\{(H\d+)\}/g, (m, id: string) => hechos.find((h) => h.id === id)?.valor ?? m);

/** Longitud en caracteres con las marcas ya reemplazadas, como la mide el servidor (S5): puntos de código, como `chars()` en Rust. */
// oxlint-disable-next-line typescript/no-misused-spread
export const largo = (texto: string, hechos: HechoBoletin[]) => [...conValores(texto, hechos)].length;

/** De dónde salió el texto y, si fue la plantilla, por qué. */
export function textoDe(b: Pick<Boletin, 'texto_de' | 'motivo_plantilla'>): string {
    if (b.texto_de === 'ia') return 'Texto de la IA';
    return b.motivo_plantilla ? `Plantilla fija: ${b.motivo_plantilla}` : 'Plantilla fija';
}

export function resumenRedaccion(conIa: number, conPlantilla: number): string {
    const n = conIa + conPlantilla;
    return `${n} ${n === 1 ? 'boletín' : 'boletines'} en borrador: ${conIa} ${conIa === 1 ? 'redactado' : 'redactados'} con IA y ${conPlantilla} con la plantilla fija.`;
}

export type ErroresBoletin = Partial<Record<keyof TextosBoletin, string>>;

/**
 * Aviso inmediato de lo que quien edita puede romper (S5, S6). No reemplaza al servidor: él tiene la última palabra
 * y sus mensajes 422 se muestran junto al campo.
 */
export function revisarBorrador(p: TextosBoletin, hechos: HechoBoletin[]): ErroresBoletin {
    const e: ErroresBoletin = {};
    const conH1 = hechos.some((h) => h.id === 'H1');
    const cifras = (t: string): string | null => {
        if (!conH1 && t.includes('{H1}')) return 'Esta zona no tiene cifra publicable: quita {H1}.';
        return /\d/.test(conH1 ? t.replaceAll('{H1}', '') : t) ? 'Escribe las cifras solo con {H1}.' : null;
    };
    const campo = (k: 'titulo' | 'resumen' | 'sms', nombre: string) => {
        const c = cifras(p[k]);
        if (c) e[k] = c;
        else if (largo(p[k], hechos) > LIMITES[k]) e[k] = `${nombre} pasa de ${LIMITES[k]} caracteres.`;
    };
    campo('titulo', 'El título');
    campo('resumen', 'El resumen');
    campo('sms', 'El SMS');
    if (p.que_haremos.length > LIMITES.items) e.que_haremos = 'Escribe como máximo tres acciones en «Qué haremos».';
    else {
        for (const t of p.que_haremos) {
            const c = cifras(t);
            if (c) e.que_haremos = c;
            else if (largo(t, hechos) > LIMITES.que_haremos)
                e.que_haremos = 'Cada acción de «Qué haremos» llega hasta 120 caracteres.';
            if (e.que_haremos) break;
        }
    }
    if (p.guias.length > LIMITES.items) e.guias = 'Elige como máximo tres guías.';
    return e;
}

/** La vista de la comunidad armada en el navegador a partir de lo editado, para la vista previa en vivo. */
export function vistaPrevia(
    p: TextosBoletin,
    hechos: HechoBoletin[],
    guias: GuiaDisponible[],
    cuandoLlamar: string,
): VistaBoletin {
    const v = (t: string) => conValores(t, hechos);
    return {
        titulo: v(p.titulo),
        resumen: v(p.resumen),
        que_haremos: p.que_haremos.map(v).filter((t) => t.trim()),
        sms: v(p.sms),
        acciones: p.guias.flatMap((id) =>
            guias.filter((g) => g.id === id).map((g) => ({ id: g.id, texto: g.texto, fuente: g.fuente, url: g.url })),
        ),
        cuando_llamar: cuandoLlamar,
    };
}

const txt = (x: unknown) => (typeof x === 'string' ? x : '');
const lista = (x: unknown): unknown[] => (Array.isArray(x) ? x : []);

/** `zonas[id].boletin` leído con tolerancia: sin título o resumen no hay tarjeta. */
export function boletinPublico(x: unknown): BoletinPublico | null {
    if (!x || typeof x !== 'object') return null;
    const b = x as Record<string, unknown>;
    if (typeof b.titulo !== 'string' || typeof b.resumen !== 'string') return null;
    return {
        titulo: b.titulo,
        resumen: b.resumen,
        que_haremos: lista(b.que_haremos).filter((t): t is string => typeof t === 'string'),
        acciones: lista(b.acciones)
            .filter(
                (a): a is Record<string, unknown> =>
                    !!a && typeof a === 'object' && typeof (a as { texto?: unknown }).texto === 'string',
            )
            .map((a) => ({ texto: txt(a.texto), fuente: txt(a.fuente), url: txt(a.url) })),
        cuando_llamar: txt(b.cuando_llamar),
        publicado_en: typeof b.publicado_en === 'string' ? b.publicado_en : null,
        con_ia: b.con_ia === true,
    };
}

/** Solo enlaces http o https; cualquier otro esquema no se enlaza. */
export function urlSegura(u: string): string | null {
    try {
        const p = new URL(u).protocol;
        return p === 'https:' || p === 'http:' ? u : null;
    } catch {
        return null;
    }
}

const JSON_H = { Accept: 'application/json' };
const ESCRIBIR = () => ({ ...JSON_H, 'Content-Type': 'application/json', 'X-XSRF-TOKEN': xsrf() });
const SIN_CONEXION = 'No se pudo conectar con el servidor.';

async function mensaje(r: Response, otro: string): Promise<string> {
    if (r.status === 403) return 'Solo Planeación puede trabajar con boletines.';
    if (r.status === 429) return 'Demasiadas solicitudes seguidas. Espera un minuto y vuelve a intentar.';
    const c = (await r.json().catch(() => null)) as { errors?: Record<string, string[]>; message?: string } | null;
    return (typeof c?.message === 'string' && c.message) || Object.values(c?.errors ?? {})[0]?.[0] || otro;
}

/** GET /api/boletines?decision=. */
export async function listarBoletines(decision: number, signal?: AbortSignal): Promise<Boletin[] | string> {
    const r = await fetch(`/api/boletines?decision=${decision}`, { headers: JSON_H, signal }).catch(() => null);
    if (!r) return SIN_CONEXION;
    if (!r.ok) return mensaje(r, 'No se pudieron leer los boletines.');
    const c: unknown = await r.json().catch(() => null);
    const l = Array.isArray(c) ? c : (c as { boletines?: unknown } | null)?.boletines;
    return Array.isArray(l) ? (l as Boletin[]) : 'La lista de boletines llegó incompleta.';
}

/** POST /api/decisiones/{id}/boletines. Puede tardar más de un minuto; `signal` deja de esperar. */
export async function redactarBoletines(decision: number, signal?: AbortSignal): Promise<Redaccion | string> {
    const r = await fetch(`/api/decisiones/${decision}/boletines`, {
        method: 'POST',
        headers: ESCRIBIR(),
        signal,
    }).catch(() => null);
    if (!r) return signal?.aborted ? 'Dejaste de esperar la redacción.' : SIN_CONEXION;
    if (!r.ok) return mensaje(r, 'No se pudieron redactar los boletines.');
    const c = (await r.json().catch(() => null)) as Redaccion | null;
    return c && Array.isArray(c.boletines)
        ? { boletines: c.boletines, con_ia: c.con_ia ?? 0, con_plantilla: c.con_plantilla ?? 0 }
        : 'La respuesta llegó incompleta.';
}

/** PATCH /api/boletines/{id}. Un 422 trae los motivos del servidor por campo. */
export async function editarBoletin(
    id: number,
    p: TextosBoletin,
): Promise<Boletin | { errores: ErroresBoletin } | string> {
    const r = await fetch(`/api/boletines/${id}`, {
        method: 'PATCH',
        headers: ESCRIBIR(),
        body: JSON.stringify(p),
    }).catch(() => null);
    if (!r) return SIN_CONEXION;
    if (r.status === 422) {
        const c = (await r.json().catch(() => null)) as { errors?: Record<string, string[]>; message?: string } | null;
        const errores: ErroresBoletin = {};
        for (const [k, v] of Object.entries(c?.errors ?? {})) {
            const campo = k.split('.')[0] as keyof TextosBoletin;
            if (v[0] && !errores[campo]) errores[campo] = v[0];
        }
        if (Object.keys(errores).length) return { errores };
        return c?.message || 'El texto no pasó la verificación.';
    }
    if (!r.ok) return mensaje(r, 'No se pudo guardar el borrador.');
    return ((await r.json().catch(() => null)) as Boletin | null) ?? 'La respuesta llegó incompleta.';
}

async function accion(id: number, que: 'publicar' | 'retirar'): Promise<Boletin | string> {
    const r = await fetch(`/api/boletines/${id}/${que}`, { method: 'POST', headers: ESCRIBIR() }).catch(() => null);
    if (!r) return SIN_CONEXION;
    if (!r.ok) return mensaje(r, que === 'publicar' ? 'No se pudo publicar.' : 'No se pudo retirar.');
    return ((await r.json().catch(() => null)) as Boletin | null) ?? 'La respuesta llegó incompleta.';
}

export const publicarBoletin = (id: number) => accion(id, 'publicar');
export const retirarBoletin = (id: number) => accion(id, 'retirar');

/** POST /api/avisos con `boletin_id`: el SMS es el `vista.sms` del boletín publicado; no viaja texto libre (RF-A7). */
export async function enviarAvisoBoletin(zona: string, boletinId: number): Promise<Aviso | string> {
    const r = await fetch('/api/avisos', {
        method: 'POST',
        headers: ESCRIBIR(),
        body: JSON.stringify({ zona, boletin_id: boletinId }),
    }).catch(() => null);
    if (!r) return SIN_CONEXION;
    if (r.status === 422) {
        const c = (await r.json().catch(() => null)) as { errors?: Record<string, string[]>; message?: string } | null;
        return Object.values(c?.errors ?? {})[0]?.[0] || c?.message || 'El aviso no es válido.';
    }
    if (r.status === 403) return 'Solo Planeación puede enviar avisos.';
    if (r.status === 429) return 'Demasiados avisos seguidos. Espera un minuto.';
    if (!r.ok) return 'No se pudo enviar el aviso.';
    return ((await r.json().catch(() => null)) as Aviso | null) ?? 'No se pudo enviar el aviso.';
}
