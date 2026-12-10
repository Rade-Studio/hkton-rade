import { useState, type Dispatch, type SetStateAction } from 'react';

import { CEL_ERRADO, celMal, celOk, darDeBaja, inscribir } from '../../lib/ciudadania';
import { mismoBarrio } from '../../lib/direccion';
import { buscarVivienda, type RespuestaVivienda } from '../../lib/vivienda';
import type { Medida, Nivel, PanelDatos, TipoAmenaza } from '../../types/panel';
import { useClave } from '../panel/estado';
import {
    CLIMA,
    CLN,
    GRIS,
    INTRO,
    MEDIDA,
    NIV,
    NOMF,
    NOMN,
    PASOS,
    TINTA,
    TIPO,
    conteo,
    nivelZona,
    ordenRiesgo,
    soloCel,
} from './comun';
import { Consentimiento } from './Consentimiento';
import { FichaImprimible } from './FichaImprimible';
import { BoletinZona } from './TarjetaBoletin';
import { ExplicacionDeCasa } from './ExplicacionCasa';
import DecisionesEstadoZona from '../plancha/DecisionesPublico';

export interface EstadoPasos {
    paso: number;
    /** paso más alto al que llegó */
    visto: number;
    zona: string | null;
    barrio: string;
    /** el barrio escrito no está en la lista */
    noBarrio?: boolean;
    /** zonas entre las que elegir (barrio en varias zonas o no encontrado) */
    opZonas?: string[] | null;
    verViv: boolean;
    dir?: string;
    clave?: string;
    res?: RespuestaVivienda | null;
    buscando?: boolean;
    tipo?: TipoAmenaza;
}

interface Props {
    d: PanelDatos;
    s: EstadoPasos;
    set: Dispatch<SetStateAction<EstadoPasos>>;
    inicio: () => void;
    fin: () => void;
    arriba: () => void;
}

/** Los cinco pasos de Ciudadano.dc.html con los datos públicos de la zona. */
export function Pasos({ d, s, set, inicio, fin, arriba }: Props) {
    const z = s.zona ? d.zonas[s.zona] : null;
    const ok = [!!z, s.visto >= 2, s.visto >= 3, s.visto >= 4, false];
    const bloqueado = s.paso === 1 && !z;
    return (
        <section className="civ-pant" aria-labelledby="t-paso">
            <div className="civ-avance">
                <span className="civ-txt">Paso {s.paso} de 5</span>
                <div className="civ-barras" aria-hidden="true">
                    {PASOS.map((t, i) => (
                        <span key={t} className={ok[i] ? 'civ-ok' : i + 1 === s.paso ? 'civ-aqui' : ''} />
                    ))}
                </div>
            </div>
            <h1 className="civ-paso-t" id="t-paso">
                {PASOS[s.paso - 1]}
            </h1>
            {s.paso === 1 && <Paso1 d={d} s={s} set={set} />}
            {s.paso === 2 && z && <Paso2 d={d} id={s.zona!} />}
            {s.paso === 3 && <Paso3 d={d} s={s} set={set} />}
            {s.paso === 4 && z && <Paso4 d={d} s={s} />}
            {s.paso === 5 && <Paso5 d={d} s={s} />}
            <nav className="civ-navpasos" aria-label="Pasos">
                <button
                    className="civ-sec civ-chico"
                    onClick={() => {
                        if (s.paso === 1) return inicio();
                        set((x) => ({ ...x, paso: x.paso - 1 }));
                        arriba();
                    }}
                >
                    {s.paso === 1 ? 'Inicio' : 'Anterior'}
                </button>
                <div className="civ-der">
                    {bloqueado && <span className="civ-falta">Busca tu barrio para seguir</span>}
                    <button
                        className="civ-prim"
                        disabled={bloqueado}
                        onClick={() => {
                            if (s.paso === 5) {
                                set((x) => ({ ...x, visto: 5 }));
                                return fin();
                            }
                            set((x) => ({ ...x, paso: x.paso + 1, visto: Math.max(x.visto, x.paso + 1) }));
                            arriba();
                        }}
                    >
                        {s.paso === 5 ? 'Terminar' : 'Siguiente'}
                    </button>
                </div>
            </nav>
        </section>
    );
}

