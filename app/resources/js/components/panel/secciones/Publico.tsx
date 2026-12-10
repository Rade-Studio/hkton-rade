import { useMemo, useState } from 'react';

import { fecha } from '../../../lib/clima';
import { TIPO } from '../../../lib/panel';
import type { NivelClima } from '../../../types/panel';
import { LeyendaClima, PC } from '../clima/PC';
import { useClave, useEstado } from '../estado';
import { MapaBase, ZoomCtl } from '../MapaBase';

type Capa = 'riesgo' | 'clima' | 'calor';
const CAPAS: [Capa, string][] = [
    ['riesgo', 'Riesgo'],
    ['clima', 'Clima de hoy'],
    ['calor', 'Calor por barrio'],
];

/** Pestaña Consulta pública (fPubMapa y fPubTabla del lienzo): solo agregados por zona y barrio (S3). */
export default function Publico() {
    const { d, zona, setZona } = useEstado();
    const [capa, setCapa] = useState<Capa>('riesgo');
    const clave = useClave();
    const clima = useMemo(() => d.clima?.[clave] ?? {}, [d, clave]);
    const niv = useMemo(() => {
        const n: Record<string, NivelClima> = {};
        for (const [id, c] of Object.entries(clima)) n[id] = c.nivel;
        return n;
    }, [clima]);
    const z = d.zonas[zona];
    const cz = clima[zona];
    return (
        <div className="a-pub">
            <section className="card mapa">
                {/* sin puntos ni calor de viviendas: lo público es solo agregado (S3) */}
                <MapaBase
                    zonas={capa === 'clima' ? 'estado' : capa === 'riesgo' ? 'coro' : 'amenaza'}
                    niv={niv}
                    calorBarrios={capa === 'calor'}
                    etq
                    selz
                    label={
                        capa === 'clima'
                            ? 'Condición de hoy por zona'
                            : capa === 'calor'
                              ? 'Calor por barrio: porcentaje de viviendas en riesgo alto o crítico'
                              : 'Porcentaje de viviendas en riesgo alto o crítico por zona'
                    }
                    onZona={setZona}
                />
                {capa === 'clima' ? (
                    <LeyendaClima />
                ) : capa === 'calor' ? (
                    <div className="leyenda">
                        <span>Barrios con viviendas en riesgo alto o crítico</span>
                        <span className="et">menos</span>
                        <span className="grad-c"></span>
                        <span className="et">más</span>
                        <span className="et">· barrios de menos de 5 viviendas no se muestran</span>
                    </div>
                ) : (
                    <div className="leyenda">
                        <span>Viviendas en riesgo alto o crítico</span>
                        <span className="num">{Math.round(d.pca[0])} %</span>
                        <span className="grad"></span>
                        <span className="num">{Math.round(d.pca[1])} %</span>
                    </div>
                )}
                <div className="capa-tog" role="group" aria-label="Capa del mapa">
                    {CAPAS.map(([c, t]) => (
                        <button key={c} aria-pressed={capa === c} onClick={() => setCapa(c)}>
                            {t}
                        </button>
                    ))}
                </div>
                <ZoomCtl />
            </section>
            <aside className="card scroll">
                <p className="aviso-pub">● Solo datos agregados</p>
                {z && (
                    <>
                        <h2 style={{ marginTop: 12 }}>
                            {zona} · {z.nom}
                        </h2>
                        <p className="et">
                            {TIPO[z.tipo]} · {z.loc} · {z.inm} viviendas · <b className="num">{z.pca} %</b> en riesgo
                            alto o crítico
                        </p>
                        {capa === 'clima' && (
                            <>
                                <h3 className="sub">Condición de hoy</h3>
                                {cz ? (
                                    <>
                                        <PC n={cz.nivel} t={cz.etiqueta} />
                                        <p>{cz.motivo}</p>
                                        {fecha(cz.hora) && <p className="et">Actualizado {fecha(cz.hora)}</p>}
                                    </>
                                ) : (
                                    <p className="et">Sin datos de clima para esta zona.</p>
                                )}
                            </>
                        )}
                        <h3 className="sub">Qué hacer en esta zona</h3>
                        <ul style={{ margin: 0, paddingLeft: 18, display: 'grid', gap: 4 }}>
                            {d.fichas[z.tipo].antes.map((x) => (
                                <li key={x}>{x}</li>
                            ))}
                        </ul>
                    </>
                )}
                <h3 className="sub">Riesgo por barrio</h3>
                <table className="tb">
                    <thead>
                        <tr>
                            <th>Barrio</th>
                            <th>Zonas</th>
                            <th>Viviendas</th>
                            <th>En riesgo alto o crítico</th>
                        </tr>
                    </thead>
                    <tbody>
                        {d.barrios.map((b) => {
                            const oculto = b.n == null || b.n < 5;
                            return (
                                <tr key={b.b} onClick={() => setZona(b.z[0])}>
                                    <td>
                                        <b>{b.b}</b>
                                    </td>
                                    <td className="nw">{b.z.join(', ')}</td>
                                    <td className="num">{oculto ? '—' : b.n}</td>
                                    <td className="num">
                                        {oculto ? (
                                            <span className="et">Dato protegido (menos de 5)</span>
                                        ) : (
                                            b.pca + ' %'
                                        )}
                                    </td>
                                </tr>
                            );
                        })}
                    </tbody>
                </table>
                <p className="et" style={{ marginTop: 10 }}>
                    No se muestran viviendas, hogares ni personas individuales. Grupos de menos de 5 viviendas se
                    ocultan.
                </p>
            </aside>
        </div>
    );
}
