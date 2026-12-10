import { xsrf } from './clima';
import { CRITERIOS, type Criterio, dinero } from './decisiones';
import { crearConsultas } from './plancha/consulta';

/** Contrato de S14 (odd/tasks/segunda-opinion.md). Montos en miles de pesos, enteros. */
export interface EstadoIa {
    disponible: boolean;
    encendida: boolean;
    modelo: string | null;
    origen: string;
    /** Lo que publica el servidor de IA (ia-comunidad S4). Solo se muestra; nada usa embeddings ni voz. */
    capacidades: Capacidades;
}

export interface Capacidades {
    texto: boolean;
    embeddings: boolean;
    voz: boolean;
}

export type Veredicto = 'aprobar' | 'aprobar_con_reservas' | 'revisar';
export type Gravedad = 'alta' | 'media' | 'baja';

/** Trozo del texto (S5 de odd/tasks/plan-amplio.md): texto llano o una cifra del motor con su hecho. */
export type Parte = { t: string } | { h: string; v: string };

export interface Objecion {
    titulo: string;
    gravedad: Gravedad;
    texto: string;
    hechos: string[];
    partes?: Parte[];
}

export interface Mejora {
    titulo: string;
    texto: string;
    hechos: string[];
    partes?: Parte[];
}

export interface Hecho {
    id: string;
    texto: string;
    valor: string;
    herramienta: string;
    unidad?: string;
    tipo?: 'estrategia' | 'zona' | 'general';
    sujeto?: string | null;
    medida?: string;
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

/** Respuesta 200 de GET /api/segunda-opinion/ultima (ia-comunidad RF-C1): la opinión tal como se guardó. */
export interface OpinionGuardada extends SegundaOpinion {
    guardada: true;
    guardada_en: string;
    criterio: Criterio;
    monto: number;
    /** Si estrategia y monto son los pedidos; si no, es la última de la versión de datos. */
    coincide: boolean;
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

const esParte = (p: unknown): p is Parte =>
    !!p &&
    typeof p === 'object' &&
    (typeof (p as { t?: unknown }).t === 'string' ||
        (typeof (p as { h?: unknown }).h === 'string' && typeof (p as { v?: unknown }).v === 'string'));

/** Las partes del texto si llegaron y unidas dan exactamente `texto`; si no, el texto llano como una sola parte. */
export function partesDe(x: { texto: string; partes?: Parte[] }): Parte[] {
    const ps = x.partes;
    if (Array.isArray(ps) && ps.every(esParte) && ps.map((p) => ('h' in p ? p.v : p.t)).join('') === x.texto) return ps;
    return [{ t: x.texto }];
}

export interface Evidencia {
    /** Hechos de estrategias como tabla: filas `medidas`, columnas `sujetos` (la elegida primero). */
    estrategias: {
        medidas: string[];
        sujetos: string[];
        celda: (medida: string, sujeto: string) => Hecho | undefined;
        /** La unidad de la fila si todas sus celdas la comparten; si no, va en cada celda. */
        unidad: (medida: string) => string | undefined;
    } | null;
    zonas: { sujeto: string; hechos: Hecho[] }[];
    /** Generales y los que llegan sin `tipo`, `sujeto` o `medida`: en lista. */
    generales: Hecho[];
}

/** Agrupa los hechos citados por igualdad de `tipo`, `sujeto` y `medida`, sin leer el texto. */
export function agruparEvidencia(hechos: Hecho[], elegida: string): Evidencia {
    const medidas: string[] = [];
    const sujetos: string[] = [];
    const celdas = new Map<string, Hecho>();
    const zonas: Evidencia['zonas'] = [];
    const generales: Hecho[] = [];
    const clave = (m: string, s: string) => JSON.stringify([m, s]);
    for (const h of hechos) {
        const { sujeto, medida } = h;
        if (h.tipo === 'estrategia' && sujeto && medida) {
            if (!medidas.includes(medida)) medidas.push(medida);
            if (!sujetos.includes(sujeto)) sujetos.push(sujeto);
            if (!celdas.has(clave(medida, sujeto))) celdas.set(clave(medida, sujeto), h);
        } else if (h.tipo === 'zona' && sujeto && medida) {
            const g = zonas.find((z) => z.sujeto === sujeto);
            if (g) g.hechos.push(h);
            else zonas.push({ sujeto, hechos: [h] });
        } else generales.push(h);
    }
    const orden = [...sujetos.filter((s) => s === elegida), ...sujetos.filter((s) => s !== elegida)];
    return {
        estrategias: medidas.length
            ? {
                  medidas,
                  sujetos: orden,
                  celda: (m, s) => celdas.get(clave(m, s)),
                  unidad: (m) => {
                      const us = new Set([...celdas.values()].filter((h) => h.medida === m).map((h) => h.unidad || ''));
                      const [u] = us;
                      return us.size === 1 && u ? u : undefined;
                  },
              }
            : null,
        zonas,
        generales,
    };
}

/** Cifra con su unidad: «58 inmuebles», «56 %». */
export const conUnidad = (h: Hecho) => (h.unidad ? `${h.valor} ${h.unidad}` : h.valor);

/** «3 objeciones: 2 de gravedad alta, 1 de gravedad media · con una mejora». */
export function resumenOpinion(os: Objecion[], mejora: boolean): string {
    const m = mejora ? 'con una mejora' : 'sin mejora';
    if (!os.length) return `Sin objeciones · ${m}`;
    const por = (['alta', 'media', 'baja'] as Gravedad[])
        .map((g) => [g, os.filter((o) => o.gravedad === g).length] as const)
        .filter(([, n]) => n > 0)
        .map(([g, n]) => `${n} de gravedad ${g}`);
    return `${os.length} ${os.length === 1 ? 'objeción' : 'objeciones'}: ${por.join(', ')} · ${m}`;
}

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

/** Una línea con las capacidades del servidor: «Capacidades: texto». */
export function textoCapacidades(c: Capacidades): string {
    const hay = [c.texto && 'texto', c.embeddings && 'embeddings', c.voz && 'voz'].filter(Boolean);
    return `Capacidades: ${hay.length ? hay.join(', ') : 'ninguna'}`;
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

export const SIN_GUARDADA = 'Todavía no hay una opinión guardada para esta versión de datos.';

/** GET /api/segunda-opinion/ultima. Solo lee la base: no llama al modelo ni consume su cupo. Un 404 es `SIN_GUARDADA`. */
export async function leerUltimaGuardada(monto: number, criterio: Criterio): Promise<OpinionGuardada | string> {
    const q = new URLSearchParams({ criterio, monto: String(monto) });
    const r = await fetch(`/api/segunda-opinion/ultima?${q}`, { headers: JSON_H }).catch(() => null);
    if (!r) return 'No se pudo conectar con el servidor.';
    if (r.status === 404) return SIN_GUARDADA;
    if (r.ok) {
        const c = (await r.json().catch(() => null)) as OpinionGuardada | null;
        return c?.guardada === true && Array.isArray(c.objeciones) && Array.isArray(c.hechos)
            ? c
            : 'La opinión guardada llegó incompleta.';
    }
    return fallo(r, 'Solo Planeación puede ver la última opinión guardada.', 'No se pudo leer la opinión guardada.');
}

/** Banda de una opinión guardada: cuándo se guardó y, si no es de la selección, sobre qué estrategia y monto es. */
export function textoGuardada(guardadaEn: string, coincide: boolean, criterio: Criterio, monto: number): string {
    const d = new Date(guardadaEn);
    const fecha = Number.isNaN(d.getTime())
        ? guardadaEn
        : d.toLocaleString('es-CO', { dateStyle: 'long', timeStyle: 'short', timeZone: 'America/Bogota' });
    // La hora en español termina en «a. m.» o «p. m.»: no se le suma otro punto.
    const base = `Opinión guardada el ${fecha}${fecha.endsWith('.') ? '' : '.'}`;
    return coincide
        ? base
        : `${base} Es sobre ${CRITERIOS[criterio]} con ${dinero(monto)}, no sobre la estrategia y el monto elegidos.`;
}

async function fallo(r: Response, prohibido: string, otro: string): Promise<string> {
    if (r.status === 403) return prohibido;
    if (r.status === 429) return 'Demasiadas solicitudes seguidas. Espera un minuto y vuelve a intentar.';
    const c = (await r.json().catch(() => null)) as { errors?: Record<string, string[]>; message?: string } | null;
    return Object.values(c?.errors ?? {})[0]?.[0] ?? c?.message ?? otro;
}

/** Segundas opiniones pedidas en esta página, por estrategia y monto: siguen aunque se cambie de parte o de hoja (S5 de
 *  odd/tasks/planes.md). */
export const consultasIa = crearConsultas<{ criterio: Criterio; monto: number }, SegundaOpinion>(
    (p) => `${p.criterio}:${p.monto}`,
);
