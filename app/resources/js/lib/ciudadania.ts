/** Inscripción a avisos por SMS, baja y reportes de la vista ciudadana (`/api/inscripciones`, `/api/reportes`). */

export const CEL_ERRADO = 'Revisa el número: un celular en Colombia tiene 10 dígitos y empieza por 3.';
const FALLA = 'No pudimos enviar. Revisa tu conexión e intenta de nuevo.';

/** Celular de Colombia: 10 dígitos que empiezan por 3 (sin el +57). */
export const celOk = (t: string) => /^3\d{9}$/.test(t.replace(/\D/g, ''));
/** Hay algo escrito y no es un celular. */
export const celMal = (t: string) => t.replace(/\D/g, '').length > 0 && !celOk(t);

type Resultado<T> = { ok: true; datos: T } | { ok: false; message: string };

async function enviar<T>(ruta: string, cuerpo: unknown): Promise<Resultado<T>> {
    try {
        const r = await fetch(ruta, {
            method: 'POST',
            headers: { Accept: 'application/json', 'Content-Type': 'application/json' },
            body: JSON.stringify(cuerpo),
        });
        const json = (await r.json().catch(() => ({}))) as T & { message?: string };
        if (r.ok) return { ok: true, datos: json };
        if (r.status === 429)
            return { ok: false, message: 'Demasiados intentos. Espera un minuto y vuelve a intentarlo.' };
        return { ok: false, message: json.message || FALLA };
    } catch {
        return { ok: false, message: FALLA };
    }
}

export const inscribir = (celular: string, zona: string, acepta: boolean) =>
    enviar<{ celular: string; zona: string }>('/api/inscripciones', { celular, zona, acepta });

export const darDeBaja = (celular: string) => enviar<{ message: string }>('/api/inscripciones/baja', { celular });

export type TipoReporte = 'agua' | 'tierra' | 'fuego' | 'obra' | 'otro';

export interface NuevoReporte {
    tipo: TipoReporte;
    barrio: string;
    zona: string | null;
    referencia: string;
    descripcion: string;
    contacto: string;
    acepta: boolean;
}

export const enviarReporte = (r: NuevoReporte) => enviar<{ numero: string }>('/api/reportes', r);

/** Un reporte en `GET /api/reportes` (Planeación y Campo): el contacto llega enmascarado. */
export interface ReporteRecibido {
    numero: string;
    tipo: TipoReporte;
    zona: string | null;
    barrio: string | null;
    referencia: string | null;
    descripcion: string | null;
    contacto: string | null;
    estado: 'nuevo';
    creado_en: string;
}

export const TIPOS_REPORTE: Record<TipoReporte, string> = {
    agua: 'Agua que sube, inundación o caño desbordado',
    tierra: 'Grietas, muros que se inclinan o tierra que se mueve',
    fuego: 'Humo o fuego en vegetación',
    obra: 'Construcción nueva en una zona de riesgo',
    otro: 'Otra situación de riesgo',
};

/** Reportes recibidos; `null` si no se pudieron leer (red, 403 o 5xx). */
export async function leerReportes(): Promise<ReporteRecibido[] | null> {
    const r = await fetch('/api/reportes', { headers: { Accept: 'application/json' } }).catch(() => null);
    if (!r?.ok) return null;
    const json = (await r.json().catch(() => null)) as { reportes?: ReporteRecibido[] } | null;
    return Array.isArray(json?.reportes) ? json.reportes : null;
}
