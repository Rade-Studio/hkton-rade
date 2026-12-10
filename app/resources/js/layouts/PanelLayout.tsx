import { Link, router, usePage } from '@inertiajs/react';
import type { Map as Mapa } from 'maplibre-gl';
import { useCallback, useEffect, useMemo, useRef, useState, type ReactNode } from 'react';

import { alCambiarLosDatos } from '../components/panel/datos/carga';
import { Estado, type EstadoPanel } from '../components/panel/estado';
import { Modal, type Abierto } from '../components/panel/Modal';
import { SIN_FILTROS, ROLES, grupoDe, rolDe, type Icono, type Rol, type Seccion } from '../lib/panel';
import { financiar } from '../lib/presupuesto';
import type { Usuario } from '../pages/Panel';
import type { PanelDatos } from '../types/panel';

const ICO: Record<Icono, ReactNode> = {
    mapa: <path d="M9 4 3 6v14l6-2 6 2 6-2V4l-6 2zM9 4v14M15 6v14" />,
    plan: <path d="M9 6h11M9 12h11M9 18h11M4 6l1 1 2-2M4 12l1 1 2-2M4 18l1 1 2-2" />,
    condicion: <path d="M12 3v2M5.6 5.6l1.4 1.4M3 12h2M16 9a4 4 0 0 0-7.5 2M8 20h9a4 4 0 0 0 0-8h-1a5 5 0 0 0-8.9 3" />,
    fuentes: (
        <path d="M4 6c0-1.7 3.6-3 8-3s8 1.3 8 3-3.6 3-8 3-8-1.3-8-3zM4 6v6c0 1.7 3.6 3 8 3s8-1.3 8-3V6M4 12v6c0 1.7 3.6 3 8 3s8-1.3 8-3v-6" />
    ),
    publico: (
        <path d="M16 20v-2a4 4 0 0 0-8 0v2M12 12a3 3 0 1 0 0-6 3 3 0 0 0 0 6M21 20v-1.5a3 3 0 0 0-3-3M3 20v-1.5a3 3 0 0 1 3-3" />
    ),
};

/** Última pestaña visitada de cada grupo del menú (ULTIMA del lienzo). */
const ULTIMA: Record<string, Seccion> = {};

/** Pide los datos del panel para el rol; en desarrollo, si falla, usa el fixture extraído del lienzo. */
async function cargarDatos(rol: Rol): Promise<PanelDatos> {
    try {
        const r = await fetch(`/api/panel?ver=${rol}`, { headers: { Accept: 'application/json' } });
        if (!r.ok) throw new Error(`GET /api/panel: ${r.status}`);
        return (await r.json()) as PanelDatos;
    } catch (e) {
        if (!import.meta.env.DEV) throw e;
        const { default: url } = await import('../fixtures/panel.json?url');
        return (await (await fetch(url)).json()) as PanelDatos;
    }
}

/** Cascarón: la plancha para Planeación y Campo; para Ciudadanía, la barra superior, el menú y «Ver como» del lienzo 01. */
export default function PanelLayout({ children }: { children: ReactNode }) {
    const { seccion, auth } = usePage<{ seccion: Seccion; auth: { usuario: Usuario | null } }>().props;
    const rol = rolDe(seccion);
    const [datos, setDatos] = useState<{ rol: Rol; d: PanelDatos } | null>(null);
    const [error, setError] = useState(false);
    /** sube al publicar o activar una versión en Cargar datos: se vuelven a pedir los datos */
    const [version, setVersion] = useState(0);

    useEffect(() => alCambiarLosDatos(() => setVersion((v) => v + 1)), []);

    useEffect(() => {
        let vivo = true;
        cargarDatos(rol).then(
            (d) => vivo && setDatos({ rol, d }),
            () => vivo && setError(true),
        );
        return () => {
            vivo = false;
        };
    }, [rol, version]);

    const contenido =
        datos?.rol === rol ? (
            <Proveedor key={`${datos.rol}-${version}`} d={datos.d}>
                {children}
            </Proveedor>
        ) : error ? (
            <p className="vacio pag">No se pudieron cargar los datos del panel.</p>
        ) : null;

    // Planeación y Campo: la plancha ocupa toda la pantalla, sin barra superior ni «Ver como».
    if (rol !== 'publico') return <div className="plancha-raiz">{contenido}</div>;

    return (
        <>
            <header className="top">
                <div className="marca">
                    <svg width="26" height="26" viewBox="0 0 24 24" aria-hidden="true">
                        <path className="esc" d="M12 2 4 5v6c0 5 3.4 9.4 8 11 4.6-1.6 8-6 8-11V5z" />
                        <path className="chk" d="M8 12.5l2.6 2.6L16 9.8" strokeWidth="2" fill="none" />
                    </svg>
                    <span>Territorio Previene</span>
                </div>
                <Nav seccion={seccion} />
                <div>
                    <VerComo rol={rol} usuario={auth.usuario} />
                </div>
            </header>
            <SubNav seccion={seccion} />
            <main id="vista" data-tab={seccion}>
                {/* al cambiar de rol (Ver como, Salir) la pestaña nueva espera sus datos: los del rol anterior tienen otra forma */}
                {contenido}
            </main>
        </>
    );
}

function enlace(s: Seccion, t: string, actual: Seccion) {
    return (
        <Link key={s} href={`/${s}`} aria-current={actual === s ? 'page' : undefined}>
            <span>{t}</span>
        </Link>
    );
}