/** Elige la zona: la del barrio, la de la lista o la de la vivienda consultada. */
const conZona = (x: EstadoPasos, d: PanelDatos, id: string, extra?: Partial<EstadoPasos>): EstadoPasos => ({
    ...x,
    zona: id,
    tipo: d.zonas[id].tipo,
    noBarrio: false,
    ...extra,
});

/** Franja de nivel y ficha de la zona (paso 1 y fin). */
export function FichaZona({
    d,
    id,
    dat,
    hoy,
    boletin = true,
}: {
    d: PanelDatos;
    id: string;
    dat: string;
    hoy?: React.ReactNode;
    /** falso cuando la misma tarjeta ya va junto a «Mi vivienda» en esta pantalla */
    boletin?: boolean;
}) {
    const z = d.zonas[id];
    const n = nivelZona(d, z);
    return (
        <>
            <div className="civ-franja" style={{ background: n ? NIV[n] : GRIS, color: n ? TINTA[n] : '#fff' }}>
                <b>{n ? `Riesgo ${NOMN[n]}` : 'Riesgo sin publicar'}</b>
                <span>{TIPO[z.tipo]}</span>
            </div>
            <div className="civ-ficha">
                <p className="civ-nom">{z.nom}</p>
                <p className="civ-dat">{dat}</p>
                {hoy}
            </div>
            {boletin && <BoletinZona boletin={z.boletin} className="civ-boletin-zona" />}
        </>
    );
}

function HoyClima({ d, id }: { d: PanelDatos; id: string }) {
    const c = d.clima?.[useClave()]?.[id];
    const n = c?.nivel ?? 'sin_datos';
    return (
        <p className="civ-hoy">
            <span className="civ-pastilla" style={{ border: `1px solid ${CLIMA[n]}`, color: CLIMA[n] }}>
                Hoy: {CLN[n].toLowerCase()}
            </span>
            <span className="civ-suave">{c?.motivo ?? 'Sin datos de clima para esta zona.'}</span>
        </p>
    );
}

