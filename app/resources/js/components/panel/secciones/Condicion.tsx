import { Link } from '@inertiajs/react';
import { Fragment, useMemo } from 'react';

import { AMZ, NIVC, RANK, consultado, fDia } from '../../../lib/clima';
import type { CondicionZona, Fuente, NivelClima } from '../../../types/panel';
import { EnviarAviso } from '../avisos/EnviarAviso';
import { LeyendaClima, PC } from '../clima/PC';
import { useClave, useEstado } from '../estado';
import { MapaBase, ZoomCtl } from '../MapaBase';
import { Origen } from '../Pastillas';

/** Pestaña Condición de hoy (layout `condicion` de L01): cabecera con fuentes, mapa por estado y zonas. */
export default function Condicion() {
    const zonas = useZonas();
    return (
        <div className="a-cond">
            <section className="card">
                <Cabecera />
            </section>
            <div className="a-cond-g">
                <section className="card mapa">
                    <MapaCond zonas={zonas} />
                </section>
                <section className="scroll cz-lista">
                    <Lista zonas={zonas} />
                </section>
            </div>
        </div>
    );
}

/** Hoja «Hoy» de la plancha: la cabecera y la lista, sin mapa propio (el mapa es el de la plancha). */
export function CondicionHoja() {
    const zonas = useZonas();
    return (
        <div className="hoja-cond">
            <Cabecera />
            <Lista zonas={zonas} />
        </div>
    );
}

/** Condición por zona con las fuentes encendidas, primero las de mayor nivel (condZonas del lienzo). */
export function useZonas(): CondicionZona[] {
    const { d } = useEstado();
    return (d.cond?.var?.[useClave()] ?? [])
        .slice()
        .sort((a, b) => RANK[b.nivel] - RANK[a.nivel] || a.id_zona.localeCompare(b.id_zona));
}

function Cabecera() {
    const { d, fon } = useEstado();
    const on = (['open_meteo', 'nasa_power'] as const).filter((f) => fon[f]);
    const consulta = (f: Fuente['id']) => d.cond.fuentes.find((x) => x.id === f)?.ultima_consulta;
    return (
        <>
            <h1>Condición de hoy</h1>
            <p className="et" style={{ maxWidth: '72ch' }}>
                Cómo están hoy los cauces, las laderas y las coberturas vegetales, y qué se espera los próximos días.
                Primero las zonas en alerta. <b>No cambia el puntaje ni el plan</b>: sirve para avisar y programar
                visitas.
            </p>
            <p className="cc-f">
                {on.length ? (
                    <>
                        <span className="et">Datos de</span>{' '}
                        {on.map((f, i) => (
                            <Fragment key={f}>
                                {i ? ' ' : ''}
                                <Origen f={f} extra={consultado(consulta(f))} />
                            </Fragment>
                        ))}
                    </>
                ) : (
                    <span className="pastilla marca-q">Fuentes externas apagadas</span>
                )}{' '}
                <Link href="/fuentes" className="limpiar">
                    Encender o apagar fuentes
                </Link>
            </p>
        </>
    );
}

function MapaCond({ zonas }: { zonas: CondicionZona[] }) {
    const { setZona } = useEstado();
    // memoizado por contenido: el mapa solo repinta si cambia algún nivel
    const clave = zonas.map((z) => `${z.id_zona}:${z.nivel}`).join();
    const niv = useMemo(() => {
        const n: Record<string, NivelClima> = {};
        zonas.forEach((z) => (n[z.id_zona] = z.nivel));
        return n;
        // eslint-disable-next-line react-hooks/exhaustive-deps
    }, [clave]);
    return (
        <>
            <MapaBase zonas="estado" niv={niv} etq label="Condición de hoy por zona" onZona={setZona} />
            <LeyendaClima />
            <ZoomCtl />
        </>
    );
}

function Lista({ zonas }: { zonas: CondicionZona[] }) {
    const { zona, setZona } = useEstado();
    const clave = useClave();
    return (
        <>
            {zonas.map((z) => (
                <article
                    key={z.id_zona}
                    className={'cz' + (zona === z.id_zona ? ' sel' : '')}
                    data-zona={z.id_zona}
                    onClick={(e) => {
                        if (!(e.target as Element).closest('.origen')) setZona(z.id_zona);
                    }}
                >
                    <header>
                        <div>
                            <p className="et">
                                {z.id_zona} · {AMZ[z.amenaza]}
                            </p>
                            <h2>{z.nombre_zona}</h2>
                        </div>
                        <PC n={z.nivel} t={z.etiqueta} />
                    </header>
                    <p>{z.resumen}</p>
                    {z.aviso && <p className="aviso">{z.aviso}</p>}
                    {z.motivos.length > 0 && (
                        <ul className="mot">
                            {z.motivos.map((m, i) => (
                                <li key={i} className={m.cumple ? 'si' : ''}>
                                    <span className="mk" aria-label={m.cumple ? 'se cumple' : 'no se cumple'}>
                                        {m.cumple ? '▲' : '·'}
                                    </span>
                                    <span>
                                        {m.texto}{' '}
                                        <Origen
                                            f={m.fuente as Fuente['id']}
                                            extra={
                                                m.fecha_dato
                                                    ? 'dato del ' +
                                                      m.fecha_dato.slice(8) +
                                                      '/' +
                                                      m.fecha_dato.slice(5, 7)
                                                    : ''
                                            }
                                        />
                                    </span>
                                </li>
                            ))}
                        </ul>
                    )}
                    {z.dias.length > 0 && (
                        <>
                            <p className="et" style={{ marginTop: 10 }}>
                                Próximos días
                            </p>
                            <ol className="dias">
                                {z.dias.map((x) => (
                                    <li key={x.fecha} className={`d-${x.nivel}`} title={x.texto}>
                                        <span>{fDia(x.fecha)}</span>
                                        <b>{NIVC[x.nivel]}</b>
                                    </li>
                                ))}
                            </ol>
                        </>
                    )}
                    {zona === z.id_zona && (
                        <EnviarAviso
                            zona={z.id_zona}
                            nivel={z.nivel === 'sin_datos' ? 'normal' : z.nivel}
                            motivo={z.resumen}
                            condicion={clave}
                        />
                    )}
                </article>
            ))}
        </>
    );
}
