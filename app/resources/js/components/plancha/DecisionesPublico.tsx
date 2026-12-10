import { COLOR_ESTADO, ESTADOS } from '../../lib/decisiones';
import type { Zona } from '../../types/panel';

/** Pastilla pública del estado de la zona (S4: solo el estado, nada más). Sin estado no muestra nada. */
export default function DecisionesEstadoZona({ estado }: { estado: Zona['estado'] }) {
    if (!estado) return null;
    const c = COLOR_ESTADO[estado];
    return (
        <span className="civ-borde" style={{ marginLeft: 8, borderColor: c, color: c }}>
            {ESTADOS[estado]}
        </span>
    );
}
