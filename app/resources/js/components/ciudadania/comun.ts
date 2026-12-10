import type { Nivel, NivelClima, PanelDatos, TipoAmenaza, Zona } from '../../types/panel';

/** Colores y textos de Ciudadano.dc.html (design/plancha). */
export const NIV: Record<Nivel, string> = { critico: '#a61b1b', alto: '#dd5a12', medio: '#e3a008', bajo: '#2a8c80' };
export const TINTA: Record<Nivel, string> = { critico: '#fff', alto: '#fff', medio: '#2b1d00', bajo: '#fff' };
export const NOMN: Record<Nivel, string> = { critico: 'crítico', alto: 'alto', medio: 'medio', bajo: 'bajo' };
export const NOMF: Record<Nivel, string> = { critico: 'Crítico', alto: 'Alto', medio: 'Medio', bajo: 'Bajo' };
export const TIPO: Record<TipoAmenaza, string> = {
    inundacion: 'Inundación',
    deslizamiento: 'Deslizamiento',
    incendio_forestal: 'Incendio forestal',
};
export const INTRO: Record<TipoAmenaza, string> = {
    inundacion: 'Tu zona tiene amenaza de inundación. Esto es lo que conviene hacer antes y durante una lluvia fuerte.',
    deslizamiento:
        'Tu zona tiene amenaza de deslizamiento. Esto es lo que conviene hacer antes y durante una lluvia fuerte.',
    incendio_forestal:
        'Tu zona tiene amenaza de incendio forestal. Esto es lo que conviene hacer antes y durante un incendio.',
};
export const CLIMA: Record<NivelClima, string> = {
    normal: '#3d7f4f',
    atencion: '#9a6f0b',
    alerta: '#c62f2f',
    sin_datos: '#59616c',
};
export const CLN: Record<NivelClima, string> = {
    normal: 'Normal',
    atencion: 'Atención',
    alerta: 'Alerta',
    sin_datos: 'Sin datos',
};
export const PASOS = [
    'Busca tu barrio',
    'Entiende por qué',
    'Prepárate y sabe qué hacer',
    'Conoce qué hará la alcaldía',
    'Recibe avisos si llueve fuerte',
];
/** Sin dato publicado (zona con menos de 5 viviendas conocidas): gris y sin palabra de nivel. */
export const GRIS = '#59616c';

/** Nivel de la zona con su puntaje medio y los umbrales del motor; nulo si el puntaje no se publica. */
export function nivelZona(d: PanelDatos, z: Zona): Nivel | null {
    if (typeof z.mp !== 'number') return null;
    const u = d.umbrales;
    return z.mp >= u.critico ? 'critico' : z.mp >= u.alto ? 'alto' : z.mp >= u.medio ? 'medio' : 'bajo';
}

/** Zonas de mayor a menor % de viviendas en riesgo alto o crítico (el orden de atención no es público). */
export function ordenRiesgo(d: PanelDatos): string[] {
    return Object.keys(d.zonas).sort((a, b) => d.zonas[b].pca - d.zonas[a].pca || a.localeCompare(b));
}

/** Conteo público: de 1 a 4 se muestra «<5» para que nadie identifique a un hogar. */
export const conteo = (n: number) => (n > 0 && n < 5 ? '<5' : n.toLocaleString('es-CO'));

export const soloCel = (t: string) => t.replace(/[^\d ]/g, '');
