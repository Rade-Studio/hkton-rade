import { useCallback, useEffect, useState } from 'react';

import { configAvisos, enviarAviso, type Aviso, type ConfigAvisos } from '../../../lib/avisos';
import { fecha, type FilaEscenario } from '../../../lib/clima';
import { fmt } from '../../../lib/panel';
import { claveEnvio, resumenEnvio } from '../../../lib/plancha/avisos';

type Registrado = Aviso & { created_at?: string };

/** Últimos avisos guardados por el servidor (`GET /api/avisos`), con el estado de sus SMS de prueba. */
function useRegistro() {
    const [lista, setLista] = useState<Registrado[]>([]);
    const recargar = useCallback(() => {
        fetch('/api/avisos', { headers: { Accept: 'application/json' } })
            .then((r) => (r.ok ? (r.json() as Promise<{ avisos: Registrado[] }>) : null))
            .then((j) => setLista(j && Array.isArray(j.avisos) ? j.avisos : []))
            .catch(() => undefined);
    }, []);
    useEffect(recargar, [recargar]);
    return { lista, recargar };
}

/** Envíos ya hechos en esta sesión: clave zonas+hora → «HH:MM» del envío. */
const enviados = new Map<string, string>();

/**
 * «Avisar a N hogares» de la hoja Clima: confirma y envía el aviso real (`POST /api/avisos`) a cada zona
 * que el motor deja en Alerta en esa hora. El SMS sale solo a los celulares de prueba del equipo.
 */
export function AvisarHogares({ filas, hora, envio }: { filas: FilaEscenario[]; hora: string; envio: boolean }) {
    const alerta = filas.filter((x) => x.nivel === 'alerta');
    const hog = alerta.reduce((a, x) => a + x.hogares_con_mensaje, 0);
    const clave = claveEnvio(
        alerta.map((z) => z.id_zona),
        hora,
    );
    const [paso, setPaso] = useState<'cerrado' | 'cargando' | 'confirmar' | 'enviando'>('cerrado');
    const [config, setConfig] = useState<ConfigAvisos | null>(null);
    const [resultado, setResultado] = useState<string | null>(null);
    const [, setVersion] = useState(0);
    const reg = useRegistro();
    const avisado = enviados.get(clave);

    const abrir = async () => {
        setResultado(null);
        setPaso('cargando');
        try {
            setConfig(await configAvisos());
        } catch {
            setConfig(null);
        }
        setPaso('confirmar');
    };
    const enviar = async () => {
        // Si la fuente cambió a historial o a mano con la confirmación abierta, no se envía.
        if (!envio) return setPaso('cerrado');
        setPaso('enviando');
        const rs: (Aviso | string)[] = [];
        for (const z of alerta)
            rs.push(await enviarAviso(z.id_zona, 'alerta', z.motivo).catch(() => 'No se pudo enviar.'));
        if (rs.some((r) => typeof r !== 'string' && r.estado !== 'error'))
            enviados.set(
                clave,
                new Date().toLocaleTimeString('es-CO', { hour: '2-digit', minute: '2-digit', hour12: false }),
            );
        setResultado(resumenEnvio(rs, alerta.length));
        setVersion((v) => v + 1);
        setPaso('cerrado');
        reg.recargar();
    };

    return (
        <>
            {paso === 'confirmar' && envio ? (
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
                        <button type="button" className="prim" onClick={enviar} disabled={!!avisado}>
                            Confirmar
                        </button>
                        <button type="button" className="sec" onClick={() => setPaso('cerrado')}>
                            Cancelar
                        </button>
                    </div>
                </div>
            ) : !envio ? (
                <p className="pl-nota">Los avisos se envían solo con datos de hoy o del pronóstico.</p>
            ) : (
                <button
                    type="button"
                    className="prim"
                    style={{ width: '100%' }}
                    disabled={hog === 0 || paso !== 'cerrado' || !!avisado}
                    onClick={abrir}
                >
                    {paso === 'enviando'
                        ? 'Enviando…'
                        : avisado
                          ? `Avisado a las ${avisado}`
                          : `Avisar a ${fmt(hog)} hogares`}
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
