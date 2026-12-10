import { Fragment, useEffect, useMemo, useState, type ReactNode } from 'react';

import {
    ENTRADA_API,
    MANUAL_INICIAL,
    PRESETS,
    RANK,
    consultado,
    cuerpoManual,
    fh,
    xsrf,
    type Entrada,
    type FilaEscenario,
    type Manual,
    type SerieEscenario,
} from '../../../lib/clima';
import { TIPO, fmt } from '../../../lib/panel';
import type { NivelClima, PanelDatos } from '../../../types/panel';
import { EnviarAviso } from '../avisos/EnviarAviso';
import { LeyendaClima, PC } from '../clima/PC';
import { Timeline, type DatosTimeline } from '../clima/Timeline';
import { useEstado } from '../estado';
import { MapaBase, ZoomCtl } from '../MapaBase';
import { Origen } from '../Pastillas';

type Reproducible = Exclude<Entrada, 'manual'>;

/**
 * Pestaña Escenarios (layout `escenarios` de L01): entrada, resumen, mapa y tabla.
 * La regla la aplica el servidor (`clima::escenario::simular`); aquí solo se elige la hora y se muestra.
 */
export default function Escenarios({ hoja = false }: { hoja?: boolean }) {
    const { d, fon } = useEstado();
    const S = d.cond.serie;
    const [elegida, setEnt] = useState<Entrada>('est');
    const ent: Entrada = elegida === 'pron' && !fon.open_meteo ? 'est' : elegida;
    const [pos, setPos] = useState<Record<Reproducible, number>>({ est: d.h0, hist: S.ahora, pron: 0 });
    const [man, setMan] = useState<Manual>(MANUAL_INICIAL);
    const [reproduciendo, setReproduciendo] = useState(false);
    const serie = useSerie(ent, fon);
    const manual = useManual(ent === 'manual' ? man : null);

    const t = ent === 'manual' ? null : tlDatos(d, ent);
    const n = t?.n ?? 0;

    useEffect(() => {
        if (!reproduciendo || ent === 'manual') return;
        const paso = matchMedia('(prefers-reduced-motion: reduce)').matches ? 6 : 1;
        const id = setInterval(() => setPos((p) => ({ ...p, [ent]: (p[ent] + paso) % n })), 110);
        return () => clearInterval(id);
    }, [reproduciendo, ent, n]);

    const elegir = (e: Entrada) => {
        setReproduciendo(false);
        setEnt(e);
    };

    const filas = ent === 'manual' ? manual.r : serie.s?.por_hora[pos[ent]];
    const r = (filas ?? []).slice().sort((a, b) => RANK[b.nivel] - RANK[a.nivel] || b.personas - a.personas);

    return (
        <div className={hoja ? 'a-esc hoja-esc' : 'a-esc'}>
            <aside className="card scroll">
                <EntradaEsc ent={ent} elegir={elegir} man={man} setMan={setMan}>
                    {t && ent !== 'manual' && (
                        <Timeline
                            t={t}
                            k={pos[ent]}
                            setK={(k) => setPos((p) => ({ ...p, [ent]: k }))}
                            reproduciendo={reproduciendo}
                            alternar={() => setReproduciendo(!reproduciendo)}
                        />
                    )}
                </EntradaEsc>
            </aside>
            <div className="a-esc-c">
                <section className="card">
                    {ent !== 'manual' && !serie.s ? (
                        <CargaSerie estado={serie} />
                    ) : ent === 'manual' && manual.error ? (
                        <>
                            <p className="vacio" role="alert">
                                {manual.error} El resultado de abajo es del escenario anterior.
                            </p>
                            <div style={{ opacity: 0.5 }}>
                                <Resumen ent={ent} k={0} r={r} serie={null} />
                            </div>
                        </>
                    ) : (
                        <Resumen ent={ent} k={ent === 'manual' ? 0 : pos[ent]} r={r} serie={serie.s} />
                    )}
                </section>
                {!hoja && (
                    <section className="card mapa">
                        <MapaEsc ent={ent} r={r} />
                    </section>
                )}
            </div>
            <section className="card scroll">{filas && <Tabla r={r} />}</section>
        </div>
    );
}

/** Mensaje del servidor (`message`) o uno genérico si la respuesta no lo trae. */
async function mensaje(r: Response): Promise<string> {
    const j = (await r.json().catch(() => null)) as { message?: unknown } | null;
    return typeof j?.message === 'string' ? j.message : `El servidor respondió ${r.status}.`;
}

