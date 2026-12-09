import { useState } from 'react';

import { NOM, TIPO } from '../../../lib/panel';
import { buscarVivienda, type RespuestaVivienda } from '../../../lib/vivienda';

/**
 * Pestaña Mi vivienda (fFamilia y fichaHTML del lienzo). En vez del código, la familia escribe su dirección y la
 * clave que le dejó la visita (S5): con la clave ve la ficha de su casa; sin ella, solo la de su zona (S3).
 */
export default function Familia() {
    const [dir, setDir] = useState('');
    const [clave, setClave] = useState('');
    const [r, setR] = useState<RespuestaVivienda | null>(null);
    const [buscando, setBuscando] = useState(false);

    return (
        <div className="pag scroll">
            <div className="fam">
                <h1>Mi vivienda</h1>
                <p className="et">
                    Escribe la dirección de tu vivienda y la clave que te dejó el funcionario en la visita para ver el
                    riesgo de tu vivienda y qué hacer. Sin la clave verás el riesgo de tu zona.
                </p>
                <form
                    className="fam-b"
                    onSubmit={async (e) => {
                        e.preventDefault();
                        setBuscando(true);
                        setR(await buscarVivienda(dir, clave));
                        setBuscando(false);
                    }}
                >
                    <label className="et" htmlFor="dir">
                        Dirección
                    </label>
                    <input
                        id="dir"
                        style={{ gridColumn: '1/-1' }}
                        value={dir}
                        onChange={(e) => setDir(e.target.value)}
                        placeholder="Calle 60 # 28-12"
                        autoComplete="street-address"
                        required
                    />
                    <label className="et" htmlFor="cod">
                        Clave de la visita (opcional)
                    </label>
                    <input
                        id="cod"
                        value={clave}
                        onChange={(e) => setClave(e.target.value)}
                        autoComplete="off"
                        autoCapitalize="characters"
                        spellCheck={false}
                    />
                    <button className="btn prim" disabled={buscando}>
                        Ver mi ficha
                    </button>
                </form>
                {r && (
                    <Resultado
                        r={r}
                        elegir={async (zona) => {
                            setBuscando(true);
                            setR(await buscarVivienda(dir, clave, zona));
                            setBuscando(false);
                        }}
                    />
                )}
            </div>
        </div>
    );
}

function Resultado({ r, elegir }: { r: RespuestaVivienda; elegir: (zona: string) => void }) {
    if (r.estado === 'elige_zona') {
        return (
            <div role="status">
                <p className="vacio">{r.message}</p>
                <select aria-label="Tu zona" defaultValue="" onChange={(e) => e.target.value && elegir(e.target.value)}>
                    <option value="" disabled>
                        Elige tu zona
                    </option>
                    {r.zonas.map((z) => (
                        <option key={z.id} value={z.id}>
                            {z.id} · {z.nom}
                        </option>
                    ))}
                </select>
            </div>
        );
    }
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
