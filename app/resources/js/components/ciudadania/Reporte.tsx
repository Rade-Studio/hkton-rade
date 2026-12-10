import { useState, type ReactNode } from 'react';

import { CEL_ERRADO, TIPOS_REPORTE, celMal, celOk, enviarReporte, type TipoReporte } from '../../lib/ciudadania';
import { mismoBarrio } from '../../lib/direccion';
import type { PanelDatos } from '../../types/panel';
import { soloCel } from './comun';
import { Consentimiento } from './Consentimiento';

const REPORTES = Object.entries(TIPOS_REPORTE) as [TipoReporte, string][];

/** «Reporta un riesgo» (captura 26) y, al enviarlo, «Recibimos tu reporte» con su número (captura 27). */
export function Reporte({
    d,
    barrio,
    setBarrio,
    volver,
    inicio,
}: {
    d: PanelDatos;
    barrio: string;
    setBarrio: (b: string) => void;
    volver: ReactNode;
    inicio: () => void;
}) {
    const [tipo, setTipo] = useState<TipoReporte | ''>('');
    const [ref, setRef] = useState('');
    const [txt, setTxt] = useState('');
    const [foto, setFoto] = useState('');
    const [cel, setCel] = useState('');
    const [acepta, setAcepta] = useState(false);
    const [enviando, setEnviando] = useState(false);
    const [error, setError] = useState('');
    const [numero, setNumero] = useState('');
    const listo = !!tipo && barrio.trim() !== '' && (cel.trim() === '' || celOk(cel)) && acepta;
    const enviar = async () => {
        if (!tipo) return;
        const zonas = d.barrios.find((b) => mismoBarrio(b.b, barrio))?.z;
        setEnviando(true);
        setError('');
        const r = await enviarReporte({
            tipo,
            barrio: barrio.trim(),
            zona: zonas?.length === 1 ? zonas[0] : null,
            referencia: ref,
            descripcion: txt,
            contacto: cel,
            acepta,
        });
        setEnviando(false);
        if (r.ok) setNumero(r.datos.numero);
        else setError(r.message);
    };
    if (numero)
        return (
            <section className="civ-pant" aria-labelledby="t-repok">
                <h1 id="t-repok">Recibimos tu reporte</h1>
                <div className="civ-radicado">
                    <span>Número de reporte</span>
                    <b>{numero}</b>
                    <span style={{ marginTop: 6 }}>
                        {tipo ? TIPOS_REPORTE[tipo] : ''}
                        {barrio ? ` · ${barrio}` : ''}
                    </span>
                </div>
                <div className="civ-cuerpo">
                    <p className="civ-h3">Qué pasa ahora</p>
                    <ol className="civ-pasos-sig">
                        <li>Un funcionario de gestión del riesgo lo revisa en las próximas 48 horas.</li>
                        <li>Si es urgente, lo pasa a bomberos o a la entidad que corresponda.</li>
                        <li>
                            {celOk(cel)
                                ? `Te escribiremos por SMS al ··· ${cel.replace(/\D/g, '').slice(-4)} cuando tengamos novedades.`
                                : 'Como no dejaste número, guarda el número de reporte para preguntar por él en la Línea 123.'}
                        </li>
                    </ol>
                </div>
                <div className="civ-acciones">
                    <button className="civ-prim" onClick={inicio}>
                        Volver al inicio
                    </button>
                    <button
                        className="civ-sec"
                        onClick={() => {
                            setTipo('');
                            setRef('');
                            setTxt('');
                            setFoto('');
                            setNumero('');
                        }}
                    >
                        Enviar otro reporte
                    </button>
                </div>
            </section>
        );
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
                    maxLength={1000}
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
                <p className="civ-nota">
                    Evita que salgan rostros o placas de vehículos. Por ahora la foto no se envía con el reporte:
                    guárdala por si un funcionario te la pide.
                </p>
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
                {celMal(cel) && (
                    <p className="civ-error" style={{ marginTop: 6 }}>
                        {CEL_ERRADO}
                    </p>
                )}
                <Consentimiento id="acepta-rep" acepta={acepta} setAcepta={setAcepta}>
                    Autorizo usar estos datos para revisar mi reporte.
                </Consentimiento>
                <div style={{ marginTop: 26, display: 'flex', alignItems: 'center', gap: 14, flexWrap: 'wrap' }}>
                    <button className="civ-prim" disabled={!listo || enviando} onClick={() => void enviar()}>
                        Enviar reporte
                    </button>
                    {!listo && (
                        <span className="civ-nota" style={{ margin: 0 }}>
                            Elige qué pasa, escribe el barrio y acepta la política.
                        </span>
                    )}
                </div>
                {error && (
                    <p className="civ-error" role="status">
                        {error}
                    </p>
                )}
            </div>
        </section>
    );
}
