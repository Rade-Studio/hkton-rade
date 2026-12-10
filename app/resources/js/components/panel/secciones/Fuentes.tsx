import { useState } from 'react';

import { SIAPAGAS, fecha, txtEstado } from '../../../lib/datos';
import type { Fuente } from '../../../types/panel';
import { useEstado } from '../estado';

/** Pestaña Fuentes de datos (fFuentes del lienzo): qué aporta cada fuente y el interruptor de las de clima. */
export default function Fuentes() {
    const { d, fon, setFon } = useEstado();
    return (
        <div className="pag scroll">
            <h1>Fuentes de datos</h1>
            <div>
                <p className="et" style={{ maxWidth: '72ch', marginBottom: 14 }}>
                    Cada número de la app viene de una de estas fuentes. Si apagas una, la app sigue funcionando y avisa
                    qué deja de calcular. Junto a cada dato verás{' '}
                    <span className="origen" style={{ pointerEvents: 'none' }}>
                        <span aria-hidden="true">ⓘ</span> su fuente
                    </span>
                    : tócalo para saber de dónde sale.
                </p>
                <div className="fu-grid">
                    {d.cond.fuentes.map((x) => {
                        const on = x.id === 'sample' || fon[x.id],
                            e = x.id === 'sample' ? 'ok' : on ? x.estado : 'apagada';
                        return (
                            <article key={x.id} className={'fu' + (on ? '' : ' apagada')}>
                                <header>
                                    <h2>{x.nombre}</h2>
                                    {x.se_puede_apagar && x.id !== 'sample' ? (
                                        <button
                                            className="switch"
                                            role="switch"
                                            aria-checked={on}
                                            aria-label={`Encender o apagar ${x.nombre}`}
                                            onClick={() => setFon({ ...fon, [x.id]: !on })}
                                        >
                                            <span></span>
                                        </button>
                                    ) : (
                                        <span className="et">Siempre encendida</span>
                                    )}
                                </header>
                                <p className={`estado-f ${e === 'ok' ? 'ok' : 'off'}`}>
                                    {txtEstado(e)}
                                    {x.ultima_consulta && on ? ' · consultada ' + fecha(x.ultima_consulta) : ''}
                                </p>
                                <DlFuente x={x} />
                            </article>
                        );
                    })}
                </div>
            </div>
        </div>
    );
}

/** dlFuente del lienzo: la misma ficha que muestra «¿De dónde sale este dato?». */
export function DlFuente({ x }: { x: Fuente }) {
    return (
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
            <dd>{SIAPAGAS[x.id]}</dd>
            <dt>Licencia</dt>
            <dd>{x.licencia}</dd>
            <dt>Cómo citarla</dt>
            <dd className="et">{x.cita}</dd>
        </dl>
    );
}

/** Hoja Fuentes de la plancha: nombre, qué aporta y licencia; el interruptor y la ficha completa al tocarla (S3). */
export function FuentesHoja() {
    const { d, fon, setFon } = useEstado();
    const [abierta, setAbierta] = useState<string | null>(null);
    return (
        <>
            {d.cond.fuentes.map((x) => {
                const on = x.id === 'sample' || fon[x.id];
                const ab = abierta === x.id;
                return (
                    <div key={x.id} className={'regla pl-fuente' + (on ? '' : ' apagada')}>
                        <div className="pl-fuente-cab">
                            <button
                                type="button"
                                className="pl-fuente-nom"
                                aria-expanded={ab}
                                onClick={() => setAbierta(ab ? null : x.id)}
                            >
                                {x.nombre}
                            </button>
                            {x.se_puede_apagar && x.id !== 'sample' && (
                                <button
                                    type="button"
                                    className="pl-switch"
                                    role="switch"
                                    aria-checked={on}
                                    aria-label={`Encender o apagar ${x.nombre}`}
                                    onClick={() => setFon({ ...fon, [x.id]: !on })}
                                >
                                    <span />
                                </button>
                            )}
                        </div>
                        <p className="pl-fuente-ap">{x.aporta}</p>
                        <p className="pl-fuente-lic">{x.licencia}</p>
                        {ab && (
                            <div className="pl-cal-det">
                                <p className="pl-suave">
                                    {txtEstado(on ? x.estado : 'apagada')}
                                    {x.ultima_consulta && on ? ' · consultada ' + fecha(x.ultima_consulta) : ''}
                                </p>
                                <DlFuente x={x} />
                            </div>
                        )}
                    </div>
                );
            })}
        </>
    );
}
