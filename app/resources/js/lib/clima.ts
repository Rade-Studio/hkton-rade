import type { NivelClima } from '../types/panel';

/** Textos y formatos de la capa de clima del lienzo (generar_artboards.py JS_APP), con los mismos valores. */

export const NIVC: Record<NivelClima, string> = {
    normal: 'Normal',
    atencion: 'Atención',
    alerta: 'Alerta',
    sin_datos: 'Sin datos',
};
export const CLS: Record<NivelClima, string> = {
    normal: 'niv-bajo',
    atencion: 'niv-medio',
    alerta: 'niv-critico',
    sin_datos: 'marca-q',
};
export const RANK: Record<NivelClima, number> = { alerta: 3, atencion: 2, normal: 1, sin_datos: 0 };
export const AMZ: Record<string, string> = {
    inundacion: 'Cauce (inundación)',
    ladera: 'Ladera (deslizamiento)',
    incendio: 'Cobertura vegetal (incendio)',
};

/** «20 sept · 13:00» a partir de «2026-09-20 13:00» o «2026-09-20T13:00». */
export const fh = (h: string) => {
    const d = new Date(h.replace(' ', 'T'));
    return d.toLocaleDateString('es-CO', { day: 'numeric', month: 'short' }) + ' · ' + h.slice(11);
};
/** Fecha y hora cortas; vacío si la fecha falta o no es válida (nunca «Invalid Date»). */
export const fecha = (iso: string | null | undefined) => {
    const d = new Date(iso ?? '');
    return isNaN(d.getTime())
        ? ''
        : d.toLocaleString('es-CO', { day: 'numeric', month: 'short', hour: '2-digit', minute: '2-digit' });
};
/** «consultado 9 dic, 13:00» o «sin consulta» si la fuente no tiene hora de consulta. */
export const consultado = (iso: string | null | undefined) => {
    const f = fecha(iso);
    return f ? 'consultado ' + f : 'sin consulta';
};
export const fDia = (f: string) =>
    new Date(f + 'T12:00').toLocaleDateString('es-CO', { weekday: 'short', day: 'numeric' });

/** Entradas del simulador: claves del lienzo y nombre en `GET /api/escenarios`. */
export type Entrada = 'est' | 'hist' | 'pron' | 'manual';
export const ENTRADA_API: Record<Exclude<Entrada, 'manual'>, string> = {
    est: 'estaciones',
    hist: 'historial',
    pron: 'pronostico',
};

/** Resultado de una zona según `clima::escenario::simular` (lo calcula el servidor). */
export interface FilaEscenario {
    id_zona: string;
    nivel: NivelClima;
    etiqueta: string;
    motivo: string;
    personas: number;
    hogares_con_mensaje: number;
    alerta_general: boolean;
}
export interface SerieEscenario {
    horas: string[];
    por_hora: FilaEscenario[][];
}

/** Lo que se escribe a mano, como texto de cada campo (igual que `ST.man` del lienzo). */
export interface Manual {
    zona: string;
    l1: string;
    l24: string;
    l72: string;
    suelo: string;
    tmax: string;
    hr: string;
    viento: string;
    secos: string;
    mes: boolean;
}
const man = (zona: string, v: (string | number)[], mes: boolean): Manual => {
    const [l1, l24, l72, suelo, tmax, hr, viento, secos] = v.map(String);
    return { zona, l1, l24, l72, suelo, tmax, hr, viento, secos, mes };
};
export const MANUAL_INICIAL = man('ZD-01', [0, 60, 0, '', '', '', '', 0], false);
export const PRESETS: Record<string, [string, Manual]> = {
    aguacero: ['Aguacero fuerte', man('', [40, 60, 0, '', '', '', '', 0], false)],
    temporal: ['Temporal de 3 días', man('', [15, 60, 50, 42, '', '', '', 0], false)],
    calor: ['Ola de calor seca', man('', [0, 0, 0, '', 35, 40, 25, 15], true)],
};

/** Cuerpo de `POST /api/escenarios`: el clima escrito a mano, con la misma conversión que el lienzo. */
export function cuerpoManual(m: Manual) {
    const n = (v: string) => (v === '' ? null : +v);
    return {
        zona: m.zona || null,
        clima: {
            lluvia_1h: +m.l1 || 0,
            lluvia_24h: +m.l24 || 0,
            lluvia_72h_pasada: +m.l72 || 0,
            suelo: m.suelo === '' ? null : +m.suelo / 100,
            tmax: n(m.tmax),
            hr_min: n(m.hr),
            viento: n(m.viento),
            dias_secos: +m.secos || 0,
            mes_seco: m.mes ? true : null,
        },
    };
}

/** Token CSRF de la cookie XSRF-TOKEN (fetch no la envía solo). */
export function xsrf(): string {
    const c = document.cookie.split('; ').find((x) => x.startsWith('XSRF-TOKEN='));
    return c ? decodeURIComponent(c.slice('XSRF-TOKEN='.length)) : '';
}
