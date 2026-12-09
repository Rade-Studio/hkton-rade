import { TIPO } from '../../../lib/panel';
import { useEstado } from '../estado';
import { MapaSvg, ZoomCtl } from '../MapaSvg';

/** Pestaña Consulta pública (fPubMapa y fPubTabla del lienzo): solo agregados por zona y barrio (S3). */
export default function Publico() {
    const { d, zona, setZona } = useEstado();
    const z = d.zonas[zona];
    return (
        <div className="a-pub">
            <section className="card mapa">
                <MapaSvg
                    zonas="coro"
                    etq
                    selz
                    label="Porcentaje de viviendas en riesgo alto o crítico por zona"
                    onZona={setZona}
                />
                <div className="leyenda">
                    <span>Viviendas en riesgo alto o crítico</span>
                    <span className="num">{Math.round(d.pca[0])} %</span>
                    <span className="grad"></span>
                    <span className="num">{Math.round(d.pca[1])} %</span>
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
