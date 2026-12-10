import { useState, type MouseEvent } from 'react';
import { COMP, MARCA, NIVELES, NOM, SIN_FILTROS, TIPO, fmt, pasa, type Filtros as F } from '../../../lib/panel';
import { useEstado } from '../estado';
import { MapaBase, ZoomCtl } from '../MapaBase';
import { Origen, PM, PN } from '../Pastillas';

/** Pestaña Mapa (layout `mapa` de L01): indicadores, filtros, priorización, mapa y detalle. */
export default function Mapa() {
    // Cajón abierto en tablet y celular (`data-panel` del lienzo); en escritorio el CSS lo ignora.
    const [panel, setPanel] = useState<'' | 'lista' | 'detalle'>('');
    const cajon = (p: 'lista' | 'detalle', t: string) => (
        <button
            type="button"
            className="cajon-btn"
            aria-pressed={panel === p}
            onClick={() => setPanel(panel === p ? '' : p)}
        >
            {t}
        </button>
    );
    const alElegir = (e: MouseEvent) => {
        const t = e.target as Element;
        if (matchMedia('(max-width:1199px)').matches && !t.closest('select,input')) setPanel('detalle');
    };
    return (
        <div className="a-mapa" data-panel={panel}>
            <div className="cajon-bar" role="toolbar" aria-label="Paneles">
                {cajon('lista', '☰ Lista y filtros')}
                {cajon('detalle', 'Detalle del inmueble')}
            </div>
            <aside className="col">
                <section className="kpis">
                    <Kpis />
                </section>
                <section className="card">
                    <h2 className="h">Filtros</h2>
                    <div className="filtros">
                        <Filtros />
                    </div>
                </section>
                <section className="card lista">
                    <h2 className="h">Priorización</h2>
                    <div id="lista" className="scroll" onClick={alElegir}>
                        <Lista />
                    </div>
                </section>
            </aside>
            <section className="card mapa">
                <MapaRiesgo />
            </section>
            <aside className="card scroll" id="detalle" aria-live="polite">
                <Detalle />
            </aside>
        </div>
    );
}

function Kpis() {
    const a = useEstado().d.meta.antes;
    return (
        <>
            <div className="kpi">
                <p className="et">Inmuebles críticos</p>
                <p className="g num">{a.crit}</p>
                <p className="et num">de 910 · {fmt(a.pcrit)} personas</p>
            </div>
            <div className="kpi">
                <p className="et">Inmuebles altos</p>
                <p className="g num">{a.alto}</p>
                <p className="et num">{fmt(a.palto)} personas</p>
            </div>
            <div className="kpi ancho">
                <p className="et">Población vulnerable en riesgo crítico</p>
                <p className="vuln num">
                    <b>{a.m5}</b> menores de 5 · <b>{a.ma}</b> adultos mayores · <b>{a.di}</b> con discapacidad
                </p>
                <p style={{ marginTop: 6 }}>
                    <Origen f="sample" extra="modelo de riesgo" />
                </p>
            </div>
        </>
    );
}

function Filtros() {
    const { d, f, setF } = useEstado();
    const act = f.t || f.l || f.b || f.z;
    const sel = (k: keyof F, etiqueta: string, todos: string, ops: [string, string][]) => (
        <label>
            {etiqueta}
            <select value={f[k]} onChange={(e) => setF({ ...f, [k]: e.target.value })}>
                <option value="">{todos}</option>
                {ops.map(([v, t]) => (
                    <option key={v} value={v}>
                        {t}
                    </option>
                ))}
            </select>
        </label>
    );
    return (
        <>
            {sel('t', 'Tipo de amenaza', 'Todas', Object.entries(TIPO))}
            {sel(
                'l',
                'Localidad',
                'Todas',
                d.fil.l.map((x) => [x, x.replace('Localidad ', '')]),
            )}
            {sel(
                'b',
                'Barrio',
                'Todos',
                d.fil.b.map((x) => [x, x]),
            )}
            {sel(
                'z',
                'Zona',
                'Todas',
                d.fil.z.map((x) => [x, x + ' · ' + d.zonas[x].nom]),
            )}
            {act ? <Limpiar /> : null}
        </>
    );
}

function Limpiar() {
    const { setF } = useEstado();
    return (
        <button className="limpiar" onClick={() => setF(SIN_FILTROS)}>
            Quitar filtros
        </button>
    );
}

