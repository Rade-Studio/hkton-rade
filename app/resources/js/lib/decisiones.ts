import { xsrf } from './clima';
import { cop, fmt, type Rol } from './panel';
import type { Medida } from '../types/panel';

/** Contrato de S10.11: montos y costos en miles de pesos, enteros. */
export type Criterio = 'criticos' | 'vulnerables' | 'costo_beneficio';
export type EstadoIntervencion = 'aprobada' | 'en_ejecucion' | 'verificada' | 'cancelada';

export interface ZonaEstrategia {
    zona: string;
    medida: Medida;
    costo: number;
    bajan: number;
}

export interface Estrategia {
    criterio: Criterio;
    nombre: string;
    aprobable: boolean;
    motivo: string | null;
    gasto: number;
    zonas: ZonaEstrategia[];
    /** críticos esperados con los planes vigentes, antes de sumar esta estrategia */
    criticos_antes: number;
    criticos_despues: number;
    personas: number;
    menores_5: number;
    adultos_mayores: number;
    discapacidad: number;
}

/** GET /api/estrategias?monto= */
export interface Estrategias {
    version: number;
    monto: number;
    criticos_antes: number;
    estrategias: Estrategia[];
    /** zonas con plan vigente (S2 de odd/tasks/planes.md); pueden faltar en servidores anteriores */
    en_plan?: { zona: string; estado: EstadoIntervencion }[];
    /** cuántas zonas quedan sin plan */
    sin_plan?: number;
}

export interface Evento {
    de: EstadoIntervencion | null;
    a: EstadoIntervencion;
    nota: string | null;
    user_id: number | null;
    created_at: string;
}

/** Lo que Campo recibe de cada intervención y lo que devuelve «avanzar». */
export interface IntervencionCampo {
    id: number;
    zona: string;
    medida: Medida;
    estado: EstadoIntervencion;
}

export interface Intervencion extends IntervencionCampo {
    costo: number;
    bajan: number | null;
    eventos: Evento[];
}

export interface Decision {
    id: number;
    criterio: Criterio;
    monto: number;
    gasto: number;
    criticos_antes: number;
    criticos_despues: number;
    personas: number;
    menores_5: number;
    adultos_mayores: number;
    discapacidad: number;
    nota: string | null;
    user_id: number | null;
    created_at: string;
    intervenciones: Intervencion[];
}

/** Las cifras vienen vacías cuando los datos en uso no tienen el plan calculado. */
export interface Resumen {
    criticos_hoy: number | null;
    criticos_esperados: number | null;
    bajan_esperados: number | null;
    bajan_en_ejecucion: number | null;
    bajan_verificados: number | null;
}

/** GET /api/intervenciones para Planeación. */
export interface IntervencionesPlaneacion {
    version: number;
    resumen: Resumen;
    decisiones: Decision[];
}

/** GET /api/intervenciones para Campo: solo las aprobadas y en ejecución. */
export interface IntervencionesCampo {
    version: number;
    intervenciones: IntervencionCampo[];
}

/** Respuesta 201 de POST /api/decisiones. */
export interface DecisionCreada {
    decision: Omit<Decision, 'intervenciones'> & { version: number };
    intervenciones: (IntervencionCampo & { costo: number })[];
}

export const CRITERIOS: Record<Criterio, string> = {
    criticos: 'Más críticos primero',
    vulnerables: 'Más vulnerables primero',
    costo_beneficio: 'Mejor costo-beneficio',
};

export const ESTADOS: Record<EstadoIntervencion, string> = {
    aprobada: 'Aprobada',
    en_ejecucion: 'En ejecución',
    verificada: 'Verificada',
    cancelada: 'Cancelada',
};

/** Color de la pastilla de cada estado (tokens de design/plancha). */
export const COLOR_ESTADO: Record<EstadoIntervencion, string> = {
    aprobada: '#1f5fbf',
    en_ejecucion: '#9a6f0b',
    verificada: '#2f7d4a',
    cancelada: '#59616c',
};

export interface Paso {
    a: EstadoIntervencion;
    etiqueta: string;
    notaObligatoria: boolean;
}

/** Siguientes pasos que el rol puede dar desde un estado (S10.6). */
export function siguientesPasos(estado: EstadoIntervencion, rol: Rol): Paso[] {
    if (rol === 'planeacion' && estado === 'aprobada')
        return [
            { a: 'en_ejecucion', etiqueta: 'Iniciar ejecución', notaObligatoria: false },
            { a: 'cancelada', etiqueta: 'Cancelar', notaObligatoria: false },
        ];
    if (rol === 'campo' && estado === 'en_ejecucion')
        return [{ a: 'verificada', etiqueta: 'Confirmar ejecución', notaObligatoria: true }];
    return [];
}

/** El control de presupuesto está en millones de pesos; la API usa miles, enteros. */
export const millonesAMiles = (m: number) => Math.round(m * 1000);
export const milesAMillones = (miles: number) => miles / 1000;

/** Miles de pesos como en el resto del panel: «$4,8 mil M» o «$950 M». */
export const dinero = (miles: number) => cop(milesAMillones(miles));

