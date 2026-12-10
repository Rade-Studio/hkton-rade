import { xsrf } from './clima';

export type NivelAviso = 'alerta' | 'atencion' | 'normal';

export interface EnvioAviso {
    destino: string;
    estado: 'enviado' | 'error' | 'entregado' | 'fallido' | 'incierto';
    error: string | null;
}

export interface Aviso {
    id: number;
    zona: string;
    nivel: NivelAviso;
    hogares: number;
    destinatarios: number;
    estado: 'enviado' | 'error' | 'registro';
    texto: string;
    envios: EnvioAviso[];
    modo_registro: boolean;
}

/** Cuántos celulares de prueba hay configurados y si la app está en modo registro. */
export interface ConfigAvisos {
    destinos: number;
    modo_registro: boolean;
}

let config: Promise<ConfigAvisos | null> | null = null;

/** `null` si no se pudo saber; un fallo no se guarda, así que se reintenta al volver a abrir. */
export function configAvisos(): Promise<ConfigAvisos | null> {
    config ??= fetch('/api/avisos', { headers: { Accept: 'application/json' } })
        .then((r) => (r.ok ? (r.json() as Promise<ConfigAvisos>) : null))
        .catch(() => null)
        .then((c) => {
            if (!c) config = null;
            return c;
        });
    return config;
}

/**
 * POST /api/avisos: el SMS real va solo a los celulares de prueba del equipo.
 * `condicion` es la variante de Condición de hoy que ve Planeación ('11', '01', …).
 */
export async function enviarAviso(
    zona: string,
    nivel?: NivelAviso,
    motivo?: string,
    condicion?: string,
): Promise<Aviso | string> {
    const r = await fetch('/api/avisos', {
        method: 'POST',
        headers: { Accept: 'application/json', 'Content-Type': 'application/json', 'X-XSRF-TOKEN': xsrf() },
        body: JSON.stringify({ zona, nivel, motivo, condicion }),
    }).catch(() => null);
    if (!r) return 'No se pudo conectar con el servidor.';
    if (r.status === 429) return 'Demasiados avisos seguidos. Espera un minuto.';
    if (r.status === 403) return 'Solo Planeación puede enviar avisos.';
    if (r.status === 422) return mensaje422(await r.json().catch(() => null));
    if (!r.ok) return 'No se pudo enviar el aviso.';
    return (await r.json()) as Aviso;
}

/** Solo un `nivel` que ya no coincide con Condición de hoy se arregla recargando. */
function mensaje422(cuerpo: { errors?: Record<string, string[]> } | null): string {
    const errores = cuerpo?.errors ?? {};
    if (errores.nivel) return 'Condición de hoy cambió: recarga la página y vuelve a intentarlo.';
    return Object.values(errores)[0]?.[0] ?? 'El aviso no es válido.';
}
