import '../../../css/ia.css';

import { useEffect, useRef, useState } from 'react';

import { CRITERIOS, type Criterio, dinero } from '../../lib/decisiones';
import {
    cambiarIa,
    type EstadoIa,
    GRAVEDADES,
    hechosCitados,
    type Hecho,
    IA_OCUPADA,
    leerIa,
    nombresConsultas,
    ordenarObjeciones,
    pedirSegundaOpinion,
    segundos,
    type SegundaOpinion as Opinion,
    textoDescartadas,
    textoInterruptor,
    VEREDICTOS,
} from '../../lib/ia';

interface Pedido {
    criterio: Criterio;
    monto: number;
}

/** Segunda opinión de la IA sobre la estrategia elegida (S3, S6, S15). Sin IA disponible no muestra nada. */
export default function SegundaOpinion({ criterio, monto }: Pedido) {
    const [ia, setIa] = useState<EstadoIa | null | undefined>(undefined);
    const [cambiando, setCambiando] = useState(false);
    const [errorIa, setErrorIa] = useState<string | null>(null);
    const [esperando, setEsperando] = useState<Pedido | null>(null);
    const [res, setRes] = useState<(Pedido & { opinion: Opinion }) | null>(null);
    const [error, setError] = useState<(Pedido & { msg: string }) | null>(null);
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

    if (!ia?.disponible) return null;

    const alternar = async () => {
        setCambiando(true);
        setErrorIa(null);
        const r = await cambiarIa(!ia.encendida);
        if (!vivo.current) return;
        setCambiando(false);
        if (typeof r === 'string') setErrorIa(r);
        else setIa(r);
    };

    const pedir = async () => {
        const p = { criterio, monto };
        setEsperando(p);
        setError(null);
        const r = await pedirSegundaOpinion(p.monto, p.criterio);
        if (!vivo.current) return;
        setEsperando(null);
        if (typeof r === 'string') setError({ ...p, msg: r });
        else setRes({ ...p, opinion: r });
    };

    const actual = (p: Pedido) => p.criterio === criterio && p.monto === monto;

    return (
        <div className="ia">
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
            </div>
            {errorIa && (
                <p className="ia-error" role="alert">
                    {errorIa}
                </p>
            )}
            {ia.encendida && (
                <>
                    <button type="button" className="sec ia-pedir" disabled={esperando !== null} onClick={pedir}>
                        {res || error ? 'Pedir otra segunda opinión' : 'Pedir segunda opinión'}
                    </button>
                    <p className="pl-sub ia-para">
                        Para {CRITERIOS[criterio]} con {dinero(monto)}.
                    </p>
                    <div role="status">
                        {esperando && (
                            <p className="ia-espera">
                                El modelo está consultando el motor sobre {CRITERIOS[esperando.criterio]} con{' '}
                                {dinero(esperando.monto)}. Puede tardar hasta dos minutos; puedes seguir usando la hoja
                                y aprobar sin esperar.
                            </p>
                        )}
                    </div>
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
                        </div>
                    )}
                    {res && <Resultado {...res} vigente={actual(res)} />}
                </>
            )}
        </div>
    );
}

function Resultado({ opinion: o, criterio, monto, vigente }: Pedido & { opinion: Opinion; vigente: boolean }) {
    const objeciones = ordenarObjeciones(o.objeciones);
    return (
        <article className={'ia-res' + (vigente ? '' : ' vieja')} aria-label="Segunda opinión">
            {!vigente && (
                <p className="ia-vieja">
                    Esta opinión es sobre {CRITERIOS[criterio]} con {dinero(monto)}, no sobre la selección actual. Pide
                    una nueva para la estrategia y el monto elegidos.
                </p>
            )}
            <p className="et">Segunda opinión</p>
            <p className={`ia-veredicto ${o.veredicto}`}>{VEREDICTOS[o.veredicto]}</p>
            {objeciones.length === 0 ? (
                <p className="pl-nota">Sin objeciones con los hechos disponibles.</p>
            ) : (
                <ol className="ia-objeciones">
                    {objeciones.map((x, k) => (
                        <li key={k}>
                            <span className={`ia-grav ${x.gravedad}`}>{GRAVEDADES[x.gravedad]}</span>
                            <b>{x.titulo}</b>
                            <p>{x.texto}</p>
                            <Hechos hechos={hechosCitados(x.hechos, o.hechos)} />
                        </li>
                    ))}
                </ol>
            )}
            {o.mejora && (
                <div className="ia-mejora">
                    <span className="et">Mejora</span>
                    <b>{o.mejora.titulo}</b>
                    <p>{o.mejora.texto}</p>
                    <Hechos hechos={hechosCitados(o.mejora.hechos, o.hechos)} />
                </div>
            )}
            <p className="pl-sub ia-meta">
                Consultó: {o.consultas.length ? nombresConsultas(o.consultas).join(', ') : 'nada'}
                {o.descartadas > 0 && ` · ${textoDescartadas(o.descartadas)}`}
                {` · ${o.modelo} · ${o.origen} · ${segundos(o.ms)}`}
            </p>
            <p className="ia-leyenda">Cifras del motor. La decisión es de Planeación.</p>
        </article>
    );
}

function Hechos({ hechos }: { hechos: Hecho[] }) {
    if (!hechos.length) return null;
    return (
        <dl className="ia-hechos">
            {hechos.map((h) => (
                <div key={h.id}>
                    <dt>{h.texto}</dt>
                    <dd>{h.valor}</dd>
                </div>
            ))}
        </dl>
    );
}
