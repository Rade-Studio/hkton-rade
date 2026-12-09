import type { Fuente, Inmueble } from '../types/panel';

/** Textos del grupo Datos y de Campo del lienzo (generar_artboards.py JS_APP), con los mismos valores. */

export const SIAPAGAS: Record<Fuente['id'], string> = {
    sample: 'No se puede apagar: es la base del puntaje y del plan.',
    open_meteo:
        'Sin pronóstico: la ladera usa solo el satélite (con días de retraso), el incendio usa promedios del satélite y en Escenarios se desactiva «Pronóstico 72 h».',
    nasa_power:
        'La ladera pierde la confirmación por satélite y el incendio deja de comparar con la lluvia normal del mes.',
};

export const fecha = (iso: string) =>
    new Date(iso).toLocaleString('es-CO', { day: 'numeric', month: 'short', hour: '2-digit', minute: '2-digit' });

export const txtEstado = (e: string) => (e === 'ok' ? '● Funcionando' : e === 'apagada' ? '○ Apagada' : '● ' + e);

/** Archivos que espera Cargar datos: nombre, qué contiene, obligatorio, filas del reto, unidad. */
export const ESPERADOS: [string, string, boolean, number, string][] = [
    ['inmuebles.csv', 'Viviendas: ubicación, amenaza, construcción y personas', true, 915, 'filas'],
    ['hogares.csv', 'Hogares de cada vivienda (datos protegidos)', true, 1220, 'filas'],
    ['zonas_amenaza.geojson', 'Zonas de amenaza y cauces', true, 35, 'elementos'],
    ['eventos_historicos.csv', 'Emergencias pasadas', false, 140, 'filas'],
    ['costos_referencia.csv', 'Costos de las medidas', false, 8, 'filas'],
    ['estaciones_lluvia.csv', 'Estaciones de lluvia', false, 4, 'filas'],
    ['lluvia_horaria_sep2026.csv', 'Lluvia hora a hora', false, 2880, 'filas'],
];

export const tipoDe = (nombre: string) => {
    const n = nombre.toLowerCase();
    return ESPERADOS.find(([e]) => n === e)?.[0] ?? ESPERADOS.find(([e]) => n.includes(e.split(/[_.]/)[0]))?.[0];
};

/** Por qué hay que visitar un inmueble (Visitas de campo). */
export function motivo(i: Pick<Inmueble, 'q'>) {
    if (i.q.includes('construccion_nueva_sin_visita')) return 'Construcción 2026 sin visita';
    if (i.q.includes('dato_imputado')) return 'Dato imputado: confirmar material o estado';
    if (i.q.includes('amenaza_inconsistente_con_poligono')) return 'Verificar nivel de amenaza';
    return 'Nunca visitado';
}