function Paso1({ d, s, set }: { d: PanelDatos; s: EstadoPasos; set: Props['set'] }) {
    const [acepta, setAcepta] = useState(false);
    const buscar = (t: string, alEscribir: boolean) => {
        const b = d.barrios.find((x) => mismoBarrio(x.b, t));
        set((x) => {
            const y = { ...x, barrio: t };
            if (!b)
                return alEscribir ? { ...y, noBarrio: false } : { ...y, noBarrio: true, opZonas: Object.keys(d.zonas) };
            if (b.z.length === 1) return conZona(y, d, b.z[0], { opZonas: null });
            return { ...y, noBarrio: false, opZonas: b.z };
        });
    };
    const consultar = async (zona?: string) => {
        set((x) => ({ ...x, buscando: true }));
        const b = d.barrios.find((x) => mismoBarrio(x.b, s.barrio));
        const r = await buscarVivienda({
            barrio: b?.b ?? '',
            direccion: s.dir ?? '',
            clave: s.clave ?? '',
            zona: zona ?? s.zona ?? undefined,
            acepta,
        });
        set((x) => {
            const y = { ...x, res: r, buscando: false };
            return r.estado === 'zona' || r.estado === 'vivienda' ? conZona(y, d, r.zona.id) : y;
        });
    };
    const r = s.res;
    const casa = r?.estado === 'vivienda' ? r.vivienda : null;
    const elegido = d.barrios.find((x) => mismoBarrio(x.b, s.barrio));
    return (
        <div className="civ-cuerpo">
            <p className="civ-suave">Escribe el nombre de tu barrio. Te mostramos el riesgo de la zona donde está.</p>
            <div className="civ-buscar">
                <input
                    id="barrio"
                    className="civ-in"
                    list="barrios"
                    placeholder="Ej.: El Porvenir"
                    aria-label="Barrio"
                    value={s.barrio}
                    onChange={(e) => buscar(e.target.value, true)}
                    onKeyDown={(e) => e.key === 'Enter' && buscar(s.barrio, false)}
                />
                <datalist id="barrios">
                    {d.barrios.map((b) => (
                        <option key={b.b} value={b.b} />
                    ))}
                </datalist>
                <button className="civ-prim" onClick={() => buscar(s.barrio, false)}>
                    Buscar
                </button>
            </div>
            {s.noBarrio && (
                <p className="civ-error">
                    No encontramos ese barrio. Revisa cómo se escribe o elige tu zona en la lista.
                </p>
            )}
            {!s.noBarrio && s.opZonas && elegido && (
                <p className="civ-nota">Este barrio está en {s.opZonas.length} zonas: elige la tuya en la lista.</p>
            )}
            {s.opZonas && (
                <>
                    <label className="civ-et" htmlFor="zona-lista">
                        Zona
                    </label>
                    <select
                        id="zona-lista"
                        className="civ-in"
                        value={s.zona && s.opZonas.includes(s.zona) ? s.zona : ''}
                        onChange={(e) => e.target.value && set((x) => conZona(x, d, e.target.value))}
                    >
                        <option value="">Elige tu zona</option>
                        {s.opZonas.map((id) => (
                            <option key={id} value={id}>
                                {d.zonas[id].nom}
                            </option>
                        ))}
                    </select>
                </>
            )}
            {s.zona && (
                <FichaZona
                    d={d}
                    id={s.zona}
                    dat={`${d.zonas[s.zona].loc} · Barrios: ${d.zonas[s.zona].bar}`}
                    hoy={<HoyClima d={d} id={s.zona} />}
                    boletin={!(casa && r?.estado === 'vivienda' && r.zona.id === s.zona)}
                />
            )}
            <div className="civ-plegable">
                <button
                    className="civ-enlace"
                    aria-expanded={s.verViv}
                    onClick={() => set((x) => ({ ...x, verViv: !x.verViv }))}
                >
                    ¿Te visitó un funcionario? Consulta tu vivienda
                </button>
                {s.verViv && (
                    <>
                        <p className="civ-nota">
                            Usa la dirección completa y la clave de 8 letras y números que te dejaron en la visita. Sin
                            la clave solo ves tu zona.
                        </p>
                        <label className="civ-et" htmlFor="dir">
                            Dirección
                        </label>
                        <input
                            id="dir"
                            className="civ-in"
                            placeholder="Ej.: Calle 24 # 1-97"
                            autoComplete="off"
                            value={s.dir ?? ''}
                            onChange={(e) => set((x) => ({ ...x, dir: e.target.value, res: null }))}
                        />
                        <label className="civ-et" htmlFor="clave">
                            Clave de la visita
                        </label>
                        <input
                            id="clave"
                            className="civ-in"
                            maxLength={8}
                            placeholder="8 letras y números"
                            autoComplete="off"
                            autoCapitalize="characters"
                            spellCheck={false}
                            style={{ maxWidth: 220 }}
                            value={s.clave ?? ''}
                            onChange={(e) =>
                                set((x) => ({
                                    ...x,
                                    clave: e.target.value.toUpperCase().replace(/[^A-Z0-9]/g, ''),
                                    res: null,
                                }))
                            }
                        />
                        <Consentimiento id="acepta-viv" acepta={acepta} setAcepta={setAcepta}>
                            Autorizo consultar mi vivienda con estos datos.
                        </Consentimiento>
                        <div
                            style={{ marginTop: 16, display: 'flex', alignItems: 'center', gap: 14, flexWrap: 'wrap' }}
                        >
                            <button
                                className="civ-sec civ-chico"
                                disabled={s.buscando || !acepta}
                                onClick={() => void consultar()}
                            >
                                Consultar mi vivienda
                            </button>
                            {!acepta && (
                                <span className="civ-nota" style={{ margin: 0 }}>
                                    Acepta la política para consultar.
                                </span>
                            )}
                        </div>
                        {r?.estado === 'error' && (
                            <p className="civ-error" role="status">
                                {r.message}
                            </p>
                        )}
                        {r?.estado === 'elige_zona' && (
                            <>
                                <p className="civ-error" role="status">
                                    {r.message}
                                </p>
                                <label className="civ-et" htmlFor="zona-viv">
                                    Zona
                                </label>
                                <select
                                    id="zona-viv"
                                    className="civ-in"
                                    value=""
                                    onChange={(e) => e.target.value && void consultar(e.target.value)}
                                >
                                    <option value="">Elige tu zona</option>
                                    {r.zonas.map((o) => (
                                        <option key={o.id} value={o.id}>
                                            {o.nom}
                                        </option>
                                    ))}
                                </select>
                            </>
                        )}
                        {r?.estado === 'zona' && (
                            <p className="civ-nota" role="status">
                                {r.message ? `${r.message} ` : ''}Te mostramos solo tu zona. La clave está en la hoja
                                que te dejó el funcionario.
                            </p>
                        )}
                        {casa && r?.estado === 'vivienda' && (
                            <div className="civ-casa" role="status">
                                <p
                                    style={{
                                        margin: 0,
                                        display: 'flex',
                                        gap: 10,
                                        alignItems: 'center',
                                        flexWrap: 'wrap',
                                    }}
                                >
                                    <span
                                        className="civ-pastilla"
                                        style={{ background: NIV[casa.n], color: TINTA[casa.n] }}
                                    >
                                        Tu vivienda: riesgo {NOMN[casa.n]}
                                    </span>
                                    <span className="civ-suave" style={{ fontSize: 15 }}>
                                        Barrio {casa.b}
                                    </span>
                                </p>
                                <p style={{ margin: '10px 0 0', fontSize: 18, fontWeight: 700 }}>
                                    {casa.medida}
                                    {casa.mo ? ` (${casa.mo.toLowerCase()})` : ''}
                                </p>
                                <p className="civ-nota" style={{ marginTop: 4 }}>
                                    Es la medida que el plan propone para tu vivienda. Un funcionario te contactará
                                    antes de cualquier obra o traslado.
                                </p>
                                <div style={{ marginTop: 12 }}>
                                    <button className="civ-sec civ-chico" onClick={() => print()}>
                                        Imprimir la ficha de mi familia
                                    </button>
                                </div>
                                <FichaImprimible r={r} />
                            </div>
                        )}
                        {casa && r?.estado === 'vivienda' && <ExplicacionDeCasa r={r} />}
                        {casa && r?.estado === 'vivienda' && (
                            <BoletinZona boletin={d.zonas[r.zona.id]?.boletin} className="civ-boletin-viv" />
                        )}
                    </>
                )}
            </div>
        </div>
    );
}