/** Serie de la entrada: el resultado, o si se está pidiendo o falló (nunca se muestra como «0 zonas»). */
export interface EstadoSerie {
    s: SerieEscenario | null;
    error: string | null;
    reintentar: () => void;
}

/** Resultados de cada hora de la entrada, pedidos una vez por entrada y fuentes encendidas. Los fallos no se guardan. */
const CACHE: Record<string, SerieEscenario> = {};
export function useSerie(ent: Entrada, fon: Record<'open_meteo' | 'nasa_power', boolean>): EstadoSerie {
    const url =
        ent === 'manual'
            ? null
            : `/api/escenarios?entrada=${ENTRADA_API[ent]}&open_meteo=${fon.open_meteo}&nasa_power=${fon.nasa_power}`;
    const [, setListo] = useState(0);
    const [error, setError] = useState<{ url: string; texto: string } | null>(null);
    const [intento, setIntento] = useState(0);
    useEffect(() => {
        if (!url || CACHE[url]) return;
        let vivo = true;
        setError(null);
        fetch(url, { headers: { Accept: 'application/json' } })
            .then(async (r) => {
                if (!r.ok) throw new Error(await mensaje(r));
                return r.json() as Promise<SerieEscenario>;
            })
            .then((s) => {
                CACHE[url] = s;
                if (vivo) setListo((x) => x + 1);
            })
            .catch((e: unknown) => {
                if (vivo) setError({ url, texto: e instanceof Error && e.message ? e.message : 'No hubo conexión.' });
            });
        return () => {
            vivo = false;
        };
    }, [url, intento]);
    return {
        s: url ? (CACHE[url] ?? null) : null,
        error: error && error.url === url ? error.texto : null,
        reintentar: () => setIntento((x) => x + 1),
    };
}

/** Cargando o error de la serie, con el mismo estilo de los avisos vacíos del lienzo. */
function CargaSerie({ estado }: { estado: EstadoSerie }) {
    return (
        <>
            <h2 className="h">3. ¿Qué pasaría?</h2>
            {estado.error ? (
                <p className="vacio" role="alert">
                    No se pudo calcular el escenario: {estado.error}{' '}
                    <button className="btn" onClick={estado.reintentar}>
                        Reintentar
                    </button>
                </p>
            ) : (
                <p className="vacio" role="status">
                    Calculando el escenario…
                </p>
            )}
        </>
    );
}

/**
 * «Lo escribo yo»: el servidor corre la regla con lo escrito. Si rechaza lo escrito (422) o falla,
 * se conserva el último resultado válido y `error` dice que ya no corresponde a lo escrito.
 */
export function useManual(man: Manual | null): { r: FilaEscenario[] | null; error: string | null } {
    const [r, setR] = useState<FilaEscenario[] | null>(null);
    const [error, setError] = useState<string | null>(null);
    const cuerpo = man ? JSON.stringify(cuerpoManual(man)) : null;
    useEffect(() => {
        if (!cuerpo) return;
        const c = new AbortController();
        fetch('/api/escenarios', {
            method: 'POST',
            signal: c.signal,
            headers: { Accept: 'application/json', 'Content-Type': 'application/json', 'X-XSRF-TOKEN': xsrf() },
            body: cuerpo,
        })
            .then(async (x) => {
                if (!x.ok) throw new Error(await mensaje(x));
                return x.json() as Promise<{ zonas: FilaEscenario[] }>;
            })
            .then((x) => {
                setR(x.zonas);
                setError(null);
            })
            .catch((e: unknown) => {
                if (c.signal.aborted) return;
                setError(e instanceof Error && e.message ? e.message : 'No hubo conexión.');
            });
        return () => c.abort();
    }, [cuerpo]);
    return { r, error };
}

