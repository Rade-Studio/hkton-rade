import { Link } from '@inertiajs/react';
import { useState, type ComponentType } from 'react';

import { NIVC } from '../../lib/clima';
import { type Criterio, millonesAMiles } from '../../lib/decisiones';
import { MARCA, NIVELES, NOM, TIPO, fmt, pasa, SIN_FILTROS, type Filtros as F, type Rol } from '../../lib/panel';
import { CLIMA_PL, calorColor } from '../../lib/plancha/mapa';
import { metaPres } from '../../lib/presupuesto';
import type { Medida } from '../../types/panel';
import { EnviarAviso } from '../panel/avisos/EnviarAviso';
import { useClave, useEstado } from '../panel/estado';
import { CalidadHoja } from '../panel/secciones/Calidad';
import { CargarHoja } from '../panel/secciones/Cargar';
import { useZonas } from '../panel/secciones/Condicion';
import { FuentesHoja } from '../panel/secciones/Fuentes';
import { PlanExtras } from '../panel/secciones/Plan';
import Visitas, { ReportesLista, useHechas } from './VisitasHoja';
import { ClimaEsc, ClimaHoy, ClimaSep } from './Clima';
import DecisionesPlan from './DecisionesPlan';
import { BibliotecaExplicaciones } from './Explicaciones';
import SegundaOpinion from './SegundaOpinion';

export type Pest = 'resumen' | 'filtros' | 'prioridad' | 'plan' | 'clima' | 'datos' | 'visitas' | 'zona' | 'inmueble';
export type VistaClima = 'hoy' | 'sep' | 'esc';
export type VistaDatos = 'cal' | 'fue' | 'car' | 'rep' | 'exp';

/** Lo que Campo pide abrir en la hoja Visitas: el formulario de un inmueble (`k`) o la lista de una zona (`z`). */
export interface Pedida {
    k?: number;
    z?: string;
}

export interface PropsHoja {
    rol: Exclude<Rol, 'publico'>;
    elegirZona: (z: string) => void;
    elegirInm: (k: number) => void;
    /** encuadra la zona en el mapa sin cambiar de hoja */
    verZona: (z: string) => void;
    visitar: (p: Pedida) => void;
    pedida: Pedida | null;
    atender: () => void;
    vc: VistaClima;
    setVc: (v: VistaClima) => void;
    vd: VistaDatos;
    setVd: (v: VistaDatos) => void;
    /** hora de la lluvia de septiembre (índice en d.ll.H) */
    hora: number;
    setHora: (h: number) => void;
    /** hoja Plan desde 1280 px: si está ampliada, cómo alternar y en cuántas columnas va «Planear»;
     *  `null` cuando no puede ampliarse */
    plan: { amplio: boolean; alternar: () => void; columnas: 1 | 2 } | null;
}

const NIV: Record<string, string> = { critico: '#a61b1b', alto: '#dd5a12', medio: '#e3a008', bajo: '#2a8c80' };
const TINTA: Record<string, string> = { critico: '#fff', alto: '#fff', medio: '#2b1d00', bajo: '#fff' };
const MEDC: Record<Medida, string> = {
    reubicar: '#6b3fa0',
    obra: '#1f5fbf',
    mejoramiento: '#1f5fbf',
    vigilar: '#59616c',
    comunicar: '#2f7d4a',
};
/** Nombres cortos de las medidas, como la maqueta (MED de Main.dc.html). */
const MED: Record<Medida, string> = {
    reubicar: 'Reubicar',
    obra: 'Mitigar con obra',
    mejoramiento: 'Mejoramiento',
    vigilar: 'Vigilar ocupación',
    comunicar: 'Comunicar',
};
const ORDEN_MED: Medida[] = ['reubicar', 'obra', 'mejoramiento', 'comunicar', 'vigilar'];
const COMP = ['Amenaza', 'V. física', 'V. social', 'Exposición'];
const dec = (n: number, k: number) => n.toLocaleString('es-CO', { minimumFractionDigits: k, maximumFractionDigits: k });

function useFiltrados() {
    const { d, f } = useEstado();
    return d.inm.filter((i) => pasa(f, i));
}

