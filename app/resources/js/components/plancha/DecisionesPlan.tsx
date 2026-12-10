import { consultasIa } from '../../lib/ia';
import '../../../css/decisiones.css';
import '../../../css/planes.css';

import { useCallback, useEffect, useRef, useState, type KeyboardEvent, type ReactNode } from 'react';
import { createPortal } from 'react-dom';

import { fecha } from '../../lib/clima';
import {
    aprobarEstrategia,
    avanzarIntervencion,
    COLOR_ESTADO,
    CRITERIOS,
    type Criterio,
    dinero,
    type EstadoIntervencion,
    ESTADOS,
    esPlaneacion,
    type Estrategia,
    type Estrategias,
    type IntervencionesPlaneacion,
    leerEstrategias,
    leerIntervenciones,
    millonesAMiles,
    resumenConfirmacion,
    siguientesPasos,
    vulnerables,
} from '../../lib/decisiones';
import { fmt, MED } from '../../lib/panel';
import {
    contarPlanes,
    nombreParte,
    parteConTecla,
    type Parte,
    PARTES,
    abiertosAlAprobar,
    abiertosIniciales,
    alternarPlan,
    recientes,
    todosLosPlanes,
    textoEnPlan,
} from '../../lib/plancha/planes';

/** Intervenciones con boletín posible (S9). */
const ACTIVAS: EstadoIntervencion[] = ['aprobada', 'en_ejecucion', 'verificada'];

/** Una cifra, o una raya cuando el servidor no pudo calcularla. */
const cifra = (n: number | null) => (n == null ? '—' : fmt(n));
import { EnviarAviso } from '../panel/avisos/EnviarAviso';
import { ActaDecision } from './Acta';
import { BoletinesDecision } from './Boletines';
import { useEstado } from '../panel/estado';

export function PastillaEstado({ estado }: { estado: EstadoIntervencion }) {
    const c = COLOR_ESTADO[estado];
    return (
        <span className="pastilla dec-pastilla" style={{ border: `1px solid ${c}`, color: c }}>
            {ESTADOS[estado]}
        </span>
    );
}

/** Lectura con su carga y su error: `undefined` cargando, `null` falló. */
function useIntervenciones() {
    const [datos, setDatos] = useState<IntervencionesPlaneacion | null | undefined>(undefined);
    const vigente = useRef(true);
    const recargar = useCallback(() => {
        setDatos((x) => (x === null ? undefined : x));
        void leerIntervenciones().then((r) => {
            if (vigente.current) setDatos(r && esPlaneacion(r) ? r : null);
        });
    }, []);
    useEffect(() => {
        vigente.current = true;
        recargar();
        return () => {
            vigente.current = false;
        };
    }, [recargar]);
    return { datos, recargar };
}

/**
 * Hoja Plan en tres partes (S3 de odd/tasks/planes.md): «Planear», «Planes aprobados» y «Plan completo», con un
 * selector arriba. Las tres quedan montadas y solo se ocultan: la segunda opinión, el diálogo de aprobar, un pedido
 * en curso y los avisos siguen vivos al cambiar de parte. Cambiar de ancho solo cambia clases (no desmonta nada).
 */
/** La parte abierta se recuerda al salir de la hoja Plan y volver. */
const abierta: { parte: Parte } = { parte: 'planear' };

