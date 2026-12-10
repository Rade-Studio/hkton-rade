import { Link } from '@inertiajs/react';
import { Fragment } from 'react';

import { AMZ, NIVC, RANK, fDia, fecha } from '../../../lib/clima';
import type { CondicionZona, Fuente, NivelClima } from '../../../types/panel';
import { EnviarAviso } from '../avisos/EnviarAviso';
import { LeyendaClima, PC } from '../clima/PC';
import { useEstado } from '../estado';
import { MapaSvg, ZoomCtl } from '../MapaSvg';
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

/** Condición por zona con las fuentes encendidas, primero las de mayor nivel (condZonas del lienzo). */
function useZonas(): CondicionZona[] {
    const { d } = useEstado();
    return d.cond.var[useClave()]
        .slice()
        .sort((a, b) => RANK[b.nivel] - RANK[a.nivel] || a.id_zona.localeCompare(b.id_zona));
}

/** Variante de Condición de hoy según las fuentes encendidas: '11', '01', '10' o '00'. */
function useClave(): string {
    const { fon } = useEstado();
    return (fon.open_meteo ? '1' : '0') + (fon.nasa_power ? '1' : '0');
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
                                <Origen f={f} extra={'consultado ' + fecha(consulta(f) ?? '')} />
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
    const niv: Record<string, NivelClima> = {};
    zonas.forEach((z) => (niv[z.id_zona] = z.nivel));
    return (
        <>
            <MapaSvg zonas="estado" niv={niv} etq label="Condición de hoy por zona" onZona={setZona} />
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