function Paso2({ d, id }: { d: PanelDatos; id: string }) {
    const z = d.zonas[id];
    const n = nivelZona(d, z);
    const niveles: Nivel[] = ['critico', 'alto', 'medio', 'bajo'];
    return (
        <div className="civ-cuerpo">
            <p>
                El riesgo de cada vivienda junta tres cosas y da un puntaje de 0 a 100. Según el puntaje, el nivel es
                crítico, alto, medio o bajo.
            </p>
            <ul className="civ-ingred">
                <li>
                    <b>La amenaza</b>
                    <span className="civ-suave">
                        Qué tan expuesto está el sitio a inundación, deslizamiento o incendio forestal.
                    </span>
                </li>
                <li>
                    <b>La vivienda</b>
                    <span className="civ-suave">De qué material es y en qué estado está.</span>
                </li>
                <li>
                    <b>El hogar</b>
                    <span className="civ-suave">
                        Quiénes viven ahí: niños pequeños, personas mayores o con discapacidad.
                    </span>
                </li>
            </ul>
            <p>
                En <b>{z.nom}</b> las viviendas se reparten así:
                <DecisionesEstadoZona estado={z.estado} />
            </p>
            <div className="civ-tabla" role="table" aria-label="Viviendas y personas por nivel de riesgo">
                <div className="civ-fila civ-cab" role="row">
                    <span role="columnheader">Nivel</span>
                    <span className="civ-r" role="columnheader">
                        Viviendas
                    </span>
                    <span className="civ-r" role="columnheader">
                        Personas
                    </span>
                </div>
                {niveles.map((k) => (
                    <div className="civ-fila" role="row" key={k}>
                        <span role="cell">
                            <span className="civ-punto" style={{ background: NIV[k] }} />
                            {NOMF[k]}
                        </span>
                        <b className="civ-r" role="cell">
                            {conteo(z.niv?.[k])}
                        </b>
                        <span className="civ-r" role="cell">
                            {conteo(z.pniv?.[k])}
                        </span>
                    </div>
                ))}
            </div>
            <p>
                En nivel crítico viven <b>{conteo(z.vc?.m5)}</b> menores de 5 años, <b>{conteo(z.vc?.ma)}</b> personas
                mayores y <b>{conteo(z.vc?.di)}</b> con discapacidad.
            </p>
            <p className="civ-nota">
                {n ? `La zona en conjunto queda en riesgo ${NOMN[n]}, pero cada vivienda tiene su propio nivel. ` : ''}
                Los conteos de 1 a 4, y los que permitirían deducirlos, aparecen como «—» para que nadie pueda
                identificar a un hogar.
            </p>
        </div>
    );
}

