import { useState } from 'react';

import { DIR_VACIA, formatear, mismoBarrio, type Direccion } from '../../../lib/direccion';
import { NOM, TIPO } from '../../../lib/panel';
import {
    buscarVivienda,
    formularioVivienda,
    type ConsultaVivienda,
    type RespuestaVivienda,
} from '../../../lib/vivienda';
import { useEstado } from '../estado';
import { BarrioCombo } from '../familia/BarrioCombo';
import { DireccionCampos } from '../familia/DireccionCampos';
import { ZonasPorAmenaza } from '../familia/ZonasPorAmenaza';

/**
 * Pestaña Mi vivienda (fFamilia y fichaFam del lienzo). Primero el barrio (lista pública), que lleva a la zona; la
 * dirección se pide solo al escribir la clave de la visita (S5, S11): con la clave se ve la ficha de la casa. No se
 * autocompleta la dirección: revelaría cuáles están en el registro (S3, S9).
 */
export default function Familia() {
    const { d } = useEstado();
    const [barrio, setBarrio] = useState('');
    const [dir, setDir] = useState<Direccion>(DIR_VACIA);
    const [clave, setClave] = useState('');
    const [r, setR] = useState<RespuestaVivienda | null>(null);
    const [buscando, setBuscando] = useState(false);
    const elegido = d.barrios.find((b) => mismoBarrio(b.b, barrio));
    const form = formularioVivienda(clave, formatear(dir));

    const buscar = async (zona?: string) => {
        const consulta: ConsultaVivienda = { barrio: elegido?.b ?? barrio, direccion: formatear(dir), clave, zona };
        setBuscando(true);
        setR(await buscarVivienda(consulta));
        setBuscando(false);
    };

    return (
        <div className="pag scroll">
            <div className="fam">
                <div>
                    <h1>Mi vivienda</h1>
                    <p className="et">
                        Elige tu barrio para ver el riesgo de tu zona y qué hacer. Si te dejaron una clave en la visita,
                        escríbela con tu dirección para ver la ficha de tu casa.
                    </p>
                </div>
                <form
                    className="card fam-f"
                    onSubmit={(e) => {
                        e.preventDefault();
                        void buscar();
                    }}
                >
                    <div className="fam-campo">
                        <label htmlFor="barrio" className="fam-paso">
                            1. Tu barrio
                        </label>
                        <p className="fam-ayuda">Con tu barrio te mostramos el riesgo de tu zona y qué hacer.</p>
                        <BarrioCombo barrios={d.barrios} valor={barrio} onCambio={setBarrio} />
                        <p id="barrio-ayuda" className="fam-ayuda">
                            {elegido ? (
                                elegido.z.length === 1 ? (
                                    <>
                                        Tu zona: <b>{elegido.z[0]}</b> · {d.zonas[elegido.z[0]]?.nom}
                                    </>
                                ) : (
                                    <>Este barrio está en {elegido.z.length} zonas: te pediremos elegir la tuya.</>
                                )
                            ) : (
                                'Sin barrio te mostramos todas las zonas para que elijas la tuya.'
                            )}
                        </p>
                    </div>
                    <div className="fam-bloque">
                        <div className="fam-campo fam-clave">
                            <label htmlFor="cod" className="fam-paso fam-paso-2">
                                2. ¿Te dejaron una clave en la visita?
                            </label>
                            <input
                                id="cod"
                                className="fam-in"
                                value={clave}
                                onChange={(e) => setClave(e.target.value.toUpperCase())}
                                placeholder="8 letras y números"
                                maxLength={20}
                                autoComplete="off"
                                autoCapitalize="characters"
                                spellCheck={false}
                            />
                        </div>
                        {form.conClave ? (
                            <DireccionCampos valor={dir} onCambio={setDir} />
                        ) : (
                            <p className="fam-ayuda">Con la clave y tu dirección verás la ficha de tu casa.</p>
                        )}
                        {form.direccionSinClave && (
                            <p className="fam-ayuda fam-aviso" role="status">
                                Tu dirección solo se usa con la clave. Sin ella te mostramos tu zona.
                            </p>
                        )}
                    </div>
                    <div className="fam-acc">
                        <button className="btn prim" disabled={buscando}>
                            {form.boton}
                        </button>
                    </div>
                </form>
                {r && <Resultado r={r} elegir={(zona) => void buscar(zona)} />}
            </div>
        </div>
    );
}

function Resultado({ r, elegir }: { r: RespuestaVivienda; elegir: (zona: string) => void }) {
    if (r.estado === 'elige_zona') return <ZonasPorAmenaza zonas={r.zonas} message={r.message} elegir={elegir} />;
    if (r.estado !== 'zona' && r.estado !== 'vivienda') {
        return (
            <p className="vacio" role="status">
                {r.message}
            </p>
        );
    }
    const z = r.zona;
    const v = r.estado === 'vivienda' ? r.vivienda : null;
    return (
        <>
            {r.estado === 'zona' && r.message && (
                <p className="vacio" role="status">
                    {r.message} Te mostramos el riesgo de tu zona.
                </p>
            )}
            <div className="hoja">
                <div className="hoja-acc">
                    <button className="btn" onClick={() => print()}>
                        Imprimir
                    </button>
                </div>
                <p className="et">Territorio Previene · Gestión del Riesgo</p>
                <h2>Ficha de prevención para tu familia</h2>
                {v ? (
                    <>
                        <div className={`nivel-g niv-${v.n}`}>Riesgo {NOM[v.n].toUpperCase()}</div>
                        <p>
                            Vivienda <b>{v.id}</b> · {v.b} · {z.nom}. Amenaza principal:{' '}
                            <b>{TIPO[v.t].toLowerCase()}</b>.
                        </p>
                        <p style={{ marginTop: 6 }}>
                            Tu vivienda está priorizada para: <b>{v.medida}</b>
                            {v.mo ? ` (${v.mo.toLowerCase()})` : ''}. Un funcionario te visitará para explicarte los
                            pasos.
                        </p>
                    </>
                ) : (
                    <>
                        <p>
                            Zona <b>{z.id}</b> · {z.nom} · {z.loc.replace('Localidad ', '')}. Amenaza principal:{' '}
                            <b>{TIPO[z.tipo].toLowerCase()}</b>. En la zona, <b className="num">{z.pca} %</b> de las
                            viviendas está en riesgo alto o crítico.
                        </p>
                        <p style={{ marginTop: 6 }}>
                            Si tu vivienda está priorizada, un funcionario te visitará para explicarte la medida y los
                            pasos.
                        </p>
                    </>
                )}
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
                <h3>Para recibir alertas</h3>
                <p>
                    Autoriza en la visita que te enviemos avisos por WhatsApp, SMS o correo cuando la lluvia supere el
                    umbral de tu zona{z.umbral ? ` (${z.umbral} mm en una hora)` : ''}.
                </p>
                <div className="linea123">Línea de emergencias 123</div>
            </div>
        </>
    );
}
