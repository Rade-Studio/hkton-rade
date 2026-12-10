import '../../../css/decisiones.css';

import { useCallback, useEffect, useMemo, useRef, useState } from 'react';

import {
    avanzarIntervencion,
    esPlaneacion,
    type IntervencionCampo,
    leerIntervenciones,
    siguientesPasos,
} from '../../lib/decisiones';
import { Modal, PastillaEstado } from './DecisionesPlan';

/** Intervenciones activas para Campo: `undefined` cargando, `null` falló. */
export function useIntervencionesCampo() {
    const [lista, setLista] = useState<IntervencionCampo[] | null | undefined>(undefined);
    const vigente = useRef(true);
    const recargar = useCallback(() => {
        setLista((x) => (x === null ? undefined : x));
        void leerIntervenciones().then((r) => {
            if (!vigente.current) return;
            if (!r) return setLista(null);
            const xs = esPlaneacion(r) ? r.decisiones.flatMap((d) => d.intervenciones) : r.intervenciones;
            setLista(xs.filter((i) => i.estado === 'aprobada' || i.estado === 'en_ejecucion'));
        });
    }, []);
    useEffect(() => {
        vigente.current = true;
        recargar();
        return () => {
            vigente.current = false;
        };
    }, [recargar]);
    const zonas = useMemo(() => new Set((lista ?? []).map((i) => i.zona)), [lista]);
    return { lista, zonas, recargar };
}

/** Zonas aprobadas o en ejecución, arriba de la lista de Visitas; «Confirmar ejecución» las verifica. */
export default function DecisionesCampo({
    lista,
    recargar,
}: {
    lista: IntervencionCampo[] | null | undefined;
    recargar: () => void;
}) {
    const [abierta, setAbierta] = useState<IntervencionCampo | null>(null);
    const [hecho, setHecho] = useState<string | null>(null);
    if (lista === undefined) return <p className="pl-nota dec-campo">Cargando zonas en intervención…</p>;
    if (lista === null)
        return (
            <p className="dec-error dec-campo" role="alert">
                No se pudieron cargar las zonas en intervención.{' '}
                <button type="button" className="seg" onClick={recargar}>
                    Reintentar
                </button>
            </p>
        );
    if (lista.length === 0 && !hecho) return null;
    return (
        <section className="dec-campo" aria-labelledby="dec-campo-t">
            <p className="et" id="dec-campo-t">
                Zonas en intervención
            </p>
            <ul className="dec-zonas">
                {lista.map((i) => (
                    <li key={i.id}>
                        <b>{i.zona}</b>
                        <PastillaEstado estado={i.estado} />
                        <span className="dec-acc">
                            {siguientesPasos(i.estado, 'campo').map((p) => (
                                <button
                                    key={p.a}
                                    type="button"
                                    className="prim"
                                    aria-label={`${p.etiqueta} en ${i.zona}`}
                                    onClick={() => {
                                        setHecho(null);
                                        setAbierta(i);
                                    }}
                                >
                                    {p.etiqueta}
                                </button>
                            ))}
                            {i.estado === 'aprobada' && <span className="pl-sub">Aún no ha iniciado</span>}
                        </span>
                    </li>
                ))}
            </ul>
            {hecho && (
                <p className="pl-nota" role="status">
                    {hecho}
                </p>
            )}
            {abierta && (
                <Verificar
                    i={abierta}
                    cerrar={() => setAbierta(null)}
                    listo={() => {
                        setHecho(`${abierta.zona} quedó verificada.`);
                        setAbierta(null);
                        recargar();
                    }}
                />
            )}
        </section>
    );
}

function Verificar({ i, cerrar, listo }: { i: IntervencionCampo; cerrar: () => void; listo: () => void }) {
    const [nota, setNota] = useState('');
    const [enviando, setEnviando] = useState(false);
    const [error, setError] = useState<string | null>(null);
    const enviar = async () => {
        if (!nota.trim()) return setError('Escribe una nota con lo que se verificó en campo.');
        setEnviando(true);
        setError(null);
        const r = await avanzarIntervencion(i.id, 'verificada', nota.trim());
        setEnviando(false);
        if (typeof r === 'string') setError(r);
        else listo();
    };
    return (
        <Modal titulo={`Confirmar ejecución en ${i.zona}`} ocupado={enviando} cerrar={cerrar}>
            <label className="et" htmlFor="dec-verif">
                Nota de la verificación (obligatoria)
            </label>
            <textarea
                id="dec-verif"
                className="sel-in"
                rows={3}
                maxLength={500}
                required
                aria-required="true"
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
                    {enviando ? 'Guardando…' : 'Confirmar ejecución'}
                </button>
            </div>
        </Modal>
    );
}
