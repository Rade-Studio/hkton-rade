import { Link } from '@inertiajs/react';
import { useCallback, useRef, type KeyboardEvent, type PointerEvent } from 'react';

import { RN, TIPO, cop, fmt } from '../../../lib/panel';
import { efectoPres, metaPres, nivelPlan } from '../../../lib/presupuesto';
import type { Inmueble, Medida } from '../../../types/panel';
import { useEstado } from '../estado';
import { MapaBase, ZoomCtl } from '../MapaBase';
import { Origen, PM } from '../Pastillas';

/**
 * Lo que la hoja «Plan» de la plancha suma al diseño (S3): la cortina como un segmentado (el mapa de la
 * plancha muestra hoy o con el plan) y el calendario de lluvias.
 */
export function PlanExtras() {
    const { cort, setCort } = useEstado();
    const plan = cort < 50;
    return (
        <div className="pl-extra">
            <p className="et">Ver en el mapa</p>
            <div className="segs" role="group" aria-label="Comparar hoy y con el plan">
                <button
                    type="button"
                    className={'seg' + (plan ? '' : ' on')}
                    aria-pressed={!plan}
                    onClick={() => setCort(100)}
                >
                    Mapa de hoy
                </button>
                <button
                    type="button"
                    className={'seg' + (plan ? ' on' : '')}
                    aria-pressed={plan}
                    onClick={() => setCort(0)}
                >
                    Con el plan
                </button>
            </div>
            {plan && (
                <p className="pl-nota">
                    Los puntos muestran el nivel con el plan en las zonas que alcanza el presupuesto.
                </p>
            )}
            <CalendarioHoja />
        </div>
    );
}

/** Calendario de lluvias en la hoja: cuándo hacer las obras (NASA POWER). */
function CalendarioHoja() {
    const { d, fon } = useEstado();
    if (!fon.nasa_power)
        return (
            <>
                <p className="et" style={{ marginTop: 16 }}>
                    Calendario de lluvias
                </p>
                <p className="pl-nota">No disponible: NASA POWER está apagada (Datos → Fuentes).</p>
            </>
        );
    const T = d.cond.temp,
        mx = Math.max(...T.map((m) => m.mm_dia)),
        hoy = new Date(d.cond.gen).getMonth(),
        pico = T.reduce((a, b) => (b.mm_dia > a.mm_dia ? b : a)),
        v = ventana(T),
        ini = T.find((m) => m.tipo === 'lluvias');
    return (
        <>
            <p className="et" style={{ marginTop: 16 }}>
                Calendario de lluvias · cuándo hacer las obras
            </p>
            <p style={{ marginTop: 4, fontSize: 13 }}>
                Ventana para obras:{' '}
                <b>
                    {v[0]}–{v[v.length - 1]}
                </b>{' '}
                (temporada seca). Terminar antes de <b>{ini?.nombre}</b>. Mes más lluvioso: <b>{pico.nombre}</b> (
                {pico.mm_dia.toLocaleString('es-CO')} mm por día).
            </p>
            <ol className="pl-meses">
                {T.map((m, k) => (
                    <li
                        key={m.mes}
                        title={`${m.nombre}: ${m.mm_dia} mm por día`}
                        className={k === hoy ? 'hoy' : undefined}
                    >
                        <span
                            style={{
                                height: `${Math.max(2, (m.mm_dia / mx) * 44).toFixed(0)}px`,
                                background: COLT[m.tipo],
                            }}
                        />
                        <b>{m.nombre.slice(0, 3)}</b>
                    </li>
                ))}
            </ol>
            <p className="pl-ley-meses">
                <span>
                    <i style={{ background: COLT.seca }} />
                    Seca
                </span>
                <span>
                    <i style={{ background: COLT.transicion }} />
                    Transición
                </span>
                <span>
                    <i style={{ background: COLT.lluvias }} />
                    Lluvias
                </span>
                <span>▲ mes actual</span>
            </p>
            <p className="pl-nota">Fuente: NASA POWER, lluvia normal de cada mes desde 1981.</p>
        </>
    );
}

