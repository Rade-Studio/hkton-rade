import { useRef, type ClipboardEvent, type InputHTMLAttributes } from 'react';

import { VIAS, escribir, formatear, type Campo, type Direccion } from '../../../lib/direccion';

/**
 * Dirección por partes: vía, número # cruce - placa. «#» salta al cruce y «-» a la placa; al pegar o escribir
 * una dirección completa en cualquier casilla se reparte sola.
 */
export function DireccionCampos({ valor, onCambio }: { valor: Direccion; onCambio: (d: Direccion) => void }) {
    const refs = useRef<Partial<Record<Campo, HTMLInputElement | null>>>({});
    const texto = formatear(valor);

    const cambiar = (c: Campo, crudo: string) => {
        const { dir, foco } = escribir(valor, c, crudo);
        onCambio(dir);
        if (foco) refs.current[foco]?.focus();
    };
    // Al pegar se lee solo lo pegado, no lo que ya tenía la casilla.
    const alPegar = (c: Campo) => (e: ClipboardEvent<HTMLInputElement>) => {
        const crudo = e.clipboardData.getData('text');
        if (c === 'placa' || !/[\s#-]/.test(crudo.trim())) return;
        e.preventDefault();
        cambiar(c, crudo);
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
                onChange={(e) => cambiar(c, e.target.value)}
                onPaste={alPegar(c)}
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
                })}
                {campo('letra', 'Letra', {
                    placeholder: 'A',
                    'aria-label': 'Letra, Bis o sentido de la vía',
                    autoCapitalize: 'characters',
                })}
                <span className="dir-s" aria-hidden="true">
                    #
                </span>
                {campo('cruce', 'Cruce', {
                    inputMode: 'numeric',
                    placeholder: '28',
                    'aria-label': 'Número del cruce',
                })}
                {campo('letraCruce', 'Letra', {
                    placeholder: 'B',
                    'aria-label': 'Letra del cruce',
                    autoCapitalize: 'characters',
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
