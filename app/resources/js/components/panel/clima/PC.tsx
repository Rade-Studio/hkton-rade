import { CLS, NIVC } from '../../../lib/clima';
import type { NivelClima } from '../../../types/panel';

/** Pastilla del nivel de clima (pC del lienzo). */
export function PC({ n, t }: { n: NivelClima; t?: string }) {
    return <span className={`pastilla ${CLS[n]}`}>{t || NIVC[n]}</span>;
}

/** Leyenda de los niveles de clima bajo los mapas (leyC del lienzo). */
export function LeyendaClima() {
    return (
        <div className="leyenda">
            {(['normal', 'atencion', 'alerta', 'sin_datos'] as const).map((n) => (
                <PC key={n} n={n} />
            ))}
        </div>
    );
}
