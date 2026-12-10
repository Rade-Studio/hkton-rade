import { xsrf } from './clima';

export const MATERIALES = ['Bloque/concreto', 'Mixto', 'Bahareque', 'Madera', 'Materiales recuperados'] as const;
export const ESTADOS = ['Bueno', 'Regular', 'Malo'] as const;
export const SENALES = [
    'Grietas nuevas en muros o piso',
    'Humedad o agua estancada',
    'Muro o árbol inclinado',
    'Construcción o ampliación en curso',
] as const;

/** Lo que pide el formulario de la visita (sin fotos). */
export interface NuevaVisita {
    id_inmueble: string;
    hay_personas: boolean;
    material: (typeof MATERIALES)[number];
    estado: (typeof ESTADOS)[number];
    senales: string[];
    hogares: number;
    observaciones: string | null;
}

/** GET /api/visitas: inmuebles visitados en la versión activa y la fecha (RFC 3339, UTC) de su última visita. */
export interface Visitados {
    version: number;
    inmuebles: string[];
    ultimas: Record<string, string>;
}

/** Inmuebles visitados → fecha de su última visita; `null` si no se pudo leer (red, 403, 5xx o cuerpo mal formado). */
export async function visitados(): Promise<Map<string, Date> | null> {
    const r = await fetch('/api/visitas', { headers: { Accept: 'application/json' } }).catch(() => null);
    if (!r?.ok) return null;
    const cuerpo = (await r.json().catch(() => null)) as Partial<Visitados> | null;
    const ultimas = cuerpo?.ultimas;
    if (!ultimas || typeof ultimas !== 'object' || Array.isArray(ultimas)) return null;
    const mapa = new Map<string, Date>();
    for (const [id, f] of Object.entries(ultimas)) {
        const fecha = typeof f === 'string' ? new Date(f) : null;
        if (!fecha || Number.isNaN(fecha.getTime())) return null;
        mapa.set(id, fecha);
    }
    return mapa;
}

/** Une dos mapas de visitas y deja, por inmueble, la fecha más reciente. */
export function unirVisitas(a: Map<string, Date>, b: Map<string, Date>): Map<string, Date> {
    const unido = new Map(a);
    for (const [id, f] of b) {
        const actual = unido.get(id);
        if (!actual || f > actual) unido.set(id, f);
    }
    return unido;
}

/** Si la fecha cae hoy en la hora local del navegador. */
export function esHoy(fecha: Date, hoy = new Date()): boolean {
    return fecha.toDateString() === hoy.toDateString();
}

/** POST /api/visitas. `null` si se guardó; si no, el mensaje para mostrar en pantalla. */
export async function guardarVisita(visita: NuevaVisita): Promise<string | null> {
    const r = await fetch('/api/visitas', {
        method: 'POST',
        headers: { Accept: 'application/json', 'Content-Type': 'application/json', 'X-XSRF-TOKEN': xsrf() },
        body: JSON.stringify(visita),
    }).catch(() => null);
    if (!r) return 'No se pudo conectar con el servidor. La visita no se guardó.';
    if (r.ok) return null;
    if (r.status === 403) return 'Tu sesión no puede guardar visitas. Vuelve a iniciar sesión.';
    if (r.status === 429) return 'Estás guardando visitas muy rápido. Espera un minuto y vuelve a intentar.';
    if (r.status === 422) {
        const cuerpo = (await r.json().catch(() => null)) as { errors?: Record<string, string[]> } | null;
        return Object.values(cuerpo?.errors ?? {})[0]?.[0] ?? 'Revisa los datos de la visita.';
    }
    return 'No se pudo guardar la visita. Intenta de nuevo.';
}
