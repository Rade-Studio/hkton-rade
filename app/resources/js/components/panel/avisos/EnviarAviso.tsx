import { usePage } from '@inertiajs/react';
import { useState } from 'react';

import { enviarAvisoBoletin } from '../../../lib/boletines';
import { configAvisos, enviarAviso, type Aviso, type ConfigAvisos, type NivelAviso } from '../../../lib/avisos';
import { fmt } from '../../../lib/panel';
import { useEstado } from '../estado';

type Paso = { tipo: 'cerrado' } | { tipo: 'confirmar'; config: ConfigAvisos | null } | { tipo: 'enviando' };

/** «Enviar aviso» (solo Planeación): confirma a cuántos hogares llegaría y a cuántos celulares de prueba sale. */
export function EnviarAviso({
    zona,
    nivel,
    motivo,
    condicion,
    boletin,
    etiqueta = 'Enviar aviso',
}: {
    zona: string;
    nivel?: NivelAviso;
    motivo?: string;
    condicion?: string;
    /** Boletín publicado: el SMS es su `vista.sms`, de solo lectura; el servidor lo toma por `boletin_id` (RF-A7). */
    boletin?: { id: number; sms: string };
    etiqueta?: string;
}) {
    const { d } = useEstado();
    const { auth } = usePage<{ auth: { usuario: { rol: string } | null } }>().props;
    const [paso, setPaso] = useState<Paso>({ tipo: 'cerrado' });
    const [resultado, setResultado] = useState<Aviso | string | null>(null);
    if (auth.usuario?.rol !== 'planeacion') return null;

    const hogares = d.zonas[zona]?.acep ?? 0;
    const abrir = async () => {
        setResultado(null);
        setPaso({ tipo: 'confirmar', config: await configAvisos() });
    };
    const enviar = async () => {
        setPaso({ tipo: 'enviando' });
        try {
            setResultado(
                await (boletin ? enviarAvisoBoletin(zona, boletin.id) : enviarAviso(zona, nivel, motivo, condicion)),
            );
        } catch {
            setResultado('No se pudo enviar el aviso.');
        } finally {
            setPaso({ tipo: 'cerrado' });
        }
    };

    return (
        <div className="aviso-sms" onClick={(e) => e.stopPropagation()}>
            {paso.tipo === 'confirmar' ? (
                <>
                    {boletin && (
                        <>
                            <p className="et">SMS del boletín publicado</p>
                            <p className="aviso-sms-texto">{boletin.sms}</p>
                            <p className="pl-sub">Para cambiarlo, edita y publica de nuevo el boletín.</p>
                        </>
                    )}
                    <p>
                        Llegaría a <b className="num">{fmt(hogares)}</b> hogares que aceptaron ·{' '}
                        {!paso.config ? (
                            <>no se pudo saber a cuántos celulares de prueba sale</>
                        ) : paso.config.modo_registro ? (
                            <>modo registro: no sale ningún SMS</>
                        ) : (
                            <>
                                se envía a <b className="num">{paso.config.destinos}</b> celulares de prueba
                            </>
                        )}
                    </p>
                    <p className="aviso-sms-b">
                        <button className="btn prim" onClick={enviar}>
                            Confirmar
                        </button>
                        <button className="btn" onClick={() => setPaso({ tipo: 'cerrado' })}>
                            Cancelar
                        </button>
                    </p>
                </>
            ) : (
                <button className="btn" disabled={paso.tipo === 'enviando'} onClick={abrir}>
                    {paso.tipo === 'enviando' ? 'Enviando…' : etiqueta}
                </button>
            )}
            {resultado && <Resultado r={resultado} />}
        </div>
    );
}

function Resultado({ r }: { r: Aviso | string }) {
    if (typeof r === 'string') return <p className="aviso">{r}</p>;
    if (r.estado === 'registro')
        return <p className="et">Aviso anotado en modo registro (Telnyx sin configurar): no salió ningún SMS.</p>;
    const ok = r.envios.filter((e) => e.estado === 'enviado').length;
    return (
        <p className={r.estado === 'error' ? 'aviso' : 'et'}>
            {ok} de {r.envios.length} SMS de prueba enviados · llegaría a {fmt(r.hogares)} hogares.
            {r.envios
                .filter((e) => e.error)
                .map((e) => ` ${e.destino}: ${e.error}`)
                .join('')}
        </p>
    );
}
