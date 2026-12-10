import { router, usePage } from '@inertiajs/react';
import type { Feature } from 'geojson';
import type { Map as Mapa } from 'maplibre-gl';
import { useCallback, useEffect, useMemo, useRef, useState, useSyncExternalStore, type CSSProperties } from 'react';

import { centro, limites } from '../../lib/mapa';
import { ENCUADRE, acercar, escalaBarra, volarA, zoomAjuste } from '../../lib/plancha/capas';
import { almacenLocal, guardarPlanReducida, leerPlanReducida } from '../../lib/plancha/preferencia';
import { anchoPanel, DESDE_PLAN_AMPLIO, horaCorta, MARGEN_PEST } from '../../lib/plancha/mapa';
import { columnasPlan } from '../../lib/plancha/planes';
import { consultasIa } from '../../lib/ia';
import { NIVELES, NOM, RN, ROLES, type Rol, type Seccion } from '../../lib/panel';
import { nivelPlan } from '../../lib/presupuesto';
import type { Usuario } from '../../pages/Panel';
import type { Inmueble, NivelClima } from '../../types/panel';
import { useEstado } from '../panel/estado';
import { MapaBase } from '../panel/MapaBase';
import { useZonas } from '../panel/secciones/Condicion';
import { useSerie } from '../panel/secciones/Escenarios';
import { HOJAS, type Pedida, type Pest, type VistaClima, type VistaDatos } from './Hojas';
import { Logo } from './Logo';

/** Pestañas de cada rol, en el orden fijo del diseño (TABS de Main.dc.html). */
const TABS: Record<Exclude<Rol, 'publico'>, Pest[]> = {
    planeacion: ['resumen', 'filtros', 'prioridad', 'plan', 'clima', 'datos', 'zona', 'inmueble'],
    campo: ['filtros', 'prioridad', 'visitas', 'zona', 'inmueble'],
};
/** Alto máximo de cada hoja (ALTO del diseño). */
const ALTO: Record<Pest, number> = {
    resumen: 330,
    filtros: 380,
    prioridad: 560,
    plan: 650,
    visitas: 600,
    clima: 620,
    datos: 560,
    zona: 460,
    inmueble: 640,
};
/** Hojas que se abren como panel ancho a la derecha (S7); el resto queda en 304 px. */
const AMPLIAS = new Set<Pest>(['zona', 'inmueble', 'plan', 'clima', 'datos']);
const NOMBRE: Record<Pest, string> = {
    resumen: 'Resumen',
    filtros: 'Filtros',
    prioridad: 'Prioridad',
    plan: 'Plan',
    clima: 'Clima',
    datos: 'Datos',
    visitas: 'Visitas',
    zona: 'Zona',
    inmueble: 'Inmueble',
};
const DESDE: Partial<Record<Seccion, Pest>> = {
    mapa: 'resumen',
    plan: 'plan',
    condicion: 'clima',
    escenarios: 'clima',
    cargar: 'datos',
    calidad: 'datos',
    fuentes: 'datos',
    visitas: 'visitas',
};
const COLOR_NIVEL: Record<string, string> = { critico: '#a61b1b', alto: '#dd5a12', medio: '#e3a008', bajo: '#2a8c80' };
const ESTRECHO = '(max-width: 719px)';
const quieto = () => matchMedia('(prefers-reduced-motion: reduce)').matches;

function useMedida() {
    const medir = () => ({ alto: innerHeight, ancho: innerWidth, estrecho: matchMedia(ESTRECHO).matches });
    const [m, setM] = useState(medir);
    useEffect(() => {
        const f = () => setM(medir());
        addEventListener('resize', f);
        return () => removeEventListener('resize', f);
    }, []);
    return m;
}

