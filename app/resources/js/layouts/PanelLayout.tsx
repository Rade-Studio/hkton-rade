import { usePage } from '@inertiajs/react';
import type { Map as Mapa } from 'maplibre-gl';
import { useCallback, useEffect, useMemo, useRef, useState, type ReactNode } from 'react';

import { alCambiarLosDatos } from '../components/panel/datos/carga';
import { Estado, type EstadoPanel } from '../components/panel/estado';
import { Modal, type Abierto } from '../components/panel/Modal';
import { SIN_FILTROS, rolDe, type Rol, type Seccion } from '../lib/panel';
import { financiar } from '../lib/presupuesto';
import type { PanelDatos } from '../types/panel';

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

/** Cascarón: carga los datos del rol y los comparte con la plancha (Planeación y Campo) o la vista ciudadana. */
export default function PanelLayout({ children }: { children: ReactNode }) {
    const { seccion } = usePage<{ seccion: Seccion }>().props;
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

    // Planeación y Campo: la plancha ocupa toda la pantalla; Ciudadanía trae su propia barra (Ciudadano.dc.html).
    return <div className={rol === 'publico' ? undefined : 'plancha-raiz'}>{contenido}</div>;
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
