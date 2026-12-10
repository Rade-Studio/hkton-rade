import { Link } from '@inertiajs/react';
import { useState } from 'react';

import { ESPERADOS, fecha } from '../../../lib/datos';
import { fmt } from '../../../lib/panel';
import {
    activarVersion,
    conSample,
    leerArchivos,
    publicarVersion,
    revisar,
    useCarga,
    type Carga,
} from '../datos/carga';

/** Pestaña Cargar datos (fCargar del lienzo): subir → revisar → publicar, y versiones publicadas. */
export default function Cargar() {
    const [c, setC] = useCarga();
    const subir = async (files: File[]) => setC(await leerArchivos(c, files));

    return (
        <div className="pag scroll">
            <div>
                <h1>Cargar datos</h1>
                <p className="et" style={{ maxWidth: '76ch' }}>
                    Sube archivos nuevos (por ejemplo, después de un censo o de visitas de campo). La app los limpia, te
                    muestra qué corrigió y qué cambia, y solo cuando publicas pasan a usarse en el mapa, el plan y los
                    indicadores. <b>No hay que reiniciar el servidor</b> y siempre puedes volver a la versión anterior.
                </p>
                <Pasos p={c.paso} />
                {c.paso === 1 ? (
                    <Subir c={c} setC={setC} subir={subir} />
                ) : c.paso === 2 ? (
                    <Revisar c={c} setC={setC} />
                ) : (
                    <Publicado c={c} setC={setC} />
                )}
            </div>
        </div>
    );
}

function Pasos({ p }: { p: number }) {
    return (
        <ol className="pasos">
            {['Subir archivos', 'Revisar la limpieza', 'Publicar'].map((t, k) => (
                <li key={t} className={k + 1 === p ? 'act' : k + 1 < p ? 'hecho' : ''}>
                    <span>{k + 1 < p ? '✓' : k + 1}</span>
                    {t}
                </li>
            ))}
        </ol>
    );
}

/** Corre un pedido al servidor con el botón ocupado; el resultado reemplaza la carga. */
async function correr(c: Carga, setC: (c: Carga) => void, f: (c: Carga) => Promise<Carga>) {
    setC({ ...c, ocupado: true });
    let r: Carga;
    try {
        r = await f(c);
    } catch {
        r = { ...c, error: 'No se pudo conectar con el servidor. Intenta de nuevo.' };
    }
    setC({ ...r, ocupado: false });
}

function Subir({ c, setC, subir }: { c: Carga; setC: (c: Carga) => void; subir: (f: File[]) => void }) {
    const [encima, setEncima] = useState(false);
    const listos = ESPERADOS.filter((e) => e[2]).every((e) => c.arch[e[0]]?.ok);
    return (
        <>
            <div
                className={'drop' + (encima ? ' encima' : '')}
                onDragOver={(e) => {
                    e.preventDefault();
                    setEncima(true);
                }}
                onDragLeave={() => setEncima(false)}
                onDrop={(e) => {
                    e.preventDefault();
                    setEncima(false);
                    subir([...e.dataTransfer.files]);
                }}
            >
                <p>
                    <b>Arrastra aquí los archivos</b> o{' '}
                    <label className="btn prim">
                        elígelos
                        <input
                            type="file"
                            multiple
                            accept=".csv,.geojson,.json"
                            hidden
                            onChange={(e) => subir([...(e.target.files ?? [])])}
                        />
                    </label>
                </p>
                <p className="et">
                    CSV con coma y UTF-8, y GeoJSON en WGS84, con las mismas columnas que los archivos de muestra. Los
                    opcionales que no subas se mantienen de la versión actual.
                </p>
            </div>
            <table className="tb">
                <thead>
                    <tr>
                        <th>Archivo</th>
                        <th>Qué contiene</th>
                        <th></th>
                        <th>Estado</th>
                    </tr>
                </thead>
                <tbody>
                    {ESPERADOS.map(([n, desc, o]) => {
                        const a = c.arch[n];
                        return (
                            <tr key={n}>
                                <td className="nw">
                                    <b>{n}</b>
                                </td>
                                <td>{desc}</td>
                                <td>
                                    {o ? (
                                        <span className="pastilla niv-alto">Obligatorio</span>
                                    ) : (
                                        <span className="pastilla marca-q">Opcional</span>
                                    )}
                                </td>
                                <td>
                                    {a ? (
                                        a.ok ? (
                                            <>
                                                <span className="pastilla med-comunicar">Recibido</span>{' '}
                                                <span className="et num">
                                                    {a.nombre} · {fmt(a.n ?? 0)}
                                                </span>
                                            </>
                                        ) : (
                                            <span className="pastilla niv-critico">No se pudo leer</span>
                                        )
                                    ) : o ? (
                                        <span className="et">Falta</span>
                                    ) : (
                                        <span className="et">Se mantiene el actual</span>
                                    )}
                                </td>
                            </tr>
                        );
                    })}
                </tbody>
            </table>
            <p className="acciones">
                <button className="btn" onClick={() => setC(conSample(c))}>
                    Probar con los archivos de muestra
                </button>
                <button className="btn prim" disabled={!listos || c.ocupado} onClick={() => correr(c, setC, revisar)}>
                    Revisar →
                </button>
                {listos ? null : <span className="et">Faltan archivos obligatorios</span>}
                {c.error && <span className="et">{c.error}</span>}
            </p>
            <Versiones c={c} setC={setC} />
        </>
    );
}