/** Cascarón «Plancha del POT»: un mapa a pantalla completa con rótulo, convenciones, barra y hojas. */
export default function Plancha({ seccion, rol }: { seccion: Seccion; rol: Exclude<Rol, 'publico'> }) {
    const e = useEstado();
    const { d, mapas, setSel, setZona, financ, cort, setPres, fon } = e;
    const { auth } = usePage<{ auth: { usuario: Usuario | null } }>().props;
    const { alto, ancho, estrecho } = useMedida();
    const [abierta, setAbierta] = useState<Pest | null>(() =>
        rol === 'campo' ? 'visitas' : (DESDE[seccion] ?? 'resumen'),
    );
    const [ultima, setUltima] = useState<Pest | null>(abierta);
    const [modo, setModo] = useState<'riesgo' | 'clima'>(DESDE[seccion] === 'clima' ? 'clima' : 'riesgo');
    const [vc, setVc] = useState<VistaClima>(seccion === 'escenarios' ? 'esc' : 'hoy');
    // hora de la lluvia de septiembre (índice en d.ll.H), compartida por la hoja, el mapa y la barra
    const [hora, setHora] = useState(d.h0);
    const sep = useSerie(vc === 'sep' ? 'est' : 'manual', fon).s;
    const [vd, setVd] = useState<VistaDatos>(seccion === 'fuentes' ? 'fue' : seccion === 'cargar' ? 'car' : 'cal');
    const [zonaSel, setZonaSel] = useState(false);
    const [inmSel, setInmSel] = useState(false);
    const [m, setM] = useState<Mapa | null>(null);
    const [pedida, setPedida] = useState<Pedida | null>(null);
    const [planReducida, setPlanReducida] = useState(() => leerPlanReducida(almacenLocal()));
    // La segunda opinión sigue en segundo plano aunque la hoja Plan se cierre: la pestaña lo indica (S5).
    const iaEnCurso = useSyncExternalStore(consultasIa.suscribir, consultasIa.leer).enCurso;
    // La hoja Plan amplia solo existe desde 1280 px; por debajo, todo queda como antes.
    const puedeAmpliar = ancho >= DESDE_PLAN_AMPLIO;
    const planAmplio = puedeAmpliar && !planReducida;
    const alternarPlan = () => {
        const v = !planReducida;
        setPlanReducida(v);
        guardarPlanReducida(almacenLocal(), v);
    };
    const panelDe = (k: Pest) => anchoPanel(ancho, k === 'plan' && planAmplio);

    // MapaBase registra su mapa al montarse (sus efectos corren antes que los del padre).
    useEffect(() => setM(mapas.current.values().next().value ?? null), [mapas]);
    // Si la plancha abre con un panel ancho, la ciudad se encuadra en la parte del mapa que queda libre.
    const encuadrada = useRef(false);
    useEffect(() => {
        if (!m || encuadrada.current) return;
        encuadrada.current = true;
        const b = limites(d);
        if (b && abierta && AMPLIAS.has(abierta) && !estrecho)
            m.fitBounds(b, {
                padding: encuadre(anchoPanel(innerWidth, abierta === 'plan' && planAmplio)),
                animate: false,
            });
    }, [m, d, abierta, estrecho, planAmplio]);
    // La plancha abre sin inmueble elegido: la pestaña Inmueble aparece al elegir uno.
    useEffect(() => setSel(null), [setSel]);
    // Presupuesto inicial del diseño: 5.000 M.
    // Campo no recibe la meta del plan.
    const costo = d.meta?.costo;
    useEffect(() => {
        if (costo != null) setPres(Math.min(5000, costo));
    }, [setPres, costo]);

    const abrir = (k: Pest | null) => {
        setAbierta(k);
        if (k) setUltima(k);
    };
    const volar = useCallback(
        (c: number[] | null, paso: number) => {
            if (!m || !c) return;
            const b = limites(d);
            // Pasos de zoom del diseño sobre el encuadre de la ciudad; Zona e Inmueble abren el panel ancho,
            // así que el destino se centra en la parte del mapa que queda libre a la izquierda.
            const corrida = estrecho ? 0 : -(anchoPanel(ancho) + MARGEN_PEST) / 2;
            volarA(m, { lon: c[0], lat: c[1] }, paso, corrida, b ? zoomAjuste(m, b) : undefined);
        },
        [m, d, estrecho, ancho],
    );
    const elegirZona = useCallback(
        (z: string) => {
            setZona(z);
            setZonaSel(true);
            setAbierta('zona');
            setUltima('zona');
            volar(centro((d.zonas[z]?.geo?.features ?? []) as Feature[]), 2);
        },
        [d, setZona, volar],
    );
    const elegirInm = useCallback(
        (k: number) => {
            const i = d.inm[k];
            if (!i) return;
            setSel(k);
            setZona(i.z);
            setInmSel(true);
            setZonaSel(true);
            setAbierta('inmueble');
            setUltima('inmueble');
            if (i.lon != null && i.lat != null) volar([i.lon, i.lat], 4);
        },
        [d, setSel, setZona, volar],
    );

    const verZona = useCallback(
        (z: string) => {
            setZona(z);
            setZonaSel(true);
            volar(centro((d.zonas[z]?.geo?.features ?? []) as Feature[]), 2);
        },
        [d, setZona, volar],
    );
    // Campo: abre la hoja Visitas en el formulario de un inmueble o en la lista de una zona.
    const visitar = useCallback((p: Pedida) => {
        setPedida(p);
        setAbierta('visitas');
        setUltima('visitas');
    }, []);
    const atender = useCallback(() => setPedida(null), []);

    const zonasClima = useZonas();
    const clave = zonasClima.map((z) => `${z.id_zona}:${z.nivel}`).join();
    const nivHoy = useMemo(() => {
        const n: Record<string, NivelClima> = {};
        zonasClima.forEach((z) => (n[z.id_zona] = z.nivel));
        return n;
        // eslint-disable-next-line react-hooks/exhaustive-deps
    }, [clave]);
    // En «Septiembre 2026» el nivel de cada zona es el que calcula el motor para esa hora.
    const filasSep = vc === 'sep' ? sep?.por_hora[hora] : undefined;
    const niv = useMemo(() => {
        if (!filasSep) return nivHoy;
        const n: Record<string, NivelClima> = {};
        filasSep.forEach((x) => (n[x.id_zona] = x.nivel));
        return n;
    }, [filasSep, nivHoy]);

    const calorZonas = useMemo(() => {
        const c: Record<string, number> = {};
        for (const [id, z] of Object.entries(d.zonas)) if (typeof z.mp === 'number') c[id] = z.mp;
        return c;
    }, [d]);
    // Lluvia de las últimas 24 h de cada estación propia, hasta la hora actual (h0) o la elegida en septiembre.
    const hMm = vc === 'sep' ? hora : d.h0;
    const estacionesMm = useMemo(() => {
        const mm: Record<string, number> = {};
        for (const [id, serie] of Object.entries(d.ll?.S ?? {}))
            mm[id] = Math.round(serie.slice(Math.max(0, hMm - 23), hMm + 1).reduce((a, v) => a + v, 0));
        return mm;
    }, [d, hMm]);

    const fin = financ.fin;
    const conPlan = abierta === 'plan' && cort < 50;
    const nivel = useCallback((i: Inmueble) => nivelPlan(fin, i), [fin]);
    const mejora = useCallback((i: Inmueble) => RN[nivelPlan(fin, i)] > RN[i.n], [fin]);
    const clima = modo === 'clima';

    // Campo ve Zona e Inmueble desde que entra (S10); Planeación, al elegir algo, como el diseño.
    const lista = TABS[rol].filter(
        (k) => rol === 'campo' || ((k !== 'zona' || zonaSel) && (k !== 'inmueble' || inmSel)),
    );
    // Pestañas de texto horizontal (S8): 44 px de alto; las ocho caben desde 420 px de alto.
    const hPest = 44;
    const usuario = auth.usuario;

    return (
        <div className="plancha" data-modo={modo}>
            <div className="pl-mapa">
                <MapaBase
                    estilo="plancha"
                    modo={modo}
                    climaZona={niv}
                    calorZonas={calorZonas}
                    estacionesMm={clima ? estacionesMm : undefined}
                    label={
                        clima
                            ? 'Plano de Barranquilla con el clima por zona'
                            : 'Plano de Barranquilla con el riesgo por zona'
                    }
                    zonas={clima ? 'estado' : conPlan ? 'plan' : 'amenaza'}
                    niv={clima ? niv : undefined}
                    fin={conPlan ? fin : undefined}
                    nivel={conPlan ? nivel : undefined}
                    mejora={conPlan ? mejora : undefined}
                    est={clima}
                    puntos={!clima}
                    etq
                    selz={zonaSel}
                    onPunto={elegirInm}
                    onZona={elegirZona}
                />
            </div>

            <div className="pl-hoja pl-rotulo">
                <div className="pl-rotulo-nom">
                    <Logo />
                    <p>Territorio Previene</p>
                </div>
                <div className="pl-rotulo-cta">
                    <span className="pl-et">{ROLES[rol].nom}</span>
                    <span className="pl-cuenta">{usuario?.email}</span>
                </div>
                <button type="button" className="pl-salir" onClick={() => router.post('/logout')}>
                    Salir
                </button>
            </div>

            <Convenciones modo={modo} setModo={setModo} estrecho={estrecho} />

            <BarraPlancha
                m={m}
                panel={abierta && AMPLIAS.has(abierta) && !estrecho ? panelDe(abierta) : 0}
                cod={clima ? 'C-01' : 'R-01'}
                nom={
                    clima
                        ? vc === 'hoy'
                            ? 'Clima de hoy'
                            : vc === 'sep'
                              ? 'Lluvia ' + horaCorta(d.ll.H[hora] ?? '')
                              : 'Escenarios de lluvia'
                        : 'Riesgo por zona'
                }
            />

            <div className="pl-pests" style={{ '--pest-h': `${hPest}px` } as CSSProperties}>
                {lista.map((k, i) => {
                    const top = 16 + i * (hPest + 6);
                    const h = Math.min(ALTO[k], alto - 32);
                    const desplazar = Math.min(0, alto - 16 - top - h);
                    const Hoja = HOJAS[k];
                    const vacia = (k === 'zona' && !zonaSel) || (k === 'inmueble' && !inmSel);
                    return (
                        <div
                            key={k}
                            className={
                                'pl-fila' + (abierta === k ? ' abierta' : '') + (AMPLIAS.has(k) ? ' amplia' : '')
                            }
                        >
                            <button
                                type="button"
                                className="pest"
                                aria-expanded={abierta === k}
                                aria-controls={`hoja-${k}`}
                                onClick={() => {
                                    abrir(abierta === k ? null : k);
                                    if (k === 'clima' && abierta !== k) setModo('clima');
                                }}
                            >
                                <svg
                                    className="chev"
                                    width="16"
                                    height="16"
                                    viewBox="0 0 24 24"
                                    fill="none"
                                    stroke="currentColor"
                                    strokeWidth="2.4"
                                    strokeLinecap="round"
                                    strokeLinejoin="round"
                                    aria-hidden="true"
                                >
                                    <path d="M15 6l-6 6 6 6" />
                                </svg>
                                <span className="nom">{NOMBRE[k]}</span>
                                {k === 'plan' && iaEnCurso && (
                                    <span
                                        className="pest-ia"
                                        role="img"
                                        aria-label="Segunda opinión de la IA en curso"
                                        title="Segunda opinión de la IA en curso"
                                    />
                                )}
                            </button>
                            <div
                                className="caja"
                                id={`hoja-${k}`}
                                style={{ '--top': `${desplazar}px` } as CSSProperties}
                            >
                                <div
                                    className={
                                        'pl-card' +
                                        (AMPLIAS.has(k) ? ' amplia' : '') +
                                        (k === 'plan' && planAmplio ? ' amplio' : '')
                                    }
                                    style={{ '--alto': `${h}px` } as CSSProperties}
                                    role="region"
                                    aria-label={NOMBRE[k]}
                                >
                                    {(abierta === k || ultima === k) &&
                                        vacia &&
                                        (k === 'zona' ? (
                                            <>
                                                <p className="pl-nota">Elige una zona para ver su detalle:</p>
                                                <div className="pl-vacia-zonas">
                                                    {Object.keys(d.zonas)
                                                        .sort()
                                                        .map((id) => (
                                                            <button
                                                                key={id}
                                                                type="button"
                                                                className="sec"
                                                                onClick={() => elegirZona(id)}
                                                            >
                                                                <b>{id}</b> · {d.zonas[id].nom}
                                                            </button>
                                                        ))}
                                                </div>
                                            </>
                                        ) : (
                                            <>
                                                <p className="pl-nota">
                                                    Elige una vivienda en el mapa o en la lista de Visitas.
                                                </p>
                                                <button type="button" className="prim" onClick={() => abrir('visitas')}>
                                                    Ir a Visitas
                                                </button>
                                            </>
                                        ))}
                                    {(abierta === k || ultima === k) && !vacia && (
                                        <Hoja
                                            rol={rol}
                                            elegirZona={elegirZona}
                                            elegirInm={elegirInm}
                                            verZona={verZona}
                                            visitar={visitar}
                                            pedida={pedida}
                                            atender={atender}
                                            vc={vc}
                                            setVc={(v) => {
                                                setVc(v);
                                                setModo('clima');
                                            }}
                                            vd={vd}
                                            setVd={setVd}
                                            hora={hora}
                                            setHora={setHora}
                                            plan={
                                                puedeAmpliar && !estrecho
                                                    ? {
                                                          amplio: planAmplio,
                                                          alternar: alternarPlan,
                                                          columnas: columnasPlan(ancho, planAmplio),
                                                      }
                                                    : null
                                            }
                                        />
                                    )}
                                </div>
                            </div>
                        </div>
                    );
                })}
            </div>
        </div>
    );
}