function Segs<T extends string>({ ops, v, set }: { ops: [T, string][]; v: T; set: (v: T) => void }) {
    return (
        <div className="segs" style={{ marginBottom: 12 }}>
            {ops.map(([k, t]) => (
                <button
                    key={k}
                    type="button"
                    className={'seg' + (v === k ? ' on' : '')}
                    aria-pressed={v === k}
                    onClick={() => set(k)}
                >
                    {t}
                </button>
            ))}
        </div>
    );
}

function Resumen({ rol }: PropsHoja) {
    const xs = useFiltrados();
    const crit = xs.filter((i) => i.n === 'critico');
    const suma = (k: 'pe' | 'm5' | 'ma' | 'di') => fmt(crit.reduce((a, i) => a + i[k], 0));
    return (
        <>
            <p className="et">Inmuebles en riesgo crítico</p>
            <div className="pl-cifra-fila">
                <p className="cifra" style={{ color: '#a61b1b' }}>
                    {fmt(crit.length)}
                </p>
                <p>{suma('pe')} personas</p>
            </div>
            <div className="pl-tres">
                <div>
                    <p>{suma('m5')}</p>menores de 5
                </div>
                <div>
                    <p>{suma('ma')}</p>adultos mayores
                </div>
                <div>
                    <p>{suma('di')}</p>discapacidad
                </div>
            </div>
            <p className="et" style={{ marginTop: 18 }}>
                Inmuebles por nivel
            </p>
            <div className="pl-barras">
                {NIVELES.map((n) => {
                    const c = xs.filter((i) => i.n === n).length;
                    return (
                        <div key={n}>
                            <span>{NOM[n]}</span>
                            <span className="pl-pista">
                                <span
                                    style={{ width: `${xs.length ? (c / xs.length) * 100 : 0}%`, background: NIV[n] }}
                                />
                            </span>
                            <b>{fmt(c)}</b>
                        </div>
                    );
                })}
            </div>
            <p className="pl-nota">{fmt(xs.length)} inmuebles en el filtro</p>
            {rol === 'planeacion' && (
                <p className="pl-nota">
                    <Link href="/publico">Ver la consulta pública →</Link>
                </p>
            )}
        </>
    );
}

function Filtros() {
    const { d, f, setF } = useEstado();
    const n = useFiltrados().length;
    const sel = (k: keyof F, id: string, etq: string, todos: string, ops: [string, string][]) => (
        <>
            <label className="et" htmlFor={id}>
                {etq}
            </label>
            <select id={id} className="sel-in" value={f[k]} onChange={(e) => setF({ ...f, [k]: e.target.value })}>
                <option value="">{todos}</option>
                {ops.map(([v, t]) => (
                    <option key={v} value={v}>
                        {t}
                    </option>
                ))}
            </select>
        </>
    );
    return (
        <>
            {sel(
                'l',
                'f-loc',
                'Localidad',
                'Todas',
                d.fil.l.map((x) => [x, x]),
            )}
            {sel(
                'b',
                'f-bar',
                'Barrio',
                'Todos',
                d.fil.b.map((x) => [x, x]),
            )}
            {sel(
                'z',
                'f-zona',
                'Zona',
                'Todas',
                d.fil.z.map((x) => [x, x]),
            )}
            {sel('t', 'f-tipo', 'Tipo de amenaza', 'Todas', Object.entries(TIPO))}
            <div className="regla pl-filtros-pie">
                <span>
                    <b>{fmt(n)}</b> de {fmt(d.inm.length)} inmuebles
                </span>
                <button type="button" className="item pl-limpiar" onClick={() => setF(SIN_FILTROS)}>
                    Limpiar
                </button>
            </div>
        </>
    );
}