/** Lluvia que se dibuja en la línea de tiempo (tlDatos del lienzo). */
function tlDatos(d: PanelDatos, ent: Reproducible): DatosTimeline {
    const S = d.cond.serie;
    if (ent === 'est')
        return {
            n: d.ll.H.length,
            lin: Object.entries(d.ll.S).map(([e, v]) => [`var(--serie-${e})`, v]),
            ley: d.est.map((e) => (
                <span key={e.id}>
                    <i style={{ background: `var(--serie-${e.id})` }}></i>
                    {e.id} {e.nom}
                </span>
            )),
        };
    const i0 = ent === 'hist' ? 0 : S.ahora,
        n = ent === 'hist' ? S.ahora + 1 : Math.min(73, S.horas.length - S.ahora),
        zs = Object.values(S.zonas),
        mx = Array.from({ length: n }, (_, k) => Math.max(0, ...zs.map((z) => z.lluvia[i0 + k] || 0)));
    return {
        n,
        lin: [['var(--serie-EST-01)', mx]],
        ley: (
            <span>
                <i style={{ background: 'var(--serie-EST-01)' }}></i>Lluvia por hora en la zona que más llueve
            </span>
        ),
    };
}

function EntradaEsc({
    ent,
    elegir,
    man,
    setMan,
    children,
}: {
    ent: Entrada;
    elegir: (e: Entrada) => void;
    man: Manual;
    setMan: (m: Manual) => void;
    children: ReactNode;
}) {
    const { d, fon } = useEstado();
    const S = d.cond.serie,
        api = fon.open_meteo,
        fs = (x: number) => fh(S.horas[x]);
    const consulta = (f: 'open_meteo' | 'nasa_power') =>
        consultado(d.cond.fuentes.find((x) => x.id === f)?.ultima_consulta);
    const opciones: [Entrada, string, string][] = [
        [
            'est',
            'Estaciones propias',
            `Lluvia de septiembre 2026 · ${d.est.length} estaciones cargadas en Cargar datos`,
        ],
        ['hist', 'Historial guardado', `Open-Meteo guardado por hora · ${fs(0)} a ${fs(S.ahora)}`],
        [
            'pron',
            'Pronóstico 72 h',
            api
                ? 'Open-Meteo hora a hora desde ahora' + (fon.nasa_power ? ' · NASA POWER para el mes seco' : '')
                : 'Open-Meteo está apagada',
        ],
        ['manual', 'Lo escribo yo', '«¿Y si caen 60 mm?»'],
    ];
    const nasa = fon.nasa_power ? (
        <Origen f="nasa_power" extra={consulta('nasa_power')} />
    ) : (
        <span className="et">NASA POWER apagada: no se compara con la lluvia normal del mes.</span>
    );

    return (
        <>
            <h2 className="h">1. ¿De dónde sale el clima?</h2>
            <div className="seg" role="radiogroup" aria-label="Entrada del escenario">
                {opciones.map(([k, t, x]) => (
                    <button
                        key={k}
                        role="radio"
                        aria-checked={ent === k}
                        disabled={k === 'pron' && !api}
                        onClick={() => elegir(k)}
                    >
                        <b>{t}</b>
                        <small>{x}</small>
                    </button>
                ))}
            </div>
            <h2 className="h" style={{ marginTop: 14 }}>
                2. {ent === 'manual' ? 'Escribe el escenario' : 'Elige la hora (o pulsa reproducir)'}
            </h2>
            <div>
                {children}
                {ent === 'est' && (
                    <p style={{ marginTop: 6 }}>
                        <Origen f="sample" extra="estaciones cargadas en Cargar datos · septiembre 2026" />
                    </p>
                )}
                {ent === 'hist' && (
                    <>
                        <p style={{ marginTop: 6 }}>
                            Lo que la app ya consultó y guardó, hora a hora: lluvia, humedad del suelo, temperatura,
                            humedad del aire y viento.
                        </p>
                        <p style={{ marginTop: 6 }}>
                            <Origen f="open_meteo" extra={'guardado hasta ' + fs(S.ahora)} /> {nasa}
                        </p>
                    </>
                )}
                {ent === 'pron' && (
                    <>
                        <p style={{ marginTop: 6 }}>
                            Pronóstico de las próximas 72 horas: en cada hora, qué zonas pasarían a Atención o Alerta.
                        </p>
                        <p style={{ marginTop: 6 }}>
                            <Origen f="open_meteo" extra={consulta('open_meteo')} /> {nasa}
                        </p>
                    </>
                )}
                {ent === 'manual' && <FormManual man={man} setMan={setMan} />}
            </div>
        </>
    );
}

