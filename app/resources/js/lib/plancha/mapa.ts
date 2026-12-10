/** Aspecto «Plancha del POT» (design/plancha) sobre MapLibre: tokens, rampa de calor, escala y pasos de zoom. */
import type { NivelClima, Nivel } from '../../types/panel';

/** Tokens de design/plancha/DESIGN.md que usa el mapa (MapLibre no lee variables CSS). */
export const PL = {
    tinta: '#033b37',
    plano: '#f3f3f0',
    agua: '#cbdde6',
    aguaRotulo: '#4a7387',
    cauce: '#2b6f8e',
    parque: '#e1eadb',
    edificio: '#ecece7',
    calleMenor: '#d4d4cd',
    viaPrincipal: '#97978f',
    alta: '#a61b1b',
    media: '#dd5a12',
    calorReposo: '#5ea86a',
} as const;

export const NIVEL_PL: Record<Nivel, string> = {
    critico: '#a61b1b',
    alto: '#dd5a12',
    medio: '#e3a008',
    bajo: '#2a8c80',
};
export const CLIMA_PL: Record<NivelClima, string> = {
    normal: '#3d7f4f',
    atencion: '#9a6f0b',
    alerta: '#c62f2f',
    sin_datos: '#8a9099',
};

/** Metros por unidad del plano SVG de la maqueta: convierte sus trazos y su desenfoque a metros reales. */
export const M_UNIDAD = 10.7;

const RAMPA = [
    [94, 168, 106],
    [226, 196, 92],
    [236, 138, 60],
    [207, 52, 46],
];
/**
 * Color del calor por puntaje medio de la zona sobre verde, amarillo, naranja y rojo. El diseño usa
 * 48 → 63 con sus datos sintéticos; con datos reales se pasa el rango observado (menor → mayor), como
 * dice su leyenda «Riesgo de la zona: Menor → Mayor».
 */
export function calorColor(p: number, min = 48, max = 63): string {
    const t = Math.max(0, Math.min(1, (p - min) / (max - min || 1))) * (RAMPA.length - 1);
    const i = Math.min(RAMPA.length - 2, Math.floor(t)),
        f = t - i;
    return `rgb(${RAMPA[i].map((v, k) => Math.round(v + (RAMPA[i + 1][k] - v) * f)).join(',')})`;
}

const METROS = [50, 100, 200, 250, 500, 1000, 2000, 2500, 5000];
/** Barra de escala: el mayor valor redondo que cabe en 94 px (50 m si ninguno cabe). */
export function escala(metrosPorPx: number): { px: number; etiqueta: string } {
    const m = METROS.filter((v) => v / metrosPorPx <= 94).pop() ?? 50;
    const km = m / 1000;
    return {
        px: Math.round(m / metrosPorPx),
        etiqueta: m >= 1000 ? `${km.toLocaleString('es-CO', { maximumFractionDigits: 1 })} km` : `${m} m`,
    };
}

/** Metros por píxel de MapLibre (teselas de 512 px) a esa latitud y zoom. */
export const metrosPorPx = (lat: number, zoom: number) =>
    (40075016.686 * Math.cos((lat * Math.PI) / 180)) / (512 * 2 ** zoom);

/** Los cinco pasos de acercamiento del diseño (×1, 1,6, 2,6, 4 y 6) en niveles de zoom sobre el encuadre. */
export const ZOOM_PASOS = [1, 1.6, 2.6, 4, 6].map((x) => Math.round(Math.log2(x) * 100) / 100);
/** Un botón de −/+ multiplica o divide la escala por 1,6. */
export const ZOOM_BOTON = Math.log2(1.6);
export const zoomDePaso = (ajuste: number, paso: number) =>
    ajuste + ZOOM_PASOS[Math.max(0, Math.min(ZOOM_PASOS.length - 1, paso))];

export const DURACION = 480;
/** cubic-bezier(.2,0,0,1) del diseño como función de easing para MapLibre. */
export function curva(t: number): number {
    if (t <= 0) return 0;
    if (t >= 1) return 1;
    const x1 = 0.2,
        y1 = 0,
        x2 = 0,
        y2 = 1;
    const bx = (u: number) => 3 * x1 * u * (1 - u) ** 2 + 3 * x2 * u ** 2 * (1 - u) + u ** 3;
    let a = 0,
        b = 1,
        u = t;
    for (let k = 0; k < 30; k++) {
        u = (a + b) / 2;
        if (bx(u) < t) a = u;
        else b = u;
    }
    return 3 * y1 * u * (1 - u) ** 2 + 3 * y2 * u ** 2 * (1 - u) + u ** 3;
}