function Prioridad({ elegirInm }: PropsHoja) {
    const { d, f, sel } = useEstado();
    const xs = d.op.filter((k) => pasa(f, d.inm[k]));
    return (
        <div className="pl-prio">
            <div className="pl-prio-cab">
                <span>#</span>
                <span />
                <span>Inmueble</span>
                <span>Puntaje</span>
            </div>
            {xs.length ? (
                xs.slice(0, 100).map((k) => {
                    const i = d.inm[k];
                    return (
                        <button
                            key={k}
                            type="button"
                            className={'item' + (sel === k ? ' sel' : '')}
                            onClick={() => elegirInm(k)}
                        >
                            <span className="pl-pr">{i.pr}</span>
                            <span className="punto" style={{ background: NIV[i.n] }} title={NOM[i.n]} />
                            <span className="pl-prio-nom">
                                <b>{i.id}</b>
                                <span>{i.b}</span>
                            </span>
                            <b>{dec(i.p, 1)}</b>
                        </button>
                    );
                })
            ) : (
                <p className="pl-nota">Ningún inmueble cumple los filtros.</p>
            )}
            {xs.length > 100 && <p className="pl-nota">Se muestran los 100 primeros de {fmt(xs.length)}.</p>}
        </div>
    );
}

/** La estrategia elegida se recuerda al salir de la hoja Plan y volver, como la consulta a la IA (planes S5). */
const recordada: { elegida: Criterio } = { elegida: 'criticos' };

function Plan({ elegirZona, plan }: PropsHoja) {
    const { d, pres, setPres, setCort, financ } = useEstado();
    const [elegida, setElegidaEstado] = useState<Criterio>(recordada.elegida);
    const setElegida = (c: Criterio) => {
        recordada.elegida = c;
        setElegidaEstado(c);
    };
    const m = d.meta;
    const fin = financ.fin;
    const paso = 500;
    const presupuesto = (
        <div className="pl-plan-pres">
            <label className="et" htmlFor="pres">
                Presupuesto disponible · {fmt(pres)} M
            </label>
            <input
                id="pres"
                type="range"
                className="pl-rango"
                min={0}
                max={Math.ceil(m.costo / paso) * paso}
                step={paso}
                value={pres}
                onChange={(e) => {
                    setPres(Number(e.target.value));
                    setCort(0);
                }}
                style={{ margin: '8px 0 4px' }}
            />
        </div>
    );
    // «Plan completo» (S3): la lista de referencia de todas las zonas con su medida y su costo.
    const completo = (
        <>
            <div className="pl-cols">
                <div>
                    <p className="et">Críticos con el plan completo</p>
                    <p className="pl-plan-cifra">
                        {m.antes.crit} <span className="flecha">→</span>{' '}
                        <span style={{ color: '#2f7d4a' }}>{m.despues.crit}</span>
                    </p>
                    <p className="pl-sub" style={{ marginTop: 4 }}>
                        {fmt(m.costo)} M en total
                    </p>
                    <div className="pl-medidas">
                        {ORDEN_MED.filter((k) => m.medidas[k]).map((k) => (
                            <span key={k} style={{ borderColor: MEDC[k], color: MEDC[k] }}>
                                {MED[k]} <b>{fmt(m.medidas[k])}</b>
                            </span>
                        ))}
                    </div>
                </div>
                <p className="regla" style={{ paddingTop: 12, fontSize: 13 }}>
                    Con {fmt(pres)} M quedan <b style={{ color: '#a61b1b' }}>{fmt(metaPres(d.inm, fin).crit)}</b>{' '}
                    críticos · alcanza para {fin.size} zonas en el orden de esta lista
                </p>
            </div>
            <div className="pl-plan-cab">
                <span>#</span>
                <span>Zona</span>
                <span>Medida</span>
                <span>Críticos</span>
                <span style={{ textAlign: 'right' }}>M</span>
            </div>
            {d.plan.map((r) => (
                <button
                    key={r.z}
                    type="button"
                    className={'item pl-plan-fila' + (fin.has(r.z) ? ' dentro' : '')}
                    onClick={() => elegirZona(r.z)}
                >
                    <span className="pl-suave">{r.orden}</span>
                    <b>{r.z}</b>
                    <span>{MED[r.med]}</span>
                    <span>
                        {r.ca} → {r.cd}
                    </span>
                    <span style={{ textAlign: 'right' }}>{fmt(r.costo)}</span>
                </button>
            ))}
            <PlanExtras />
        </>
    );
    return (
        <>
            {plan && (
                <div className="pl-ampliar">
                    <p className="et">Plan por zonas</p>
                    <button
                        type="button"
                        className="seg"
                        aria-label={
                            plan.amplio
                                ? 'Reducir la hoja Plan al ancho de siempre'
                                : 'Ampliar la hoja Plan a todo el ancho de la pantalla'
                        }
                        onClick={plan.alternar}
                    >
                        {plan.amplio ? 'Reducir hoja' : 'Ampliar hoja'}
                    </button>
                </div>
            )}
            {/* Un solo árbol en los dos anchos y en las tres partes: cambiar de ancho o de parte no desmonta nada
                (pedido en curso, confirmación, aviso). */}
            <DecisionesPlan
                elegida={elegida}
                elegir={setElegida}
                presupuesto={presupuesto}
                columnas={plan?.columnas ?? 1}
                opinion={
                    <aside className="pl-plan-ia" aria-label="Segunda opinión de la IA">
                        <SegundaOpinion criterio={elegida} monto={millonesAMiles(pres)} />
                    </aside>
                }
                completo={completo}
            />
        </>
    );
}