function Paso3({ d, s, set }: { d: PanelDatos; s: EstadoPasos; set: Props['set'] }) {
    const z = s.zona ? d.zonas[s.zona] : null;
    const tipo = s.tipo ?? z?.tipo ?? 'inundacion';
    const f = d.fichas[tipo];
    const seg = (t: TipoAmenaza, txt: string) => (
        <button
            className={'civ-seg' + (tipo === t ? ' civ-on' : '')}
            aria-pressed={tipo === t}
            onClick={() => set((x) => ({ ...x, tipo: t }))}
        >
            {txt}
        </button>
    );
    return (
        <div className="civ-cuerpo">
            <p className="civ-suave">{z ? INTRO[z.tipo] : 'Elige el tipo de amenaza.'}</p>
            <div className="civ-segs" role="group" aria-label="Tipo de amenaza">
                {seg('inundacion', 'Inundación')}
                {seg('deslizamiento', 'Deslizamiento')}
                {seg('incendio_forestal', 'Incendio')}
            </div>
            <p className="civ-h3">Antes</p>
            <ol className="civ-lista">
                {f.antes.map((t) => (
                    <li key={t}>{t}</li>
                ))}
            </ol>
            <p className="civ-h3">Durante</p>
            <ol className="civ-lista">
                {f.durante.map((t) => (
                    <li key={t}>{t}</li>
                ))}
            </ol>
            <a className="civ-linea" href="tel:123">
                <span>Emergencias, a cualquier hora</span>
                <b>Línea 123</b>
            </a>
        </div>
    );
}

function Paso4({ d, s }: { d: PanelDatos; s: EstadoPasos }) {
    const orden = ordenRiesgo(d);
    const z = d.zonas[s.zona!];
    const casa = s.res?.estado === 'vivienda' ? s.res.vivienda : null;
    const plan = z.plan;
    const medidas = (Object.keys(MEDIDA) as Medida[]).filter((m) => plan?.mez[m] !== 0 && m in (plan?.mez ?? {}));
    const viviendas = (v: number | null | undefined) =>
        v == null ? '—' : `${conteo(v)} ${v === 1 ? 'vivienda' : 'viviendas'}`;
    return (
        <div className="civ-cuerpo">
            <p className="civ-suave">
                La alcaldía atiende las {orden.length} zonas en orden, empezando por las de mayor riesgo. Tu zona va
                así:
            </p>
            <div className="civ-orden">
                <b>{(plan?.ord ?? orden.indexOf(s.zona!) + 1) + '.ª'}</b>
                <span>de {orden.length} zonas en el orden de atención</span>
            </div>
            <p className="civ-medida">
                {casa
                    ? `${casa.medida}${casa.mo ? ` (${casa.mo.toLowerCase()})` : ''}`
                    : plan
                      ? MEDIDA[plan.med]
                      : `Amenaza principal: ${TIPO[z.tipo].toLowerCase()}`}
            </p>
            <p className="civ-suave" style={{ marginTop: 2 }}>
                {casa
                    ? 'Es la medida que el plan propone para tu vivienda.'
                    : (plan?.obra ??
                      'Si tu vivienda está priorizada, un funcionario te visitará para explicarte la medida y los pasos.')}
            </p>
            {plan && (
                <>
                    <p>Medidas previstas para las viviendas de tu zona:</p>
                    <div className="civ-mez">
                        {medidas.map((m) => (
                            <div key={m}>
                                <span>{MEDIDA[m]}</span>
                                <b>{viviendas(plan.mez[m])}</b>
                            </div>
                        ))}
                        {plan.np && (
                            <div>
                                <span>Nivel de la zona después del plan</span>
                                <b>{NOMF[plan.np]}</b>
                            </div>
                        )}
                    </div>
                </>
            )}
        </div>
    );
}

