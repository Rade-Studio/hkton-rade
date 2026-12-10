import type { RespuestaVivienda } from '../../lib/vivienda';
import { NOMF, TIPO } from './comun';

/** Ficha de prevención para la familia: solo se ve al imprimir (bonus «ficha imprimible»). */
export function FichaImprimible({ r }: { r: Extract<RespuestaVivienda, { estado: 'vivienda' }> }) {
    const z = r.zona,
        v = r.vivienda;
    return (
        <div className="civ-imp">
            <p className="civ-imp-et">Territorio Previene · Gestión del Riesgo</p>
            <h2>Ficha de prevención para tu familia</h2>
            <p>
                <b>Riesgo {NOMF[v.n].toLowerCase()}</b> · Barrio {v.b} · {z.nom}. Amenaza principal:{' '}
                {TIPO[v.t].toLowerCase()}.
            </p>
            <p>
                Tu vivienda está priorizada para: <b>{v.medida}</b>
                {v.mo ? ` (${v.mo.toLowerCase()})` : ''}. Un funcionario te visitará para explicarte los pasos.
            </p>
            <h3>Qué hacer antes</h3>
            <ul>
                {r.que_hacer.antes.map((x) => (
                    <li key={x}>{x}</li>
                ))}
            </ul>
            <h3>Durante la emergencia</h3>
            <ul>
                {r.que_hacer.durante.map((x) => (
                    <li key={x}>{x}</li>
                ))}
            </ul>
            <p>
                Para recibir avisos cuando la lluvia supere el umbral de tu zona
                {z.umbral ? ` (${z.umbral} mm en una hora)` : ''}, autorízalo en la visita.
            </p>
            <p>
                <b>Línea de emergencias 123</b>
            </p>
        </div>
    );
}