function Clima({ vc, setVc, hora, setHora, elegirZona }: PropsHoja) {
    return (
        <>
            <Segs
                ops={[
                    ['hoy', 'Hoy'],
                    ['sep', 'Septiembre 2026'],
                    ['esc', 'Escenarios'],
                ]}
                v={vc}
                set={setVc}
            />
            {vc === 'hoy' ? (
                <ClimaHoy elegirZona={elegirZona} />
            ) : vc === 'sep' ? (
                <ClimaSep hora={hora} setHora={setHora} elegirZona={elegirZona} />
            ) : (
                <ClimaEsc elegirZona={elegirZona} />
            )}
        </>
    );
}

function Datos({ vd, setVd, elegirInm }: PropsHoja) {
    return (
        <>
            <Segs
                ops={[
                    ['cal', 'Calidad'],
                    ['fue', 'Fuentes'],
                    ['car', 'Cargar'],
                    ['rep', 'Reportes'],
                    ['exp', 'Biblioteca de explicaciones'],
                ]}
                v={vd}
                set={setVd}
            />
            {vd === 'exp' ? (
                <BibliotecaExplicaciones />
            ) : vd === 'rep' ? (
                <ReportesLista zona={null} />
            ) : vd === 'cal' ? (
                <div className="pl-rejilla">
                    <CalidadHoja elegirInm={elegirInm} />
                </div>
            ) : vd === 'fue' ? (
                <div className="pl-rejilla">
                    <FuentesHoja />
                </div>
            ) : (
                <CargarHoja />
            )}
        </>
    );
}

