import type { Map as Mapa } from 'maplibre-gl';
import { createContext, useContext, type RefObject } from 'react';

import type { Filtros } from '../../lib/panel';
import type { Financiacion } from '../../lib/presupuesto';
import type { Fuente, PanelDatos } from '../../types/panel';

/** Estado compartido por las pestañas del panel (el `ST` del lienzo). Vive en el layout persistente. */
export interface EstadoPanel {
    d: PanelDatos;
    /** inmueble elegido (índice en d.inm) */
    sel: number | null;
    setSel: (k: number | null) => void;
    /** zona elegida en el plan */
    zona: string;
    setZona: (z: string) => void;
    f: Filtros;
    setF: (f: Filtros) => void;
    capa: 'puntos' | 'calor';
    setCapa: (c: 'puntos' | 'calor') => void;
    /** cortina Hoy / Con el plan, en % */
    cort: number;
    setCort: (v: number) => void;
    /** presupuesto en millones de pesos */
    pres: number;
    setPres: (v: number) => void;
    financ: Financiacion;
    /** fuentes encendidas (se cambian en Fuentes de datos) */
    fon: Record<'open_meteo' | 'nasa_power', boolean>;
    setFon: (f: Record<'open_meteo' | 'nasa_power', boolean>) => void;
    /** cámara común de los mapas: se conserva al cambiar de pestaña */
    vista: RefObject<{ center: [number, number]; zoom: number } | null>;
    /** mapas abiertos que comparten cámara (la cortina del plan mueve los dos a la vez) */
    mapas: RefObject<Set<Mapa>>;
    abrirFicha: (k: number) => void;
    abrirOrigen: (f: Fuente['id']) => void;
}

export const Estado = createContext<EstadoPanel | null>(null);

export function useEstado(): EstadoPanel {
    const e = useContext(Estado);
    if (!e) throw new Error('useEstado fuera del panel');
    return e;
}

/** Variante de la condición de hoy según las fuentes encendidas: '11', '01', '10' o '00'. */
export function useClave(): string {
    const { fon } = useEstado();
    return (fon.open_meteo ? '1' : '0') + (fon.nasa_power ? '1' : '0');
}
