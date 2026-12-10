import type { Inmueble, Medida, Nivel, TipoAmenaza } from '../types/panel';

/** Textos y utilidades del lienzo (generar_artboards.py JS_APP), con los mismos valores. */

export const NOM: Record<Nivel, string> = { critico: 'Crítico', alto: 'Alto', medio: 'Medio', bajo: 'Bajo' };
export const NIVELES = Object.keys(NOM) as Nivel[];
export const TIPO: Record<TipoAmenaza, string> = {
    inundacion: 'Inundación',
    deslizamiento: 'Deslizamiento',
    incendio_forestal: 'Incendio forestal',
};
export const MED: Record<Medida, string> = {
    reubicar: 'Reubicar',
    obra: 'Mitigar con obra',
    mejoramiento: 'Mitigar: mejoramiento',
    vigilar: 'Vigilar y controlar ocupación',
    comunicar: 'Comunicar',
};
export const COMP = ['Amenaza', 'Vulnerabilidad física', 'Vulnerabilidad social', 'Exposición'];
export const MARCA: Record<string, string> = {
    coordenadas_invertidas_corregidas: 'Coordenadas corregidas',
    barrio_normalizado: 'Barrio normalizado',
    dato_imputado: 'Dato imputado',
    construccion_nueva: 'Construcción 2026',
    construccion_nueva_sin_visita: '2026 sin visita',
    amenaza_inconsistente_con_poligono: 'Amenaza distinta al polígono',
    multiamenaza: 'Dos amenazas',
    sin_poblacion: 'Sin población',
    visita_anterior_a_construccion: 'Visita antes de construir',
    evento_anterior_a_construccion: 'Evento antes de construir',
    direccion_repetida: 'Dirección repetida',
    zona_inexistente: 'Zona inexistente',
    fuera_del_territorio: 'Fuera del territorio',
    en_poligono_de_otra_zona: 'En otra zona',
};
/** Rango de nivel: mayor es mejor (crítico 0 … bajo 3). */
export const RN: Record<Nivel, number> = { critico: 0, alto: 1, medio: 2, bajo: 3 };

export const fmt = (n: number) => Math.round(n).toLocaleString('es-CO');
/** Millones de pesos: «$270,8 mil M» o «$950 M». */
export const cop = (m: number) =>
    m >= 1000 ? '$' + (m / 1000).toLocaleString('es-CO', { maximumFractionDigits: 1 }) + ' mil M' : '$' + fmt(m) + ' M';

export interface Filtros {
    t: string;
    l: string;
    b: string;
    z: string;
}
export const SIN_FILTROS: Filtros = { t: '', l: '', b: '', z: '' };
export const pasa = (f: Filtros, i: Inmueble) =>
    (!f.t || i.t === f.t) && (!f.l || i.l === f.l) && (!f.b || i.b === f.b) && (!f.z || i.z === f.z);

export type Seccion =
    | 'mapa'
    | 'plan'
    | 'condicion'
    | 'escenarios'
    | 'cargar'
    | 'calidad'
    | 'fuentes'
    | 'visitas'
    | 'publico'
    | 'familia';
export type Rol = 'planeacion' | 'campo' | 'publico';
export type Icono = 'mapa' | 'plan' | 'condicion' | 'fuentes' | 'publico';

export interface Grupo {
    nom: string;
    ico: Icono;
    tabs: [Seccion, string][];
}
export interface RolVista {
    nom: string;
    desc: string;
    grupos: Grupo[];
}

/** «Ver como»: mismos grupos y pestañas que el lienzo; la clave del rol es la del backend. */
export const ROLES: Record<Rol, RolVista> = {
    planeacion: {
        nom: 'Planeación',
        desc: 'Equipo de prevención: decide zonas, medidas y orden',
        grupos: [
            {
                nom: 'Riesgo',
                ico: 'mapa',
                tabs: [
                    ['mapa', 'Mapa'],
                    ['plan', 'Plan por zona'],
                ],
            },
            {
                nom: 'Clima',
                ico: 'condicion',
                tabs: [
                    ['condicion', 'Condición de hoy'],
                    ['escenarios', 'Escenarios'],
                ],
            },
            {
                nom: 'Datos',
                ico: 'fuentes',
                tabs: [
                    ['cargar', 'Cargar datos'],
                    ['calidad', 'Calidad de datos'],
                    ['fuentes', 'Fuentes de datos'],
                ],
            },
        ],
    },
    campo: {
        nom: 'Campo',
        desc: 'Funcionario que hace las visitas técnicas',
        grupos: [{ nom: 'Campo', ico: 'plan', tabs: [['visitas', 'Visitas de campo']] }],
    },
    publico: {
        nom: 'Ciudadanía',
        desc: 'Familias y público: solo datos agregados',
        grupos: [
            {
                nom: 'Ciudadanía',
                ico: 'publico',
                tabs: [
                    ['publico', 'Consulta pública'],
                    ['familia', 'Mi vivienda'],
                ],
            },
        ],
    },
};

export const rolDe = (s: Seccion): Rol =>
    (Object.keys(ROLES) as Rol[]).find((r) => ROLES[r].grupos.some((g) => g.tabs.some(([t]) => t === s))) ??
    'planeacion';
export const grupoDe = (s: Seccion): Grupo => ROLES[rolDe(s)].grupos.find((g) => g.tabs.some(([t]) => t === s))!;
export const tituloDe = (s: Seccion) => grupoDe(s).tabs.find(([t]) => t === s)![1];