/** Pestaña Plan por zona (layout `plan` de L01). */
export default function Plan() {
    return (
        <div className="a-plan">
            <section className="card">
                <Presupuesto />
            </section>
            <section className="metas">
                <Metas />
            </section>
            <div className="a-plan-g">
                <section className="card" style={{ padding: 0 }}>
                    <div className="h100">
                        <Cortina />
                    </div>
                </section>
                <aside className="card scroll">
                    <ZonaDet />
                </aside>
            </div>
            <section className="card">
                <Calendario />
            </section>
            <section className="card">
                <h2 className="h">
                    Orden de intervención · primero las zonas con más inmuebles críticos; en empate, más personas
                    vulnerables
                </h2>
                <div>
                    <TablaPlan />
                </div>
            </section>
        </div>
    );
}

function Presupuesto() {
    const { d, pres, setPres, setCort, financ } = useEstado();
    const T = d.meta.costo,
        paso = 500;
    const e = efectoPres(d.plan, d.inm, financ.fin);
    const poner = (v: number) => {
        setPres(v);
        setCort(0);
    };
    return (
        <>
            <div className="pres">
                <div>
                    <h2 className="h">¿Cuánto se puede invertir?</h2>
                    <p className="et">
                        Mueve la barra: el mapa pasa a <b>«Con el plan»</b> y muestra en verde las zonas que se
                        intervienen con ese dinero (en el orden de intervención) y con borde verde las viviendas que
                        bajan de nivel. Arrastra ⇆ para compararlo con hoy. Costos de <Origen f="sample" />
                    </p>
                </div>
                <div className="pres-c">
                    <input
                        type="range"
                        id="pres"
                        min="0"
                        max={Math.ceil(T / paso) * paso}
                        step={paso}
                        value={pres}
                        aria-label="Presupuesto en millones de pesos"
                        onChange={(ev) => poner(Number(ev.target.value))}
                    />
                    <p className="pre">
                        {(
                            [
                                [5000, '$5 mil M'],
                                [50000, '$50 mil M'],
                                [T, 'Todo el plan'],
                            ] as [number, string][]
                        ).map(([v, t]) => (
                            <button
                                key={t}
                                className="chip"
                                aria-pressed={Math.abs(pres - v) < 1}
                                onClick={() => poner(v)}
                            >
                                {t}
                            </button>
                        ))}
                    </p>
                </div>
                <p className="pres-r num">
                    Con <b>{cop(pres)}</b> se atienden{' '}
                    <b>
                        {financ.fin.size} de {d.plan.length}
                    </b>{' '}
                    zonas
                    <br />
                    <span className="et">Se gastan {cop(financ.gasto)}</span>
                </p>
            </div>
            <div className="pres-x">
                {e.zonas.length ? (
                    <>
                        <p>
                            <b>Qué se logra:</b> <b className="num">{e.bajan}</b> viviendas bajan de nivel y{' '}
                            <b className="num">{e.crit}</b> dejan de ser críticas: <b className="num">{fmt(e.per)}</b>{' '}
                            personas salen del riesgo crítico, entre ellas <b className="num">{e.m5}</b> menores de 5,{' '}
                            <b className="num">{e.ma}</b> adultos mayores y <b className="num">{e.di}</b> con
                            discapacidad.
                        </p>
                        <p className="et">
                            Zonas que se intervienen:{' '}
                            {e.zonas.map((z, k) => (
                                <span key={z}>
                                    {k ? ' ' : ''}
                                    <span className="chip-id">{z}</span>
                                </span>
                            ))}
                            {pres - financ.gasto > 1
                                ? ` · sobran ${cop(pres - financ.gasto)} (no alcanzan para la siguiente zona)`
                                : ''}
                        </p>
                    </>
                ) : (
                    <p>
                        <b>Con este dinero no alcanza para ninguna zona completa.</b>{' '}
                        <span className="et">La más barata cuesta {cop(Math.min(...d.plan.map((r) => r.costo)))}.</span>
                    </p>
                )}
            </div>
        </>
    );
}