function Revisar({ c, setC }: { c: Carga; setC: (c: Carga) => void }) {
    const r = c.rev!,
        cal = r.cal,
        nueva = r.nueva,
        u = r.en_uso;
    return (
        <>
            <div className="rev">
                {cal && (
                    <section className="card">
                        <h2 className="h">Lo que corrigió la limpieza</h2>
                        <p className="num" style={{ marginBottom: 8 }}>
                            <b>{cal.leidas}</b> filas leídas → <b>{cal.tot.inmuebles}</b> viviendas limpias ·{' '}
                            {fmt(cal.tot.hogares)} hogares · {fmt(cal.tot.personas)} personas
                        </p>
                        <ul className="corr">
                            {cal.reglas
                                .filter((r) => r.conteo)
                                .map((r) => (
                                    <li key={r.regla}>
                                        <span className="num g2">{r.conteo}</span>
                                        <span>
                                            <b>{r.titulo}</b>
                                            <br />
                                            <span className="et">{r.accion}</span>
                                        </span>
                                    </li>
                                ))}
                        </ul>
                        <p style={{ marginTop: 8 }}>
                            <Link href="/calidad" className="limpiar">
                                Ver el detalle con cada vivienda
                            </Link>
                        </p>
                    </section>
                )}
                <section className="card">
                    <h2 className="h">Qué cambia frente a la versión en uso (v{u.v})</h2>
                    <table className="tb">
                        <thead>
                            <tr>
                                <th></th>
                                <th>En uso</th>
                                <th>Nueva</th>
                            </tr>
                        </thead>
                        <tbody>
                            <Fila t="Viviendas" a={u.viviendas} b={nueva?.viviendas ?? '—'} />
                            <Fila t="Viviendas críticas" a={u.criticas} b={nueva?.criticas ?? '—'} />
                            <Fila t="Personas" a={fmt(u.personas)} b={nueva ? fmt(nueva.personas) : '—'} />
                            <Fila t="Zonas de amenaza" a={u.zonas} b={nueva?.zonas ?? '—'} />
                        </tbody>
                    </table>
                    {r.errores.length ? (
                        <ul>
                            {r.errores.map((e) => (
                                <li key={e} className="pastilla niv-critico">
                                    {e}
                                </li>
                            ))}
                        </ul>
                    ) : (
                        <p className="ok-pub">✓ Sin errores que impidan publicar</p>
                    )}
                    <p className="et">
                        Impiden publicar: un archivo obligatorio que falta, columnas que no coinciden o viviendas fuera
                        del territorio que no se pueden corregir.
                    </p>
                </section>
            </div>
            <p className="acciones">
                <button className="btn" onClick={() => setC({ ...c, paso: 1 })}>
                    ← Volver
                </button>
                <button
                    className="btn prim"
                    disabled={r.errores.length > 0 || c.ocupado}
                    onClick={() => correr(c, setC, publicarVersion)}
                >
                    Publicar como versión {Math.max(0, ...c.vers.map((x) => x.v)) + 1}
                </button>
                {c.error && <span className="et">{c.error}</span>}
            </p>
        </>
    );
}

