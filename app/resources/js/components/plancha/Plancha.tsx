import { router, usePage } from '@inertiajs/react';
import type { Feature } from 'geojson';
import type { Map as Mapa } from 'maplibre-gl';
import {
    useCallback,
    useEffect,
    useMemo,
    useState,
    type ComponentProps,
    type ComponentType,
    type CSSProperties,
} from 'react';

import { centro, limites } from '../../lib/mapa';
import { NIVELES, NOM, RN, ROLES, type Rol, type Seccion } from '../../lib/panel';
import { nivelPlan } from '../../lib/presupuesto';
import type { Usuario } from '../../pages/Panel';
import type { Inmueble, NivelClima } from '../../types/panel';
import { useEstado } from '../panel/estado';
import { MapaBase } from '../panel/MapaBase';
import { useZonas } from '../panel/secciones/Condicion';
import { HOJAS, type Pest, type VistaClima, type VistaDatos } from './Hojas';
import { Logo } from './Logo';

/**
 * Props del modo «plancha» de MapaBase (feat/rework-mapa, T2).
 * TODO(T2): quitar este tipo local cuando MapaBase los declare; hoy MapaBase los ignora.
 */
interface PropsPlancha {
    estilo?: 'plancha';
    modo?: 'riesgo' | 'clima';
    climaZona?: Record<string, NivelClima>;
}
const MapaPlancha = MapaBase as ComponentType<ComponentProps<typeof MapaBase> & PropsPlancha>;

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
    const [m, setM] = useState(() => ({ alto: innerHeight, estrecho: matchMedia(ESTRECHO).matches }));
    useEffect(() => {
        const f = () => setM({ alto: innerHeight, estrecho: matchMedia(ESTRECHO).matches });
        addEventListener('resize', f);
        return () => removeEventListener('resize', f);
    }, []);
    return m;
}