function Metas() {
    const { d, financ } = useEstado();
    const a = d.meta.antes,
        m = metaPres(d.inm, financ.fin);
    const c = (t: string, x: number, y: number) => (
        <div key={t} className="kpi meta">
            <p className="et">{t}</p>
            <p className="g num">
                {x} <span className="flecha">→</span> <span className="desp">{y}</span>
            </p>
            <p className="et num">{x ? Math.round(((x - y) / x) * 100) : 0} % menos con el plan</p>
        </div>
    );
    return (
        <>
            {c('Inmuebles críticos', a.crit, m.crit)}
            {c('Personas en riesgo crítico', a.pcrit, m.pcrit)}
            {c('Menores de 5 en crítico', a.m5, m.m5)}
            {c('Adultos mayores en crítico', a.ma, m.ma)}
            {c('Discapacidad en crítico', a.di, m.di)}
        </>
    );
}

function Cortina() {
    const { d, cort, setCort, financ, setSel, setZona } = useEstado();
    const caja = useRef<HTMLDivElement>(null);
    const fin = financ.fin;
    const nivel = useCallback((i: Inmueble) => nivelPlan(fin, i), [fin]);
    const mejora = useCallback((i: Inmueble) => RN[nivelPlan(fin, i)] > RN[i.n], [fin]);
    const mover = (v: number) => setCort(Math.max(0, Math.min(100, v)));
    const n = Math.round(cort);

    function arrastrar(e: PointerEvent<HTMLDivElement>) {
        const l = e.currentTarget,
            c = caja.current;
        if (!c) return;
        e.preventDefault();
        try {
            l.setPointerCapture(e.pointerId);
        } catch {
            // sin captura, el arrastre sigue mientras el puntero esté encima
        }
        l.classList.add('arrastrando');
        const mv = (ev: globalThis.PointerEvent) => {
            const r = c.getBoundingClientRect();
            mover(((ev.clientX - r.left) / r.width) * 100);
        };
        const finA = () => {
            l.classList.remove('arrastrando');
            l.removeEventListener('pointermove', mv);
            l.removeEventListener('pointerup', finA);
            l.removeEventListener('pointercancel', finA);
        };
        l.addEventListener('pointermove', mv);
        l.addEventListener('pointerup', finA);
        l.addEventListener('pointercancel', finA);
    }

    function teclas(e: KeyboardEvent<HTMLSpanElement>) {
        const k = (
            { ArrowLeft: -5, ArrowDown: -5, ArrowRight: 5, ArrowUp: 5, PageDown: -20, PageUp: 20 } as Record<
                string,
                number
            >
        )[e.key];
        if (k != null) {
            e.preventDefault();
            mover(cort + k);
        } else if (e.key === 'Home') {
            e.preventDefault();
            mover(0);
        } else if (e.key === 'End') {
            e.preventDefault();
            mover(100);
        }
    }

    return (
        <div className="cort" ref={caja}>
            <div className="capa">
                <MapaBase puntos r={3.6} etq label="Hoy" onPunto={setSel} onZona={setZona} />
            </div>
            <div className="capa plan" style={{ clipPath: `inset(0 0 0 ${cort}%)` }}>
                <MapaBase
                    puntos
                    r={3.6}
                    etq
                    label="Con el plan"
                    zonas="plan"
                    fin={fin}
                    nivel={nivel}
                    mejora={mejora}
                    onPunto={setSel}
                    onZona={setZona}
                />
            </div>
            <div className="linea-c" style={{ left: `${cort}%` }} onPointerDown={arrastrar}>
                <span
                    className="asa"
                    role="slider"
                    tabIndex={0}
                    aria-label="Comparar hoy y con el plan: arrastra o usa las flechas"
                    aria-valuemin={0}
                    aria-valuemax={100}
                    aria-valuenow={n}
                    aria-valuetext={`${n} % con el plan`}
                    title="Arrastra para comparar"
                    onKeyDown={teclas}
                >
                    ⇆
                </span>
            </div>
            <span className="lab izq">Hoy · {d.meta.antes.crit} críticos</span>
            <span className="lab der">Con el plan · {metaPres(d.inm, fin).crit} críticos</span>
            <div className="ley-plan">
                <span className="lp fin">Zona que se interviene</span>
                <span className="lp nofin">No alcanza el dinero</span>
                <span className="lp mej">Vivienda que baja de nivel</span>
                <span className="et">Arrastra ⇆ para comparar con hoy</span>
            </div>
            <ZoomCtl />
        </div>
    );
}