function Zona({ rol, visitar }: PropsHoja) {
    const clave = useClave();
    const { d, zona } = useEstado();
    const hoy = useZonas().find((x) => x.id_zona === zona);
    const z = d.zonas[zona];
    if (!z) return <p className="pl-nota">Elige una zona en el mapa.</p>;
    const p = d.plan?.find((x) => x.z === zona);
    const mp = z.mp ?? 0;
    const mps = Object.values(d.zonas)
        .map((x) => x.mp)
        .filter((x): x is number => typeof x === 'number');
    const nc = hoy?.nivel ?? 'sin_datos';
    return (
        <>
            <div className="pl-zona-cab">
                <span
                    className="pl-cuadro"
                    style={{ background: calorColor(mp, Math.min(...mps), Math.max(...mps)) }}
                />
                <p className="pl-tit">{zona}</p>
                {p && (
                    <span className="pl-sub pl-suave">
                        orden {p.orden} de {d.plan.length}
                    </span>
                )}
                <span
                    className="pastilla"
                    style={{ marginLeft: 'auto', border: `1px solid ${CLIMA_PL[nc]}`, color: CLIMA_PL[nc] }}
                >
                    {NIVC[nc]}
                </span>
            </div>
            <p className="pl-zona-nom">{z.nom}</p>
            <p className="pl-zona-loc">
                {z.loc} · {z.bar}
            </p>
            <div className="pl-cuatro">
                <div>
                    <p style={{ color: '#a61b1b' }}>{z.crit}</p>críticos
                </div>
                <div>
                    <p>{z.inm}</p>inmuebles
                </div>
                <div>
                    <p>{fmt(z.per)}</p>personas
                </div>
                <div>
                    <p>{dec(mp, 1)}</p>puntaje
                </div>
            </div>
            <div className="pl-cols">
                <div>
                    {p && (
                        <>
                            <p className="et" style={{ marginTop: 16 }}>
                                Medida del plan
                            </p>
                            <p style={{ margin: '2px 0 0', fontWeight: 600 }}>{MED[p.med]}</p>
                            {p.obra && (
                                <p className="pl-sub">
                                    {p.obra.nombre} · {fmt(p.obra.cant)} {p.obra.unidad}
                                </p>
                            )}
                            {rol === 'planeacion' && (
                                <div className="pl-dos">
                                    <div>
                                        <p>{fmt(p.costo)} M</p>con el plan
                                    </div>
                                    <div>
                                        <p>{fmt(p.creub)} M</p>si se reubica a todos
                                    </div>
                                </div>
                            )}
                        </>
                    )}
                </div>
                <div>
                    <p className="pl-zona-avisos" style={{ margin: '12px 0 0', fontSize: 13 }}>
                        <b>{z.acep}</b> de {z.hog} hogares aceptan avisos
                    </p>
                    {rol === 'planeacion' && hoy && (hoy.nivel === 'alerta' || hoy.nivel === 'atencion') && (
                        <EnviarAviso zona={zona} nivel={hoy.nivel} motivo={hoy.resumen} condicion={clave} />
                    )}
                </div>
            </div>
            {rol === 'campo' && <PendientesZona zona={zona} visitar={visitar} />}
        </>
    );
}

/** Campo: las primeras pendientes de la zona por prioridad, cada una con «Realizar visita». */
function PendientesZona({ zona, visitar }: { zona: string; visitar: PropsHoja['visitar'] }) {
    const { d } = useEstado();
    const { hechas, sinCargar, cargar } = useHechas();
    const pend = d.op.filter((k) => d.inm[k].v && d.inm[k].z === zona && !hechas.has(d.inm[k].id));
    return (
        <section className="plv-zona" aria-labelledby="plv-zona-t">
            <button type="button" className="prim plv-ancho" onClick={() => visitar({ z: zona })}>
                Ver visitas de esta zona
            </button>
            <p className="et" id="plv-zona-t">
                Pendientes de visita{sinCargar ? '' : ` · ${fmt(pend.length)}`}
            </p>
            {sinCargar && (
                <p className="plv-aviso" role="alert">
                    No se pudieron cargar las visitas guardadas.{' '}
                    <button type="button" className="seg" onClick={cargar}>
                        Reintentar
                    </button>
                </p>
            )}
            {pend.length ? (
                pend.slice(0, 8).map((k) => {
                    const i = d.inm[k];
                    return (
                        <div key={k} className="plv-fila">
                            <span className="punto" style={{ background: NIV[i.n] }} title={NOM[i.n]} />
                            <span className="plv-nom">
                                <span>
                                    <b>{i.id}</b>
                                    <span className="plv-sub">
                                        <span>{i.dir}</span>
                                        <span> · prioridad {i.pr}</span>
                                    </span>
                                </span>
                            </span>
                            <button
                                type="button"
                                className="plv-acc-fila prim"
                                aria-label={'Realizar visita ' + i.id}
                                onClick={() => visitar({ k })}
                            >
                                Realizar visita
                            </button>
                        </div>
                    );
                })
            ) : (
                <p className="pl-nota">No hay visitas pendientes en esta zona.</p>
            )}
        </section>
    );
}

