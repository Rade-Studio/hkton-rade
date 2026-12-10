/** Reglas puras del botón «Avisar a N hogares» de la hoja Clima. */

/** Origen de los datos: `sep` (Hoy/Septiembre), `pron` (pronóstico), `hist` (historial) o `manual` (a mano). */
export type OrigenDatos = 'sep' | 'pron' | 'hist' | 'manual';

/** El envío real solo se ofrece con datos de hoy o del pronóstico, nunca con horas pasadas ni escenarios a mano. */
export function puedeEnviar(origen: OrigenDatos): boolean {
    return origen === 'sep' || origen === 'pron';
}

/** Identifica un envío por conjunto de zonas (sin importar el orden) y hora. */
export function claveEnvio(zonas: string[], hora: string): string {
    return [...zonas].sort().join(',') + '@' + hora;
}

type Respuesta = { estado: string; envios: { estado: string }[] } | string;

/** Resumen fiel del resultado: zonas registradas, con SMS enviado, solo registro y con error. */
export function resumenEnvio(rs: Respuesta[], total: number): string {
    const ok = rs.filter((r) => typeof r !== 'string');
    const fallos = [...new Set(rs.filter((r): r is string => typeof r === 'string'))];
    const env = ok.filter((r) => r.estado === 'enviado');
    const reg = ok.filter((r) => r.estado === 'registro').length;
    const err = ok.filter((r) => r.estado === 'error').length;
    const sms = env.flatMap((r) => r.envios).filter((e) => e.estado === 'enviado').length;
    const partes = [`${ok.length} de ${total} zonas registradas`];
    if (env.length) partes.push(`${env.length} con SMS enviado (${sms} SMS)`);
    if (reg)
        partes.push(
            reg === ok.length && !fallos.length ? `${reg} solo registro: no salió ningún SMS.` : `${reg} solo registro`,
        );
    if (err) partes.push(`${err} con error`);
    return [...partes, ...fallos].join(' · ');
}
