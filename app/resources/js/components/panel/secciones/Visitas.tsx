import { useCallback, useEffect, useMemo, useRef, useState } from 'react';

import { motivo } from '../../../lib/datos';
import {
    esHoy,
    ESTADOS,
    guardarVisita,
    MATERIALES,
    type NuevaVisita,
    SENALES,
    unirVisitas,
    visitados,
} from '../../../lib/visitas';
import { useEstado } from '../estado';
import { MapaBase, ZoomCtl } from '../MapaBase';
import { PN } from '../Pastillas';

const sinTilde = (t: string) =>
    t
        .normalize('NFD')
        .replace(/[\u0300-\u036f]/g, '')
        .toLowerCase();

/** Pestaña Visitas de campo (fVis, fVisFilas, fVisSel, fVisForm y fVisMapa del lienzo). */
export default function Visitas({ hoja = false }: { hoja?: boolean }) {
    const { d, setSel, setZona } = useEstado();
    const pend = useMemo(() => d.op.filter((k) => d.inm[k].v), [d]);
    const [vz, setVz] = useState('');
    const [vq, setVq] = useState('');
    const [vsel, setVsel] = useState<number | null>(null);
    const [paso, setPaso] = useState<'lista' | 'form'>('lista');
    const [hechas, setHechas] = useState<Map<string, Date>>(new Map());
    const [sinCargar, setSinCargar] = useState(false);
    const raiz = useRef<HTMLDivElement>(null);
    const xs = useMemo(() => pend.filter((k) => !vz || d.inm[k].z === vz), [d, pend, vz]);
    const filas = useMemo(() => {
        const q = sinTilde(vq.trim());
        return xs.filter((k) => {
            const i = d.inm[k];
            return !q || sinTilde(`${i.dir} ${i.id} ${i.b}`).includes(q);
        });
    }, [d, xs, vq]);
    const solo = useMemo(() => {
        const vis = new Set(filas);
        return (_i: unknown, k: number) => vis.has(k);
    }, [filas]);

    const vigente = useRef(true);
    const cargar = useCallback(() => {
        setSinCargar(false);
        void visitados().then((ultimas) => {
            if (!vigente.current) return;
            if (ultimas) setHechas((prev) => unirVisitas(prev, ultimas));
            else setSinCargar(true);
        });
    }, []);
    useEffect(() => {
        vigente.current = true;
        cargar();
        return () => {
            vigente.current = false;
        };
    }, [cargar]);

    const enfocar = (sel: string) =>
        requestAnimationFrame(() => raiz.current?.querySelector<HTMLElement>(sel)?.focus());
    const elegir = (k: number) => {
        setSel(k);
        setVsel(k);
    };
    const ir = (p: 'lista' | 'form') => {
        setPaso(p);
        if (p === 'form') raiz.current?.closest('#vista')?.scrollTo({ top: 0 });
        enfocar(p === 'form' ? '#vp-tit' : '[data-acc=visitar]');
    };

    if (paso === 'form' && vsel != null) {
        return (
            <div className="a-vis" data-paso="form" ref={raiz}>
                <Formulario
                    key={vsel}
                    k={vsel}
                    volver={() => ir('lista')}
                    guardar={() => {
                        const id = d.inm[vsel].id;
                        setHechas((prev) => unirVisitas(prev, new Map([[id, new Date()]])));
                        ir('lista');
                    }}
                />
            </div>
        );
    }

    const crit = xs.filter((k) => ['critico', 'alto'].includes(d.inm[k].n)).length;
    return (
        <div className="a-vis" data-paso="lista" ref={raiz}>
            <div className="vis-col">
                <section className="card scroll">
                    {sinCargar && (
                        <p className="vacio" role="alert">
                            No se pudieron cargar las visitas guardadas.{' '}
                            <button type="button" className="btn" onClick={cargar}>
                                Reintentar
                            </button>
                        </p>
                    )}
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
                            <p className="g num">
                                {sinCargar ? '—' : xs.length - xs.filter((k) => hechas.has(d.inm[k].id)).length}
                            </p>
                        </div>
                        <div>
                            <p className="et">Críticos o altos</p>
                            <p className="g num">{crit}</p>
                        </div>
                        <div>
                            <p className="et">Hechas hoy</p>
                            <p className="g num">
                                {sinCargar ? '—' : [...hechas.values()].filter((f) => esHoy(f)).length}
                            </p>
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
                                                    {hechas.has(i.id) && (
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
                <Resumen k={vsel} hecha={vsel != null && hechas.has(d.inm[vsel].id)} visitar={() => ir('form')} />
            </div>
            {!hoja && (
                <section className="card mapa">
                    <MapaBase
                        puntos
                        r={5}
                        solo={solo}
                        label="Inmuebles pendientes de visita"
                        onPunto={elegir}
                        onZona={setZona}
                    />
                    <ZoomCtl />
                </section>
            )}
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

/** Página de la visita (fVisForm del lienzo): ficha fija a la izquierda, formulario por secciones y barra de acciones. */
function Formulario({ k, volver, guardar }: { k: number; volver: () => void; guardar: () => void }) {
    const { d } = useEstado();
    const i = d.inm[k];
    const soloK = useCallback((_i: unknown, j: number) => j === k, [k]);
    const [abierta, setAbierta] = useState(() => matchMedia('(min-width: 1200px)').matches);
    const [v, setV] = useState<Omit<NuevaVisita, 'id_inmueble'>>({
        hay_personas: true,
        personas: null,
        material: MATERIALES[0],
        estado: 'Regular',
        senales: [],
        hogares: 1,
        observaciones: null,
    });
    const [guardando, setGuardando] = useState(false);
    const salir = useCallback(() => {
        if (!guardando) volver();
    }, [guardando, volver]);
    const [error, setError] = useState<string | null>(null);

    const enviar = async () => {
        if (!Number.isInteger(v.hogares)) {
            setError('Escribe el número de hogares, de 0 en adelante.');
            return;
        }
        setGuardando(true);
        setError(null);
        const fallo = await guardarVisita({ ...v, id_inmueble: i.id });
        setGuardando(false);
        if (fallo) setError(fallo);
        else guardar();
    };

    useEffect(() => {
        const tecla = (e: KeyboardEvent) => {
            if (e.key === 'Escape' && document.querySelector('#ficha[hidden]')) salir();
        };
        document.addEventListener('keydown', tecla);
        return () => document.removeEventListener('keydown', tecla);
    }, [salir]);

    const ch = (t: string) => (
        <label className="op" key={t}>
            <input
                type="checkbox"
                checked={v.senales.includes(t)}
                onChange={(e) =>
                    setV({
                        ...v,
                        senales: e.target.checked ? [...v.senales, t] : v.senales.filter((s) => s !== t),
                    })
                }
            />{' '}
            {t}
        </label>
    );
    return (
        <div className="vp">
            <header className="vp-cab">
                <div className="vp-cab-in">
                    <button type="button" className="btn" data-acc="vis-volver" disabled={guardando} onClick={salir}>
                        ← Volver a visitas
                    </button>
                    <div className="vp-tit">
                        <h1 id="vp-tit" tabIndex={-1}>
                            Visita a {i.id}
                        </h1>
                        <p className="et">
                            {i.dir} · {i.b}
                        </p>
                    </div>
                    <PN n={i.n} />
                </div>
            </header>
            <div className="vp-cuerpo">
                <aside className="card vp-ficha" aria-label="Resumen de la vivienda">
                    <details open={abierta} onToggle={(e) => setAbierta(e.currentTarget.open)}>
                        <summary>Resumen de la vivienda</summary>
                        <div className="vp-ficha-in">
                            <p className="et">
                                {i.z} · {d.zonas[i.z].nom}
                            </p>
                            <p>
                                <PN n={i.n} /> <span className="num et">{i.p.toFixed(1)} puntos</span>
                            </p>
                            <div>
                                <h2 className="h">Por qué se visita</h2>
                                <p>{motivo(i)}</p>
                            </div>
                            {/* Campo y Planeación reciben las personas (pe, m5, ma, di); si una vivienda no las trae, no se muestran casillas vacías. */}
                            {i.pe != null && (
                                <div>
                                    <h2 className="h">Personas</h2>
                                    <dl className="vp-per">
                                        <div>
                                            <dt className="et">Personas</dt>
                                            <dd className="num">{i.pe}</dd>
                                        </div>
                                        <div>
                                            <dt className="et">Menores de 5</dt>
                                            <dd className="num">{i.m5}</dd>
                                        </div>
                                        <div>
                                            <dt className="et">Adultos mayores</dt>
                                            <dd className="num">{i.ma}</dd>
                                        </div>
                                        <div>
                                            <dt className="et">Con discapacidad</dt>
                                            <dd className="num">{i.di}</dd>
                                        </div>
                                    </dl>
                                </div>
                            )}
                            {i.cl && (
                                <p className="vp-clave">
                                    Clave para la familia: <b className="num">{i.cl}</b>
                                </p>
                            )}
                            <div className="card mapa vp-loc">
                                <MapaBase puntos r={5} ubicar={k} solo={soloK} label="Ubicación de la vivienda" />
                            </div>
                        </div>
                    </details>
                </aside>
                <form className="vp-form" onSubmit={(e) => e.preventDefault()}>
                    <section className="card vp-sec">
                        <h2>Ocupación</h2>
                        <fieldset>
                            <legend>¿Hay personas en la vivienda?</legend>
                            <div className="vp-ops">
                                <label className="op">
                                    <input
                                        type="radio"
                                        name="hay"
                                        checked={v.hay_personas}
                                        onChange={() => setV({ ...v, hay_personas: true })}
                                    />{' '}
                                    Sí
                                </label>
                                <label className="op">
                                    <input
                                        type="radio"
                                        name="hay"
                                        checked={!v.hay_personas}
                                        onChange={() => setV({ ...v, hay_personas: false })}
                                    />{' '}
                                    No
                                </label>
                            </div>
                        </fieldset>
                    </section>
                    <section className="card vp-sec">
                        <h2>Estructura: material y estado</h2>
                        <div className="vp-2">
                            <label className="campo">
                                Material observado
                                <select
                                    value={v.material}
                                    onChange={(e) =>
                                        setV({ ...v, material: e.target.value as NuevaVisita['material'] })
                                    }
                                >
                                    {MATERIALES.map((m) => (
                                        <option key={m}>{m}</option>
                                    ))}
                                </select>
                            </label>
                            <label className="campo">
                                Estado estructural
                                <select
                                    value={v.estado}
                                    onChange={(e) => setV({ ...v, estado: e.target.value as NuevaVisita['estado'] })}
                                >
                                    {ESTADOS.map((s) => (
                                        <option key={s}>{s}</option>
                                    ))}
                                </select>
                            </label>
                        </div>
                    </section>
                    <section className="card vp-sec">
                        <h2 id="vp-h-sen">Señales observadas</h2>
                        <fieldset aria-labelledby="vp-h-sen">
                            <div className="vp-2">{SENALES.map(ch)}</div>
                        </fieldset>
                    </section>
                    <section className="card vp-sec">
                        <h2>Hogares que autorizan notificaciones</h2>
                        <label className="campo vp-num">
                            Número de hogares
                            <input
                                type="number"
                                min="0"
                                max="500"
                                value={v.hogares}
                                onChange={(e) => setV({ ...v, hogares: e.target.valueAsNumber })}
                                inputMode="numeric"
                            />
                        </label>
                    </section>
                    <section className="card vp-sec">
                        <h2>Observaciones y fotos</h2>
                        <label className="campo">
                            Observaciones
                            <textarea
                                rows={4}
                                maxLength={1000}
                                placeholder="Lo que viste en la visita"
                                value={v.observaciones ?? ''}
                                onChange={(e) => setV({ ...v, observaciones: e.target.value || null })}
                            ></textarea>
                        </label>
                        <p>
                            <button type="button" className="btn vp-foto">
                                Agregar foto
                            </button>
                        </p>
                    </section>
                </form>
            </div>
            <div className="vp-acc">
                <div className="vp-acc-in">
                    <p className="et">
                        Funciona sin conexión: se sincroniza al volver la señal y el puntaje se recalcula con lo
                        observado.
                    </p>
                    <button type="button" className="btn" data-acc="vis-cancelar" disabled={guardando} onClick={salir}>
                        Cancelar
                    </button>
                    {error && (
                        <p className="vacio" role="alert">
                            {error}
                        </p>
                    )}
                    <button type="button" className="btn prim" disabled={guardando} onClick={enviar}>
                        {guardando ? 'Guardando…' : 'Guardar visita'}
                    </button>
                </div>
            </div>
        </div>
    );
}
