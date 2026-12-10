import '../../../css/ia.css';

import { useEffect, useRef, useState, useSyncExternalStore, type ReactNode } from 'react';

import { CRITERIOS, type Criterio, dinero } from '../../lib/decisiones';
import {
    agruparEvidencia,
    cambiarIa,
    conUnidad,
    consultasIa,
    type EstadoIa,
    GRAVEDADES,
    hechosCitados,
    type Hecho,
    IA_OCUPADA,
    leerIa,
    leerUltimaGuardada,
    nombresConsultas,
    ordenarObjeciones,
    partesDe,
    type Parte,
    pedirSegundaOpinion,
    resumenOpinion,
    segundos,
    SIN_GUARDADA,
    type SegundaOpinion as Opinion,
    textoDescartadas,
    textoGuardada,
    textoCapacidades,
    textoInterruptor,
    VEREDICTOS,
} from '../../lib/ia';
import { Espera, useSegundos } from './Espera';

interface Pedido {
    criterio: Criterio;
    monto: number;
}

/**
 * Segunda opinión de la IA sobre la estrategia elegida (S3, S6, S15). Solo para Planeación (sin `/api/ia` no muestra nada).
 * «Ver la última guardada» (ia-comunidad RF-C2) lee la base y sirve con la IA apagada, sin configurar o caída.
 */
export default function SegundaOpinion({ criterio, monto }: Pedido) {
    const [ia, setIa] = useState<EstadoIa | null | undefined>(undefined);
    const [cambiando, setCambiando] = useState(false);
    const [errorIa, setErrorIa] = useState<string | null>(null);
    // La consulta vive en `consultasIa` (fuera del árbol): cambiar de parte o de hoja no la cancela (S5).
    const foto = useSyncExternalStore(consultasIa.suscribir, consultasIa.leer);
    const u = foto.ultima;
    const [guardada, setGuardada] = useState<(Pedido & { opinion: Opinion; guardadaEn: string }) | null>(null);
    const esperando = u?.estado === 'esperando' ? u.pedido : null;
    const segs = useSegundos(esperando && u ? u.inicio : null);
    const res: (Pedido & { opinion: Opinion; guardadaEn?: string }) | null =
        guardada ?? (u?.estado === 'lista' ? { ...u.pedido, opinion: u.valor } : null);
    const error = !guardada && u?.estado === 'error' ? { ...u.pedido, msg: u.msg } : null;
    const [leyendo, setLeyendo] = useState(false);
    const [aviso, setAviso] = useState<string | null>(null);
    const vivo = useRef(true);

    useEffect(() => {
        vivo.current = true;
        void leerIa().then((r) => {
            if (vivo.current) setIa(r);
        });
        return () => {
            vivo.current = false;
        };
    }, []);

    if (!ia) return null;

    const alternar = async () => {
        setCambiando(true);
        setErrorIa(null);
        const r = await cambiarIa(!ia.encendida);
        if (!vivo.current) return;
        setCambiando(false);
        if (typeof r === 'string') setErrorIa(r);
        else setIa(r);
    };

    const pedir = () => {
        setGuardada(null);
        setAviso(null);
        void consultasIa.pedir({ criterio, monto }, async (p) => {
            const r = await pedirSegundaOpinion(p.monto, p.criterio);
            return typeof r === 'string' ? { error: r } : r;
        });
    };

    const verGuardada = async () => {
        setLeyendo(true);
        setAviso(null);
        const r = await leerUltimaGuardada(monto, criterio);
        if (!vivo.current) return;
        setLeyendo(false);
        if (typeof r === 'string') return setAviso(r);
        setGuardada({ criterio: r.criterio, monto: r.monto, opinion: r, guardadaEn: r.guardada_en });
    };

    const botonGuardada = (
        <button type="button" className="seg ia-ver-guardada" disabled={leyendo} onClick={verGuardada}>
            {leyendo ? 'Buscando…' : 'Ver la última guardada'}
        </button>
    );

    const actual = (p: Pedido) => p.criterio === criterio && p.monto === monto;

    return (
        <div className="ia">
            {!ia.disponible && (
                <p className="pl-sub ia-que">
                    La IA no está configurada en este servidor. Puedes ver la última opinión guardada para esta versión
                    de datos.
                </p>
            )}
            {ia.disponible && (
                <div className="ia-fila">
                    <button
                        type="button"
                        className="ia-switch"
                        role="switch"
                        aria-checked={ia.encendida}
                        aria-describedby="ia-estado"
                        disabled={cambiando}
                        onClick={alternar}
                    >
                        <span className="ia-riel" aria-hidden="true">
                            <span />
                        </span>
                        IA
                    </button>
                    <span className="pl-sub" id="ia-estado">
                        {cambiando ? 'Guardando…' : textoInterruptor(ia)}
                    </span>
                    <span className="pl-sub ia-capacidades">{textoCapacidades(ia.capacidades)}</span>
                </div>
            )}
            {ia.disponible && !ia.encendida && (
                <p className="pl-sub ia-que">
                    Al encenderla, un modelo de lenguaje revisa la estrategia y el monto elegidos con cifras del motor y
                    señala objeciones; no aprueba ni cambia nada.
                </p>
            )}
            {errorIa && (
                <p className="ia-error" role="alert">
                    {errorIa}
                </p>
            )}
            <div className="ia-botones">
                {ia.encendida && (
                    <button type="button" className="sec ia-pedir" disabled={foto.enCurso} onClick={pedir}>
                        {res || error ? 'Pedir otra segunda opinión' : 'Pedir segunda opinión'}
                    </button>
                )}
                {botonGuardada}
            </div>
            {aviso && (
                <p
                    className={'ia-sin-guardada' + (aviso === SIN_GUARDADA ? '' : ' falla')}
                    role={aviso === SIN_GUARDADA ? 'status' : 'alert'}
                >
                    {aviso}
                </p>
            )}
            {ia.encendida && (
                <>
                    <p className="pl-sub ia-para">
                        Para {CRITERIOS[criterio]} con {dinero(monto)}.
                    </p>
                    {!res && !error && !esperando && !aviso && (
                        <div className="ia-vacia">
                            <p className="et">Qué pasa al pedirla</p>
                            <ul>
                                <li>
                                    El modelo interroga al motor de riesgo: compara las tres estrategias, revisa la
                                    robustez y la calidad de datos de las zonas financiadas, la condición de hoy, la
                                    siguiente zona que queda fuera y las intervenciones en curso.
                                </li>
                                <li>Devuelve hasta tres objeciones y una mejora.</li>
                                <li>Toda cifra sale del motor. La decisión sigue siendo de Planeación.</li>
                            </ul>
                        </div>
                    )}
                    {esperando && (
                        <Espera segundos={segs} fondo tarjetas={res ? 0 : 3} clase="ia-espera">
                            El modelo está consultando el motor sobre {CRITERIOS[esperando.criterio]} con{' '}
                            {dinero(esperando.monto)}. Puede tardar hasta dos minutos; puedes aprobar sin esperar.
                        </Espera>
                    )}
                    {error && !esperando && (
                        <div className="ia-error" role="alert">
                            <p>
                                {error.msg === IA_OCUPADA || actual(error)
                                    ? error.msg
                                    : `${error.msg} (era para ${CRITERIOS[error.criterio]} con ${dinero(error.monto)})`}
                            </p>
                            <button type="button" className="seg" onClick={pedir}>
                                Volver a intentar
                            </button>
                            {botonGuardada}
                        </div>
                    )}
                </>
            )}
            {res && <Resultado {...res} vigente={actual(res)} />}
        </div>
    );
}

