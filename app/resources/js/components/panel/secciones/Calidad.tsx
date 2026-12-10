import { router } from '@inertiajs/react';
import { useMemo, useState } from 'react';

import { SIN_FILTROS, fmt } from '../../../lib/panel';
import { useEstado } from '../estado';

/** Pestaña Calidad de datos (fCalidad del lienzo): lo que corrigió la limpieza en la versión en uso. */
export default function Calidad() {
    const { d, setSel, setF } = useEstado();
    const idx = useMemo(() => new Map(d.inm.map((i, k) => [i.id, k])), [d.inm]);
    const c = d.cal,
        t = c.tot;
    const ir = (k: number) => {
        setSel(k);
        setF(SIN_FILTROS);
        router.visit('/mapa');
    };

    return (
        <div className="pag">
            <h1>Calidad de datos</h1>
            <p className="et" style={{ maxWidth: '76ch' }}>
                Lo que corrigió la limpieza en la versión en uso. Se genera solo con cada carga de archivos: así el
                equipo sabe qué datos se arreglaron, cuáles se rellenaron y qué viviendas hay que verificar en campo.
                Pulsa un código para verlo en el mapa.
            </p>
            <div>
                <div className="cal-tot">
                    <div>
                        <p className="et">Filas leídas</p>
                        <p className="g num">{c.leidas}</p>
                    </div>
                    <span className="flecha" style={{ fontSize: 24 }}>
                        →
                    </span>
                    <div>
                        <p className="et">Inmuebles limpios</p>
                        <p className="g num">{t.inmuebles}</p>
                    </div>
                    <p className="et num">
                        {fmt(t.hogares)} hogares · {fmt(t.personas)} personas · {t.menores_5} menores de 5 ·{' '}
                        {t.adultos_mayores} adultos mayores · {t.personas_discapacidad} con discapacidad
                    </p>
                </div>
                <div className="cal-grid">
                    {c.reglas.map((r) => (
                        <article key={r.regla} className={'cal' + (r.conteo ? '' : ' cero')}>
                            <p className="g num">{r.conteo}</p>
                            <h3>
                                {r.titulo} {r.nueva && <span className="pastilla nueva">No anunciado</span>}
                            </h3>
                            <p>{r.descripcion}</p>
                            <p className="et">{r.accion}</p>
                            {r.ids.length > 0 && (
                                <p className="ids">
                                    {r.ids.slice(0, 8).map((id) => {
                                        const k = idx.get(id);
                                        return k != null ? (
                                            <button
                                                key={id}
                                                className="chip-id num"
                                                title="Ver en el mapa"
                                                onClick={() => ir(k)}
                                            >
                                                {id}
                                            </button>
                                        ) : (
                                            <span key={id} className="chip-id num">
                                                {id}
                                            </span>
                                        );
                                    })}
                                    {r.ids.length > 8 && <span className="et">y {r.ids.length - 8} más</span>}
                                </p>
                            )}
                        </article>
                    ))}
                </div>
            </div>
        </div>
    );
}

/** Hoja Calidad de la plancha: filas leídas → limpias y cada regla con su conteo; al tocarla, su detalle (S3). */
export function CalidadHoja({ elegirInm }: { elegirInm: (k: number) => void }) {
    const { d } = useEstado();
    const idx = useMemo(() => new Map(d.inm.map((i, k) => [i.id, k])), [d.inm]);
    const [abierta, setAbierta] = useState<string | null>(null);
    const c = d.cal;
    return (
        <>
            <p className="pl-cal-tot">
                <b>{fmt(c.leidas)}</b> filas leídas → <b>{fmt(c.tot.inmuebles)}</b> inmuebles limpios
            </p>
            {c.reglas.map((r) => {
                const ab = abierta === r.regla;
                return (
                    <div key={r.regla} className="regla">
                        <button
                            type="button"
                            className="pl-cal-fila"
                            aria-expanded={ab}
                            onClick={() => setAbierta(ab ? null : r.regla)}
                        >
                            <span>{r.titulo}</span>
                            {r.nueva && <span className="marca">No anunciado</span>}
                            <b>{r.conteo}</b>
                        </button>
                        {ab && (
                            <div className="pl-cal-det">
                                <p>{r.descripcion}</p>
                                <p className="pl-suave">{r.accion}</p>
                                {r.ids.length > 0 && (
                                    <div className="pl-marcas">
                                        {r.ids.slice(0, 12).map((id) => {
                                            const k = idx.get(id);
                                            return k != null ? (
                                                <button
                                                    key={id}
                                                    type="button"
                                                    className="pl-chip"
                                                    title="Ver en el mapa"
                                                    onClick={() => elegirInm(k)}
                                                >
                                                    {id}
                                                </button>
                                            ) : (
                                                <span key={id} className="pl-chip">
                                                    {id}
                                                </span>
                                            );
                                        })}
                                        {r.ids.length > 12 && (
                                            <span className="pl-suave">y {r.ids.length - 12} más</span>
                                        )}
                                    </div>
                                )}
                            </div>
                        )}
                    </div>
                );
            })}
        </>
    );
}