const ventana = (temp: { nombre: string; tipo: string }[]) =>
    temp.filter((m) => m.tipo === 'seca').map((m) => m.nombre);

function ZonaDet() {
    const { d, zona, financ, fon } = useEstado();
    const r = d.plan.find((x) => x.z === zona) || d.plan[0];
    if (!r) return null;
    const z = d.zonas[r.z],
        mx = Math.max(r.costo, r.creub, 1),
        alcanza = financ.fin.has(r.z),
        v = ventana(d.cond.temp);
    return (
        <>
            <p className="et">
                Orden {r.orden} de {d.plan.length} · {TIPO[r.tipo]} · {z.loc}
            </p>
            <h2>
                {r.z} · {z.nom}
            </h2>
            <p style={{ margin: '4px 0 8px' }}>
                {alcanza ? (
                    <span className="pastilla med-comunicar">Alcanza con el presupuesto</span>
                ) : (
                    <span className="pastilla marca-q">No alcanza con el presupuesto</span>
                )}
            </p>
            <p>{r.regla}</p>
            <h3 className="sub">Medidas</h3>
            <ul className="mez">
                {(Object.entries(r.mez) as [Medida, number][])
                    .filter(([, n]) => n)
                    .map(([k, n]) => (
                        <li key={k}>
                            <PM m={k} />
                            <span className="num">{n} inmuebles</span>
                        </li>
                    ))}
            </ul>
            {r.obra ? (
                <p className="et" style={{ marginTop: 6 }}>
                    Obra: {r.obra.nombre} · {r.obra.cant.toLocaleString('es-CO')} {r.obra.unidad} · {cop(r.obra.costo)}
                    {fon.nasa_power ? ` · hacerla en temporada seca (${v[0]}–${v[v.length - 1]})` : ''}
                </p>
            ) : null}
            <h3 className="sub">Meta en la zona</h3>
            <p className="num">
                Críticos {r.ca} → <b>{r.cd}</b> · personas en crítico {r.pa} → <b>{r.pd}</b>
                <br />
                Menores, mayores y discapacidad en crítico {r.va} → <b>{r.vd}</b>
            </p>
            <h3 className="sub">Mitigar vs. reubicar</h3>
            <div className="cmp">
                <span>Plan propuesto</span>
                <div className="barra g">
                    <span className="c-plan" style={{ width: `${((r.costo / mx) * 100).toFixed(1)}%` }}></span>
                </div>
                <span className="num">{cop(r.costo)}</span>
                <span>Reubicar {r.ncrub} críticos y altos</span>
                <div className="barra g">
                    <span className="c-reub" style={{ width: `${((r.creub / mx) * 100).toFixed(1)}%` }}></span>
                </div>
                <span className="num">{cop(r.creub)}</span>
            </div>
            <p className="et num" style={{ marginTop: 8 }}>
                {r.pprot
                    ? `${r.pprot} personas bajan de nivel · ${cop(r.costo / r.pprot)} por persona`
                    : 'Ninguna persona baja de nivel con estas medidas'}
            </p>
        </>
    );
}

const COLT = { seca: 'var(--color-medida-comunicar)', transicion: '#CBD5E1', lluvias: 'var(--color-cauce)' };