function Fila({ t, a, b }: { t: string; a: number | string; b: number | string }) {
    return (
        <tr>
            <td>{t}</td>
            <td className="num">{a}</td>
            <td className="num">
                <b>{b}</b>
            </td>
        </tr>
    );
}

function Publicado({ c, setC }: { c: Carga; setC: (c: Carga) => void }) {
    const v = c.vers.find((x) => x.activa);
    return (
        <>
            <div className="publicado">
                <p className="g2">✓</p>
                <div>
                    <h2>Versión {v?.v} publicada</h2>
                    <p>
                        El mapa, el plan, los indicadores y Calidad de datos ya usan estos datos. No hizo falta
                        reiniciar el servidor.
                    </p>
                </div>
            </div>
            <p className="acciones">
                <Link className="btn prim" href="/mapa">
                    Ver el mapa
                </Link>
                <button className="btn" onClick={() => setC({ ...c, paso: 1 })}>
                    Cargar otros archivos
                </button>
            </p>
            <Versiones c={c} setC={setC} />
        </>
    );
}

function Versiones({ c, setC }: { c: Carga; setC: (c: Carga) => void }) {
    return (
        <>
            <h2 className="h" style={{ marginTop: 18 }}>
                Versiones publicadas
            </h2>
            <table className="tb">
                <thead>
                    <tr>
                        <th>Versión</th>
                        <th>Publicada</th>
                        <th>Origen</th>
                        <th>Viviendas</th>
                        <th>Críticos</th>
                        <th></th>
                    </tr>
                </thead>
                <tbody>
                    {c.vers
                        .slice()
                        .reverse()
                        .map((x) => (
                            <tr key={x.v}>
                                <td>
                                    <b>v{x.v}</b>
                                </td>
                                <td>{fecha(x.fecha)}</td>
                                <td>{x.nota}</td>
                                <td className="num">{x.inm}</td>
                                <td className="num">{x.crit}</td>
                                <td>
                                    {x.activa ? (
                                        <span className="pastilla med-comunicar">En uso</span>
                                    ) : (
                                        <button
                                            className="btn"
                                            disabled={c.ocupado}
                                            onClick={() => correr(c, setC, (k) => activarVersion(k, x.v))}
                                        >
                                            Volver a esta versión
                                        </button>
                                    )}
                                </td>
                            </tr>
                        ))}
                </tbody>
            </table>
        </>
    );
}

