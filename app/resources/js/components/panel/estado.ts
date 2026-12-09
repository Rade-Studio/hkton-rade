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
    /** vista común de todos los mapas: [x, y, ancho, alto] */
    vb: number[];
    vb0: number[];
    setVb: (vb: number[]) => void;
    /** se acaba de arrastrar un mapa: el clic que sigue no elige nada */
    arrastro: RefObject<boolean>;
    abrirFicha: (k: number) => void;
    abrirOrigen: (f: Fuente['id']) => void;
}

export const Estado = createContext<EstadoPanel | null>(null);

export function useEstado(): EstadoPanel {
    const e = useContext(Estado);
    if (!e) throw new Error('useEstado fuera del panel');
    return e;
}