export default function DecisionesPlan({
    elegida,
    elegir: setElegida,
    presupuesto,
    opinion,
    completo,
    columnas,
}: {
    elegida: Criterio;
    elegir: (c: Criterio) => void;
    /** lo que va arriba de las estrategias en «Planear» (el presupuesto) */
    presupuesto: ReactNode;
    /** la segunda opinión, al lado o debajo de la decisión */
    opinion: ReactNode;
    /** la lista de referencia de todas las zonas */
    completo: ReactNode;
    /** «Planear» en una o dos columnas (columnasPlan) */
    columnas: 1 | 2;
}) {
    const { pres } = useEstado();
    const monto = millonesAMiles(pres);
    const inter = useIntervenciones();
    const [rev, setRev] = useState(0);
    const [est, setEst] = useState<Estrategias | null | undefined>(undefined);
    const [confirmar, setConfirmar] = useState(false);
    const [hecho, setHecho] = useState<string | null>(null);
    const [parte, setParteEstado] = useState<Parte>(abierta.parte);
    const setParte = (p: Parte) => {
        abierta.parte = p;
        setParteEstado(p);
    };
    const [nuevo, setNuevo] = useState<number | null>(null);
    const pestanas = useRef(new Map<Parte, HTMLButtonElement>());

    useEffect(() => {
        if (monto <= 0) {
            setEst(undefined);
            return;
        }
        const ctl = new AbortController();
        setEst(undefined);
        const t = setTimeout(() => {
            void leerEstrategias(monto, ctl.signal).then((r) => {
                if (!ctl.signal.aborted) setEst(r);
            });
        }, 400);
        return () => {
            clearTimeout(t);
            ctl.abort();
        };
    }, [monto, rev]);

    // El plan recién aprobado a la vista en cuanto llega en la lista.
    const hayNuevo = nuevo !== null && !!inter.datos?.decisiones.some((d) => d.id === nuevo);
    useEffect(() => {
        if (!hayNuevo) return;
        const el = document.getElementById(`plan-${nuevo}`);
        el?.scrollIntoView({ block: 'start' });
        el?.focus({ preventScroll: true });
        setNuevo(null);
    }, [hayNuevo, nuevo]);

    const e = est?.estrategias.find((x) => x.criterio === elegida);
    const aprobada = (m: string, id: number) => {
        setConfirmar(false);
        setHecho(m);
        setNuevo(id);
        setParte('aprobados');
        // Las zonas de cada estrategia cambian con el plan nuevo: la opinión pedida antes ya no aplica.
        consultasIa.vaciar();
        inter.recargar();
        setRev((r) => r + 1);
    };
    const planes = contarPlanes(inter.datos);
    const enPlan = est ? textoEnPlan(est) : null;
    const tecla = (ev: KeyboardEvent) => {
        const p = parteConTecla(parte, ev.key);
        if (!p) return;
        ev.preventDefault();
        setParte(p);
        pestanas.current.get(p)?.focus();
    };
    const panel = (p: Parte) => ({
        role: 'tabpanel' as const,
        id: `plan-parte-${p}`,
        'aria-labelledby': `plan-tab-${p}`,
        hidden: parte !== p,
        className: `pl-parte pl-parte-${p}`,
    });

    return (
        <>
            <div className="pl-partes" role="tablist" aria-label="Partes de la hoja Plan" onKeyDown={tecla}>
                {PARTES.map((p) => (
                    <button
                        key={p}
                        ref={(b) => {
                            if (b) pestanas.current.set(p, b);
                        }}
                        type="button"
                        role="tab"
                        id={`plan-tab-${p}`}
                        className="pl-parte-tab"
                        aria-selected={parte === p}
                        aria-controls={`plan-parte-${p}`}
                        tabIndex={parte === p ? 0 : -1}
                        onClick={() => setParte(p)}
                    >
                        {nombreParte(p, planes)}
                    </button>
                ))}
            </div>
            <div {...panel('planear')}>
                <div className={'pl-plan-dos' + (columnas === 2 ? ' dos' : '')}>
                    <div className="pl-plan-dec">
                        {presupuesto}
                        <section className="dec" aria-labelledby="dec-estr">
                            <p className="et" id="dec-estr">
                                Estrategias con {dinero(monto)}
                            </p>
                            {enPlan && <p className="pl-sub dec-en-plan">{enPlan}</p>}
                            {monto <= 0 ? (
                                <p className="pl-nota">Fija un presupuesto mayor que cero para comparar estrategias.</p>
                            ) : est === undefined ? (
                                <p className="pl-nota">Calculando estrategias…</p>
                            ) : est === null ? (
                                <p className="dec-error" role="alert">
                                    No se pudieron calcular las estrategias.{' '}
                                    <button type="button" className="seg" onClick={() => setRev((r) => r + 1)}>
                                        Reintentar
                                    </button>
                                </p>
                            ) : (
                                <>
                                    <div className="dec-tarjetas" role="radiogroup" aria-label="Estrategia">
                                        {est.estrategias.map((x) => (
                                            <Tarjeta
                                                key={x.criterio}
                                                e={x}
                                                antes={x.criticos_antes}
                                                on={x.criterio === elegida}
                                                elegir={() => setElegida(x.criterio)}
                                            />
                                        ))}
                                    </div>
                                    {e && <Financia e={e} />}
                                    {e && !e.aprobable && e.motivo && (
                                        <p className="dec-motivo" role="status">
                                            {e.motivo}
                                        </p>
                                    )}
                                    <button
                                        type="button"
                                        className="prim dec-aprobar"
                                        disabled={!e?.aprobable}
                                        onClick={() => {
                                            setHecho(null);
                                            setConfirmar(true);
                                        }}
                                    >
                                        Aprobar este plan
                                    </button>
                                    {confirmar && e && (
                                        <Confirmacion
                                            monto={monto}
                                            antes={e.criticos_antes}
                                            e={e}
                                            cerrar={() => setConfirmar(false)}
                                            listo={aprobada}
                                        />
                                    )}
                                </>
                            )}
                        </section>
                    </div>
                    {opinion}
                </div>
            </div>
            <div {...panel('aprobados')}>
                <div className="pl-plan-extras">
                    {hecho && (
                        <p className="pl-nota dec-hecho" role="status">
                            {hecho}
                        </p>
                    )}
                    <Seguimiento
                        datos={inter.datos}
                        nuevo={nuevo}
                        recargar={inter.recargar}
                        planear={() => setParte('planear')}
                    />
                </div>
            </div>
            <div {...panel('completo')}>{completo}</div>
        </>
    );
}