function FormManual({ man, setMan }: { man: Manual; setMan: (m: Manual) => void }) {
    const { d } = useEstado();
    const inp = (k: keyof Omit<Manual, 'zona' | 'mes'>, t: string, u: string, ph?: string) => (
        <label>
            {t}
            <span className="in">
                <input
                    type="number"
                    inputMode="decimal"
                    min="0"
                    value={man[k]}
                    placeholder={ph || ''}
                    onChange={(e) => setMan({ ...man, [k]: e.target.value })}
                />
                <small>{u}</small>
            </span>
        </label>
    );
    return (
        <>
            <p className="pre">
                <span className="et">Ejemplos:</span>{' '}
                {Object.entries(PRESETS).map(([k, [t, m]]) => (
                    <button key={k} className="chip" onClick={() => setMan({ ...m })}>
                        {t}
                    </button>
                ))}
            </p>
            <div className="man">
                <label className="ancho">
                    Zona
                    <select value={man.zona} onChange={(e) => setMan({ ...man, zona: e.target.value })}>
                        <option value="">Todas las zonas</option>
                        {d.fil.z.map((x) => (
                            <option key={x} value={x}>
                                {x + ' · ' + d.zonas[x].nom}
                            </option>
                        ))}
                    </select>
                </label>
                <fieldset>
                    <legend>Lluvia</legend>
                    {inp('l1', 'En la hora más fuerte', 'mm')}
                    {inp('l24', 'En 24 horas', 'mm')}
                    {inp('l72', 'En los 3 días anteriores', 'mm')}
                    {inp('suelo', 'Humedad del suelo', '%', 'opcional')}
                </fieldset>
                <fieldset>
                    <legend>Calor y sequía</legend>
                    {inp('tmax', 'Temperatura máxima', '°C', 'opcional')}
                    {inp('hr', 'Humedad del aire mínima', '%', 'opcional')}
                    {inp('viento', 'Viento máximo', 'km/h', 'opcional')}
                    {inp('secos', 'Días sin lluvia', 'días')}
                    <label className="chk">
                        <input
                            type="checkbox"
                            checked={man.mes}
                            onChange={(e) => setMan({ ...man, mes: e.target.checked })}
                        />{' '}
                        Mes más seco de lo normal
                    </label>
                </fieldset>
            </div>
        </>
    );
}

function Resumen({ ent, k, r, serie }: { ent: Entrada; k: number; r: FilaEscenario[]; serie: SerieEscenario | null }) {
    const { d, fon } = useEstado();
    const al = r.filter((x) => x.nivel === 'alerta'),
        at = r.filter((x) => x.nivel === 'atencion');
    const hora = serie?.horas[k];
    const t =
        ent === 'est'
            ? 'Estaciones propias · ' + fh(d.ll.H[k])
            : ent === 'hist'
              ? 'Historial guardado · ' + (hora ? fh(hora) : '')
              : ent === 'pron'
                ? 'Pronóstico 72 h · ' + (hora ? fh(hora) : '') + (k ? ` · dentro de ${k} h` : ' · ahora')
                : 'Escenario escrito a mano';
    return (
        <>
            <h2 className="h">3. ¿Qué pasaría?</h2>
            <p className="et">{t}</p>
            <div className="res-g r4">
                <div>
                    <p className="et">Zonas en alerta</p>
                    <p className="g num">{al.length}</p>
                </div>
                <div>
                    <p className="et">En atención</p>
                    <p className="g num">{at.length}</p>
                </div>
                <div>
                    <p className="et">Personas en zonas en alerta</p>
                    <p className="g num">{fmt(al.reduce((s, x) => s + x.personas, 0))}</p>
                </div>
                <div>
                    <p className="et">Hogares que reciben mensaje</p>
                    <p className="g num">{fmt(al.reduce((s, x) => s + x.hogares_con_mensaje, 0))}</p>
                </div>
            </div>
            <p className="et">
                En alerta se escribe a cada hogar que aceptó notificaciones (Ley 1581). En atención sale solo la alerta
                general de la zona.
            </p>
            {ent === 'pron' && fon.open_meteo && serie && <Cuando serie={serie} />}
            <AvisoZona r={r} />
        </>
    );
}

/** «Enviar aviso» para la zona elegida en la tabla, si está en Atención o Alerta. */
function AvisoZona({ r }: { r: FilaEscenario[] }) {
    const { zona } = useEstado();
    const x = r.find((f) => f.id_zona === zona && f.alerta_general);
    if (!x) return null;
    return (
        <div className="aviso-esc">
            <p className="et">
                <b>{x.id_zona}</b> <PC n={x.nivel} t={x.etiqueta} />
            </p>
            <EnviarAviso
                key={x.id_zona}
                zona={x.id_zona}
                nivel={x.nivel === 'alerta' ? 'alerta' : 'atencion'}
                motivo={x.motivo}
            />
        </div>
    );
}