function Calendario() {
    const { d, fon } = useEstado();
    if (!fon.nasa_power)
        return (
            <>
                <h2 className="h">Calendario de lluvias</h2>
                <p className="vacio">
                    No disponible: NASA POWER está apagada.{' '}
                    <Link href="/fuentes" className="limpiar">
                        Encender
                    </Link>
                </p>
            </>
        );
    const T = d.cond.temp,
        mx = Math.max(...T.map((m) => m.mm_dia)),
        hoy = new Date(d.cond.gen).getMonth(),
        pico = T.reduce((a, b) => (b.mm_dia > a.mm_dia ? b : a)),
        v = ventana(T),
        ini = T.find((m) => m.tipo === 'lluvias');
    return (
        <div className="cal-c">
            <div>
                <h2 className="h">Calendario de lluvias: ¿cuándo hacer las obras?</h2>
                <p>
                    Ventana para obras:{' '}
                    <b>
                        {v[0]}–{v[v.length - 1]}
                    </b>{' '}
                    (temporada seca). Las canalizaciones y los muros deben terminar antes de <b>{ini?.nombre}</b>,
                    cuando empiezan las lluvias. El mes más lluvioso es <b>{pico.nombre}</b> (
                    {pico.mm_dia.toLocaleString('es-CO')} mm por día).
                </p>
                <p style={{ marginTop: 8 }}>
                    <Origen f="nasa_power" extra="lluvia normal de cada mes desde 1981" />
                </p>
            </div>
            <div>
                <ol className="meses">
                    {T.map((m, k) => (
                        <li
                            key={m.mes}
                            title={`${m.nombre}: ${m.mm_dia} mm por día · ${m.tipo === 'seca' ? 'seca' : m.tipo === 'lluvias' ? 'lluvias' : 'transición'}`}
                            className={k === hoy ? 'hoy' : undefined}
                        >
                            <span
                                className="bar"
                                style={{
                                    height: `${Math.max(3, (m.mm_dia / mx) * 84).toFixed(0)}px`,
                                    background: COLT[m.tipo],
                                }}
                            ></span>
                            <b>{m.nombre}</b>
                        </li>
                    ))}
                </ol>
                <p className="ley-m">
                    <span>
                        <i style={{ background: COLT.seca }}></i>Seca: ventana para obras
                    </span>
                    <span>
                        <i style={{ background: COLT.transicion }}></i>Transición
                    </span>
                    <span>
                        <i style={{ background: COLT.lluvias }}></i>Lluvias
                    </span>
                    <span className="et">▲ mes actual</span>
                </p>
            </div>
        </div>
    );
}

function TablaPlan() {
    const { d, zona, setZona, financ } = useEstado();
    return (
        <table className="tb">
            <thead>
                <tr>
                    <th>Orden</th>
                    <th>Zona</th>
                    <th>Amenaza</th>
                    <th>Medida principal</th>
                    <th>Presupuesto</th>
                    <th>Críticos</th>
                    <th>Personas en crítico</th>
                    <th>Costo</th>
                    <th>Regla</th>
                </tr>
            </thead>
            <tbody>
                {d.plan.map((r) => {
                    const a = financ.fin.has(r.z);
                    return (
                        <tr
                            key={r.z}
                            tabIndex={0}
                            aria-selected={zona === r.z ? true : undefined}
                            onClick={() => setZona(r.z)}
                            onKeyDown={(e) => {
                                if (e.key === 'Enter') setZona(r.z);
                            }}
                        >
                            <td className="num">
                                <b>{r.orden}</b>
                            </td>
                            <td className="nw">
                                <b>{r.z}</b>
                                <br />
                                <span className="et">{d.zonas[r.z].nom}</span>
                            </td>
                            <td>{TIPO[r.tipo]}</td>
                            <td>
                                <PM m={r.med} />
                            </td>
                            <td>
                                {a ? (
                                    <span className="pastilla med-comunicar">Alcanza</span>
                                ) : (
                                    <span className="pastilla marca-q">No alcanza</span>
                                )}
                            </td>
                            <td className="num nw">
                                {r.ca} → <b>{a ? r.cd : r.ca}</b>
                            </td>
                            <td className="num nw">
                                {r.pa} → <b>{a ? r.pd : r.pa}</b>
                            </td>
                            <td className="num nw">{cop(r.costo)}</td>
                            <td className="regla">{r.regla}</td>
                        </tr>
                    );
                })}
            </tbody>
        </table>
    );
}