/** Zonas que financia la estrategia elegida, en su orden. */
function Financia({ e }: { e: Estrategia }) {
    return (
        <div className="dec-financia">
            <p className="et">Zonas que financia · {e.nombre}</p>
            {e.zonas.length === 0 ? (
                <p className="pl-nota">Con este monto no alcanza para ninguna zona.</p>
            ) : (
                <ol>
                    {e.zonas.map((z) => (
                        <li key={z.zona}>
                            <b>{z.zona}</b>
                            <span>{MED[z.medida]}</span>
                            <span>{dinero(z.costo)}</span>
                            <span>bajan {fmt(z.bajan)}</span>
                        </li>
                    ))}
                </ol>
            )}
        </div>
    );
}

function Tarjeta({ e, antes, on, elegir }: { e: Estrategia; antes: number; on: boolean; elegir: () => void }) {
    return (
        <button
            type="button"
            role="radio"
            aria-checked={on}
            className={'dec-tarjeta' + (on ? ' on' : '')}
            onClick={elegir}
        >
            <b className="dec-nom">{e.nombre}</b>
            <span className="dec-dato">
                <span>Gasto</span>
                <b>{dinero(e.gasto)}</b>
            </span>
            <span className="dec-dato">
                <span>Zonas</span>
                <b>{e.zonas.length ? e.zonas.map((z) => z.zona).join(', ') : 'ninguna'}</b>
            </span>
            <span className="dec-dato">
                <span>Críticos</span>
                <b>
                    {fmt(antes)} → {fmt(e.criticos_despues)}
                </b>
            </span>
            <span className="dec-dato">
                <span>Personas</span>
                <b>{fmt(e.personas)}</b>
            </span>
            <span className="dec-dato">
                <span>Vulnerables</span>
                <b>{fmt(vulnerables(e))}</b>
            </span>
            {!e.aprobable && <span className="dec-no">No aprobable</span>}
        </button>
    );
}