function Paso5({ d, s }: { d: PanelDatos; s: EstadoPasos }) {
    const [cel, setCel] = useState('');
    const [zona, setZona] = useState(s.zona ?? '');
    const [acepta, setAcepta] = useState(false);
    const [enviando, setEnviando] = useState(false);
    const [error, setError] = useState('');
    const [listo, setListo] = useState<{ cel: string; zona: string } | null>(null);
    const [celBaja, setCelBaja] = useState('');
    const [baja, setBaja] = useState('');
    const z = zona ? d.zonas[zona] : null;
    const listoPara = acepta && !!z && celOk(cel);
    const recibir = async () => {
        setEnviando(true);
        setError('');
        const r = await inscribir(cel, zona, acepta);
        setEnviando(false);
        if (r.ok) setListo({ cel: r.datos.celular, zona: z?.nom ?? zona });
        else setError(r.message);
    };
    const bajar = async () => {
        const r = await darDeBaja(celBaja);
        setBaja(r.ok ? r.datos.message : r.message);
    };
    return (
        <div className="civ-cuerpo">
            {!listo ? (
                <>
                    <p className="civ-suave">
                        Te mandamos un mensaje de texto (SMS) cuando la lluvia en tu zona supera el límite que puede
                        causar una emergencia{z?.umbral != null ? ` (${z.umbral} mm en una hora en ${z.nom})` : ''}. Es
                        opcional.
                    </p>
                    <label className="civ-et" htmlFor="contacto">
                        Número de celular
                    </label>
                    <input
                        id="contacto"
                        className="civ-in"
                        type="tel"
                        inputMode="numeric"
                        autoComplete="tel-national"
                        maxLength={12}
                        placeholder="Ej.: 300 123 4567"
                        style={{ maxWidth: 280 }}
                        aria-describedby="cel-ayuda"
                        value={cel}
                        onChange={(e) => setCel(soloCel(e.target.value))}
                    />
                    <p id="cel-ayuda" className="civ-nota" style={{ marginTop: 6 }}>
                        10 dígitos, sin el +57.
                    </p>
                    {celMal(cel) && (
                        <p className="civ-error" style={{ marginTop: 6 }}>
                            {CEL_ERRADO}
                        </p>
                    )}
                    <label className="civ-et" htmlFor="zona-al">
                        Zona
                    </label>
                    <select id="zona-al" className="civ-in" value={zona} onChange={(e) => setZona(e.target.value)}>
                        <option value="">Elige tu zona</option>
                        {Object.keys(d.zonas).map((id) => (
                            <option key={id} value={id}>
                                {d.zonas[id].nom}
                            </option>
                        ))}
                    </select>
                    <Consentimiento id="acepta-sms" acepta={acepta} setAcepta={setAcepta}>
                        Acepto recibir avisos de mi zona por SMS. Mi número solo se usa para avisarme y puedo darme de
                        baja cuando quiera.
                    </Consentimiento>
                    <div style={{ marginTop: 20 }}>
                        <button className="civ-prim" disabled={!listoPara || enviando} onClick={() => void recibir()}>
                            Recibir avisos
                        </button>
                    </div>
                    {error && (
                        <p className="civ-error" role="status">
                            {error}
                        </p>
                    )}
                </>
            ) : (
                <div className="civ-listo" role="status">
                    <b>Listo</b>
                    <p style={{ margin: '6px 0 0' }}>
                        Te mandaremos un SMS al {listo.cel} si {listo.zona} entra en alerta.
                    </p>
                    <p className="civ-nota" style={{ marginTop: 6 }}>
                        Prototipo del reto: por ahora los SMS reales solo llegan a los celulares de prueba del equipo.
                    </p>
                </div>
            )}
            <div className="civ-baja">
                <label className="civ-et" htmlFor="cel-baja" style={{ marginTop: 0 }}>
                    ¿Ya no quieres avisos? Escribe tu celular para darte de baja
                </label>
                <div className="civ-buscar">
                    <input
                        id="cel-baja"
                        className="civ-in"
                        type="tel"
                        inputMode="numeric"
                        maxLength={12}
                        placeholder="Ej.: 300 123 4567"
                        style={{ maxWidth: 280 }}
                        value={celBaja}
                        onChange={(e) => {
                            setCelBaja(soloCel(e.target.value));
                            setBaja('');
                        }}
                    />
                    <button className="civ-sec civ-chico" disabled={!celOk(celBaja)} onClick={() => void bajar()}>
                        Darme de baja
                    </button>
                </div>
                {baja && (
                    <p className="civ-nota" role="status">
                        {baja}
                    </p>
                )}
            </div>
        </div>
    );
}
