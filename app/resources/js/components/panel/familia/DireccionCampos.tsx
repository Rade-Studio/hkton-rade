import { useRef, type ClipboardEvent, type InputHTMLAttributes, type KeyboardEvent } from 'react';

import { VIAS, formatear, leerDireccion, type Direccion } from '../../../lib/direccion';

type Campo = 'num' | 'letra' | 'cruce' | 'letraCruce' | 'placa';

/**
 * Dirección por partes: vía, número # cruce - placa. «#» salta al cruce y «-» a la placa; al pegar o escribir
 * una dirección completa en cualquier casilla se reparte sola.
 */
export function DireccionCampos({ valor, onCambio }: { valor: Direccion; onCambio: (d: Direccion) => void }) {
    const refs = useRef<Partial<Record<Campo, HTMLInputElement | null>>>({});
    const texto = formatear(valor);

    const repartir = (crudo: string) => {
        const d = leerDireccion(crudo);
        if (!d.num) return false;
        onCambio(d);
        refs.current[d.placa ? 'placa' : d.cruce ? 'cruce' : 'num']?.focus();
        return true;
    };
    const alPegar = (e: ClipboardEvent<HTMLInputElement>) => {
        const crudo = e.clipboardData.getData('text');
        if (/[\s#-]/.test(crudo.trim()) && repartir(crudo)) e.preventDefault();
    };
    const saltar = (e: KeyboardEvent<HTMLInputElement>, tecla: string, destino: Campo) => {
        if (e.key !== tecla) return;
        e.preventDefault();
        refs.current[destino]?.focus();
    };
    const numero = (campo: 'num' | 'cruce', letra: 'letra' | 'letraCruce', crudo: string) => {
        if (/[a-z]{2,}.*\d|#/i.test(crudo) && repartir(crudo)) return;
        const [, digitos = '', resto = ''] = crudo.match(/^(\d*)\s*(.*)$/) ?? [];
        onCambio({ ...valor, [campo]: digitos, ...(resto ? { [letra]: resto.toUpperCase() } : {}) });
        if (resto) refs.current[letra]?.focus();
    };
    const campo = (c: Campo, etiqueta: string, extra: InputHTMLAttributes<HTMLInputElement>) => (
        <label>
            {etiqueta}
            <input
                ref={(el) => {
                    refs.current[c] = el;
                }}
                className="fam-in"
                value={valor[c]}
                onChange={(e) =>
                    c === 'num' || c === 'cruce'
                        ? numero(c, c === 'num' ? 'letra' : 'letraCruce', e.target.value)
                        : onCambio({ ...valor, [c]: e.target.value })
                }
                onPaste={alPegar}
                autoComplete="off"
                spellCheck={false}
                {...extra}
            />
        </label>
    );

    return (
        <fieldset className="dir">
            <legend>
                Dirección de tu vivienda <span className="et">· con la clave</span>
            </legend>
            <div className="dir-g">
                <label className="dir-via">
                    Vía
                    <select
                        className="fam-in"
                        value={valor.via}
                        onChange={(e) => onCambio({ ...valor, via: e.target.value })}
                    >
                        {VIAS.map((v) => (
                            <option key={v}>{v}</option>
                        ))}
                    </select>
                </label>
                {campo('num', 'Número', {
                    inputMode: 'numeric',
                    placeholder: '60',
                    'aria-label': 'Número de la vía',
                    onKeyDown: (e) => saltar(e, '#', 'cruce'),
                })}
                {campo('letra', 'Letra', {
                    placeholder: 'A',
                    'aria-label': 'Letra, Bis o sentido de la vía',
                    autoCapitalize: 'characters',
                    onKeyDown: (e) => saltar(e, '#', 'cruce'),
                })}
                <span className="dir-s" aria-hidden="true">
                    #
                </span>
                {campo('cruce', 'Cruce', {
                    inputMode: 'numeric',
                    placeholder: '28',
                    'aria-label': 'Número del cruce',
                    onKeyDown: (e) => saltar(e, '-', 'placa'),
                })}
                {campo('letraCruce', 'Letra', {
                    placeholder: 'B',
                    'aria-label': 'Letra del cruce',
                    autoCapitalize: 'characters',
                    onKeyDown: (e) => saltar(e, '-', 'placa'),
                })}
                <span className="dir-s" aria-hidden="true">
                    -
                </span>
                {campo('placa', 'Placa', { inputMode: 'numeric', placeholder: '12', 'aria-label': 'Placa' })}
            </div>
            <p className="dir-prev" aria-live="polite">
                <span className="et">Así la buscamos:</span>
                {texto ? <b>{texto}</b> : <span className="et">escribe el número de la vía</span>}
            </p>
            <p className="fam-ayuda">
                Puedes pegarla completa en cualquier casilla: «Cra 28 No. 60-12» o «cl 60 28 12».
            </p>
        </fieldset>
    );
}