/** Ventana modal: atrapa el foco y se cierra con Escape salvo con una solicitud en curso. */
export function Modal({
    titulo,
    ocupado,
    cerrar,
    children,
}: {
    titulo: string;
    ocupado: boolean;
    cerrar: () => void;
    children: ReactNode;
}) {
    const caja = useRef<HTMLDivElement>(null);
    const ocupadoRef = useRef(ocupado);
    ocupadoRef.current = ocupado;
    useEffect(() => {
        const antes = document.activeElement as HTMLElement | null;
        caja.current?.querySelector<HTMLElement>('textarea, button')?.focus();
        return () => antes?.focus();
    }, []);
    const tecla = (ev: KeyboardEvent) => {
        if (ev.key === 'Escape') {
            ev.stopPropagation();
            if (!ocupadoRef.current) cerrar();
            return;
        }
        if (ev.key !== 'Tab' || !caja.current) return;
        const fs = [...caja.current.querySelectorAll<HTMLElement>('button:not(:disabled), textarea:not(:disabled)')];
        if (!fs.length) return ev.preventDefault();
        const [a, z] = [fs[0], fs[fs.length - 1]];
        if (ev.shiftKey && document.activeElement === a) {
            ev.preventDefault();
            z.focus();
        } else if (!ev.shiftKey && document.activeElement === z) {
            ev.preventDefault();
            a.focus();
        }
    };
    const raiz = document.querySelector('.plancha') ?? document.body;
    return createPortal(
        <div className="dec-fondo">
            <div
                ref={caja}
                className="dec-modal"
                role="dialog"
                aria-modal="true"
                aria-labelledby="dec-modal-t"
                onKeyDown={tecla}
            >
                <p className="pl-tit" id="dec-modal-t">
                    {titulo}
                </p>
                {children}
            </div>
        </div>,
        raiz,
    );
}

function Confirmacion({
    monto,
    antes,
    e,
    cerrar,
    listo,
}: {
    monto: number;
    antes: number;
    e: Estrategia;
    cerrar: () => void;
    listo: (m: string, id: number) => void;
}) {
    const [nota, setNota] = useState('');
    const [enviando, setEnviando] = useState(false);
    const [error, setError] = useState<string | null>(null);
    const enviar = async () => {
        setEnviando(true);
        setError(null);
        const r = await aprobarEstrategia(monto, e.criterio, nota.trim() || null);
        setEnviando(false);
        if (typeof r === 'string') setError(r);
        else
            listo(
                `Plan ${r.decision.id} aprobado: ${r.intervenciones.length} zonas en estado Aprobada.`,
                r.decision.id,
            );
    };
    return (
        <Modal titulo="Aprobar este plan" ocupado={enviando} cerrar={cerrar}>
            <p className="marca dec-simulado">Presupuesto simulado, no compromete recursos</p>
            <ul className="dec-resumen">
                {resumenConfirmacion(monto, antes, e).map((l) => (
                    <li key={l}>{l}</li>
                ))}
            </ul>
            <label className="et" htmlFor="dec-nota">
                Nota (opcional)
            </label>
            <textarea
                id="dec-nota"
                className="sel-in"
                rows={3}
                maxLength={500}
                value={nota}
                disabled={enviando}
                onChange={(x) => setNota(x.target.value)}
            />
            {error && (
                <p className="dec-error" role="alert">
                    {error}
                </p>
            )}
            <div className="pl-botones">
                <button type="button" className="sec" disabled={enviando} onClick={cerrar}>
                    Cancelar
                </button>
                <button type="button" className="prim" disabled={enviando} onClick={enviar}>
                    {enviando ? 'Aprobando…' : 'Aprobar'}
                </button>
            </div>
        </Modal>
    );
}