/** Casco convexo de los puntos, agrandado ×f desde su centro: el halo verde de la ciudad. */
export function casco(ps: [number, number][], f = 1.06): [number, number][] {
    const p = [...ps].sort((a, b) => a[0] - b[0] || a[1] - b[1]);
    if (p.length < 3) return p;
    const cr = (o: number[], a: number[], b: number[]) => (a[0] - o[0]) * (b[1] - o[1]) - (a[1] - o[1]) * (b[0] - o[0]);
    const lo: [number, number][] = [],
        hi: [number, number][] = [];
    for (const q of p) {
        while (lo.length >= 2 && cr(lo[lo.length - 2], lo[lo.length - 1], q) <= 0) lo.pop();
        lo.push(q);
    }
    for (const q of [...p].reverse()) {
        while (hi.length >= 2 && cr(hi[hi.length - 2], hi[hi.length - 1], q) <= 0) hi.pop();
        hi.push(q);
    }
    const h = lo.slice(0, -1).concat(hi.slice(0, -1));
    const cx = h.reduce((a, q) => a + q[0], 0) / h.length,
        cy = h.reduce((a, q) => a + q[1], 0) / h.length;
    return h.map((q) => [cx + (q[0] - cx) * f, cy + (q[1] - cy) * f]);
}

/** y de Mercator (sin escala) de una latitud. */
export const mercY = (lat: number) => Math.log(Math.tan(Math.PI / 4 + (lat * Math.PI) / 360));

/** Ajustes de pintura de la base positron: plano gris, agua acero, sin PDI ni escudos; `null` la oculta. */
export function ajusteBase(id: string): Record<string, unknown> | null | undefined {
    if (id === 'background') return { 'background-color': PL.plano };
    if (id === 'water') return { 'fill-color': PL.agua };
    if (id === 'waterway') return { 'line-color': PL.agua };
    if (id === 'park' || id === 'landcover_wood') return { 'fill-color': PL.parque };
    if (id === 'landuse_residential') return { 'fill-color': PL.plano };
    if (id === 'building') return { 'fill-color': PL.edificio, 'fill-outline-color': PL.edificio };
    if (id === 'highway_path' || id === 'highway_minor') return { 'line-color': PL.calleMenor };
    if (/^highway_(major|motorway)/.test(id) && !id.includes('casing'))
        return {
            'line-color': PL.viaPrincipal,
            'line-width': ['interpolate', ['linear'], ['zoom'], 10, 0.8, 14, 2, 18, 6],
        };
    if (/^highway_(major|motorway).*casing/.test(id)) return null;
    if (id.startsWith('water_name'))
        return { 'text-color': PL.aguaRotulo, 'text-halo-color': PL.plano, 'text-halo-width': 1.5 };
    if (/shield|^label_|^airport|^highway-name|^waterway_line_label|^poi/.test(id)) return null;
    return undefined;
}

const MESES = ['ene', 'feb', 'mar', 'abr', 'may', 'jun', 'jul', 'ago', 'sep', 'oct', 'nov', 'dic'];
/** «20 sep · 13:00» a partir de «2026-09-20 13:00» o «2026-09-20T13:00:00» (fecha() de la maqueta). */
export function horaCorta(h: string): string {
    const m = /^\d{4}-(\d\d)-(\d\d)[ T](\d\d:\d\d)/.exec(h);
    return m ? `${Number(m[2])} ${MESES[Number(m[1]) - 1]} · ${m[3]}` : h;
}

/** Hueco que dejan las pestañas de texto horizontal (S8) a la derecha: 128 px de pestaña más 8 de aire.
 *  Las hojas abren a la izquierda de ese hueco (`right: 136px` en app.css). */
export const MARGEN_PEST = 136;

/** Desde aquí la hoja Plan puede ampliarse (S2 de odd/tasks/plan-amplio.md). */
export const DESDE_PLAN_AMPLIO = 1280;

/** Margen izquierdo de la hoja Plan ampliada, el mismo del rótulo. */
const MARGEN_IZQ = 16;

/** Ancho del panel ancho de la derecha (S7), el mismo que fija app.css para `.pl-card.amplia`.
 *  `amplio`: la hoja Plan ampliada ocupa todo el ancho junto a las pestañas (S4 de odd/tasks/planes.md); empieza
 *  bajo el rótulo, así que no lo tapa (`.pl-card.amplio` en app.css). */
export function anchoPanel(vw: number, amplio = false): number {
    if (amplio && vw >= DESDE_PLAN_AMPLIO) return vw - MARGEN_PEST - MARGEN_IZQ;
    const a = vw < 1100 ? Math.min(vw - 296, 560) : Math.min(820, Math.max(560, vw * 0.48));
    return Math.round(a);
}