function Convenciones({
    modo,
    setModo,
    estrecho,
}: {
    modo: 'riesgo' | 'clima';
    setModo: (m: 'riesgo' | 'clima') => void;
    estrecho: boolean;
}) {
    const [plegada, setPlegada] = useState(estrecho);
    useEffect(() => setPlegada(estrecho), [estrecho]);
    return (
        <div className="pl-hoja pl-conv" data-plegada={plegada}>
            <div className="pl-conv-cab">
                <p>Convenciones</p>
                <button
                    type="button"
                    className="pl-conv-tog"
                    aria-expanded={!plegada}
                    aria-controls="pl-conv-cuerpo"
                    onClick={() => setPlegada(!plegada)}
                >
                    {plegada ? 'Ver' : 'Ocultar'}
                </button>
            </div>
            <div id="pl-conv-cuerpo" className="pl-conv-cuerpo">
                <div className="segs">
                    <button
                        type="button"
                        className={'seg' + (modo === 'riesgo' ? ' on' : '')}
                        aria-pressed={modo === 'riesgo'}
                        onClick={() => setModo('riesgo')}
                    >
                        Riesgo
                    </button>
                    <button
                        type="button"
                        className={'seg' + (modo === 'clima' ? ' on' : '')}
                        aria-pressed={modo === 'clima'}
                        onClick={() => setModo('clima')}
                    >
                        Clima
                    </button>
                </div>
                {modo === 'riesgo' ? (
                    <>
                        <div className="pl-ley">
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
                            <span>Amenaza alta</span>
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
                            <span>Amenaza media</span>
                            <svg width="28" height="16" aria-hidden="true">
                                <path d="M1 12C8 4 18 14 27 5" fill="none" stroke="#2b6f8e" strokeWidth="2" />
                            </svg>
                            <span>Cauce</span>
                        </div>
                        <p className="et" style={{ marginTop: 12 }}>
                            Riesgo de la zona
                        </p>
                        <div className="pl-rampa">
                            <span>Menor</span>
                            <span className="barra" />
                            <span>Mayor</span>
                        </div>
                        <p className="et" style={{ marginTop: 10 }}>
                            Nivel del inmueble
                        </p>
                        <div className="pl-niveles">
                            {NIVELES.map((n) => (
                                <span key={n}>
                                    <span className="punto" style={{ background: COLOR_NIVEL[n] }} />
                                    {NOM[n]}
                                </span>
                            ))}
                        </div>
                    </>
                ) : (
                    <div className="pl-ley-clima">
                        <span>
                            <span className="caja-c" style={{ borderColor: '#3d7f4f' }} />
                            Normal
                        </span>
                        <span>
                            <span className="caja-c" style={{ borderColor: '#9a6f0b' }} />
                            Atención
                        </span>
                        <span>
                            <span className="caja-c" style={{ borderColor: '#c62f2f' }} />
                            Alerta
                        </span>
                        <span>
                            <svg width="14" height="12" aria-hidden="true">
                                <path d="M7 1L13 11H1Z" fill="#15191e" />
                            </svg>
                            Estación, mm 24 h
                        </span>
                    </div>
                )}
            </div>
        </div>
    );
}

