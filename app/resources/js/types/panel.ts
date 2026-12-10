/**
 * Forma de `GET /api/panel`: la misma del objeto `DATA` del lienzo
 * (scripts/design/generar_artboards.py, `DATA = {...}`). Claves cortas iguales al lienzo.
 */

export type Nivel = 'critico' | 'alto' | 'medio' | 'bajo';
export type TipoAmenaza = 'inundacion' | 'deslizamiento' | 'incendio_forestal';
export type Medida = 'reubicar' | 'obra' | 'mejoramiento' | 'vigilar' | 'comunicar';
export type Componente = 'amenaza' | 'vulnerabilidad_fisica' | 'vulnerabilidad_social' | 'exposicion';

/** Inmueble ya puntuado y proyectado al SVG. */
export interface Inmueble {
    id: string;
    x: number;
    y: number;
    /** nivel */
    n: Nivel;
    /** puntaje 0–100 */
    p: number;
    /** prioridad (1 = primero) */
    pr: number;
    /** zona */
    z: string;
    /** tipo de amenaza */
    t: TipoAmenaza;
    /** barrio */
    b: string;
    /** localidad */
    l: string;
    pe: number;
    m5: number;
    ma: number;
    di: number;
    /** aportes: [texto, puntos, componente] */
    ap: [string, number, Componente][];
    /** componentes: amenaza, física, social, exposición */
    c: [number, number, number, number];
    /** requiere visita técnica */
    v: boolean;
    /** marcas de calidad públicas */
    q: string[];
    /** medida del plan */
    me: Medida;
    /** obra (si la medida es obra) */
    mo: string;
    /** puntaje y nivel con el plan */
    pp: number;
    np: Nivel;
    dir: string;
    /** clave de la visita para la familia (solo planeación y campo) */
    cl?: string;
    /** coordenadas reales (solo planeación y campo) */
    lon?: number;
    lat?: number;
}

/** Polígonos de amenaza alta y media y el cauce de una zona, en lon/lat. */
export interface ZonaGeo {
    type: 'FeatureCollection';
    features: {
        type: 'Feature';
        properties: { elemento: 'zona'; nivel: 'alta' | 'media' } | { elemento: 'cauce' };
        geometry: { type: 'Polygon'; coordinates: number[][][] } | { type: 'LineString'; coordinates: number[][] };
    }[];
}

/** Boletín publicado de la zona (S11 de odd/tasks/ia-boletin.md). */
export interface BoletinZona {
    titulo: string;
    resumen: string;
    que_haremos: string[];
    acciones: { texto: string; fuente: string; url: string }[];
    cuando_llamar: string;
    publicado_en: string | null;
    /** el texto lo redactó la IA (y lo revisó Planeación) */
    con_ia: boolean;
}

export interface Zona {
    /** solo si hay un boletín publicado vigente */
    boletin?: BoletinZona;
    /** puntaje medio de las viviendas de la zona (nulo en la vista pública si son pocas) */
    mp?: number | null;
    nom: string;
    tipo: TipoAmenaza;
    loc: string;
    bar: string;
    umbral: number | null;
    est: string | null;
    hog: number;
    acep: number;
    ev: number;
    /** puntos SVG de los polígonos */
    alta: string;
    media: string;
    cauce: string;
    cx: number;
    cy: number;
    /** % de inmuebles crítico o alto (nulo en la vista pública si dejaría deducir un conteo oculto) */
    pca: number | null;
    coro: string;
    inm: number;
    crit: number;
    per: number;
    geo?: ZonaGeo;
    /** Solo en la vista pública. Cada conteo es nulo si va de 1 a 4 o si dejaría deducir uno oculto. */
    niv?: Record<Nivel, number | null>;
    /** personas por nivel */
    pniv?: Record<Nivel, number | null>;
    /** personas de la zona */
    pt?: number | null;
    /** en viviendas críticas: menores de 5, adultos mayores y personas con discapacidad */
    vc?: { m5: number | null; ma: number | null; di: number | null };
    plan?: PlanPublico | null;
    /** estado de la última intervención no cancelada de la zona (S10.9); ausente si no hay */
    estado?: 'aprobada' | 'en_ejecucion' | 'verificada';
}

/** Plan público de la zona, sin costos. */
export interface PlanPublico {
    /** lugar en el orden de atención (1 = primero) */
    ord: number;
    med: Medida;
    /** nombre de la obra de mitigación, si la hay */
    obra: string | null;
    /** viviendas por medida */
    mez: Partial<Record<Medida, number | null>>;
    /** nivel de la zona después del plan; nulo si la zona tiene pocas viviendas */
    np: Nivel | null;
}