function Lista() {
    const { d, f, sel, setSel } = useEstado();
    const xs = d.op.filter((k) => pasa(f, d.inm[k])),
        n = xs.length;
    if (!n)
        return (
            <p className="vacio">
                Ningún inmueble cumple los filtros. <Limpiar />
            </p>
        );
    return (
        <>
            <p className="cuenta et num">
                {fmt(n)} inmuebles{n > 100 ? ' · se muestran los 100 primeros' : ''}
            </p>
            <ol className="filas">
                {xs.slice(0, 100).map((k) => {
                    const i = d.inm[k];
                    return (
                        <li key={k}>
                            <button
                                className="fila"
                                aria-current={sel === k ? true : undefined}
                                onClick={() => setSel(k)}
                            >
                                <span className="num et">#{i.pr}</span>
                                <span>
                                    <b>{i.id}</b>
                                    <br />
                                    <span className="et nw">
                                        {i.b} · {i.z}
                                    </span>
                                </span>
                                <span className="num">
                                    <b>{i.p.toFixed(1)}</b>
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

function MapaRiesgo() {
    const { d, f, capa, setCapa, setSel, setZona, setF } = useEstado();
    const calor = capa === 'calor';
    const c = { critico: 0, alto: 0, medio: 0, bajo: 0 };
    for (const i of d.inm) if (pasa(f, i)) c[i.n]++;
    return (
        <>
            <MapaBase
                puntos={!calor}
                calor={calor}
                label={calor ? 'Mapa de calor del riesgo' : 'Zonas de amenaza, cauces e inmuebles por nivel de riesgo'}
                onPunto={setSel}
                onZona={(z) => {
                    setZona(z);
                    setF({ ...f, z });
                }}
            />
            {calor ? (
                <div className="leyenda">
                    <span>Concentración de riesgo</span>
                    <span className="et">menor</span>
                    <span className="grad-c"></span>
                    <span className="et">mayor</span>
                    <span className="et">· cada vivienda pesa según su puntaje</span>
                </div>
            ) : (
                <div className="leyenda">
                    {NIVELES.map((n) => (
                        <span key={n} className={`pastilla niv-${n}`}>
                            {NOM[n]} <span className="num">{c[n]}</span>
                        </span>
                    ))}
                    <span className="ley-z alta">Amenaza alta</span>
                    <span className="ley-z media">Amenaza media</span>
                    <span className="ley-c">Cauce</span>
                </div>
            )}
            <div className="capa-tog" role="group" aria-label="Forma del mapa">
                <button aria-pressed={!calor} onClick={() => setCapa('puntos')}>
                    Puntos
                </button>
                <button aria-pressed={calor} onClick={() => setCapa('calor')}>
                    Calor
                </button>
            </div>
            <ZoomCtl />
        </>
    );
}

function Detalle() {
    const { d, sel, abrirFicha } = useEstado();
    if (sel == null || !d.inm[sel])
        return <p className="vacio">Elige un inmueble en el mapa o en la lista para ver por qué tiene ese puntaje.</p>;
    const i = d.inm[sel],
        mx = Math.max(...i.ap.map((a) => a[1]), 1);
    return (
        <>
            <p className="et">
                {i.id} · {i.b} · {i.z}
            </p>
            <p className="punt num">
                {i.p.toFixed(1)} <PN n={i.n} />
            </p>
            <p className="et">
                Prioridad <b className="num">#{i.pr}</b> de 910 · {TIPO[i.t]}
            </p>
            <h3 className="sub">¿Qué subió su puntaje?</h3>
            <ul className="aportes">
                {i.ap.map((a) => (
                    <li key={a[0]}>
                        <span>{a[0]}</span>
                        <span className="num">+{a[1].toFixed(1)}</span>
                        <div className="barra">
                            <span
                                className={`c-${a[2]}`}
                                style={{ width: `${((a[1] / mx) * 100).toFixed(0)}%` }}
                            ></span>
                        </div>
                    </li>
                ))}
            </ul>
            <h3 className="sub">Con el plan</h3>
            <p className="conplan">
                <PM m={i.me} />
                {i.mo ? <span className="et">{i.mo}</span> : null}
            </p>
            <p className="num">
                {i.p.toFixed(1)} <PN n={i.n} /> <span className="flecha">→</span> <b>{i.pp.toFixed(1)}</b>{' '}
                <PN n={i.np} />
            </p>
            <h3 className="sub">Componentes del modelo</h3>
            <ul className="comps">
                {i.c.map((v, k) => (
                    <li key={COMP[k]}>
                        <span>{COMP[k]}</span>
                        <span className="num">{v.toFixed(2)}</span>
                    </li>
                ))}
            </ul>
            <h3 className="sub">Personas</h3>
            <p className="num">
                {i.pe} personas · {i.m5} menores de 5 · {i.ma} adultos mayores · {i.di} con discapacidad
            </p>
            {i.v || i.q.length ? (
                <>
                    <h3 className="sub">Calidad del dato</h3>
                    <p style={{ display: 'flex', flexWrap: 'wrap', gap: 4 }}>
                        {i.v ? <span className="pastilla nueva">Requiere visita técnica</span> : null}
                        {i.q.map((m) => (
                            <span key={m} className="pastilla marca-q">
                                {MARCA[m]}
                            </span>
                        ))}
                    </p>
                </>
            ) : null}
            <p style={{ marginTop: 16 }}>
                <button className="btn prim" onClick={() => abrirFicha(sel)}>
                    Ficha para la familia
                </button>
            </p>
        </>
    );
}
