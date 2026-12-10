import '../../../css/actas.css';

import { useEffect, useRef, useState } from 'react';

import { type Acta, leerActa, nombreArchivo, origenActa, redactarActa, urlMarkdown } from '../../lib/actas';
import { fecha } from '../../lib/clima';
import { Espera } from './Espera';

/** Acta de una decisión (S8): redactar, ver y descargar en Markdown. No depende de la IA. */
export function ActaDecision({ decision }: { decision: number }) {
    const [abierto, setAbierto] = useState(false);
    const [acta, setActa] = useState<Acta | null | string | undefined>(undefined);
    const [esperando, setEsperando] = useState<number | null>(null);
    const [falla, setFalla] = useState<string | null>(null);
    const [url, setUrl] = useState<string | null>(null);
    const ctl = useRef<AbortController | null>(null);

    const cargar = () => {
        setActa(undefined);
        void leerActa(decision).then(setActa);
    };
    useEffect(() => {
        if (abierto) cargar();
        // eslint-disable-next-line react-hooks/exhaustive-deps
    }, [abierto, decision]);
    useEffect(() => {
        if (esperando === null) return;
        const t = setInterval(() => setEsperando((s) => (s === null ? s : s + 1)), 1000);
        return () => clearInterval(t);
    }, [esperando === null]);
    useEffect(() => () => ctl.current?.abort(), []);
    const md = acta && typeof acta === 'object' ? acta.markdown : null;
    useEffect(() => {
        if (md === null) return setUrl(null);
        const u = urlMarkdown(md);
        setUrl(u);
        return () => URL.revokeObjectURL(u);
    }, [md]);

    const redactar = async () => {
        ctl.current = new AbortController();
        setEsperando(0);
        setFalla(null);
        const r = await redactarActa(decision, ctl.current.signal);
        setEsperando(null);
        if (typeof r === 'string') setFalla(r);
        else setActa(r);
    };

    const hay = acta && typeof acta === 'object';

    return (
        <section className="act-plan" aria-label={`Acta de la decisión ${decision}`}>
            <button
                type="button"
                className="seg act-abrir"
                aria-expanded={abierto}
                onClick={() => setAbierto((x) => !x)}
            >
                {abierto ? 'Ocultar acta' : 'Acta de la decisión'}
            </button>
            {abierto && (
                <div className="act-cuerpo">
                    {esperando !== null ? (
                        <>
                            <Espera segundos={esperando} clase="act-progreso">
                                Redactando el acta.
                            </Espera>
                            <button type="button" className="sec act-cancelar" onClick={() => ctl.current?.abort()}>
                                Dejar de esperar
                            </button>
                        </>
                    ) : (
                        acta !== undefined && (
                            <button type="button" className="prim act-redactar" onClick={redactar}>
                                {falla ? 'Reintentar la redacción' : hay ? 'Redactar de nuevo' : 'Redactar acta'}
                            </button>
                        )
                    )}
                    {falla && esperando === null && (
                        <p className="dec-error" role="alert">
                            {falla}
                        </p>
                    )}
                    {acta === undefined ? (
                        <p className="pl-nota">Cargando el acta…</p>
                    ) : typeof acta === 'string' ? (
                        <p className="dec-error" role="alert">
                            {acta}{' '}
                            <button type="button" className="seg" onClick={cargar}>
                                Reintentar
                            </button>
                        </p>
                    ) : acta === null ? (
                        <p className="pl-nota">Esta decisión todavía no tiene acta.</p>
                    ) : (
                        <article className="act-vista">
                            <h4 className="act-titulo">{acta.titulo}</h4>
                            <p className="act-aviso" role="note">
                                {acta.aviso}
                            </p>
                            <p className="act-origen">
                                {origenActa(acta)} · {fecha(acta.creada_en)}
                            </p>
                            {acta.secciones.map((s, i) => (
                                <section key={i} className="act-seccion">
                                    <h5 className="act-sub">{s.titulo}</h5>
                                    {s.tipo === 'tabla' ? (
                                        <div className="act-tabla-marco">
                                            <table className="act-tabla">
                                                <thead>
                                                    <tr>
                                                        {s.columnas.map((c, j) => (
                                                            <th key={j} scope="col">
                                                                {c}
                                                            </th>
                                                        ))}
                                                    </tr>
                                                </thead>
                                                <tbody>
                                                    {s.filas.map((f, j) => (
                                                        <tr key={j}>
                                                            {f.map((c, k) =>
                                                                k === 0 ? (
                                                                    <th key={k} scope="row">
                                                                        {c}
                                                                    </th>
                                                                ) : (
                                                                    <td key={k}>{c}</td>
                                                                ),
                                                            )}
                                                        </tr>
                                                    ))}
                                                </tbody>
                                            </table>
                                        </div>
                                    ) : (
                                        s.texto
                                            .split(/\n\s*\n/)
                                            .filter((p) => p.trim())
                                            .map((p, j) => (
                                                <p key={j} className="act-texto">
                                                    {p}
                                                </p>
                                            ))
                                    )}
                                </section>
                            ))}
                            {url && (
                                <a className="seg act-descargar" href={url} download={nombreArchivo(decision)}>
                                    Descargar en Markdown
                                </a>
                            )}
                        </article>
                    )}
                </div>
            )}
        </section>
    );
}
