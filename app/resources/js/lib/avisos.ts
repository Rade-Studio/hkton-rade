import { xsrf } from './clima';

export type NivelAviso = 'alerta' | 'atencion' | 'normal';

export interface EnvioAviso {
    destino: string;
    estado: 'enviado' | 'error' | 'entregado' | 'fallido';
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

export function configAvisos(): Promise<ConfigAvisos | null> {
    config ??= fetch('/api/avisos', { headers: { Accept: 'application/json' } })
        .then((r) => (r.ok ? (r.json() as Promise<ConfigAvisos>) : null))
        .catch(() => null);
    return config;
}

/** POST /api/avisos: el SMS real va solo a los celulares de prueba del equipo. */
export async function enviarAviso(zona: string, nivel?: NivelAviso, motivo?: string): Promise<Aviso | string> {
    const r = await fetch('/api/avisos', {
        method: 'POST',
        headers: { Accept: 'application/json', 'Content-Type': 'application/json', 'X-XSRF-TOKEN': xsrf() },
        body: JSON.stringify({ zona, nivel, motivo }),
    }).catch(() => null);
    if (!r) return 'No se pudo conectar con el servidor.';
    if (r.status === 429) return 'Demasiados avisos seguidos. Espera un minuto.';
    if (r.status === 403) return 'Solo Planeación puede enviar avisos.';
    if (!r.ok) return 'No se pudo enviar el aviso.';
    return (await r.json()) as Aviso;
}