function Inmueble({ rol, visitar }: PropsHoja) {
    const { d, sel, abrirFicha } = useEstado();
    const i = sel != null ? d.inm[sel] : undefined;
    if (!i || sel == null) return <p className="pl-nota">Elige un inmueble en el mapa o en la lista.</p>;
    const mx = Math.max(...i.ap.map((a) => a[1]), 1);
    return (
        <div className="pl-cols pl-inm">
            <div className="pl-inm-cab">
                <div className="pl-zona-cab">
                    <p className="pl-tit">{i.id}</p>
                    <span className="pastilla" style={{ background: NIV[i.n], color: TINTA[i.n] }}>
                        {NOM[i.n]}
                    </span>
                    <span className="pl-sub" style={{ marginLeft: 'auto' }}>
                        prioridad {i.pr}
                    </span>
                </div>
                <p className="pl-sub">
                    {i.dir} · {i.b} · {i.z}
                </p>
                <div className="pl-cifra-fila" style={{ marginTop: 10 }}>
                    <p className="cifra">{dec(i.p, 2)}</p>
                    <span className="pl-sub">de 100</span>
                </div>
                <p className="pl-sub">
                    {i.pe} personas · {i.m5} menores de 5 · {i.ma} mayores · {i.di} con discapacidad
                </p>
                {rol === 'campo' && <BotonVisita k={sel} id={i.id} visitar={visitar} />}
            </div>
            <div className="pl-inm-aportes">
                <p className="et" style={{ marginTop: 16 }}>
                    Qué subió su puntaje
                </p>
                {i.ap.map(([t, pts]) => (
                    <div key={t} className="pl-aporte">
                        <div>
                            <span>{t}</span>
                            <b>+{dec(pts, 1)}</b>
                        </div>
                        <div className="pl-pista">
                            <span style={{ width: `${(pts / mx) * 100}%`, background: '#15191e' }} />
                        </div>
                    </div>
                ))}
            </div>
            <div className="pl-inm-resto">
                <div className="pl-cuatro" style={{ marginTop: 16 }}>
                    {i.c.map((v, k) => (
                        <div key={COMP[k]}>
                            <p style={{ fontSize: 16 }}>{dec(v, 2)}</p>
                            {COMP[k]}
                        </div>
                    ))}
                </div>
                <p className="et" style={{ marginTop: 16 }}>
                    Medida
                </p>
                <p style={{ margin: '2px 0 0' }}>
                    <b>{MED[i.me]}</b> → queda en {NOM[i.np].toLowerCase()} ({dec(i.pp, 2)})
                </p>
                {i.q.length > 0 && (
                    <div className="pl-marcas">
                        {i.q.map((q) => (
                            <span key={q} className="marca">
                                {MARCA[q] ?? q}
                            </span>
                        ))}
                    </div>
                )}
                {rol === 'campo' && i.cl && (
                    <p className="regla pl-clave">
                        Clave de la visita <b>{i.cl}</b>
                    </p>
                )}
                {rol === 'planeacion' && (
                    <button
                        type="button"
                        className="prim"
                        style={{ width: '100%', marginTop: 16 }}
                        onClick={() => abrirFicha(sel)}
                    >
                        Ficha para la familia
                    </button>
                )}
            </div>
        </div>
    );
}

/** Campo: «Realizar visita» (u «Otra visita» si ya tiene una guardada) abre el formulario en la hoja Visitas. */
function BotonVisita({ k, id, visitar }: { k: number; id: string; visitar: PropsHoja['visitar'] }) {
    const { hechas } = useHechas();
    return (
        <button type="button" className="prim plv-ancho" onClick={() => visitar({ k })}>
            {hechas.has(id) ? 'Otra visita' : 'Realizar visita'}
        </button>
    );
}

function VisitasHoja({ elegirInm, verZona, pedida, atender }: PropsHoja) {
    return <Visitas elegirInm={elegirInm} verZona={verZona} pedida={pedida} atender={atender} />;
}

export const HOJAS: Record<Pest, ComponentType<PropsHoja>> = {
    resumen: Resumen,
    filtros: Filtros,
    prioridad: Prioridad,
    plan: Plan,
    clima: Clima,
    datos: Datos,
    visitas: VisitasHoja,
    zona: Zona,
    inmueble: Inmueble,
};