function Nav({ seccion }: { seccion: Seccion }) {
    const R = ROLES[rolDe(seccion)],
        g = grupoDe(seccion);
    ULTIMA[g.nom] = seccion;
    return (
        <nav aria-label="Secciones">
            {R.grupos.length === 1
                ? g.tabs.map(([s, t]) => enlace(s, t, seccion))
                : R.grupos.map((x) => (
                      <Link
                          key={x.nom}
                          href={`/${ULTIMA[x.nom] || x.tabs[0][0]}`}
                          aria-current={x === g ? 'page' : undefined}
                      >
                          <svg viewBox="0 0 24 24" aria-hidden="true">
                              {ICO[x.ico]}
                          </svg>
                          <span>{x.nom}</span>
                      </Link>
                  ))}
        </nav>
    );
}

function SubNav({ seccion }: { seccion: Seccion }) {
    const R = ROLES[rolDe(seccion)],
        uno = R.grupos.length === 1;
    return (
        <nav className="subnav" aria-label="Pestañas de la sección" hidden={uno}>
            {uno ? null : grupoDe(seccion).tabs.map(([s, t]) => enlace(s, t, seccion))}
        </nav>
    );
}

/** Qué vistas puede pedir cada rol (Rol::puede_ver del backend); sin sesión, solo la pública. */
const puedeVer = (usuario: Usuario | null, vista: Rol) =>
    usuario?.rol === 'planeacion' || vista === 'publico' || (usuario?.rol === 'campo' && vista === 'campo');

function VerComo({ rol, usuario }: { rol: Rol; usuario: Usuario | null }) {
    const [abierto, setAbierto] = useState(false);
    const caja = useRef<HTMLDivElement>(null);
    const menu = useRef<HTMLDivElement>(null);

    useEffect(() => {
        if (!abierto) return;
        menu.current?.querySelector<HTMLElement>('[aria-checked=true]')?.focus();
        const fuera = (e: MouseEvent) => {
            if (!caja.current?.contains(e.target as Node)) setAbierto(false);
        };
        const esc = (e: KeyboardEvent) => {
            if (e.key === 'Escape') setAbierto(false);
        };
        document.addEventListener('click', fuera);
        document.addEventListener('keydown', esc);
        return () => {
            document.removeEventListener('click', fuera);
            document.removeEventListener('keydown', esc);
        };
    }, [abierto]);

    return (
        <div className="rolsel" ref={caja}>
            <button
                className="rol-btn"
                aria-haspopup="menu"
                aria-expanded={abierto}
                onClick={() => setAbierto(!abierto)}
            >
                <span className="et">Ver como</span> <b>{ROLES[rol].nom}</b> <span aria-hidden="true">▾</span>
            </button>
            <div className="rol-menu" role="menu" hidden={!abierto} ref={menu}>
                {(Object.keys(ROLES) as Rol[]).map((r) => (
                    <button
                        key={r}
                        role="menuitemradio"
                        aria-checked={r === rol}
                        onClick={() => {
                            setAbierto(false);
                            router.visit(puedeVer(usuario, r) ? `/${ROLES[r].grupos[0].tabs[0][0]}` : '/login');
                        }}
                    >
                        <b>{ROLES[r].nom}</b>
                        <small>{ROLES[r].desc}</small>
                    </button>
                ))}
                {usuario ? (
                    <button
                        role="menuitem"
                        onClick={() => {
                            setAbierto(false);
                            router.post('/logout');
                        }}
                    >
                        <b>Salir</b>
                        <small>{usuario.email}</small>
                    </button>
                ) : (
                    <button role="menuitem" onClick={() => router.visit('/login')}>
                        <b>Ingresar</b>
                        <small>Funcionarios de Planeación y Campo</small>
                    </button>
                )}
            </div>
        </div>
    );
}

/** Campo y Ciudadanía reciben un recorte de `DATA` (sin plan, meta ni prioridad en el público). */
function Proveedor({ d, children }: { d: PanelDatos; children: ReactNode }) {
    // Campo y Ciudadanía reciben un recorte de DATA sin plan, meta ni prioridad (S3).
    const plan = useMemo(() => d.plan ?? [], [d.plan]);
    const [sel, setSel] = useState<number | null>(d.op?.[0] ?? null);
    const [zona, setZona] = useState(plan[0]?.z ?? Object.keys(d.zonas)[0] ?? '');
    const [f, setF] = useState(SIN_FILTROS);
    const [capa, setCapa] = useState<'puntos' | 'calor'>('puntos');
    const [cort, setCort] = useState(50);
    const [pres, setPres] = useState(d.meta?.costo ?? 0);
    const [abierto, setAbierto] = useState<Abierto>(null);
    const vista = useRef<EstadoPanel['vista']['current']>(null);
    const mapas = useRef(new Set<Mapa>());
    const [fon, setFon] = useState({ open_meteo: true, nasa_power: true });
    const financ = useMemo(() => financiar(plan, pres), [plan, pres]);
    const cerrar = useCallback(() => setAbierto(null), []);

    const e: EstadoPanel = {
        d,
        sel,
        setSel,
        zona,
        setZona,
        f,
        setF,
        capa,
        setCapa,
        cort,
        setCort,
        pres,
        setPres,
        financ,
        fon,
        setFon,
        vista,
        mapas,
        abrirFicha: (k) => setAbierto({ tipo: 'ficha', k }),
        abrirOrigen: (x) => setAbierto({ tipo: 'origen', f: x }),
    };
    return (
        <Estado value={e}>
            {children}
            <Modal d={d} abierto={abierto} fon={fon} cerrar={cerrar} />
        </Estado>
    );
}
