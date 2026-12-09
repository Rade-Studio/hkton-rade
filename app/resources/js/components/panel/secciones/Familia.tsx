import { useState } from 'react';

import { TIPO } from '../../../lib/panel';
import { useEstado } from '../estado';

/**
 * Pestaña Mi vivienda (fFamilia y fichaHTML del lienzo). El lienzo busca la vivienda por su código, pero la
 * vista pública nunca recibe viviendas (S3): la familia elige su zona y la ficha usa los agregados de esa zona.
 */
export default function Familia() {
    const { d, zona, setZona } = useEstado();
    const [elegida, setElegida] = useState(zona);
    const z = d.zonas[zona];

    return (
        <div className="pag scroll">
            <div className="fam">
                <h1>Mi vivienda</h1>
                <p className="et">
                    Elige la zona de tu vivienda para ver su riesgo y qué hacer. El riesgo de tu vivienda te lo explica
                    el funcionario en la visita.
                </p>
                <form
                    className="fam-b"
                    onSubmit={(e) => {
                        e.preventDefault();
                        setZona(elegida);
                    }}
                >
                    <label className="et" htmlFor="cod">
                        Zona de la vivienda
                    </label>
                    <select id="cod" value={elegida} onChange={(e) => setElegida(e.target.value)}>
                        {d.fil.z.map((x) => (
                            <option key={x} value={x}>
                                {x + ' · ' + d.zonas[x].nom}
                            </option>
                        ))}
                    </select>
                    <button className="btn prim">Ver mi ficha</button>
                </form>
                {z ? (
                    <div className="hoja">
                        <div className="hoja-acc">
                            <button className="btn" onClick={() => print()}>
                                Imprimir
                            </button>
                        </div>
                        <p className="et">Territorio Previene · Gestión del Riesgo</p>
                        <h2>Ficha de prevención para tu familia</h2>
                        <p>
                            Zona <b>{zona}</b> · {z.nom} · {z.loc.replace('Localidad ', '')}. Amenaza principal:{' '}
                            <b>{TIPO[z.tipo].toLowerCase()}</b>. En la zona, <b className="num">{z.pca} %</b> de las
                            viviendas está en riesgo alto o crítico.
                        </p>
                        <p style={{ marginTop: 6 }}>
                            Si tu vivienda está priorizada, un funcionario te visitará para explicarte la medida y los
                            pasos.
                        </p>
                        <h3>Qué hacer antes</h3>
                        <ul>
                            {d.fichas[z.tipo].antes.map((x) => (
                                <li key={x}>{x}</li>
                            ))}
                        </ul>
                        <h3>Durante la emergencia</h3>
                        <ul>
                            {d.fichas[z.tipo].durante.map((x) => (
                                <li key={x}>{x}</li>
                            ))}
                        </ul>
                        <h3>Para recibir alertas</h3>
                        <p>
                            Autoriza en la visita que te enviemos avisos por WhatsApp, SMS o correo cuando la lluvia
                            supere el umbral de tu zona{z.umbral ? ` (${z.umbral} mm en una hora)` : ''}.
                        </p>
                        <div className="linea123">Línea de emergencias 123</div>
                    </div>
                ) : (
                    <p className="vacio">Elige una zona de la lista.</p>
                )}
            </div>
        </div>
    );
}