/** «3 zonas: 2 aprobadas, 1 en ejecución» para la cabecera cerrada de un plan. */
function resumenZonas(xs: { estado: EstadoIntervencion }[]): string {
    const cuenta = new Map<EstadoIntervencion, number>();
    for (const x of xs) cuenta.set(x.estado, (cuenta.get(x.estado) ?? 0) + 1);
    const partes = [...cuenta].map(([e, n]) => `${n} ${ESTADOS[e].toLowerCase()}`);
    return `${xs.length} ${xs.length === 1 ? 'zona' : 'zonas'}: ${partes.join(', ')}`;
}

/** «Planes aprobados» (S3): cifras y una tarjeta por plan, del más nuevo al más viejo (GET /api/intervenciones). */
function Seguimiento({
    datos,
    nuevo,
    recargar,
    planear,
}: {
    datos: IntervencionesPlaneacion | null | undefined;
    nuevo: number | null;
    recargar: () => void;
    planear: () => void;
}) {
    const [enCurso, setEnCurso] = useState<number | null>(null);
    const [error, setError] = useState<string | null>(null);
    // `null`: nadie ha tocado el acordeón y se abre el plan más nuevo.
    const [abiertosElegidos, setAbiertos] = useState<Set<number> | null>(null);
    const ids = datos ? datos.decisiones.map((d) => d.id) : [];
    const abiertos = abiertosElegidos ?? abiertosIniciales(ids);
    const hayNuevo = nuevo !== null && ids.includes(nuevo);
    useEffect(() => {
        if (hayNuevo && nuevo !== null) setAbiertos((a) => abiertosAlAprobar(a ?? new Set(), nuevo));
    }, [hayNuevo, nuevo]);
    if (datos === undefined) return <p className="pl-nota">Cargando planes…</p>;
    if (datos === null)
        return (
            <p className="dec-error" role="alert">
                No se pudieron cargar los planes.{' '}
                <button type="button" className="seg" onClick={recargar}>
                    Reintentar
                </button>
            </p>
        );
    const r = datos.resumen;
    const varios = ids.length > 1;
    const todosAbiertos = ids.every((id) => abiertos.has(id));
    const avanzar = async (id: number, a: EstadoIntervencion) => {
        setEnCurso(id);
        setError(null);
        const res = await avanzarIntervencion(id, a, null);
        setEnCurso(null);
        if (typeof res === 'string') setError(res);
        else {
            if (a === 'cancelada') consultasIa.vaciar();
            recargar();
        }
    };
    return (
        <>
            <div className="pl-tres dec-cifras">
                <div>
                    <p>{cifra(r.criticos_esperados)}</p>Críticos esperados
                </div>
                <div>
                    <p>{cifra(r.bajan_en_ejecucion)}</p>En intervención
                </div>
                <div>
                    <p>{cifra(r.bajan_verificados)}</p>Verificados
                </div>
            </div>
            <p className="pl-nota">
                Hoy hay {cifra(r.criticos_hoy)} críticos. Aprobar no cambia ningún puntaje: un riesgo cuenta como
                resuelto solo cuando Campo lo verifica.
            </p>
            {error && (
                <p className="dec-error" role="alert">
                    {error}
                </p>
            )}
            {datos.decisiones.length === 0 ? (
                <div className="plan-vacio">
                    <p>Todavía no hay planes aprobados.</p>
                    <p className="pl-sub">Elige una estrategia en «Planear» y apruébala; aquí seguirás su ejecución.</p>
                    <button type="button" className="sec" onClick={planear}>
                        Ir a Planear
                    </button>
                </div>
            ) : (
                <>
                    {varios && (
                        <button
                            type="button"
                            className="seg plan-todos"
                            onClick={() => setAbiertos(todosLosPlanes(ids, !todosAbiertos))}
                        >
                            {todosAbiertos ? 'Cerrar todos' : 'Abrir todos'}
                        </button>
                    )}
                    <ol className="plan-lista">
                        {recientes(datos.decisiones).map((d) => (
                            <li key={d.id} id={`plan-${d.id}`} className="plan-tarjeta" tabIndex={-1}>
                                <h4 className="plan-cab">
                                    <button
                                        type="button"
                                        aria-expanded={!varios || abiertos.has(d.id)}
                                        aria-controls={`plan-cuerpo-${d.id}`}
                                        disabled={!varios}
                                        onClick={() => setAbiertos(alternarPlan(abiertos, d.id))}
                                    >
                                        <span className="plan-cab-titulo">
                                            <b>Plan {d.id}</b> · {CRITERIOS[d.criterio]}
                                        </span>
                                        <span className="pl-sub">{fecha(d.created_at)}</span>
                                        <span className="plan-cab-resumen">
                                            {dinero(d.monto)} · gasto {dinero(d.gasto)} · críticos{' '}
                                            {fmt(d.criticos_antes)} → {fmt(d.criticos_despues)} ·{' '}
                                            {resumenZonas(d.intervenciones)}
                                        </span>
                                    </button>
                                </h4>
                                <div id={`plan-cuerpo-${d.id}`} hidden={varios && !abiertos.has(d.id)}>
                                    <dl className="plan-datos">
                                        <div>
                                            <dt>Monto</dt>
                                            <dd>{dinero(d.monto)}</dd>
                                        </div>
                                        <div>
                                            <dt>Gasto</dt>
                                            <dd>{dinero(d.gasto)}</dd>
                                        </div>
                                        <div>
                                            <dt>Críticos esperados</dt>
                                            <dd>
                                                {fmt(d.criticos_antes)} → {fmt(d.criticos_despues)}
                                            </dd>
                                        </div>
                                        <div>
                                            <dt>Personas</dt>
                                            <dd>{fmt(d.personas)}</dd>
                                        </div>
                                    </dl>
                                    {d.nota && <p className="dec-nota">{d.nota}</p>}
                                    <ul className="dec-zonas">
                                        {d.intervenciones.map((i) => (
                                            <li key={i.id}>
                                                <b>{i.zona}</b>
                                                <PastillaEstado estado={i.estado} />
                                                <span className="pl-sub">
                                                    {dinero(i.costo)} · bajan {cifra(i.bajan)}
                                                </span>
                                                <span className="dec-acc">
                                                    {siguientesPasos(i.estado, 'planeacion').map((p) => (
                                                        <button
                                                            key={p.a}
                                                            type="button"
                                                            className={p.a === 'cancelada' ? 'sec' : 'prim'}
                                                            disabled={enCurso !== null}
                                                            aria-label={`${p.etiqueta} en ${i.zona}`}
                                                            onClick={() => avanzar(i.id, p.a)}
                                                        >
                                                            {enCurso === i.id ? 'Guardando…' : p.etiqueta}
                                                        </button>
                                                    ))}
                                                    {i.estado === 'en_ejecucion' && (
                                                        <span className="pl-sub">Espera la verificación de Campo</span>
                                                    )}
                                                </span>
                                                {i.medida === 'comunicar' &&
                                                    (i.estado === 'aprobada' || i.estado === 'en_ejecucion') && (
                                                        <div className="dec-avisar">
                                                            <EnviarAviso zona={i.zona} />
                                                        </div>
                                                    )}
                                                {i.eventos.length > 0 && (
                                                    <ul className="dec-eventos">
                                                        {i.eventos.map((ev, k) => (
                                                            <li key={k}>
                                                                {fecha(ev.created_at)} ·{' '}
                                                                {ev.de ? `${ESTADOS[ev.de]} → ` : ''}
                                                                {ESTADOS[ev.a]}
                                                                {ev.nota ? ` · ${ev.nota}` : ''}
                                                            </li>
                                                        ))}
                                                    </ul>
                                                )}
                                            </li>
                                        ))}
                                    </ul>
                                    {d.intervenciones.some((i) => ACTIVAS.includes(i.estado)) && (
                                        <BoletinesDecision decision={d.id} />
                                    )}
                                    <ActaDecision decision={d.id} />
                                </div>
                            </li>
                        ))}
                    </ol>
                </>
            )}
        </>
    );
}
