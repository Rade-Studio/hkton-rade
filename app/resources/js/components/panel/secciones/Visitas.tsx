import { useMemo, useState } from 'react';

import { motivo } from '../../../lib/datos';
import { useEstado } from '../estado';
import { MapaSvg, ZoomCtl } from '../MapaSvg';
import { PN } from '../Pastillas';

/** Pestaña Visitas de campo (fVisLista, fVisMapa y fVisForm del lienzo). */
export default function Visitas() {
    const { d, setSel, setZona } = useEstado();
    const pend = useMemo(() => d.op.filter((k) => d.inm[k].v), [d]);
    const [vz, setVz] = useState('');
    const [vsel, setVsel] = useState(pend[0]);
    const [hechas, setHechas] = useState<Set<number>>(new Set());
    const xs = pend.filter((k) => !vz || d.inm[k].z === vz);

    return (
        <div className="a-vis">
            <section className="card scroll">
                <Lista
                    xs={xs}
                    vz={vz}
                    vsel={vsel}
                    hechas={hechas}
                    setVsel={setVsel}
                    setVz={(z) => {
                        setVz(z);
                        const p = pend.filter((k) => !z || d.inm[k].z === z);
                        if (p.length && !p.includes(vsel)) setVsel(p[0]);
                    }}
                />
            </section>
            <section className="card mapa">
                <MapaSvg
                    puntos
                    r={5}
                    solo={(i) => i.v && (!vz || i.z === vz)}
                    label="Inmuebles pendientes de visita"
                    onPunto={setSel}
                    onZona={setZona}
                />
                <ZoomCtl />
            </section>
            <section className="scroll">
                {vsel != null && (
                    <Formulario
                        key={vsel}
                        k={vsel}
                        hecha={hechas.has(vsel)}
                        guardar={() => setHechas(new Set(hechas).add(vsel))}
                    />
                )}
            </section>
        </div>
    );
}

function Lista({
    xs,
    vz,
    vsel,
    hechas,
    setVsel,
    setVz,
}: {
    xs: number[];
    vz: string;
    vsel: number | undefined;
    hechas: Set<number>;
    setVsel: (k: number) => void;
    setVz: (z: string) => void;
}) {
    const { d } = useEstado();
    const crit = xs.filter((k) => ['critico', 'alto'].includes(d.inm[k].n)).length;
    return (
        <>
            <div className="vis-res">
                <div>
                    <p className="et">Pendientes</p>
                    <p className="g num">{xs.length - [...hechas].filter((k) => xs.includes(k)).length}</p>
                </div>
                <div>
                    <p className="et">Críticos o altos</p>
                    <p className="g num">{crit}</p>
                </div>
                <div>
                    <p className="et">Hechas hoy</p>
                    <p className="g num">{hechas.size}</p>
                </div>
            </div>
            <label className="vis-z et">
                Zona{' '}
                <select value={vz} onChange={(e) => setVz(e.target.value)}>
                    <option value="">Todas</option>
                    {d.fil.z.map((x) => (
                        <option key={x} value={x}>
                            {x + ' · ' + d.zonas[x].nom}
                        </option>
                    ))}
                </select>
            </label>
            <p className="et" style={{ margin: '8px 0 4px' }}>
                Ruta sugerida: primero las de mayor prioridad del plan
            </p>
            <ol className="filas">
                {xs.slice(0, 80).map((k) => {
                    const i = d.inm[k];
                    return (
                        <li key={k}>
                            <button
                                className="fila vis"
                                aria-current={vsel === k ? 'true' : undefined}
                                onClick={() => setVsel(k)}
                            >
                                <span className="num et">#{i.pr}</span>
                                <span>
                                    <b>{i.id}</b>{' '}
                                    {hechas.has(k) && <span className="pastilla med-comunicar">Visitada</span>}
                                    <br />
                                    <span className="et">
                                        {i.dir} · {i.b}
                                    </span>
                                    <br />
                                    <span className="et">{motivo(i)}</span>
                                </span>
                                <PN n={i.n} />
                            </button>
                        </li>
                    );
                })}
            </ol>
        </>
    );
}

function Formulario({ k, hecha, guardar }: { k: number; hecha: boolean; guardar: () => void }) {
    const i = useEstado().d.inm[k];
    const ch = (t: string) => (
        <label className="chk">
            <input type="checkbox" /> {t}
        </label>
    );
    return (
        <div className="tel">
            <div className="tel-cab">
                <p className="et">Visita técnica · {i.z}</p>
                <p style={{ fontWeight: 700, fontSize: 17 }}>{i.id}</p>
                <p className="et">
                    {i.dir} · {i.b}
                </p>
                {i.cl && (
                    <p className="et">
                        Clave para la familia: <b className="num">{i.cl}</b>
                    </p>
                )}
                <p style={{ marginTop: 6 }}>
                    <PN n={i.n} />{' '}
                    <span className="num et">
                        {i.p.toFixed(1)} puntos · {motivo(i)}
                    </span>
                </p>
            </div>
            <form className="tel-form" onSubmit={(e) => e.preventDefault()}>
                <fieldset>
                    <legend>¿Hay personas en la vivienda?</legend>
                    <label className="op">
                        <input type="radio" name="hay" defaultChecked /> Sí
                    </label>
                    <label className="op">
                        <input type="radio" name="hay" /> No
                    </label>
                </fieldset>
                <label>
                    Material observado
                    <select>
                        <option>Bloque/concreto</option>
                        <option>Mixto</option>
                        <option>Bahareque</option>
                        <option>Madera</option>
                        <option>Materiales recuperados</option>
                    </select>
                </label>
                <label>
                    Estado estructural
                    <select defaultValue="Regular">
                        <option>Bueno</option>
                        <option>Regular</option>
                        <option>Malo</option>
                    </select>
                </label>
                <fieldset>
                    <legend>Señales observadas</legend>
                    {ch('Grietas nuevas en muros o piso')}
                    {ch('Humedad o agua estancada')}
                    {ch('Muro o árbol inclinado')}
                    {ch('Construcción o ampliación en curso')}
                </fieldset>
                <label>
                    Hogares que autorizan notificaciones
                    <input type="number" min="0" defaultValue="1" inputMode="numeric" />
                </label>
                <label>
                    Observaciones
                    <textarea rows={2} placeholder="Lo que viste en la visita"></textarea>
                </label>
                <button type="button" className="btn">
                    Agregar foto
                </button>
                <button type="button" className="btn prim" onClick={guardar}>
                    {hecha ? 'Visita guardada ✓' : 'Guardar visita'}
                </button>
                <p className="et">
                    Funciona sin conexión: se sincroniza al volver la señal y el puntaje se recalcula con lo observado.
                </p>
            </form>
        </div>
    );
}