/** Encuadre de la ciudad con un panel ancho de `panel` px abierto a la derecha (0 = sin panel). */
/** Margen del mapa para el panel abierto; si el panel casi lo tapa todo (hoja Plan a todo el ancho), la ciudad se
 *  encuadra centrada debajo, porque un margen mayor que el mapa no deja encuadrar. */
const encuadre = (panel: number) =>
    panel && innerWidth - panel - MARGEN_PEST - 2 * ENCUADRE.left >= 240
        ? { ...ENCUADRE, right: panel + MARGEN_PEST + ENCUADRE.left }
        : ENCUADRE;

function BarraPlancha({ m, cod, nom, panel }: { m: Mapa | null; cod: string; nom: string; panel: number }) {
    const { d } = useEstado();
    const [esc, setEsc] = useState(() => (m ? escalaBarra(m) : { px: 0, etiqueta: '' }));
    useEffect(() => {
        if (!m) return;
        const f = () => setEsc(escalaBarra(m));
        f();
        m.on('move', f);
        return () => {
            m.off('move', f);
        };
    }, [m]);
    const animate = () => !quieto();
    return (
        <div className="pl-hoja pl-barra">
            <div className="pl-barra-cod">
                <span className="pl-et">Plancha {cod}</span>
                <span className="pl-barra-nom">{nom}</span>
            </div>
            <div className="pl-barra-esc">
                <svg width={esc.px} height="8" aria-hidden="true">
                    <rect x="0" y="1" width={esc.px / 2} height="6" fill="#15191e" />
                    <rect x={esc.px / 2} y="1" width={esc.px / 2} height="6" fill="#fff" stroke="#15191e" />
                </svg>
                <span>{esc.etiqueta}</span>
            </div>
            <div className="pl-barra-norte">
                <svg width="20" height="30" viewBox="0 0 20 30" role="img" aria-label="Norte">
                    <path d="M10 2L16 20L10 16L4 20Z" fill="#15191e" />
                    <text
                        x="10"
                        y="29"
                        textAnchor="middle"
                        fontFamily="Barlow Semi Condensed, sans-serif"
                        fontSize="10"
                        fontWeight="600"
                    >
                        N
                    </text>
                </svg>
            </div>
            <div className="pl-barra-zoom">
                <button type="button" className="zbtn" aria-label="Alejar" onClick={() => m && acercar(m, -1)}>
                    <svg width="16" height="16" viewBox="0 0 16 16" aria-hidden="true">
                        <path d="M3 8h10" stroke="currentColor" strokeWidth="1.8" />
                    </svg>
                </button>
                <button type="button" className="zbtn" aria-label="Acercar" onClick={() => m && acercar(m, 1)}>
                    <svg width="16" height="16" viewBox="0 0 16 16" aria-hidden="true">
                        <path d="M3 8h10M8 3v10" stroke="currentColor" strokeWidth="1.8" />
                    </svg>
                </button>
                <button
                    type="button"
                    className="zbtn"
                    aria-label="Ver toda la ciudad"
                    onClick={() => {
                        const b = limites(d);
                        if (m && b) m.fitBounds(b, { padding: encuadre(panel), animate: animate() });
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
            <div className="pl-barra-fuente">
                <span>Base: OpenStreetMap</span>
                <span>Datos sintéticos</span>
            </div>
        </div>
    );
}