/** Cascarón «Plancha del POT»: un mapa a pantalla completa con rótulo, convenciones, barra y hojas. */
export default function Plancha({ seccion, rol }: { seccion: Seccion; rol: Exclude<Rol, 'publico'> }) {
    const e = useEstado();
    const { d, mapas, setSel, setZona, financ, cort } = e;
    const { auth } = usePage<{ auth: { usuario: Usuario | null } }>().props;
    const { alto, estrecho } = useMedida();
    const [abierta, setAbierta] = useState<Pest | null>(() =>
        rol === 'campo' ? 'visitas' : (DESDE[seccion] ?? 'resumen'),
    );
    const [ultima, setUltima] = useState<Pest | null>(abierta);
    const [modo, setModo] = useState<'riesgo' | 'clima'>(DESDE[seccion] === 'clima' ? 'clima' : 'riesgo');
    const [vc, setVc] = useState<VistaClima>(seccion === 'escenarios' ? 'esc' : 'hoy');
    const [vd, setVd] = useState<VistaDatos>(seccion === 'fuentes' ? 'fue' : seccion === 'cargar' ? 'car' : 'cal');
    const [zonaSel, setZonaSel] = useState(false);
    const [inmSel, setInmSel] = useState(false);
    const [m, setM] = useState<Mapa | null>(null);

    // MapaBase registra su mapa al montarse (sus efectos corren antes que los del padre).
    useEffect(() => setM(mapas.current.values().next().value ?? null), [mapas]);
    // La plancha abre sin inmueble elegido: la pestaña Inmueble aparece al elegir uno.
    useEffect(() => setSel(null), [setSel]);

    const abrir = (k: Pest | null) => {
        setAbierta(k);
        if (k) setUltima(k);
    };
    const volar = useCallback(
        (c: number[] | null, zoom: number) => {
            if (!m || !c) return;
            m.flyTo({
                center: [c[0], c[1]],
                zoom: Math.max(m.getZoom(), zoom),
                offset: estrecho ? [0, -innerHeight * 0.2] : [-120, 0],
                animate: !quieto(),
            });
        },
        [m, estrecho],
    );
    const elegirZona = useCallback(
        (z: string) => {
            setZona(z);
            setZonaSel(true);
            setAbierta('zona');
            setUltima('zona');
            volar(centro((d.zonas[z]?.geo?.features ?? []) as Feature[]), 13.5);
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
            if (i.lon != null && i.lat != null) volar([i.lon, i.lat], 15);
        },
        [d, setSel, setZona, volar],
    );

    const zonasClima = useZonas();
    const clave = zonasClima.map((z) => `${z.id_zona}:${z.nivel}`).join();
    const niv = useMemo(() => {
        const n: Record<string, NivelClima> = {};
        zonasClima.forEach((z) => (n[z.id_zona] = z.nivel));
        return n;
        // eslint-disable-next-line react-hooks/exhaustive-deps
    }, [clave]);

    const fin = financ.fin;
    const conPlan = abierta === 'plan' && cort < 50;
    const nivel = useCallback((i: Inmueble) => nivelPlan(fin, i), [fin]);
    const mejora = useCallback((i: Inmueble) => RN[nivelPlan(fin, i)] > RN[i.n], [fin]);
    const clima = modo === 'clima';

    const lista = TABS[rol].filter((k) => (k !== 'zona' || zonaSel) && (k !== 'inmueble' || inmSel));
    // En pantallas bajas las pestañas se acortan para que las ocho quepan.
    const hPest = alto < 820 ? 84 : 88;
    const usuario = auth.usuario;

    return (
        <div className="plancha" data-modo={modo}>
            <div className="pl-mapa">
                <MapaPlancha
                    estilo="plancha"
                    modo={modo}
                    climaZona={niv}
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
                cod={clima ? 'C-01' : 'R-01'}
                nom={clima ? (vc === 'hoy' ? 'Clima de hoy' : 'Escenarios de lluvia') : 'Riesgo por zona'}
            />

            <div className="pl-pests" style={{ '--pest-h': `${hPest}px` } as CSSProperties}>
                {lista.map((k, i) => {
                    const top = 16 + i * (hPest + 6);
                    const h = Math.min(ALTO[k], alto - 32);
                    const desplazar = Math.min(0, alto - 16 - top - h);
                    const Hoja = HOJAS[k];
                    return (
                        <div key={k} className={'pl-fila' + (abierta === k ? ' abierta' : '')}>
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
                            </button>
                            <div
                                className="caja"
                                id={`hoja-${k}`}
                                style={{ '--top': `${desplazar}px` } as CSSProperties}
                            >
                                <div
                                    className={'pl-card' + (k === 'plan' ? ' ancha' : '')}
                                    style={{ '--alto': `${h}px` } as CSSProperties}
                                    role="region"
                                    aria-label={NOMBRE[k]}
                                >
                                    {(abierta === k || ultima === k) && (
                                        <Hoja
                                            rol={rol}
                                            elegirZona={elegirZona}
                                            elegirInm={elegirInm}
                                            vc={vc}
                                            setVc={(v) => {
                                                setVc(v);
                                                setModo('clima');
                                            }}
                                            vd={vd}
                                            setVd={setVd}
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

/** Escala gráfica del diseño (`escala`): el tramo redondo más largo que cabe en 94 px. */
function escala(m: Mapa | null) {
    if (!m) return { w: 0, txt: '' };
    const lat = m.getCenter().lat;
    const mpp = (40075016.686 * Math.cos((lat * Math.PI) / 180)) / (512 * 2 ** m.getZoom());
    const ms = [50, 100, 200, 250, 500, 1000, 2000, 2500, 5000, 10000, 20000];
    const v = ms.filter((x) => x / mpp <= 94).pop() ?? 50;
    return { w: Math.round(v / mpp), txt: v >= 1000 ? `${(v / 1000).toLocaleString('es-CO')} km` : `${v} m` };
}

function BarraPlancha({ m, cod, nom }: { m: Mapa | null; cod: string; nom: string }) {
    const { d } = useEstado();
    const [esc, setEsc] = useState(() => escala(m));
    useEffect(() => {
        if (!m) return;
        const f = () => setEsc(escala(m));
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
                <svg width={esc.w} height="8" aria-hidden="true">
                    <rect x="0" y="1" width={esc.w / 2} height="6" fill="#15191e" />
                    <rect x={esc.w / 2} y="1" width={esc.w / 2} height="6" fill="#fff" stroke="#15191e" />
                </svg>
                <span>{esc.txt}</span>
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
                <button
                    type="button"
                    className="zbtn"
                    aria-label="Alejar"
                    onClick={() => m?.zoomOut({ animate: animate() })}
                >
                    <svg width="16" height="16" viewBox="0 0 16 16" aria-hidden="true">
                        <path d="M3 8h10" stroke="currentColor" strokeWidth="1.8" />
                    </svg>
                </button>
                <button
                    type="button"
                    className="zbtn"
                    aria-label="Acercar"
                    onClick={() => m?.zoomIn({ animate: animate() })}
                >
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
                        if (m && b) m.fitBounds(b, { padding: 28, animate: animate() });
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
                <span>Datos sintéticos del reto</span>
            </div>
        </div>
    );
}