export const vulnerables = (e: Pick<Estrategia, 'menores_5' | 'adultos_mayores' | 'discapacidad'>) =>
    e.menores_5 + e.adultos_mayores + e.discapacidad;

/** Texto de la confirmación de «Aprobar esta estrategia». */
export function resumenConfirmacion(monto: number, criticosAntes: number, e: Estrategia): string[] {
    const zonas = e.zonas.map((z) => z.zona).join(', ');
    return [
        `Estrategia: ${e.nombre}`,
        `Monto: ${dinero(monto)}`,
        `Gasto: ${dinero(e.gasto)}`,
        `Zonas (${e.zonas.length}): ${zonas || 'ninguna'}`,
        `Críticos: ${fmt(criticosAntes)} → ${fmt(e.criticos_despues)}`,
        `Personas protegidas: ${fmt(e.personas)}`,
        `Vulnerables protegidos: ${fmt(vulnerables(e))} (${fmt(e.menores_5)} menores de 5, ${fmt(e.adultos_mayores)} adultos mayores, ${fmt(e.discapacidad)} con discapacidad)`,
    ];
}

/** La última intervención de cada zona, recorriendo las decisiones de la más reciente a la más antigua. */
export function ultimaPorZona(decisiones: Decision[]): Map<string, Intervencion> {
    const mapa = new Map<string, Intervencion>();
    const orden = [...decisiones].sort((a, b) => b.id - a.id);
    for (const d of orden)
        for (const i of [...d.intervenciones].sort((a, b) => b.id - a.id)) if (!mapa.has(i.zona)) mapa.set(i.zona, i);
    return mapa;
}

export const esPlaneacion = (r: IntervencionesPlaneacion | IntervencionesCampo): r is IntervencionesPlaneacion =>
    'decisiones' in r;

const JSON_H = { Accept: 'application/json' };
const ESCRIBIR = () => ({ ...JSON_H, 'Content-Type': 'application/json', 'X-XSRF-TOKEN': xsrf() });

/** GET /api/estrategias; `null` si no se pudo leer (red, 403, 422, 5xx o cuerpo mal formado). */
export async function leerEstrategias(monto: number, signal?: AbortSignal): Promise<Estrategias | null> {
    const r = await fetch(`/api/estrategias?monto=${monto}`, { headers: JSON_H, signal }).catch(() => null);
    if (!r?.ok) return null;
    const c = (await r.json().catch(() => null)) as Estrategias | null;
    return c && Array.isArray(c.estrategias) ? c : null;
}

/** GET /api/intervenciones; `null` si no se pudo leer. Sin intervenciones llega una lista vacía, no `null`. */
export async function leerIntervenciones(): Promise<IntervencionesPlaneacion | IntervencionesCampo | null> {
    const r = await fetch('/api/intervenciones', { headers: JSON_H }).catch(() => null);
    if (!r?.ok) return null;
    const c = (await r.json().catch(() => null)) as IntervencionesPlaneacion | IntervencionesCampo | null;
    if (!c || typeof c !== 'object') return null;
    if ('decisiones' in c && Array.isArray(c.decisiones) && c.resumen) return c;
    if ('intervenciones' in c && Array.isArray(c.intervenciones)) return c;
    return null;
}

/** POST /api/decisiones. La respuesta si se guardó; si no, el mensaje para mostrar. */
export async function aprobarEstrategia(
    monto: number,
    criterio: Criterio,
    nota: string | null,
): Promise<DecisionCreada | string> {
    const r = await fetch('/api/decisiones', {
        method: 'POST',
        headers: ESCRIBIR(),
        body: JSON.stringify({ monto, criterio, nota }),
    }).catch(() => null);
    if (!r) return 'No se pudo conectar con el servidor. La decisión no se guardó.';
    if (r.status === 201 || r.ok) return (await r.json()) as DecisionCreada;
    return fallo(r, 'Solo Planeación puede aprobar estrategias.', 'No se pudo aprobar la estrategia.');
}

/** POST /api/intervenciones/{id}/avanzar. La intervención con su nuevo estado o el mensaje para mostrar. */
export async function avanzarIntervencion(
    id: number,
    a: EstadoIntervencion,
    nota: string | null,
): Promise<IntervencionCampo | string> {
    const r = await fetch(`/api/intervenciones/${id}/avanzar`, {
        method: 'POST',
        headers: ESCRIBIR(),
        body: JSON.stringify({ a, nota }),
    }).catch(() => null);
    if (!r) return 'No se pudo conectar con el servidor. El estado no cambió.';
    if (r.ok) return (await r.json()) as IntervencionCampo;
    if (r.status === 404) return 'La intervención ya no existe en la versión activa. Recarga la página.';
    return fallo(r, 'Tu rol no puede dar este paso.', 'No se pudo cambiar el estado.');
}

async function fallo(r: Response, prohibido: string, otro: string): Promise<string> {
    if (r.status === 403) return prohibido;
    if (r.status === 429) return 'Demasiadas solicitudes seguidas. Espera un minuto y vuelve a intentar.';
    if (r.status === 422) {
        const c = (await r.json().catch(() => null)) as { errors?: Record<string, string[]>; message?: string } | null;
        return Object.values(c?.errors ?? {})[0]?.[0] ?? c?.message ?? otro;
    }
    return otro;
}
