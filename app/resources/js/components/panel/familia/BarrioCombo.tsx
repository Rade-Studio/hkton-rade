import { useState } from 'react';

import { filtrarBarrios, plegar } from '../../../lib/direccion';
import type { Barrio } from '../../../types/panel';

/** Barrio con autocompletado sobre la lista pública (combobox con listbox, patrón ARIA). */
export function BarrioCombo({
    barrios,
    valor,
    onCambio,
}: {
    barrios: Barrio[];
    valor: string;
    onCambio: (texto: string) => void;
}) {
    const [abierto, setAbierto] = useState(false);
    const [activo, setActivo] = useState(-1);
    const opciones = filtrarBarrios(barrios, valor);
    const visible = abierto && opciones.length > 0;

    const elegir = (b: Barrio) => {
        onCambio(b.b);
        setAbierto(false);
        setActivo(-1);
    };

    return (
        <div className="cbx">
            <input
                id="barrio"
                className="fam-in"
                role="combobox"
                aria-autocomplete="list"
                aria-expanded={visible}
                aria-controls="barrio-lista"
                aria-activedescendant={visible && activo >= 0 ? `barrio-op-${activo}` : undefined}
                aria-describedby="barrio-ayuda"
                autoComplete="off"
                spellCheck={false}
                placeholder="Escribe las primeras letras, p. ej. porv"
                value={valor}
                onChange={(e) => {
                    onCambio(e.target.value);
                    setAbierto(true);
                    setActivo(e.target.value.trim() ? 0 : -1);
                }}
                onFocus={() => setAbierto(true)}
                onBlur={() => setAbierto(false)}
                onKeyDown={(e) => {
                    if (e.key === 'ArrowDown' || e.key === 'ArrowUp') {
                        e.preventDefault();
                        const paso = e.key === 'ArrowDown' ? 1 : -1;
                        setAbierto(true);
                        if (opciones.length) setActivo((a) => (a + paso + opciones.length) % opciones.length);
                    } else if (e.key === 'Enter' && visible && activo >= 0) {
                        e.preventDefault();
                        elegir(opciones[activo]);
                    } else if (e.key === 'Escape' && visible) {
                        e.preventDefault();
                        setAbierto(false);
                    }
                }}
            />
            {visible && (
                <ul className="cbx-lista" id="barrio-lista" role="listbox" aria-label="Barrios">
                    {opciones.map((b, k) => (
                        <li
                            key={b.b}
                            id={`barrio-op-${k}`}
                            role="option"
                            aria-selected={k === activo}
                            className="cbx-op"
                            onMouseDown={(e) => e.preventDefault()}
                            onMouseEnter={() => setActivo(k)}
                            onClick={() => elegir(b)}
                        >
                            <span>
                                <Resaltado texto={b.b} q={valor} />
                            </span>
                            <small>{b.z.length > 1 ? `${b.z.length} zonas` : b.z[0]}</small>
                        </li>
                    ))}
                </ul>
            )}
        </div>
    );
}

function Resaltado({ texto, q }: { texto: string; q: string }) {
    const k = q.trim() ? plegar(texto).indexOf(plegar(q).trim()) : -1;
    if (k < 0) return <>{texto}</>;
    const fin = k + q.trim().length;
    return (
        <>
            {texto.slice(0, k)}
            <mark>{texto.slice(k, fin)}</mark>
            {texto.slice(fin)}
        </>
    );
}
