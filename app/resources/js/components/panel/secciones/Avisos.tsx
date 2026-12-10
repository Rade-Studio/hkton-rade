import { useCallback, useEffect, useState } from 'react';

import { configAvisos, enviarAviso, type Aviso, type ConfigAvisos } from '../../../lib/avisos';
import { fecha, type FilaEscenario } from '../../../lib/clima';
import { fmt } from '../../../lib/panel';

type Registrado = Aviso & { created_at?: string };

/** Últimos avisos guardados por el servidor (`GET /api/avisos`), con el estado de sus SMS de prueba. */
function useRegistro() {
    const [lista, setLista] = useState<Registrado[]>([]);
    const recargar = useCallback(() => {
        fetch('/api/avisos', { headers: { Accept: 'application/json' } })
            .then((r) => (r.ok ? (r.json() as Promise<{ avisos: Registrado[] }>) : null))
            .then((j) => j && setLista(j.avisos))
            .catch(() => undefined);
    }, []);
    useEffect(recargar, [recargar]);
    return { lista, recargar };
}

/**
 * «Avisar a N hogares» de la hoja Clima: confirma y envía el aviso real (`POST /api/avisos`) a cada zona
 * que el motor deja en Alerta en esa hora. El SMS sale solo a los celulares de prueba del equipo.
 */
export function AvisarHogares({ filas }: { filas: FilaEscenario[] }) {
    const alerta = filas.filter((x) => x.nivel === 'alerta');
    const hog = alerta.reduce((a, x) => a + x.hogares_con_mensaje, 0);
    const [paso, setPaso] = useState<'cerrado' | 'confirmar' | 'enviando'>('cerrado');
    const [config, setConfig] = useState<ConfigAvisos | null>(null);
    const [resultado, setResultado] = useState<string | null>(null);
    const reg = useRegistro();

    const abrir = async () => {
        setResultado(null);
        setConfig(await configAvisos());
        setPaso('confirmar');
    };
    const enviar = async () => {
        setPaso('enviando');
        const rs: (Aviso | string)[] = [];
        for (const z of alerta)
            rs.push(await enviarAviso(z.id_zona, 'alerta', z.motivo).catch(() => 'No se pudo enviar.'));
        const ok = rs.filter((r): r is Aviso => typeof r !== 'string');
        const fallos = rs.filter((r): r is string => typeof r === 'string');
        const sms = ok.flatMap((r) => r.envios).filter((e) => e.estado === 'enviado').length;
        setResultado(
            `${ok.length} de ${alerta.length} zonas avisadas` +
                (ok.some((r) => r.estado === 'registro')
                    ? ' · modo registro: no salió ningún SMS.'
                    : ` · ${sms} SMS de prueba enviados.`) +
                (fallos.length ? ' ' + [...new Set(fallos)].join(' ') : ''),
        );
        setPaso('cerrado');
        reg.recargar();
    };

    return (
        <>
            {paso === 'confirmar' ? (
                <div className="pl-confirma" role="group" aria-label="Confirmar aviso">
                    <p>
                        Llegaría a <b>{fmt(hog)}</b> hogares de {alerta.map((z) => z.id_zona).join(', ')} ·{' '}
                        {!config
                            ? 'no se pudo saber a cuántos celulares de prueba sale'
                            : config.modo_registro
                              ? 'modo registro: no sale ningún SMS'
                              : `se envía a ${config.destinos} celulares de prueba`}
                    </p>
                    <div className="pl-botones">
                        <button type="button" className="prim" onClick={enviar}>
                            Confirmar
                        </button>
                        <button type="button" className="sec" onClick={() => setPaso('cerrado')}>
                            Cancelar
                        </button>
                    </div>
                </div>
            ) : (
                <button
                    type="button"
                    className="prim"
                    style={{ width: '100%' }}
                    disabled={hog === 0 || paso === 'enviando'}
                    onClick={abrir}
                >
                    {paso === 'enviando' ? 'Enviando…' : `Avisar a ${fmt(hog)} hogares`}
                </button>
            )}
            <p className="pl-sol">Solo hogares que aceptaron avisos.</p>
            {resultado && (
                <p className="pl-enviado" role="status">
                    {resultado}
                </p>
            )}
            {reg.lista.slice(0, 5).map((a) => (
                <p key={a.id} className="pl-enviado">
                    Enviado {fecha(a.created_at)} · {fmt(a.hogares)} hogares · {a.zona}
                    {a.estado === 'registro' ? ' · solo registro' : a.estado === 'error' ? ' · con error' : ''}
                </p>
            ))}
        </>
    );
}
