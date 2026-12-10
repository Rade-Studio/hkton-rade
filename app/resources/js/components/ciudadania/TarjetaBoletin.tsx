import '../../../css/boletines.css';

import { boletinPublico, MARCA_IA, urlSegura, type BoletinPublico } from '../../lib/boletines';

type Contenido = Pick<BoletinPublico, 'titulo' | 'resumen' | 'que_haremos' | 'acciones' | 'cuando_llamar'>;

const dia = (s: string) => {
    const d = new Date(s);
    return Number.isNaN(d.getTime())
        ? s
        : d.toLocaleDateString('es-CO', { dateStyle: 'long', timeZone: 'America/Bogota' });
};

/** Boletín como lo ve la comunidad (S12). Todo el texto del servidor va como texto, nunca como HTML. */
export function TarjetaBoletin({
    b,
    publicadoEn,
    conIa,
    className = '',
}: {
    b: Contenido;
    publicadoEn?: string | null;
    conIa?: boolean;
    className?: string;
}) {
    return (
        <article className={`bol-tarjeta ${className}`} aria-label={`Boletín: ${b.titulo}`}>
            <p className="bol-cinta">Boletín de la zona</p>
            <h3 className="bol-titulo">{b.titulo}</h3>
            <p className="bol-texto">{b.resumen}</p>
            {b.que_haremos.length > 0 && (
                <>
                    <h4 className="bol-sub">Qué haremos</h4>
                    <ul className="bol-items">
                        {b.que_haremos.map((t, i) => (
                            <li key={i}>{t}</li>
                        ))}
                    </ul>
                </>
            )}
            {b.acciones.length > 0 && (
                <>
                    <h4 className="bol-sub">Qué hacer mientras</h4>
                    <ul className="bol-items">
                        {b.acciones.map((a, i) => {
                            const u = urlSegura(a.url);
                            return (
                                <li key={i}>
                                    {a.texto}{' '}
                                    <span className="bol-fuente">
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
            {b.cuando_llamar && (
                <>
                    <h4 className="bol-sub">Cuándo llamar</h4>
                    <p className="bol-texto">{b.cuando_llamar}</p>
                </>
            )}
            {(publicadoEn || conIa) && (
                <p className="bol-pie">
                    {publicadoEn && <span>Publicado el {dia(publicadoEn)}</span>}
                    {conIa && <span className="bol-marca-ia">{MARCA_IA}</span>}
                </p>
            )}
        </article>
    );
}

/** Tarjeta pública de `zonas[id].boletin`; sin boletín no muestra nada. */
export function BoletinZona({ boletin, className }: { boletin: BoletinPublico | undefined; className?: string }) {
    const b = boletinPublico(boletin);
    if (!b) return null;
    return <TarjetaBoletin b={b} publicadoEn={b.publicado_en} conIa={b.con_ia} className={className} />;
}
