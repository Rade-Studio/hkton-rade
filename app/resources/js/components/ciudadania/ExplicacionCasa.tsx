import '../../../css/explicaciones.css';

import {
    explicacionVivienda,
    type ExplicacionVivienda,
    MARCA_IA_EXPLICACION,
    urlSegura,
} from '../../lib/explicaciones';

/** «Explícamelo» en «Mi vivienda» (S9, S11). Todo el texto del servidor va como texto, nunca como HTML. */
export function ExplicacionCasa({ e }: { e: ExplicacionVivienda }) {
    return (
        <section className="exp-casa" aria-labelledby="exp-casa-titulo">
            <h3 id="exp-casa-titulo" className="exp-casa-titulo">
                Explícamelo
            </h3>
            <p className="exp-casa-texto">{e.resumen}</p>
            {e.por_que.length > 0 && (
                <>
                    <h4 className="exp-casa-sub">Por qué</h4>
                    <ul className="exp-casa-items">
                        {e.por_que.map((t, i) => (
                            <li key={i}>{t}</li>
                        ))}
                    </ul>
                </>
            )}
            {e.acciones.length > 0 && (
                <>
                    <h4 className="exp-casa-sub">Qué puedes hacer</h4>
                    <ul className="exp-casa-items">
                        {e.acciones.map((a, i) => {
                            const u = urlSegura(a.url);
                            return (
                                <li key={i}>
                                    {a.texto}{' '}
                                    <span className="exp-casa-fuente">
                                        Fuente:{' '}
                                        {u ? (
                                            <a href={u} target="_blank" rel="noopener noreferrer">
                                                {a.fuente || 'ver fuente'}
                                            </a>
                                        ) : (
                                            a.fuente
                                        )}
                                    </span>
                                </li>
                            );
                        })}
                    </ul>
                </>
            )}
            {e.con_ia && <p className="exp-casa-marca">{MARCA_IA_EXPLICACION}</p>}
        </section>
    );
}

/** Lee `explicacion` de la respuesta de `POST /api/vivienda`; sin ella no muestra nada. */
export function ExplicacionDeCasa({ r }: { r: object }) {
    const e = explicacionVivienda((r as { explicacion?: unknown }).explicacion);
    return e ? <ExplicacionCasa e={e} /> : null;
}
