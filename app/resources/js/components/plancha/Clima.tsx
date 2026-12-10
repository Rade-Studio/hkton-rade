import { useState } from 'react';

import { MANUAL_INICIAL, NIVC, PRESETS, type Entrada, type FilaEscenario, type Manual } from '../../lib/clima';
import { fmt } from '../../lib/panel';
import { CLIMA_PL, horaCorta } from '../../lib/plancha/mapa';
import type { NivelClima } from '../../types/panel';
import { useEstado } from '../panel/estado';
import { AvisarHogares } from '../panel/secciones/Avisos';
import { puedeEnviar } from '../../lib/plancha/avisos';
import { useZonas } from '../panel/secciones/Condicion';
import { useManual, useSerie, type EstadoSerie } from '../panel/secciones/Escenarios';

/** Orden de la lista de clima (GRAVE de la maqueta): primero Alerta, luego Atención, Sin datos y Normal. */
const GRAVE: Record<NivelClima, number> = { alerta: 0, atencion: 1, sin_datos: 2, normal: 3 };

interface FilaLista {
    id: string;
    nivel: NivelClima;
    det: string;
}

/** Lista de zonas con su nivel de clima, que sale del motor; tocar una abre su hoja. */
function ListaClima({ filas, elegirZona }: { filas: FilaLista[]; elegirZona: (z: string) => void }) {
    const xs = filas.slice().sort((a, b) => GRAVE[a.nivel] - GRAVE[b.nivel] || a.id.localeCompare(b.id));
    return (
        <div className="pl-clima-lista">
            {xs.map((z) => (
                <button key={z.id} type="button" className="item" onClick={() => elegirZona(z.id)}>
                    <span className="pl-caja-c" style={{ borderColor: CLIMA_PL[z.nivel] }} />
                    <span className="pl-clima-txt">
                        <span>
                            <b>{z.id}</b> <span className="pl-suave">{NIVC[z.nivel]}</span>
                        </span>
                        {z.det && <span className="pl-clima-det">{z.det}</span>}
                    </span>
                </button>
            ))}
        </div>
    );
}

/** «Hoy»: el nivel de cada zona según Condición de hoy (motor), con su resumen si no está en Normal. */
export function ClimaHoy({ elegirZona }: { elegirZona: (z: string) => void }) {
    const zonas = useZonas();
    return (
        <ListaClima
            filas={zonas.map((z) => ({ id: z.id_zona, nivel: z.nivel, det: z.nivel === 'normal' ? '' : z.resumen }))}
            elegirZona={elegirZona}
        />
    );
}

/** Cifras, aviso y lista de un resultado del motor para una hora o un escenario. */
function Resultado({
    filas,
    hora,
    envio,
    elegirZona,
}: {
    filas: FilaEscenario[];
    hora: string;
    envio: boolean;
    elegirZona: (z: string) => void;
}) {
    const al = filas.filter((x) => x.nivel === 'alerta');
    return (
        <>
            <div className="pl-cols">
                <div className="pl-dos-cifras">
                    <div>
                        <p className="cifra" style={{ color: '#c62f2f' }}>
                            {al.length}
                        </p>
                        <p className="et">zonas en alerta</p>
                    </div>
                    <div>
                        <p className="cifra">{fmt(al.reduce((a, x) => a + x.personas, 0))}</p>
                        <p className="et">personas expuestas</p>
                    </div>
                </div>
                <div>
                    <AvisarHogares filas={filas} hora={hora} envio={envio} />
                </div>
            </div>
            <ListaClima
                filas={filas.map((x) => ({ id: x.id_zona, nivel: x.nivel, det: x.motivo }))}
                elegirZona={elegirZona}
            />
        </>
    );
}

function Espera({ s }: { s: EstadoSerie }) {
    return s.error ? (
        <p className="pl-nota" role="alert">
            No se pudo calcular: {s.error}{' '}
            <button type="button" className="item pl-limpiar" onClick={s.reintentar}>
                Reintentar
            </button>
        </p>
    ) : (
        <p className="pl-nota" role="status">
            Calculando…
        </p>
    );
}

/** «Septiembre 2026»: la lluvia de las estaciones propias hora a hora; el motor da el nivel de cada zona. */
export function ClimaSep({
    hora,
    setHora,
    elegirZona,
}: {
    hora: number;
    setHora: (h: number) => void;
    elegirZona: (z: string) => void;
}) {
    const { d, fon } = useEstado();
    const s = useSerie('est', fon);
    const n = d.ll.H.length;
    return (
        <>
            <label className="et" htmlFor="hora">
                {horaCorta(d.ll.H[hora] ?? '')}
            </label>
            <input
                id="hora"
                type="range"
                className="pl-rango"
                min={0}
                max={Math.max(0, n - 1)}
                step={1}
                value={hora}
                onChange={(e) => setHora(Number(e.target.value))}
            />
            {s.s?.por_hora[hora] ? (
                <Resultado
                    filas={s.s.por_hora[hora]}
                    hora={d.ll.H[hora] ?? ''}
                    envio={puedeEnviar('sep')}
                    elegirZona={elegirZona}
                />
            ) : (
                <Espera s={s} />
            )}
        </>
    );
}