function Resultado({
    opinion: o,
    criterio,
    monto,
    vigente,
    guardadaEn,
}: Pedido & { opinion: Opinion; vigente: boolean; guardadaEn?: string }) {
    const objeciones = ordenarObjeciones(o.objeciones);
    // Hecho resaltado: la cifra en el texto y su celda en la evidencia se encienden juntas.
    const [activo, setActivo] = useState<string | null>(null);
    const porId = new Map(o.hechos.map((h) => [h.id, h]));
    const enlace = { activo, setActivo, porId, elegida: CRITERIOS[criterio] };
    return (
        <article
            className={'ia-res' + (vigente ? '' : ' vieja') + (guardadaEn ? ' guardada' : '')}
            aria-label={guardadaEn ? 'Segunda opinión guardada' : 'Segunda opinión'}
        >
            {guardadaEn && <p className="ia-guardada">{textoGuardada(guardadaEn, vigente, criterio, monto)}</p>}
            {!vigente && !guardadaEn && (
                <p className="ia-vieja">
                    Esta opinión es sobre {CRITERIOS[criterio]} con {dinero(monto)}, no sobre la selección actual. Pide
                    una nueva para la estrategia y el monto elegidos.
                </p>
            )}
            <header className={`ia-cab ${o.veredicto}`}>
                <p className="et">{guardadaEn ? 'Segunda opinión guardada' : 'Segunda opinión'} · veredicto</p>
                <p className="ia-veredicto">{VEREDICTOS[o.veredicto]}</p>
                <p className="ia-sobre">
                    Sobre {CRITERIOS[criterio]} con {dinero(monto)}
                </p>
                <p className="ia-cuenta">{resumenOpinion(objeciones, !!o.mejora)}</p>
            </header>
            {objeciones.length === 0 ? (
                <p className="pl-nota">Sin objeciones con los hechos disponibles.</p>
            ) : (
                <ol className="ia-objeciones">
                    {objeciones.map((x, k) => (
                        <li key={k} className={`ia-tarjeta ${x.gravedad}`}>
                            <span className={`ia-grav ${x.gravedad}`}>{GRAVEDADES[x.gravedad]}</span>
                            <b className="ia-tit">{x.titulo}</b>
                            <Texto partes={partesDe(x)} {...enlace} />
                            <Evidencia hechos={hechosCitados(x.hechos, o.hechos)} {...enlace} />
                        </li>
                    ))}
                </ol>
            )}
            {o.mejora && (
                <section className="ia-tarjeta ia-mejora" aria-label="Mejora propuesta">
                    <span className="ia-grav">Mejora propuesta</span>
                    <b className="ia-tit">{o.mejora.titulo}</b>
                    <Texto partes={partesDe(o.mejora)} {...enlace} />
                    <Evidencia hechos={hechosCitados(o.mejora.hechos, o.hechos)} {...enlace} />
                </section>
            )}
            <footer className="ia-pie">
                <p className="pl-sub ia-meta">
                    Consultó: {o.consultas.length ? nombresConsultas(o.consultas).join(', ') : 'nada'}
                    {o.descartadas > 0 && ` · ${textoDescartadas(o.descartadas)}`}
                    {` · ${o.modelo} · ${o.origen} · ${segundos(o.ms)}`}
                </p>
                <p className="ia-leyenda">Cifras del motor. La decisión es de Planeación.</p>
            </footer>
        </article>
    );
}

