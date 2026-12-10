import { xsrf } from './clima';
import type { Criterio } from './decisiones';

/** Contrato de S14 (odd/tasks/segunda-opinion.md). Montos en miles de pesos, enteros. */
export interface EstadoIa {
    disponible: boolean;
    encendida: boolean;
    modelo: string | null;
    origen: string;
}

export type Veredicto = 'aprobar' | 'aprobar_con_reservas' | 'revisar';
export type Gravedad = 'alta' | 'media' | 'baja';

export interface Objecion {
    titulo: string;
    gravedad: Gravedad;
    texto: string;
    hechos: string[];
}

export interface Mejora {
    titulo: string;
    texto: string;
    hechos: string[];
}

export interface Hecho {
    id: string;
    texto: string;
    valor: string;
    herramienta: string;
}

/** Respuesta 200 de POST /api/segunda-opinion. */
export interface SegundaOpinion {
    id: number;
    veredicto: Veredicto;
    objeciones: Objecion[];
    mejora: Mejora | null;
    hechos: Hecho[];
    consultas: string[];
    descartadas: number;
    modelo: string;
    origen: string;
    ms: number;
}

export const VEREDICTOS: Record<Veredicto, string> = {
    aprobar: 'Aprobar',
    aprobar_con_reservas: 'Aprobar con reservas',
    revisar: 'Revisar antes de aprobar',
};

export const GRAVEDADES: Record<Gravedad, string> = {
    alta: 'Gravedad alta',
    media: 'Gravedad media',
    baja: 'Gravedad baja',
};

const ORDEN: Record<Gravedad, number> = { alta: 0, media: 1, baja: 2 };

/** Hasta tres objeciones, de la más grave a la menos grave; a igual gravedad conserva el orden recibido. */
export const ordenarObjeciones = (os: Objecion[]): Objecion[] =>
    [...os].sort((a, b) => ORDEN[a.gravedad] - ORDEN[b.gravedad]).slice(0, 3);

/** Los hechos citados con su texto y valor del motor; omite los que no llegaron. */
export const hechosCitados = (ids: string[], hechos: Hecho[]): Hecho[] =>
    ids.flatMap((id) => hechos.filter((h) => h.id === id).slice(0, 1));

const HERRAMIENTAS: Record<string, string> = {
    comparar_estrategias: 'estrategias',
    robustez_de_zonas: 'robustez',
    calidad_de_datos: 'calidad de datos',
    condicion_de_hoy: 'condición de hoy',
    siguiente_zona: 'zona siguiente',
    intervenciones_actuales: 'intervenciones',
};

/** Qué consultó la IA, con nombres legibles y sin repetir; un nombre desconocido se muestra tal cual. */
export const nombresConsultas = (consultas: string[]): string[] => [
    ...new Set(consultas.map((c) => HERRAMIENTAS[c] ?? c)),
];

/** «1 objeción descartada» o «N objeciones descartadas» por no pasar la verificación de cifras. */
export const textoDescartadas = (n: number) =>
    `${n} ${n === 1 ? 'objeción descartada' : 'objeciones descartadas'} por no pasar la verificación de cifras`;

/** Texto corto junto al interruptor: estado, modelo y origen. */
export function textoInterruptor(ia: EstadoIa): string {
    const quien = [ia.modelo, ia.origen].filter(Boolean).join(' · ');
    return `${ia.encendida ? 'Encendida' : 'Apagada'}${quien ? ` · ${quien}` : ''}`;
}

/** Milisegundos como segundos con una cifra decimal: «18,4 s». */
export const segundos = (ms: number) => `${(ms / 1000).toLocaleString('es-CO', { maximumFractionDigits: 1 })} s`;

export const IA_OCUPADA =
    'El servidor de IA está ocupado o no responde. Puedes aprobar sin la segunda opinión o volver a intentar.';

const JSON_H = { Accept: 'application/json' };
const ESCRIBIR = () => ({ ...JSON_H, 'Content-Type': 'application/json', 'X-XSRF-TOKEN': xsrf() });

const esEstado = (c: unknown): c is EstadoIa =>
    !!c &&
    typeof c === 'object' &&
    typeof (c as EstadoIa).disponible === 'boolean' &&
    typeof (c as EstadoIa).encendida === 'boolean';

/** GET /api/ia; `null` si no se pudo leer. «No disponible» llega como `disponible: false`, no como `null`. */
export async function leerIa(): Promise<EstadoIa | null> {
    const r = await fetch('/api/ia', { headers: JSON_H }).catch(() => null);
    if (!r?.ok) return null;
    const c: unknown = await r.json().catch(() => null);
    return esEstado(c) ? c : null;
}

/** POST /api/ia. El nuevo estado o el mensaje para mostrar. */
export async function cambiarIa(encendida: boolean): Promise<EstadoIa | string> {
    const r = await fetch('/api/ia', {
        method: 'POST',
        headers: ESCRIBIR(),
        body: JSON.stringify({ encendida }),
    }).catch(() => null);
    if (!r) return 'No se pudo conectar con el servidor. La IA no cambió.';
    if (r.ok) {
        const c: unknown = await r.json().catch(() => null);
        return esEstado(c) ? c : 'No se pudo cambiar la IA.';
    }
    return fallo(r, 'Solo Planeación puede encender o apagar la IA.', 'No se pudo cambiar la IA.');
}

/** POST /api/segunda-opinion. La opinión o el mensaje para mostrar; un 503 trae el `message` del servidor o, sin él, `IA_OCUPADA`. */
export async function pedirSegundaOpinion(monto: number, criterio: Criterio): Promise<SegundaOpinion | string> {
    const r = await fetch('/api/segunda-opinion', {
        method: 'POST',
        headers: ESCRIBIR(),
        body: JSON.stringify({ monto, criterio }),
    }).catch(() => null);
    if (!r) return 'No se pudo conectar con el servidor. Puedes aprobar sin la segunda opinión.';
    if (r.ok) {
        const c = (await r.json().catch(() => null)) as SegundaOpinion | null;
        return c && Array.isArray(c.objeciones) && Array.isArray(c.hechos)
            ? c
            : 'La respuesta de la IA llegó incompleta.';
    }
    if (r.status === 503) {
        const c = (await r.json().catch(() => null)) as { message?: unknown } | null;
        return typeof c?.message === 'string' && c.message ? c.message : IA_OCUPADA;
    }
    return fallo(r, 'Solo Planeación puede pedir una segunda opinión.', 'No se pudo obtener la segunda opinión.');
}

async function fallo(r: Response, prohibido: string, otro: string): Promise<string> {
    if (r.status === 403) return prohibido;
    if (r.status === 429) return 'Demasiadas solicitudes seguidas. Espera un minuto y vuelve a intentar.';
    const c = (await r.json().catch(() => null)) as { errors?: Record<string, string[]>; message?: string } | null;
    return Object.values(c?.errors ?? {})[0]?.[0] ?? c?.message ?? otro;
}
