import { Map as MapaGL, setWorkerUrl } from 'maplibre-gl';
import trabajador from 'maplibre-gl/dist/maplibre-gl-worker.mjs?worker&url';
import 'maplibre-gl/dist/maplibre-gl.css';
import { useEffect, useRef } from 'react';

import { repintarBase } from '../../lib/plancha/capas';

setWorkerUrl(trabajador);

/** Plano de Barranquilla sin datos de hogares ni interacción: la base de OpenStreetMap con los tonos de la plancha. */
export function MapaVista() {
    const caja = useRef<HTMLDivElement>(null);
    useEffect(() => {
        const c = caja.current;
        if (!c) return;
        let m: MapaGL;
        try {
            m = new MapaGL({
                container: c,
                style: 'https://tiles.openfreemap.org/styles/positron',
                center: [-74.83, 10.985],
                zoom: 12.05,
                interactive: false,
                attributionControl: false,
            });
        } catch {
            // sin WebGL queda el fondo de plano
            return;
        }
        m.on('style.load', () => repintarBase(m));
        m.on('error', (e) => console.warn('Mapa de ingreso:', e.error?.message ?? e));
        return () => m.remove();
    }, []);
    return <div ref={caja} className="ing-mapa-gl" aria-hidden="true" />;
}
