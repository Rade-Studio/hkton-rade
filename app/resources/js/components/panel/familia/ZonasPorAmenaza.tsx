import { TIPO } from '../../../lib/panel';
import type { ZonaElegible } from '../../../lib/vivienda';
import type { TipoAmenaza } from '../../../types/panel';

const ORDEN: TipoAmenaza[] = ['inundacion', 'deslizamiento', 'incendio_forestal'];

const ICONO: Record<TipoAmenaza, string> = {
    inundacion:
        'M12 3s-5 5.6-5 9a5 5 0 0 0 10 0c0-3.4-5-9-5-9zM3 20c1.5 0 1.5-1 3-1s1.5 1 3 1 1.5-1 3-1 1.5 1 3 1 1.5-1 3-1 1.5 1 3 1',
    deslizamiento: 'M3 20h18L13 6l-3 5-2-2zM15 14l2 2M7 17l1.5-1.5',
    incendio_forestal:
        'M12 21a6 6 0 0 0 6-6c0-4-3-6-4-10-1.5 2-2 3.5-2 5-1-1-2-2-2-4-2 2-4 5-4 9a6 6 0 0 0 6 6zM12 21a2.5 2.5 0 0 1-2.5-2.5c0-1.5 1-2.5 2.5-4 1.5 1.5 2.5 2.5 2.5 4A2.5 2.5 0 0 1 12 21z',
};

export function IconoAmenaza({ tipo }: { tipo: TipoAmenaza }) {
    return (
        <span className={`ico-am am-${tipo}`} aria-hidden="true">
            <svg viewBox="0 0 24 24">
                <path d={ICONO[tipo]} />
            </svg>
        </span>
    );
}

/** Tarjetas de zona agrupadas por amenaza, con el % de viviendas en riesgo alto o crítico (dato público). */
export function ZonasPorAmenaza({
    zonas,
    message,
    elegir,
}: {
    zonas: ZonaElegible[];
    message: string;
    elegir: (zona: string) => void;
}) {
    return (
        <section className="zc-g" aria-labelledby="zc-titulo">
            <div>
                <h2 id="zc-titulo">Elige tu zona</h2>
                <p className="et" role="status">
                    {message}
                </p>
            </div>
            {ORDEN.map((tipo) => {
                const grupo = zonas.filter((z) => z.tipo === tipo);
                if (!grupo.length) return null;
                return (
                    <section key={tipo} className="zc-grupo" aria-labelledby={`zc-${tipo}`}>
                        <h3 id={`zc-${tipo}`}>
                            <IconoAmenaza tipo={tipo} />
                            {TIPO[tipo]} <span className="et">· {grupo.length}</span>
                        </h3>
                        <ul className="zc-lista">
                            {grupo.map((z) => (
                                <li key={z.id}>
                                    <button type="button" className="zc" onClick={() => elegir(z.id)}>
                                        <span className="zc-id num">{z.id}</span>
                                        <b>{z.nom}</b>
                                        <span className="zc-pca">
                                            <span className="num">{z.pca} %</span> en riesgo alto o crítico
                                        </span>
                                        <span className="barra">
                                            <span style={{ width: `${z.pca}%` }}></span>
                                        </span>
                                        <span className="zc-ir">Ver mi zona →</span>
                                    </button>
                                </li>
                            ))}
                        </ul>
                    </section>
                );
            })}
        </section>
    );
}
