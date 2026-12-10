import type { TextoDe } from './boletines';
import { xsrf } from './clima';

/** Contrato de S7 (odd/tasks/ia-acta.md). */
export type SeccionActa =
    | { titulo: string; tipo: 'prosa'; texto: string }
    | { titulo: string; tipo: 'tabla'; columnas: string[]; filas: string[][] };

export interface Acta {
    id: number;
    decision_id: number;
    texto_de: TextoDe;
    motivo_plantilla: string | null;
    titulo: string;
    secciones: SeccionActa[];
    aviso: string;
    markdown: string;
    modelo?: string | null;
    origen?: string | null;
    ms?: number | null;
    creada_en: string;
}

export const nombreArchivo = (decision: number) => `acta-decision-${decision}.md`;

/** De dónde salió la prosa y, si fue la plantilla, por qué. */
export function origenActa(a: Pick<Acta, 'texto_de' | 'motivo_plantilla'>): string {
    if (a.texto_de === 'ia') return 'Prosa redactada con IA';
    return a.motivo_plantilla ? `Prosa de la plantilla fija: ${a.motivo_plantilla}` : 'Prosa de la plantilla fija';
}

/** URL de un Blob con el `markdown` del servidor, para el enlace de descarga. */
export const urlMarkdown = (markdown: string) =>
    URL.createObjectURL(new Blob([markdown], { type: 'text/markdown;charset=utf-8' }));

const JSON_H = { Accept: 'application/json' };
const SIN_CONEXION = 'No se pudo conectar con el servidor.';

async function mensaje(r: Response, otro: string): Promise<string> {
    if (r.status === 403) return 'Solo Planeación puede trabajar con actas.';
    if (r.status === 429) return 'Demasiadas actas seguidas. Espera un minuto y vuelve a intentar.';
    const c = (await r.json().catch(() => null)) as { message?: string } | null;
    return (typeof c?.message === 'string' && c.message) || otro;
}

const valida = (c: unknown): c is Acta =>
    !!c && typeof c === 'object' && Array.isArray((c as Acta).secciones) && typeof (c as Acta).markdown === 'string';

/** GET /api/decisiones/{id}/acta. `null` si la decisión aún no tiene acta. */
export async function leerActa(decision: number, signal?: AbortSignal): Promise<Acta | null | string> {
    const r = await fetch(`/api/decisiones/${decision}/acta`, { headers: JSON_H, signal }).catch(() => null);
    if (!r) return SIN_CONEXION;
    if (r.status === 404) return null;
    if (!r.ok) return mensaje(r, 'No se pudo leer el acta.');
    const c: unknown = await r.json().catch(() => null);
    return valida(c) ? c : 'El acta llegó incompleta.';
}

/** POST /api/decisiones/{id}/acta: redacta y guarda una nueva. */
export async function redactarActa(decision: number, signal?: AbortSignal): Promise<Acta | string> {
    const r = await fetch(`/api/decisiones/${decision}/acta`, {
        method: 'POST',
        headers: { ...JSON_H, 'Content-Type': 'application/json', 'X-XSRF-TOKEN': xsrf() },
        signal,
    }).catch(() => null);
    if (!r) return signal?.aborted ? 'Dejaste de esperar la redacción.' : SIN_CONEXION;
    if (!r.ok) return mensaje(r, 'No se pudo redactar el acta.');
    const c: unknown = await r.json().catch(() => null);
    return valida(c) ? c : 'La respuesta llegó incompleta.';
}