/**
 * Pronóstico: primera hora de las próximas 72 en que cada zona llega a Atención o Alerta (cuando del lienzo).
 * Se toma el nivel de cada hora, no `alerta_general`; si después sube a Alerta, se añade esa primera hora.
 */
function Cuando({ serie }: { serie: SerieEscenario }) {
    const pri: Record<string, { nivel: NivelClima; etq: string; k: number; alerta?: { etq: string; k: number } }> = {};
    serie.por_hora.forEach((filas, k) => {
        for (const x of filas) {
            if (RANK[x.nivel] < RANK.atencion) continue;
            const p = (pri[x.id_zona] ??= { nivel: x.nivel, etq: x.etiqueta, k });
            if (x.nivel === 'alerta' && p.nivel !== 'alerta' && !p.alerta) p.alerta = { etq: x.etiqueta, k };
        }
    });
    const l = Object.entries(pri).sort((a, b) => a[1].k - b[1].k);
    return (
        <p className="et" style={{ marginTop: 8 }}>
            {l.length ? (
                <>
                    Próximas 72 h:{' '}
                    {l.map(([id, v], i) => (
                        <Fragment key={id}>
                            {i ? ' · ' : ''}
                            <b>{id}</b> <PC n={v.nivel} t={v.etq} /> {fh(serie.horas[v.k])}
                            {v.alerta && (
                                <>
                                    {' → '}
                                    <PC n="alerta" t={v.alerta.etq} /> {fh(serie.horas[v.alerta.k])}
                                </>
                            )}
                        </Fragment>
                    ))}
                </>
            ) : (
                'Próximas 72 h: ninguna zona pasa a Atención ni a Alerta.'
            )}
        </p>
    );
}

function MapaEsc({ ent, r }: { ent: Entrada; r: FilaEscenario[] }) {
    const { setZona } = useEstado();
    // memoizado por contenido: el mapa solo repinta si cambia algún nivel
    const clave = r.map((x) => `${x.id_zona}:${x.nivel}`).join();
    const niv = useMemo(() => {
        const n: Record<string, NivelClima> = {};
        r.forEach((x) => (n[x.id_zona] = x.nivel));
        return n;
        // eslint-disable-next-line react-hooks/exhaustive-deps
    }, [clave]);
    return (
        <>
            <MapaBase
                zonas="estado"
                niv={niv}
                etq
                est={ent === 'est'}
                label="Resultado del escenario por zona"
                onZona={setZona}
            />
            <LeyendaClima />
            <ZoomCtl />
        </>
    );
}

function Tabla({ r }: { r: FilaEscenario[] }) {
    const { d, zona, setZona } = useEstado();
    if (!r.length) return <p className="vacio">No hay datos para esta entrada. Revisa las fuentes encendidas.</p>;
    return (
        <table className="tb">
            <thead>
                <tr>
                    <th>Zona</th>
                    <th>Nivel</th>
                    <th>Por qué</th>
                    <th>Personas</th>
                    <th>Mensajes</th>
                </tr>
            </thead>
            <tbody>
                {r.map((x) => (
                    <tr
                        key={x.id_zona}
                        data-zona={x.id_zona}
                        aria-selected={zona === x.id_zona ? true : undefined}
                        onClick={() => setZona(x.id_zona)}
                    >
                        <td className="nw">
                            <b>{x.id_zona}</b>
                            <br />
                            <span className="et">{TIPO[d.zonas[x.id_zona].tipo]}</span>
                        </td>
                        <td>
                            <PC n={x.nivel} t={x.etiqueta} />
                        </td>
                        <td className="regla">{x.motivo}</td>
                        <td className="num">{x.personas}</td>
                        <td>
                            {x.nivel === 'alerta' ? (
                                <>
                                    <span className="canal">Correo</span>
                                    <span className="canal">SMS</span>
                                    <br />
                                    <span className="num et">{x.hogares_con_mensaje} hogares</span>
                                </>
                            ) : x.alerta_general ? (
                                <span className="et">Alerta general</span>
                            ) : (
                                '—'
                            )}
                        </td>
                    </tr>
                ))}
            </tbody>
        </table>
    );
}
