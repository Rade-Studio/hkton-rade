import { useState, type ReactNode } from 'react';

import type { PanelDatos } from '../../types/panel';
import { soloCel } from './comun';

const REPORTES = [
    ['agua', 'Agua que sube, inundación o caño desbordado'],
    ['tierra', 'Grietas, muros que se inclinan o tierra que se mueve'],
    ['fuego', 'Humo o fuego en vegetación'],
    ['obra', 'Construcción nueva en una zona de riesgo'],
    ['otro', 'Otra situación de riesgo'],
];

/**
 * «Reporta un riesgo» (captura 26). El servidor todavía no recibe reportes: el formulario se muestra como el
 * diseño, pero no se envía ni se inventa un número de reporte; la salida es la Línea 123.
 */
export function Reporte({
    d,
    barrio,
    setBarrio,
    volver,
}: {
    d: PanelDatos;
    barrio: string;
    setBarrio: (b: string) => void;
    volver: ReactNode;
}) {
    const [tipo, setTipo] = useState('');
    const [ref, setRef] = useState('');
    const [txt, setTxt] = useState('');
    const [foto, setFoto] = useState('');
    const [cel, setCel] = useState('');
    return (
        <section className="civ-pant" aria-labelledby="t-rep">
            {volver}
            <h1 id="t-rep">Reporta un riesgo</h1>
            <p className="civ-lead">Cuéntanos qué ves. Un funcionario lo revisa y, si dejas tu número, te escribe.</p>
            <div className="civ-peligro">
                <span>¿Hay peligro ahora mismo? No esperes: llama.</span>
                <a href="tel:123">Línea 123</a>
            </div>
            <div className="civ-cuerpo">
                <fieldset className="civ-opciones">
                    <legend>¿Qué pasa?</legend>
                    {REPORTES.map(([k, t]) => (
                        <label key={k} className={'civ-op' + (tipo === k ? ' civ-on' : '')}>
                            <input type="radio" name="rtipo" checked={tipo === k} onChange={() => setTipo(k)} />
                            {t}
                        </label>
                    ))}
                </fieldset>
                <label className="civ-et" htmlFor="rbarrio">
                    Barrio
                </label>
                <input
                    id="rbarrio"
                    className="civ-in"
                    list="barrios-r"
                    placeholder="Ej.: El Porvenir"
                    value={barrio}
                    onChange={(e) => setBarrio(e.target.value)}
                />
                <datalist id="barrios-r">
                    {d.barrios.map((b) => (
                        <option key={b.b} value={b.b} />
                    ))}
                </datalist>
                <label className="civ-et" htmlFor="rref">
                    Dirección o punto de referencia <i>(opcional)</i>
                </label>
                <input
                    id="rref"
                    className="civ-in"
                    placeholder="Ej.: frente al parque, junto al caño"
                    value={ref}
                    onChange={(e) => setRef(e.target.value)}
                />
                <label className="civ-et" htmlFor="rtxt">
                    Cuéntanos más <i>(opcional)</i>
                </label>
                <textarea
                    id="rtxt"
                    className="civ-in"
                    placeholder="Qué viste y desde cuándo"
                    value={txt}
                    onChange={(e) => setTxt(e.target.value)}
                />
                <span className="civ-et">
                    Foto <i>(opcional)</i>
                </span>
                <label className="civ-sec civ-chico civ-archivo">
                    <input
                        type="file"
                        accept="image/*"
                        capture="environment"
                        aria-label="Agregar una foto"
                        onChange={(e) => setFoto(e.target.files?.[0]?.name ?? '')}
                    />
                    <svg
                        width="18"
                        height="18"
                        viewBox="0 0 24 24"
                        fill="none"
                        stroke="currentColor"
                        strokeWidth="1.8"
                        aria-hidden="true"
                    >
                        <path d="M4 8h3l2-3h6l2 3h3v11H4z" />
                        <circle cx="12" cy="13" r="3.5" />
                    </svg>
                    {foto ? `Foto: ${foto}` : 'Agregar una foto'}
                </label>
                <p className="civ-nota">Evita que salgan rostros o placas de vehículos.</p>
                <label className="civ-et" htmlFor="rcel">
                    Tu celular <i>(opcional)</i>
                </label>
                <input
                    id="rcel"
                    className="civ-in"
                    type="tel"
                    inputMode="numeric"
                    autoComplete="tel-national"
                    maxLength={12}
                    placeholder="Ej.: 300 123 4567"
                    style={{ maxWidth: 280 }}
                    value={cel}
                    onChange={(e) => setCel(soloCel(e.target.value))}
                />
                <p className="civ-nota" style={{ marginTop: 6 }}>
                    Solo para escribirte sobre este reporte. No se publica.
                </p>
                <div style={{ marginTop: 26, display: 'flex', alignItems: 'center', gap: 14, flexWrap: 'wrap' }}>
                    <button className="civ-prim" disabled>
                        Enviar reporte
                    </button>
                    <span className="civ-nota" style={{ margin: 0 }} role="status">
                        El envío de reportes en línea todavía no está disponible. Llama a la Línea 123.
                    </span>
                </div>
            </div>
        </section>
    );
}
