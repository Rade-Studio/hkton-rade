import { useMemo, useRef, useState } from 'react';

import { motivo } from '../../../lib/datos';
import { useEstado } from '../estado';
import { MapaSvg, ZoomCtl } from '../MapaSvg';
import { PN } from '../Pastillas';

const sinTilde = (t: string) =>
    t
        .normalize('NFD')
        .replace(/[\u0300-\u036f]/g, '')
        .toLowerCase();

/** Pestaña Visitas de campo (fVis, fVisFilas, fVisSel, fVisForm y fVisMapa del lienzo). */
export default function Visitas() {
    const { d, setSel, setZona } = useEstado();
    const pend = useMemo(() => d.op.filter((k) => d.inm[k].v), [d]);
    const [vz, setVz] = useState('');
    const [vq, setVq] = useState('');
    const [vsel, setVsel] = useState<number | null>(null);
    const [paso, setPaso] = useState<'lista' | 'form'>('lista');
    const [hechas, setHechas] = useState<Set<number>>(new Set());
    const raiz = useRef<HTMLDivElement>(null);
    const xs = pend.filter((k) => !vz || d.inm[k].z === vz);
    const q = sinTilde(vq.trim());
    const filas = xs.filter((k) => {
        const i = d.inm[k];
        return !q || sinTilde(`${i.dir} ${i.id} ${i.b}`).includes(q);
    });
    const vis = new Set(filas);

    const enfocar = (sel: string) =>
        requestAnimationFrame(() => raiz.current?.querySelector<HTMLElement>(sel)?.focus());
    const elegir = (k: number) => {
        setSel(k);
        setVsel(k);
    };
    const ir = (p: 'lista' | 'form') => {
        setPaso(p);
        if (p === 'form') raiz.current?.closest('#vista')?.scrollTo({ top: 0 });
        enfocar(p === 'form' ? '[data-acc=vis-volver]' : '[data-acc=visitar]');
    };

    if (paso === 'form' && vsel != null) {
        return (
            <div className="a-vis" data-paso="form" ref={raiz}>
                <div className="vis-form">
                    <button type="button" className="btn" data-acc="vis-volver" onClick={() => ir('lista')}>
                        ← Volver
                    </button>
                    <Formulario
                        key={vsel}
                        k={vsel}
                        guardar={() => {
                            setHechas(new Set(hechas).add(vsel));
                            ir('lista');
                        }}
                    />
                </div>
            </div>
        );
    }

    const crit = xs.filter((k) => ['critico', 'alto'].includes(d.inm[k].n)).length;
    return (
        <div className="a-vis" data-paso="lista" ref={raiz}>
            <div className="vis-col">
                <section className="card scroll">
                    <label className="vis-z et">
                        Buscar vivienda
                        <input
                            type="search"
                            value={vq}
                            onChange={(e) => setVq(e.target.value)}
                            placeholder="Buscar por dirección, código o barrio"
                            autoComplete="off"
                        />
                    </label>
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
                        <select
                            value={vz}
                            onChange={(e) => {
                                const z = e.target.value;
                                setVz(z);
                                if (vsel != null && z && d.inm[vsel].z !== z) setVsel(null);
                            }}
                        >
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
                    <div>
                        {filas.length ? (
                            <ol className="filas">
                                {filas.slice(0, 80).map((k) => {
                                    const i = d.inm[k];
                                    return (
                                        <li key={k}>
                                            <button
                                                className="fila vis"
                                                aria-current={vsel === k ? 'true' : undefined}
                                                onClick={() => elegir(k)}
                                            >
                                                <span className="num et">#{i.pr}</span>
                                                <span>
                                                    <b>{i.id}</b>{' '}
                                                    {hechas.has(k) && (
                                                        <span className="pastilla med-comunicar">Visitada</span>
                                                    )}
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
                        ) : (
                            <p className="vacio">No hay visitas pendientes con esa búsqueda.</p>
                        )}
                    </div>
                </section>
                <Resumen k={vsel} hecha={vsel != null && hechas.has(vsel)} visitar={() => ir('form')} />
            </div>
            <section className="card mapa">
                <MapaSvg
                    puntos
                    r={5}
                    solo={(_i, k) => vis.has(k)}
                    label="Inmuebles pendientes de visita"
                    onPunto={elegir}
                    onZona={setZona}
                />
                <ZoomCtl />
            </section>
        </div>
    );
}

function Resumen({ k, hecha, visitar }: { k: number | null; hecha: boolean; visitar: () => void }) {
    const { d } = useEstado();
    if (k == null)
        return (
            <section className="card vis-sel">
                <p className="vacio">Elige una vivienda de la lista o del mapa para ver su resumen.</p>
            </section>
        );
    const i = d.inm[k];
    return (
        <section className="card vis-sel" aria-label="Vivienda elegida">
            <p className="et">
                Vivienda elegida · {i.z} · {d.zonas[i.z].nom}
            </p>
            <p className="vis-sel-id">
                <b>{i.id}</b> {hecha && <span className="pastilla med-comunicar">Visitada</span>}
            </p>
            <p className="et">
                {i.dir} · {i.b}
            </p>
            <p>
                <PN n={i.n} />{' '}
                <span className="num et">
                    {i.p.toFixed(1)} puntos · {motivo(i)}
                </span>
            </p>
            {i.cl && (
                <p className="et">
                    Clave para la familia: <b className="num">{i.cl}</b>
                </p>
            )}
            <button type="button" className="btn prim" data-acc="visitar" onClick={visitar}>
                Realizar visita
            </button>
        </section>
    );
}

function Formulario({ k, guardar }: { k: number; guardar: () => void }) {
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
                    Guardar visita
                </button>
                <p className="et">
                    Funciona sin conexión: se sincroniza al volver la señal y el puntaje se recalcula con lo observado.
                </p>
            </form>
        </div>
    );
}
