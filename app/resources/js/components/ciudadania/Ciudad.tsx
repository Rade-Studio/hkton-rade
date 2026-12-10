import { useEffect, useMemo, useState, type ReactNode } from 'react';

import { limites } from '../../lib/mapa';
import { acercar, volarA, zoomAjuste } from '../../lib/plancha/capas';
import type { NivelClima, PanelDatos } from '../../types/panel';
import { useClave, useEstado } from '../panel/estado';
import { MapaBase } from '../panel/MapaBase';
import { CLIMA, CLN, GRIS, NIV, NOMF, TINTA, conteo, nivelZona, ordenRiesgo } from './comun';
import DecisionesEstadoZona from '../plancha/DecisionesPublico';

/** «La ciudad hoy» (captura 28): tabla de zonas, aviso de clima y el plano (MapLibre con el aspecto de la plancha, S2). */
export function Ciudad({
    d,
    zona,
    elegir,
    volver,
}: {
    d: PanelDatos;
    zona: string | null;
    elegir: (z: string) => void;
    volver: ReactNode;
}) {
    const { setZona, mapas } = useEstado();
    const clave = useClave();
    const [modo, setModo] = useState<'riesgo' | 'clima'>('riesgo');
    const clima = useMemo(() => d.clima?.[clave] ?? {}, [d, clave]);
    const orden = ordenRiesgo(d);
    const nivClima = (id: string): NivelClima => clima[id]?.nivel ?? 'sin_datos';
    const niv = useMemo(() => {
        const n: Record<string, NivelClima> = {};
        for (const id of Object.keys(d.zonas)) n[id] = clima[id]?.nivel ?? 'sin_datos';
        return n;
    }, [d, clima]);
    const calorZonas = useMemo(() => {
        const c: Record<string, number> = {};
        for (const [id, z] of Object.entries(d.zonas)) if (typeof z.mp === 'number') c[id] = z.mp;
        return c;
    }, [d]);
    const alerta = orden.filter((id) => nivClima(id) === 'alerta').length;
    const atencion = orden.filter((id) => nivClima(id) === 'atencion').length;
    const aviso = orden.find((id) => nivClima(id) !== 'normal');
    const zonaSi = (n: number) => n + (n === 1 ? ' zona está' : ' zonas están');
    const resumen =
        alerta + atencion === 0
            ? `Hoy las ${orden.length} zonas están en condición normal. La tabla sigue el orden en que la alcaldía las atiende.`
            : 'Hoy ' +
              (alerta ? zonaSi(alerta) + ' en alerta' : '') +
              (alerta && atencion ? ' y ' : '') +
              (atencion ? zonaSi(atencion) + ' en atención' : '') +
              '; las demás están en condición normal. La tabla sigue el orden en que la alcaldía las atiende.';

    useEffect(() => {
        if (zona) setZona(zona);
    }, [zona, setZona]);

    const mapa = () => mapas.current.values().next().value;
    const pick = (id: string) => {
        elegir(id);
        const m = mapa();
        const cs = (d.zonas[id].geo?.features ?? []).flatMap((f) =>
            f.geometry.type === 'Polygon' ? f.geometry.coordinates[0] : [],
        );
        const b = limites(d);
        if (m && cs.length)
            volarA(
                m,
                {
                    lon: cs.reduce((s, c) => s + c[0], 0) / cs.length,
                    lat: cs.reduce((s, c) => s + c[1], 0) / cs.length,
                },
                2,
                0,
                b ? zoomAjuste(m, b, 28) : undefined,
            );
    };

    return (
        <section className="civ-pant" aria-labelledby="t-ciudad">
            {volver}
            <h1 id="t-ciudad">La ciudad hoy</h1>
            <p className="civ-lead">{resumen}</p>
            {aviso && (
                <div className="civ-aviso" style={{ borderColor: CLIMA[nivClima(aviso)] }}>
                    <div className="civ-e" style={{ background: CLIMA[nivClima(aviso)] }}>
                        {CLN[nivClima(aviso)]}
                    </div>
                    <p>
                        <b>{d.zonas[aviso].nom}.</b> {clima[aviso]?.motivo ?? 'Sin datos de clima para esta zona.'}
                    </p>
                </div>
            )}
            <div className="civ-ciudad" role="table" aria-label="Riesgo y clima de hoy por zona">
                <div className="civ-fz civ-cab" role="row">
                    <span role="columnheader">Zona, en orden de atención</span>
                    <span role="columnheader">Riesgo</span>
                    <span role="columnheader">Clima hoy</span>
                </div>
                {orden.map((id, i) => {
                    const z = d.zonas[id];
                    const n = nivelZona(d, z);
                    const c = nivClima(id);
                    return (
                        <div className={'civ-fz' + (id === zona ? ' civ-tuya' : '')} role="row" key={id}>
                            <span className="civ-zn" role="cell">
                                {i + 1}. {z.nom}
                                {id === zona && <span className="civ-tu">Tu zona</span>}
                                <DecisionesEstadoZona estado={z.estado} />
                                <span className="civ-zl">{z.loc}</span>
                            </span>
                            <span
                                className="civ-pastilla"
                                role="cell"
                                style={{
                                    justifySelf: 'start',
                                    background: n ? NIV[n] : GRIS,
                                    color: n ? TINTA[n] : '#fff',
                                }}
                            >
                                {n ? NOMF[n] : 'Sin dato'}
                            </span>
                            <span
                                className="civ-borde civ-cl"
                                role="cell"
                                style={{ borderColor: CLIMA[c], color: CLIMA[c] }}
                            >
                                {CLN[c]}
                            </span>
                        </div>
                    );
                })}
            </div>

            <h2 style={{ marginTop: 56 }}>El mapa</h2>
            <p className="civ-suave" style={{ margin: '10px 0 0', maxWidth: '36em', fontSize: 17, lineHeight: 1.55 }}>
                Las {orden.length} zonas sobre el plano de Barranquilla. Arrastra para moverte y usa la rueda o los
                botones para acercarte.
            </p>
            <div className="civ-segs" role="group" aria-label="Qué mostrar en el mapa" style={{ maxWidth: 300 }}>
                <button
                    className={'civ-seg' + (modo === 'riesgo' ? ' civ-on' : '')}
                    aria-pressed={modo === 'riesgo'}
                    onClick={() => setModo('riesgo')}
                >
                    Riesgo
                </button>
                <button
                    className={'civ-seg' + (modo === 'clima' ? ' civ-on' : '')}
                    aria-pressed={modo === 'clima'}
                    onClick={() => setModo('clima')}
                >
                    Clima hoy
                </button>
            </div>
            <div className="civ-plano">
                <MapaBase
                    estilo="plancha"
                    modo={modo}
                    climaZona={niv}
                    calorZonas={calorZonas}
                    label={`Plano de Barranquilla con ${modo === 'clima' ? 'el clima' : 'el riesgo'} de las ${orden.length} zonas`}
                    zonas={modo === 'clima' ? 'estado' : 'amenaza'}
                    niv={modo === 'clima' ? niv : undefined}
                    selz={!!zona}
                    onZona={pick}
                />
                <div className="civ-zoom" role="group" aria-label="Acercar o alejar el mapa">
                    <button
                        aria-label="Alejar"
                        onClick={() => {
                            const m = mapa();
                            if (m) acercar(m, -1);
                        }}
                    >
                        <svg width="16" height="16" viewBox="0 0 16 16" aria-hidden="true">
                            <path d="M3 8h10" stroke="currentColor" strokeWidth="1.8" />
                        </svg>
                    </button>
                    <button
                        aria-label="Acercar"
                        onClick={() => {
                            const m = mapa();
                            if (m) acercar(m, 1);
                        }}
                    >
                        <svg width="16" height="16" viewBox="0 0 16 16" aria-hidden="true">
                            <path d="M3 8h10M8 3v10" stroke="currentColor" strokeWidth="1.8" />
                        </svg>
                    </button>
                    <button
                        aria-label="Ver toda la ciudad"
                        onClick={() => {
                            const m = mapa(),
                                b = limites(d);
                            if (m && b) m.fitBounds(b, { padding: 28 });
                        }}
                    >
                        <svg
                            width="16"
                            height="16"
                            viewBox="0 0 16 16"
                            fill="none"
                            stroke="currentColor"
                            strokeWidth="1.6"
                            aria-hidden="true"
                        >
                            <path d="M2 6V2h4M10 2h4v4M14 10v4h-4M6 14H2v-4" />
                        </svg>
                    </button>
                </div>
            </div>
            {modo === 'riesgo' ? (
                <div className="civ-leyenda">
                    <span>
                        <svg width="28" height="16" aria-hidden="true">
                            <defs>
                                <pattern
                                    id="l-alta"
                                    width="5"
                                    height="5"
                                    patternUnits="userSpaceOnUse"
                                    patternTransform="rotate(45)"
                                >
                                    <line x1="0" y1="0" x2="0" y2="5" stroke="#a61b1b" strokeWidth="1.4" />
                                </pattern>
                            </defs>
                            <rect x="0.5" y="0.5" width="27" height="15" fill="url(#l-alta)" stroke="#a61b1b" />
                        </svg>
                        Amenaza alta
                    </span>
                    <span>
                        <svg width="28" height="16" aria-hidden="true">
                            <defs>
                                <pattern
                                    id="l-media"
                                    width="6"
                                    height="6"
                                    patternUnits="userSpaceOnUse"
                                    patternTransform="rotate(-45)"
                                >
                                    <line x1="0" y1="0" x2="0" y2="6" stroke="#dd5a12" strokeWidth="1.1" />
                                </pattern>
                            </defs>
                            <rect
                                x="0.5"
                                y="0.5"
                                width="27"
                                height="15"
                                fill="url(#l-media)"
                                stroke="#dd5a12"
                                strokeDasharray="3 2"
                            />
                        </svg>
                        Amenaza media
                    </span>
                    <span>
                        <svg width="28" height="16" aria-hidden="true">
                            <path d="M1 12C8 4 18 14 27 5" fill="none" stroke="#2b6f8e" strokeWidth="2" />
                        </svg>
                        Cauce
                    </span>
                    <span>
                        Riesgo de la zona: menor
                        <span
                            style={{
                                width: 90,
                                height: 8,
                                background: 'linear-gradient(90deg,#5ea86a,#e2c45c,#ec8a3c,#cf342e)',
                            }}
                        />
                        mayor
                    </span>
                </div>
            ) : (
                <div className="civ-leyenda">
                    {(['normal', 'atencion', 'alerta'] as const).map((n) => (
                        <span key={n}>
                            <span style={{ width: 16, height: 10, border: `2px solid ${CLIMA[n]}` }} />
                            {CLN[n]}
                        </span>
                    ))}
                </div>
            )}

            <h2 style={{ marginTop: 56 }}>Riesgo por barrio</h2>
            <p className="civ-suave" style={{ margin: '10px 0 0', maxWidth: '36em', fontSize: 17, lineHeight: 1.55 }}>
                Porcentaje de viviendas en riesgo alto o crítico. Los barrios con menos de 5 viviendas no se muestran.
            </p>
            <div className="civ-ciudad civ-barrios" role="table" aria-label="Riesgo por barrio">
                <div className="civ-fz civ-cab" role="row">
                    <span role="columnheader">Barrio</span>
                    <span role="columnheader">Viviendas</span>
                    <span role="columnheader">Alto o crítico</span>
                </div>
                {d.barrios.map((b) => {
                    const oculto = b.n == null || b.n < 5;
                    return (
                        <div className="civ-fz" role="row" key={b.b}>
                            <span className="civ-zn" role="cell">
                                {b.b}
                                <span className="civ-zl">{b.z.map((id) => d.zonas[id]?.nom ?? id).join(' · ')}</span>
                            </span>
                            <span role="cell">{oculto ? '—' : conteo(b.n!)}</span>
                            <span role="cell" className="civ-cl">
                                {oculto || b.pca == null ? 'Dato protegido' : `${b.pca} %`}
                            </span>
                        </div>
                    );
                })}
            </div>
        </section>
    );
}