interface Enlace {
    activo: string | null;
    setActivo: (id: string | null) => void;
    porId: Map<string, Hecho>;
    elegida: string;
}

/** Props que encienden un hecho al pasar el cursor o enfocar, y lo apagan al salir. */
const encender = (id: string, { setActivo }: Enlace) => ({
    onMouseEnter: () => setActivo(id),
    onMouseLeave: () => setActivo(null),
    onFocus: () => setActivo(id),
    onBlur: () => setActivo(null),
});

/** Texto del modelo como texto (nunca HTML), con cada cifra del motor marcada y enlazada a su hecho. */
function Texto({ partes, ...e }: Enlace & { partes: Parte[] }) {
    return (
        <p className="ia-texto">
            {partes.map((p, k) => {
                if (!('h' in p)) return p.t;
                const h = e.porId.get(p.h);
                if (!h) return p.v;
                const desc = `${h.texto}: ${conUnidad(h)}`;
                return (
                    <mark
                        key={k}
                        className={'ia-cifra' + (e.activo === h.id ? ' on' : '')}
                        tabIndex={0}
                        aria-label={desc}
                        data-desc={desc}
                        {...encender(h.id, e)}
                    >
                        {p.v}
                    </mark>
                );
            })}
        </p>
    );
}

/** Valor de un hecho con su unidad, enlazado a su cifra en el texto. */
function Valor({ h, solo, ...e }: Enlace & { h: Hecho; solo?: boolean }) {
    return (
        <span
            className={'ia-valor' + (e.activo === h.id ? ' on' : '')}
            tabIndex={0}
            aria-label={`${h.texto}: ${conUnidad(h)}`}
            {...encender(h.id, e)}
        >
            {solo ? h.valor : conUnidad(h)}
        </span>
    );
}

/** Evidencia del motor de una tarjeta: estrategias en tabla, zonas agrupadas y el resto en lista. */
function Evidencia({ hechos, ...e }: Enlace & { hechos: Hecho[] }) {
    if (!hechos.length) return null;
    const g = agruparEvidencia(hechos, e.elegida);
    const t = g.estrategias;
    const lista = (hs: Hecho[], f: (h: Hecho) => ReactNode) => (
        <dl className="ia-hechos">
            {hs.map((h) => (
                <div key={h.id}>
                    <dt>{f(h)}</dt>
                    <dd>
                        <Valor h={h} {...e} />
                    </dd>
                </div>
            ))}
        </dl>
    );
    return (
        <div className="ia-evidencia">
            <p className="et">Evidencia del motor</p>
            {t && (
                <div className="ia-tabla-caja">
                    <table className="ia-tabla">
                        <thead>
                            <tr>
                                <th scope="col">Medida</th>
                                {t.sujetos.map((s) => (
                                    <th key={s} scope="col" className={s === e.elegida ? 'elegida' : undefined}>
                                        {s}
                                        {s === e.elegida && <span className="ia-elegida">elegida</span>}
                                    </th>
                                ))}
                            </tr>
                        </thead>
                        <tbody>
                            {t.medidas.map((m) => (
                                <tr key={m}>
                                    <th scope="row">
                                        {m}
                                        {t.unidad(m) && <span className="ia-unidad">{t.unidad(m)}</span>}
                                    </th>
                                    {t.sujetos.map((s) => {
                                        const h = t.celda(m, s);
                                        return (
                                            <td key={s} className={s === e.elegida ? 'elegida' : undefined}>
                                                {h ? (
                                                    <Valor h={h} solo={!!t.unidad(m)} {...e} />
                                                ) : (
                                                    <span aria-label="Sin dato">—</span>
                                                )}
                                            </td>
                                        );
                                    })}
                                </tr>
                            ))}
                        </tbody>
                    </table>
                </div>
            )}
            {g.zonas.map((z) => (
                <div key={z.sujeto} className="ia-zona">
                    <b>{z.sujeto}</b>
                    {lista(z.hechos, (h) => h.medida)}
                </div>
            ))}
            {g.generales.length > 0 && lista(g.generales, (h) => h.texto)}
        </div>
    );
}
