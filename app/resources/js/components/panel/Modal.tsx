import { Link } from '@inertiajs/react';
import { useEffect, useRef } from 'react';
import { createPortal } from 'react-dom';

import { MED, NOM, TIPO } from '../../lib/panel';
import type { Fuente, PanelDatos } from '../../types/panel';

export type Abierto = { tipo: 'ficha'; k: number } | { tipo: 'origen'; f: Fuente['id'] } | null;

const SIAPAGAS: Record<Fuente['id'], string> = {
    sample: 'No se puede apagar: es la base del puntaje y del plan.',
    open_meteo:
        'Sin pronóstico: la ladera usa solo el satélite (con días de retraso), el incendio usa promedios del satélite y en Escenarios se desactiva «Pronóstico 72 h».',
    nasa_power:
        'La ladera pierde la confirmación por satélite y el incendio deja de comparar con la lluvia normal del mes.',
};

const fecha = (iso: string) =>
    new Date(iso).toLocaleString('es-CO', { day: 'numeric', month: 'short', hour: '2-digit', minute: '2-digit' });

/** Capa `#ficha` del lienzo: ficha de prevención para la familia o de dónde sale un dato. Va en <body> para imprimir. */
export function Modal({
    d,
    abierto,
    fon,
    cerrar,
}: {
    d: PanelDatos;
    abierto: Abierto;
    fon: Record<'open_meteo' | 'nasa_power', boolean>;
    cerrar: () => void;
}) {
    const ref = useRef<HTMLDivElement>(null);

    useEffect(() => {
        if (!abierto) return;
        ref.current?.querySelector<HTMLElement>('.btn')?.focus();
        const esc = (e: KeyboardEvent) => {
            if (e.key === 'Escape') cerrar();
        };
        document.addEventListener('keydown', esc);
        return () => document.removeEventListener('keydown', esc);
    }, [abierto, cerrar]);

    return createPortal(
        <div
            id="ficha"
            ref={ref}
            hidden={!abierto}
            onClick={(e) => {
                if (e.target === e.currentTarget) cerrar();
            }}
        >
            {abierto?.tipo === 'ficha' && <Ficha d={d} k={abierto.k} cerrar={cerrar} />}
            {abierto?.tipo === 'origen' && <OrigenDato d={d} f={abierto.f} fon={fon} cerrar={cerrar} />}
        </div>,
        document.body,
    );
}

function Ficha({ d, k, cerrar }: { d: PanelDatos; k: number; cerrar: () => void }) {
    const i = d.inm[k],
        f = d.fichas[i.t],
        z = d.zonas[i.z];
    return (
        <div className="hoja" role="dialog" aria-modal="true" aria-label="Ficha de prevención">
            <div className="hoja-acc">
                <button className="btn" onClick={() => print()}>
                    Imprimir
                </button>
                <button className="btn" onClick={cerrar}>
                    Cerrar
                </button>
            </div>
            <p className="et">Territorio Previene · Gestión del Riesgo</p>
            <h2>Ficha de prevención para tu familia</h2>
            <div className={`nivel-g niv-${i.n}`}>Riesgo {NOM[i.n].toUpperCase()}</div>
            <p>
                Vivienda <b>{i.id}</b> · {i.b} · {z.nom}. Amenaza principal: <b>{TIPO[i.t].toLowerCase()}</b>.
            </p>
            <p style={{ marginTop: 6 }}>
                Tu vivienda está priorizada para: <b>{MED[i.me]}</b>
                {i.mo ? ` (${i.mo.toLowerCase()})` : ''}. Un funcionario te visitará para explicarte los pasos.
            </p>
            {i.cl && (
                <p style={{ marginTop: 6 }}>
                    Consulta esta ficha en «Mi vivienda» con tu dirección (<b>{i.dir}</b>) y la clave de la visita{' '}
                    <b className="num">{i.cl}</b>.
                </p>
            )}
            <h3>Qué hacer antes</h3>
            <ul>
                {f.antes.map((x) => (
                    <li key={x}>{x}</li>
                ))}
            </ul>
            <h3>Durante la emergencia</h3>
            <ul>
                {f.durante.map((x) => (
                    <li key={x}>{x}</li>
                ))}
            </ul>
            <h3>Para recibir alertas</h3>
            <p>
                Autoriza en la visita que te enviemos avisos por WhatsApp, SMS o correo cuando la lluvia supere el
                umbral de tu zona{z.umbral ? ` (${z.umbral} mm en una hora)` : ''}.
            </p>
            <div className="linea123">Línea de emergencias 123</div>
        </div>
    );
}

function OrigenDato({
    d,
    f,
    fon,
    cerrar,
}: {
    d: PanelDatos;
    f: Fuente['id'];
    fon: Record<'open_meteo' | 'nasa_power', boolean>;
    cerrar: () => void;
}) {
    const x = d.cond.fuentes.find((y) => y.id === f);
    if (!x) return null;
    const e = f === 'sample' ? 'ok' : fon[f] ? x.estado : 'apagada';
    const txt = e === 'ok' ? '● Funcionando' : e === 'apagada' ? '○ Apagada' : '● ' + e;
    return (
        <div className="hoja" role="dialog" aria-modal="true" aria-label="De dónde sale este dato">
            <div className="hoja-acc">
                <button className="btn" onClick={cerrar}>
                    Cerrar
                </button>
            </div>
            <p className="et">¿De dónde sale este dato?</p>
            <h2>{x.nombre}</h2>
            <p className={`estado-f ${e === 'ok' ? 'ok' : 'off'}`}>
                {txt}
                {x.ultima_consulta && e === 'ok' ? ' · consultada ' + fecha(x.ultima_consulta) : ''}
            </p>
            <dl className="dl">
                <dt>Qué aporta</dt>
                <dd>{x.aporta}</dd>
                <dt>Dónde se usa</dt>
                <dd>{x.usado_en}</dd>
                <dt>Cada cuánto</dt>
                <dd>{x.frecuencia}</dd>
                <dt>Ojo</dt>
                <dd>{x.detalle}</dd>
                <dt>Si la apagas</dt>
                <dd>{SIAPAGAS[f]}</dd>
                <dt>Licencia</dt>
                <dd>{x.licencia}</dd>
                <dt>Cómo citarla</dt>
                <dd className="et">{x.cita}</dd>
            </dl>
            <p style={{ marginTop: 14 }}>
                <Link className="btn" href="/fuentes" onClick={cerrar}>
                    Ver todas las fuentes
                </Link>
            </p>
        </div>
    );
}
