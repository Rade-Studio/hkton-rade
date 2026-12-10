import '../../../css/planes.css';

import { useEffect, useState, type ReactNode } from 'react';

/** Segundos desde `inicio` (ms), contados cada segundo mientras se muestra. */
export function useSegundos(inicio: number | null): number {
    const [ahora, setAhora] = useState(() => Date.now());
    useEffect(() => {
        if (inicio === null) return;
        setAhora(Date.now());
        const t = setInterval(() => setAhora(Date.now()), 1000);
        return () => clearInterval(t);
    }, [inicio]);
    return inicio === null ? 0 : Math.max(0, Math.floor((ahora - inicio) / 1000));
}

/**
 * Espera de una consulta larga (S5 de odd/tasks/planes.md): barra indeterminada, segundos transcurridos y, si se
 * piden, tarjetas de relleno. No promete avance: no se sabe cuánto falta.
 */
export function Espera({
    segundos,
    children,
    fondo = false,
    tarjetas = 0,
    clase = '',
}: {
    segundos: number;
    children: ReactNode;
    /** la consulta sigue aunque se cambie de parte o de hoja */
    fondo?: boolean;
    tarjetas?: number;
    clase?: string;
}) {
    return (
        <div className={('espera ' + clase).trim()}>
            <div className="espera-barra" aria-hidden="true">
                <span />
            </div>
            <p className="espera-texto">
                <span role="status">{children}</span>{' '}
                <span className="espera-s" aria-hidden="true">
                    {segundos} s
                </span>
            </p>
            {fondo && (
                <p className="pl-sub espera-fondo">
                    Sigue en segundo plano: puedes cambiar de parte o de hoja y volver; el resultado aparecerá aquí.
                </p>
            )}
            {tarjetas > 0 && (
                <div className="espera-tarjetas" aria-hidden="true">
                    {Array.from({ length: tarjetas }, (_, k) => (
                        <div key={k} className="espera-tarjeta">
                            <span />
                            <span />
                            <span />
                        </div>
                    ))}
                </div>
            )}
        </div>
    );
}