export interface FilaPlan {
    z: string;
    tipo: TipoAmenaza;
    med: Medida;
    mez: Partial<Record<Medida, number>>;
    obra: { nombre: string; cant: number; unidad: string; costo: number } | null;
    /** millones de pesos */
    costo: number;
    ncrub: number;
    creub: number;
    ca: number;
    cd: number;
    pa: number;
    pd: number;
    va: number;
    vd: number;
    pprot: number;
    beneficio: number;
    ratio: number;
    regla: string;
    orden: number;
}

export interface Conteo {
    crit: number;
    pcrit: number;
    m5: number;
    ma: number;
    di: number;
    alto: number;
    palto: number;
}

export interface Meta {
    antes: Conteo;
    despues: Conteo;
    costo: number;
    medidas: Record<Medida, number>;
}

export interface ReglaCalidad {
    regla: string;
    descripcion: string;
    accion: string;
    conteo: number;
    ids: string[];
    titulo: string;
    nueva: boolean;
}

export interface Calidad {
    leidas: number;
    tot: {
        inmuebles: number;
        hogares: number;
        personas: number;
        menores_5: number;
        adultos_mayores: number;
        personas_discapacidad: number;
    };
    reglas: ReglaCalidad[];
}

export interface Barrio {
    b: string;
    /** null en la vista pública si el grupo es menor de 5 o se puede deducir */
    n: number | null;
    pca: number | null;
    z: string[];
    loc: string | null;
    /** centroide; solo en los barrios publicados */
    lon?: number;
    lat?: number;
}

export interface Estacion {
    id: string;
    nom: string;
    x: number;
    y: number;
    lon?: number;
    lat?: number;
}

export interface Fuente {
    id: 'sample' | 'open_meteo' | 'nasa_power';
    nombre: string;
    aporta: string;
    usado_en: string;
    frecuencia: string;
    detalle: string;
    licencia: string;
    cita: string;
    documentacion: string;
    se_puede_apagar: boolean;
    encendida: boolean;
    ultima_consulta: string | null;
    estado: string;
}

export type NivelClima = 'normal' | 'atencion' | 'alerta' | 'sin_datos';

export interface CondicionZona {
    id_zona: string;
    nombre_zona: string;
    amenaza: string;
    nivel: NivelClima;
    etiqueta: string;
    resumen: string;
    motivos: { texto: string; fuente: string; cumple: boolean; fecha_dato: string | null }[];
    dias: { fecha: string; nivel: NivelClima; texto: string }[];
    aviso: string | null;
    fuentes_usadas: string[];
}

/** Condición de hoy de una zona para la consulta pública. */
export interface ClimaZona {
    nivel: NivelClima;
    etiqueta: string;
    motivo: string;
    /** ISO 8601 */
    hora: string;
}

export interface MesTemporada {
    mes: number;
    nombre: string;
    mm_dia: number;
    tipo: 'seca' | 'transicion' | 'lluvias';
}

export interface SerieZona {
    lluvia: number[];
    suelo: number[];
    lluvia_dia: number[];
    tmax: number[];
    hr_min: number[];
    viento: number[];
}

export interface Condicion {
    /** clave: fuentes encendidas open_meteo + nasa_power ('11', '01', '10', '00') */
    var: Record<string, CondicionZona[]>;
    fuentes: Fuente[];
    gen: string;
    P: Record<string, number>;
    temp: MesTemporada[];
    serie: { horas: string[]; ahora: number; dias: string[]; mes_seco: boolean; zonas: Record<string, SerieZona> };
}

export interface PanelDatos {
    /** viewBox del SVG */
    vb: string;
    inm: Inmueble[];
    /** orden de dibujo (índices en inm) */
    od: number[];
    /** orden de prioridad (índices en inm) */
    op: number[];
    zonas: Record<string, Zona>;
    plan: FilaPlan[];
    meta: Meta;
    cal: Calidad;
    barrios: Barrio[];
    est: Estacion[];
    /** lluvia de las estaciones propias: serie por estación y horas */
    ll: { S: Record<string, number[]>; H: string[] };
    fichas: Record<TipoAmenaza, { antes: string[]; durante: string[] }>;
    fil: { l: string[]; b: string[]; z: string[] };
    umbrales: { critico: number; alto: number; medio: number };
    h0: number;
    pca: [number, number];
    /** mapa base de OpenStreetMap (ODbL) ya proyectado, como marcado SVG */
    base: string;
    cond: Condicion;
    /** consulta pública: condición de hoy por variante de fuentes ('11', '01', '10', '00') y zona */
    clima?: Record<string, Record<string, ClimaZona>>;
}