/** Hoja Cargar de la plancha: subir → revisar → publicar y las versiones, con el estilo de la plancha (S3). */
export function CargarHoja() {
    const [c, setC] = useCarga();
    const [encima, setEncima] = useState(false);
    const subir = async (files: File[]) => setC(await leerArchivos(c, files));
    const listos = ESPERADOS.filter((e) => e[2]).every((e) => c.arch[e[0]]?.ok);

    if (c.paso === 2 && c.rev) {
        const r = c.rev,
            u = r.en_uso,
            nueva = r.nueva;
        const fila = (t: string, a: number | string, b: number | string) => (
            <div className="regla pl-arch">
                <span>{t}</span>
                <span>
                    {a} → <b>{b}</b>
                </span>
            </div>
        );
        return (
            <>
                <p className="et">Qué cambia frente a la versión en uso (v{u.v})</p>
                {r.cal && (
                    <p className="pl-cal-tot" style={{ marginTop: 6 }}>
                        <b>{fmt(r.cal.leidas)}</b> filas leídas → <b>{fmt(r.cal.tot.inmuebles)}</b> inmuebles limpios
                    </p>
                )}
                {fila('Inmuebles', u.viviendas, nueva?.viviendas ?? '—')}
                {fila('Inmuebles críticos', u.criticas, nueva?.criticas ?? '—')}
                {fila('Personas', fmt(u.personas), nueva ? fmt(nueva.personas) : '—')}
                {fila('Zonas de amenaza', u.zonas, nueva?.zonas ?? '—')}
                {r.errores.length ? (
                    r.errores.map((e) => (
                        <p key={e} className="pl-error">
                            {e}
                        </p>
                    ))
                ) : (
                    <p className="pl-nota">Sin errores que impidan publicar.</p>
                )}
                <div className="pl-botones" style={{ marginTop: 12 }}>
                    <button type="button" className="sec" onClick={() => setC({ ...c, paso: 1 })}>
                        Volver
                    </button>
                    <button
                        type="button"
                        className="prim"
                        disabled={r.errores.length > 0 || c.ocupado}
                        onClick={() => correr(c, setC, publicarVersion)}
                    >
                        Publicar v{Math.max(0, ...c.vers.map((x) => x.v)) + 1}
                    </button>
                </div>
                {c.error && <p className="pl-error">{c.error}</p>}
            </>
        );
    }

    return (
        <>
            {c.paso === 3 && (
                <p className="pl-publicada" role="status">
                    Versión {c.vers.find((x) => x.activa)?.v} publicada: el mapa, el plan y los indicadores ya la usan.
                </p>
            )}
            <label
                htmlFor="archivos"
                className={'pl-drop' + (encima ? ' encima' : '')}
                onDragOver={(e) => {
                    e.preventDefault();
                    setEncima(true);
                }}
                onDragLeave={() => setEncima(false)}
                onDrop={(e) => {
                    e.preventDefault();
                    setEncima(false);
                    void subir([...e.dataTransfer.files]);
                }}
            >
                <svg
                    width="24"
                    height="24"
                    viewBox="0 0 24 24"
                    fill="none"
                    stroke="currentColor"
                    strokeWidth="1.8"
                    strokeLinecap="round"
                    strokeLinejoin="round"
                    aria-hidden="true"
                >
                    <path d="M12 16V4" />
                    <path d="M7 9l5-5 5 5" />
                    <path d="M4 20h16" />
                </svg>
                <span style={{ fontWeight: 600 }}>Arrastra o elige archivos</span>
                <input
                    id="archivos"
                    type="file"
                    multiple
                    accept=".csv,.geojson,.json"
                    onChange={(e) => subir([...(e.target.files ?? [])])}
                />
            </label>
            {ESPERADOS.map(([n, , o]) => {
                const a = c.arch[n];
                return (
                    <div key={n} className="regla pl-arch">
                        <span>{n}</span>
                        <span className={a && !a.ok ? 'pl-error' : undefined}>
                            {a
                                ? a.ok
                                    ? `Recibido · ${fmt(a.n ?? 0)}`
                                    : 'No se pudo leer'
                                : o
                                  ? 'Obligatorio'
                                  : 'Opcional'}
                        </span>
                    </div>
                );
            })}
            <div className="pl-botones regla" style={{ paddingTop: 12 }}>
                <button type="button" className="sec" onClick={() => setC(conSample(c))}>
                    Probar con la muestra
                </button>
                <button
                    type="button"
                    className="prim"
                    disabled={!listos || c.ocupado}
                    onClick={() => correr(c, setC, revisar)}
                >
                    Revisar
                </button>
            </div>
            {!listos && <p className="pl-nota">Faltan archivos obligatorios.</p>}
            {c.error && <p className="pl-error">{c.error}</p>}
            {c.vers.length > 0 && (
                <>
                    <p className="et" style={{ marginTop: 16 }}>
                        Versiones publicadas
                    </p>
                    {c.vers
                        .slice()
                        .reverse()
                        .map((x) => (
                            <div key={x.v} className="regla pl-version">
                                <span>
                                    <b>v{x.v}</b> · {fecha(x.fecha)}
                                    <span className="pl-suave">
                                        {x.nota} · {fmt(x.inm)} inmuebles · {fmt(x.crit)} críticos
                                    </span>
                                </span>
                                {x.activa ? (
                                    <span className="pl-en-uso">En uso</span>
                                ) : (
                                    <button
                                        type="button"
                                        className="sec"
                                        disabled={c.ocupado}
                                        onClick={() => correr(c, setC, (k) => activarVersion(k, x.v))}
                                    >
                                        Volver a esta
                                    </button>
                                )}
                            </div>
                        ))}
                </>
            )}
        </>
    );
}
