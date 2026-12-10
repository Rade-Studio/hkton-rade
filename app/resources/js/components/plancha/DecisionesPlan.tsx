import '../../../css/decisiones.css';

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
    ultimaPorZona,
    vulnerables,
} from '../../lib/decisiones';
import { fmt } from '../../lib/panel';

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

/** Bloque de decisión de la hoja Plan (S2, S7): estrategias, aprobar, estados por zona, cronología y cifras.
 *  La estrategia elegida vive en la hoja: la segunda opinión va aparte, en `.pl-plan-ia` (Hojas.tsx). */
export default function DecisionesPlan({
    elegida,
    elegir: setElegida,
    antes,
    opinion,
    despues,
}: {
    elegida: Criterio;
    elegir: (c: Criterio) => void;
    /** lo que va arriba de las estrategias en el bloque de la decisión (presupuesto y tabla de zonas) */
    antes: ReactNode;
    /** la segunda opinión, hermana de los dos bloques */
    opinion: ReactNode;
    /** lo que va después del seguimiento */
    despues: ReactNode;
}) {
    const { pres } = useEstado();
    const monto = millonesAMiles(pres);
    const inter = useIntervenciones();
    const [rev, setRev] = useState(0);
    const [est, setEst] = useState<Estrategias | null | undefined>(undefined);
    const [confirmar, setConfirmar] = useState(false);
    const [hecho, setHecho] = useState<string | null>(null);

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

    const e = est?.estrategias.find((x) => x.criterio === elegida);
    const aprobada = (m: string) => {
        setConfirmar(false);
        setHecho(m);
        inter.recargar();
        setRev((r) => r + 1);
    };

    // Tres bloques hermanos, siempre en este orden y con el mismo padre (`.pl-plan-dos` en Hojas.tsx): la
    // decisión hasta «Aprobar», la segunda opinión y el resto. El CSS los pone en una o dos columnas.
    return (
        <>
            <div className="pl-plan-dec">
                {antes}
                <section className="dec" aria-labelledby="dec-estr">
                    <p className="et" id="dec-estr">
                        Estrategias con {dinero(monto)}
                    </p>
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
                                        antes={est.criticos_antes}
                                        on={x.criterio === elegida}
                                        elegir={() => setElegida(x.criterio)}
                                    />
                                ))}
                            </div>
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
                                Aprobar esta estrategia
                            </button>
                            {hecho && (
                                <p className="pl-nota" role="status">
                                    {hecho}
                                </p>
                            )}
                            {confirmar && e && (
                                <Confirmacion
                                    monto={monto}
                                    antes={est.criticos_antes}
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
            <div className="pl-plan-extras">
                <Seguimiento datos={inter.datos} recargar={inter.recargar} />
                {despues}
            </div>
        </>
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
    listo: (m: string) => void;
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
        else listo(`Decisión ${r.decision.id} aprobada: ${r.intervenciones.length} zonas en estado Aprobada.`);
    };
    return (
        <Modal titulo="Aprobar esta estrategia" ocupado={enviando} cerrar={cerrar}>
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

/** Estados por zona, siguiente paso, cifras y cronología (GET /api/intervenciones). */
function Seguimiento({
    datos,
    recargar,
}: {
    datos: IntervencionesPlaneacion | null | undefined;
    recargar: () => void;
}) {
    const [enCurso, setEnCurso] = useState<number | null>(null);
    const [error, setError] = useState<string | null>(null);
    if (datos === undefined) return <p className="pl-nota">Cargando decisiones…</p>;
    if (datos === null)
        return (
            <p className="dec-error" role="alert">
                No se pudieron cargar las decisiones.{' '}
                <button type="button" className="seg" onClick={recargar}>
                    Reintentar
                </button>
            </p>
        );
    const r = datos.resumen;
    const zonas = [...ultimaPorZona(datos.decisiones).values()];
    const avanzar = async (id: number, a: EstadoIntervencion) => {
        setEnCurso(id);
        setError(null);
        const res = await avanzarIntervencion(id, a, null);
        setEnCurso(null);
        if (typeof res === 'string') setError(res);
        else recargar();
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
            <p className="et dec-tit">Estado por zona</p>
            {error && (
                <p className="dec-error" role="alert">
                    {error}
                </p>
            )}
            {zonas.length === 0 ? (
                <p className="pl-nota">Todavía no hay zonas aprobadas.</p>
            ) : (
                <ul className="dec-zonas">
                    {zonas.map((i) => (
                        <li key={i.id}>
                            <b>{i.zona}</b>
                            <PastillaEstado estado={i.estado} />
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
                            {i.medida === 'comunicar' && (i.estado === 'aprobada' || i.estado === 'en_ejecucion') && (
                                <div className="dec-avisar">
                                    <EnviarAviso zona={i.zona} />
                                </div>
                            )}
                        </li>
                    ))}
                </ul>
            )}
            <p className="et dec-tit">Decisiones</p>
            {datos.decisiones.length === 0 ? (
                <p className="pl-nota">Todavía no hay decisiones registradas.</p>
            ) : (
                <ol className="dec-crono">
                    {[...datos.decisiones]
                        .sort((a, b) => b.id - a.id)
                        .map((d) => (
                            <li key={d.id}>
                                <p>
                                    <b>Decisión {d.id}</b> · {fecha(d.created_at)} · {CRITERIOS[d.criterio]}
                                </p>
                                <p className="pl-sub">
                                    {dinero(d.monto)} aprobados · gasto {dinero(d.gasto)} · críticos{' '}
                                    {fmt(d.criticos_antes)} → {fmt(d.criticos_despues)} · {fmt(d.personas)} personas
                                </p>
                                {d.nota && <p className="dec-nota">{d.nota}</p>}
                                <ul>
                                    {d.intervenciones.map((i) => (
                                        <li key={i.id}>
                                            <span className="dec-int">
                                                <b>{i.zona}</b> · {dinero(i.costo)} · bajan {cifra(i.bajan)}
                                                <PastillaEstado estado={i.estado} />
                                            </span>
                                            <ul className="dec-eventos">
                                                {i.eventos.map((ev, k) => (
                                                    <li key={k}>
                                                        {fecha(ev.created_at)} · {ev.de ? `${ESTADOS[ev.de]} → ` : ''}
                                                        {ESTADOS[ev.a]}
                                                        {ev.nota ? ` · ${ev.nota}` : ''}
                                                    </li>
                                                ))}
                                            </ul>
                                        </li>
                                    ))}
                                </ul>
                                {d.intervenciones.some((i) => ACTIVAS.includes(i.estado)) && (
                                    <BoletinesDecision decision={d.id} />
                                )}
                                <ActaDecision decision={d.id} />
                            </li>
                        ))}
                </ol>
            )}
        </>
    );
}