type EntradaEsc = Exclude<Entrada, 'est'>;

/** «Escenarios»: pronóstico 72 h, historial guardado o un escenario escrito a mano (S3). */
export function ClimaEsc({ elegirZona }: { elegirZona: (z: string) => void }) {
    const { d, fon } = useEstado();
    const S = d.cond.serie;
    const [elegida, setEnt] = useState<EntradaEsc>('pron');
    const ent: EntradaEsc = elegida === 'pron' && !fon.open_meteo ? 'hist' : elegida;
    const [pos, setPos] = useState({ hist: S.ahora, pron: 0 });
    const [man, setMan] = useState<Manual>(MANUAL_INICIAL);
    const s = useSerie(ent, fon);
    const manual = useManual(ent === 'manual' ? man : null);
    const k = ent === 'manual' ? 0 : pos[ent];
    const filas = ent === 'manual' ? manual.r : s.s?.por_hora[k];
    const ops: [EntradaEsc, string][] = [
        ['pron', 'Pronóstico 72 h'],
        ['hist', 'Historial'],
        ['manual', 'A mano'],
    ];
    return (
        <>
            <div className="segs" style={{ marginBottom: 12 }} role="group" aria-label="Entrada del escenario">
                {ops.map(([v, t]) => (
                    <button
                        key={v}
                        type="button"
                        className={'seg' + (ent === v ? ' on' : '')}
                        aria-pressed={ent === v}
                        disabled={v === 'pron' && !fon.open_meteo}
                        onClick={() => setEnt(v)}
                    >
                        {t}
                    </button>
                ))}
            </div>
            {ent === 'manual' ? (
                <FormManual man={man} setMan={setMan} />
            ) : s.s ? (
                <>
                    <label className="et" htmlFor="hora-esc">
                        {horaCorta(s.s.horas[k] ?? '')}
                        {ent === 'pron' ? (k ? ` · dentro de ${k} h` : ' · ahora') : ''}
                    </label>
                    <input
                        id="hora-esc"
                        type="range"
                        className="pl-rango"
                        min={0}
                        max={Math.max(0, s.s.horas.length - 1)}
                        step={1}
                        value={Math.min(k, s.s.horas.length - 1)}
                        onChange={(e) => setPos({ ...pos, [ent]: Number(e.target.value) })}
                    />
                </>
            ) : null}
            {ent === 'manual' && manual.error && (
                <p className="pl-nota" role="alert">
                    {manual.error} El resultado es del escenario anterior.
                </p>
            )}
            {filas ? (
                <Resultado
                    filas={filas}
                    hora={ent === 'manual' ? '' : (s.s?.horas[k] ?? '')}
                    envio={puedeEnviar(ent)}
                    elegirZona={elegirZona}
                />
            ) : (
                ent !== 'manual' && <Espera s={s} />
            )}
        </>
    );
}

function FormManual({ man, setMan }: { man: Manual; setMan: (m: Manual) => void }) {
    const { d } = useEstado();
    const campo = (k: keyof Omit<Manual, 'zona' | 'mes'>, t: string, u: string) => (
        <label className="pl-campo">
            <span className="et">
                {t} ({u})
            </span>
            <input
                type="number"
                inputMode="decimal"
                min="0"
                className="sel-in"
                value={man[k]}
                onChange={(e) => setMan({ ...man, [k]: e.target.value })}
            />
        </label>
    );
    return (
        <div className="pl-manual">
            <div className="pl-marcas" style={{ marginTop: 0, marginBottom: 10 }}>
                {Object.entries(PRESETS).map(([k, [t, m]]) => (
                    <button key={k} type="button" className="pl-chip" onClick={() => setMan({ ...m })}>
                        {t}
                    </button>
                ))}
            </div>
            <label className="et" htmlFor="esc-zona">
                Zona
            </label>
            <select
                id="esc-zona"
                className="sel-in"
                value={man.zona}
                onChange={(e) => setMan({ ...man, zona: e.target.value })}
            >
                <option value="">Todas las zonas</option>
                {d.fil.z.map((x) => (
                    <option key={x} value={x}>
                        {x + ' · ' + d.zonas[x].nom}
                    </option>
                ))}
            </select>
            <div className="pl-campos">
                {campo('l1', 'Hora más fuerte', 'mm')}
                {campo('l24', 'En 24 h', 'mm')}
                {campo('l72', '3 días antes', 'mm')}
                {campo('suelo', 'Humedad suelo', '%')}
                {campo('tmax', 'Temp. máxima', '°C')}
                {campo('hr', 'Humedad aire mín.', '%')}
                {campo('viento', 'Viento máx.', 'km/h')}
                {campo('secos', 'Días sin lluvia', 'días')}
            </div>
            <label className="pl-chk">
                <input type="checkbox" checked={man.mes} onChange={(e) => setMan({ ...man, mes: e.target.checked })} />{' '}
                Mes más seco de lo normal
            </label>
        </div>
    );
}
