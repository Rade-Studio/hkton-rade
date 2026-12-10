import '../../../css/plancha-visitas.css';

import { useCallback, useEffect, useMemo, useRef, useState } from 'react';

import { leerReportes, TIPOS_REPORTE, type ReporteRecibido } from '../../lib/ciudadania';
import { mismoBarrio } from '../../lib/direccion';
import { fmt, NOM, pasa } from '../../lib/panel';
import {
    coincide,
    esHoy,
    ESTADOS,
    guardarVisita,
    MATERIALES,
    type NuevaVisita,
    revisarVisita,
    SENALES,
    unirVisitas,
    visitados,
} from '../../lib/visitas';
import { useEstado } from '../panel/estado';
import DecisionesCampo, { useIntervencionesCampo } from './DecisionesCampo';
import type { Pedida } from './Hojas';

const NIV: Record<string, string> = { critico: '#a61b1b', alto: '#dd5a12', medio: '#e3a008', bajo: '#2a8c80' };
const TINTA: Record<string, string> = { critico: '#fff', alto: '#fff', medio: '#2b1d00', bajo: '#fff' };

/** Inmuebles con visita guardada (del servidor) → fecha de la última; `marcar` suma uno ya guardado. */
export function useHechas() {
    const [hechas, setHechas] = useState<Map<string, Date>>(new Map());
    const [sinCargar, setSinCargar] = useState(false);
    const vigente = useRef(true);
    const cargar = useCallback(() => {
        setSinCargar(false);
        void visitados().then((ultimas) => {
            if (!vigente.current) return;
            if (ultimas) setHechas((prev) => unirVisitas(prev, ultimas));
            else setSinCargar(true);
        });
    }, []);
    useEffect(() => {
        vigente.current = true;
        cargar();
        return () => {
            vigente.current = false;
        };
    }, [cargar]);
    const marcar = useCallback((id: string) => setHechas((prev) => unirVisitas(prev, new Map([[id, new Date()]]))), []);
    return { hechas, sinCargar, cargar, marcar };
}

/**
 * Hoja Visitas de Campo (vis de Main.dc.html): pendientes, hechas hoy y la lista, con selector de zona y búsqueda;
 * «Realizar visita» abre el formulario. `pedida` llega de las hojas Zona e Inmueble.
 */
export default function VisitasHoja({
    elegirInm,
    verZona,
    pedida,
    atender,
}: {
    elegirInm: (k: number) => void;
    verZona: (z: string) => void;
    pedida: Pedida | null;
    atender: () => void;
}) {
    const { d, f, zona } = useEstado();
    const inter = useIntervencionesCampo();
    const { zonas } = inter;
    const enZona = useCallback((k: number) => zonas.has(d.inm[k].z) && d.inm[k].n === 'critico', [d, zonas]);
    // Las viviendas críticas de zonas en intervención van primero, aunque no estén marcadas para visita.
    const pend = useMemo(() => {
        const xs = d.op.filter((k) => (d.inm[k].v || enZona(k)) && pasa(f, d.inm[k]));
        return [...xs.filter(enZona), ...xs.filter((k) => !enZona(k))];
    }, [d, f, enZona]);
    const { hechas, sinCargar, cargar, marcar } = useHechas();
    const [form, setForm] = useState<number | null>(null);
    const [zf, setZf] = useState(f.z);
    const [q, setQ] = useState('');
    const raiz = useRef<HTMLDivElement>(null);

    const ir = (k: number | null, foco: string) => {
        setForm(k);
        raiz.current?.closest('.pl-card')?.scrollTo({ top: 0 });
        requestAnimationFrame(() => raiz.current?.querySelector<HTMLElement>(foco)?.focus());
    };
    useEffect(() => {
        if (!pedida) return;
        // la fila del inmueble queda a la vista al volver del formulario
        const z = pedida.k != null ? d.inm[pedida.k]?.z : pedida.z;
        if (z !== undefined) {
            setZf(z);
            setQ('');
        }
        if (pedida.k != null) ir(pedida.k, '#plv-tit');
        else setForm(null);
        atender();
        // eslint-disable-next-line react-hooks/exhaustive-deps
    }, [pedida, atender]);

    if (form != null) {
        const volver = () => ir(null, `[data-k="${form}"]`);
        return (
            <div className="plv" ref={raiz}>
                <Formulario
                    key={form}
                    k={form}
                    volver={volver}
                    guardar={() => {
                        marcar(d.inm[form].id);
                        volver();
                    }}
                />
            </div>
        );
    }

    const visibles = pend.filter((k) => (!zf || d.inm[k].z === zf) && coincide(d.inm[k], q));
    const faltan = visibles.filter((k) => !hechas.has(d.inm[k].id)).length;
    const hoy = [...hechas.values()].filter((x) => esHoy(x)).length;
    return (
        <div className="plv" ref={raiz}>
            <div className="plv-cab">
                <div>
                    <p className="et">Pendientes</p>
                    <p className="cifra">{sinCargar ? '—' : fmt(faltan)}</p>
                </div>
                <div>
                    <p className="et">Hechas hoy</p>
                    <p className="cifra" style={{ color: '#2f7d4a' }}>
                        {sinCargar ? '—' : hoy}
                    </p>
                </div>
            </div>
            <div className="plv-busca">
                <label className="et" htmlFor="plv-zona">
                    Zona
                </label>
                <select
                    id="plv-zona"
                    className="sel-in"
                    value={zf}
                    onChange={(e) => {
                        setZf(e.target.value);
                        if (e.target.value) verZona(e.target.value);
                    }}
                >
                    <option value="">Todas</option>
                    {Object.keys(d.zonas)
                        .sort()
                        .map((z) => (
                            <option key={z} value={z}>
                                {z} · {d.zonas[z].nom}
                            </option>
                        ))}
                </select>
                <label className="et" htmlFor="plv-q">
                    Buscar inmueble
                </label>
                <input
                    id="plv-q"
                    className="sel-in"
                    type="search"
                    placeholder="Código INM, dirección o barrio"
                    value={q}
                    onChange={(e) => setQ(e.target.value)}
                />
            </div>
            {sinCargar && (
                <p className="plv-aviso" role="alert">
                    No se pudieron cargar las visitas guardadas.{' '}
                    <button type="button" className="seg" onClick={cargar}>
                        Reintentar
                    </button>
                </p>
            )}
            <DecisionesCampo lista={inter.lista} recargar={inter.recargar} />
            {visibles.length ? (
                visibles.slice(0, 60).map((k) => {
                    const i = d.inm[k];
                    const hecha = hechas.has(i.id);
                    return (
                        <div key={k} className="plv-fila">
                            <span
                                className="punto"
                                style={{ background: hecha ? '#c9ccd1' : NIV[i.n] }}
                                title={hecha ? 'Visitada' : NOM[i.n]}
                            />
                            <button type="button" className="item plv-nom" onClick={() => elegirInm(k)}>
                                <span>
                                    <b>{i.id}</b>
                                    <span className="plv-sub">
                                        <span>{i.b}</span>
                                        {i.cl && <span> · clave {i.cl}</span>}
                                    </span>
                                    {enZona(k) && <span className="marca">Zona en intervención</span>}
                                </span>
                            </button>
                            <button
                                type="button"
                                className={'plv-acc-fila ' + (hecha ? 'seg' : 'prim')}
                                data-k={k}
                                aria-label={(hecha ? 'Otra visita a ' : 'Realizar visita ') + i.id}
                                onClick={() => ir(k, '#plv-tit')}
                            >
                                {hecha ? 'Otra visita' : 'Realizar visita'}
                            </button>
                        </div>
                    );
                })
            ) : (
                <p className="pl-nota">No hay visitas pendientes con estos filtros.</p>
            )}
            <ReportesLista zona={zf || f.z || zona || null} compacta />
        </div>
    );
}

/**
 * Reportes de la ciudadanía (`GET /api/reportes`, solo Planeación y Campo): los más recientes primero, con el
 * celular enmascarado. Con `zona`, solo los de esa zona (o, sin zona, los de un barrio de esa zona).
 */
export function ReportesLista({ zona, compacta }: { zona: string | null; compacta?: boolean }) {
    const { d } = useEstado();
    const [reportes, setReportes] = useState<ReporteRecibido[] | null | undefined>(undefined);
    const cargar = useCallback(() => {
        setReportes(undefined);
        void leerReportes().then(setReportes);
    }, []);
    useEffect(cargar, [cargar]);

    const z = zona ? d.zonas[zona] : null;
    const barrios = z ? z.bar.split(',').map((b) => b.trim()) : [];
    const lista = (reportes ?? []).filter(
        (r) => !z || r.zona === zona || (!r.zona && !!r.barrio && barrios.some((b) => mismoBarrio(b, r.barrio!))),
    );
    return (
        <section className={'plv-rep' + (compacta ? ' plv-rep-compacta' : '')} aria-labelledby="plv-rep-t">
            <p className="et" id="plv-rep-t">
                Reportes de la ciudadanía{z ? ` · ${z.nom}` : ''}
            </p>
            {reportes === undefined ? (
                <p className="pl-nota">Cargando reportes…</p>
            ) : reportes === null ? (
                <p className="plv-aviso" role="alert">
                    No se pudieron cargar los reportes.{' '}
                    <button type="button" className="seg" onClick={cargar}>
                        Reintentar
                    </button>
                </p>
            ) : lista.length === 0 ? (
                <p className="pl-nota">{z ? 'No hay reportes en esta zona.' : 'Todavía no hay reportes.'}</p>
            ) : (
                <ul className="plv-rep-lista">
                    {lista.slice(0, compacta ? 10 : 200).map((r) => (
                        <li key={r.numero}>
                            <p className="plv-rep-cab">
                                <b>{r.numero}</b>
                                <span>
                                    {new Date(r.creado_en).toLocaleString('es-CO', {
                                        dateStyle: 'short',
                                        timeStyle: 'short',
                                    })}
                                </span>
                            </p>
                            <p>{TIPOS_REPORTE[r.tipo] ?? r.tipo}</p>
                            <p className="plv-sub">
                                {[r.barrio, r.zona && d.zonas[r.zona]?.nom, r.referencia].filter(Boolean).join(' · ')}
                                {r.contacto ? ` · cel. ${r.contacto}` : ''}
                            </p>
                            {r.descripcion && !compacta && <p className="plv-rep-txt">{r.descripcion}</p>}
                        </li>
                    ))}
                </ul>
            )}
        </section>
    );
}

/** Formulario completo de la visita (S3), en una sola columna dentro de la hoja. */
function Formulario({ k, volver, guardar }: { k: number; volver: () => void; guardar: () => void }) {
    const { d } = useEstado();
    const i = d.inm[k];
    const [v, setV] = useState<Omit<NuevaVisita, 'id_inmueble'>>({
        hay_personas: true,
        personas: null,
        material: MATERIALES[0],
        estado: 'Regular',
        senales: [],
        hogares: 1,
        observaciones: null,
    });
    const [guardando, setGuardando] = useState(false);
    const [error, setError] = useState<string | null>(null);
    const salir = useCallback(() => {
        if (!guardando) volver();
    }, [guardando, volver]);

    const enviar = async () => {
        const falta = revisarVisita(v);
        if (falta) {
            setError(falta);
            return;
        }
        setGuardando(true);
        setError(null);
        const fallo = await guardarVisita({ ...v, id_inmueble: i.id });
        setGuardando(false);
        if (fallo) setError(fallo);
        else guardar();
    };

    useEffect(() => {
        const tecla = (e: KeyboardEvent) => {
            if (e.key === 'Escape' && !document.querySelector('#ficha:not([hidden])')) salir();
        };
        document.addEventListener('keydown', tecla);
        return () => document.removeEventListener('keydown', tecla);
    }, [salir]);

    const segs = <T,>(ops: [T, string][], val: T, set: (x: T) => void) => (
        <div className="segs">
            {ops.map(([x, t]) => (
                <button
                    key={t}
                    type="button"
                    className={'seg' + (val === x ? ' on' : '')}
                    aria-pressed={val === x}
                    onClick={() => set(x)}
                >
                    {t}
                </button>
            ))}
        </div>
    );

    return (
        <form className="plv-form" onSubmit={(e) => e.preventDefault()} aria-labelledby="plv-tit">
            <button type="button" className="item plv-volver" disabled={guardando} onClick={salir}>
                ← Volver a visitas
            </button>
            <div className="pl-zona-cab">
                <p className="pl-tit" id="plv-tit" tabIndex={-1}>
                    {i.id}
                </p>
                <span className="pastilla" style={{ background: NIV[i.n], color: TINTA[i.n] }}>
                    {NOM[i.n]}
                </span>
                <span className="pl-sub" style={{ marginLeft: 'auto' }}>
                    prioridad {i.pr}
                </span>
            </div>
            <p className="pl-sub">
                {i.dir} · {i.b} · {i.z}
            </p>
            {i.pe != null && (
                <p className="pl-sub">
                    {i.pe} personas · {i.m5} menores de 5 · {i.ma} mayores · {i.di} con discapacidad
                </p>
            )}
            {i.cl && (
                <p className="regla pl-clave">
                    Clave de la visita <b>{i.cl}</b>
                </p>
            )}

            <fieldset className="plv-sec">
                <legend className="et">¿Hay personas en la vivienda?</legend>
                {segs(
                    [
                        [true, 'Sí'],
                        [false, 'No'],
                    ],
                    v.hay_personas,
                    (x) => setV({ ...v, hay_personas: x, personas: x ? v.personas : null }),
                )}
            </fieldset>
            {v.hay_personas && (
                <div className="plv-sec">
                    <label className="et" htmlFor="plv-per">
                        ¿Cuántas personas?
                    </label>
                    <input
                        id="plv-per"
                        className="sel-in"
                        type="number"
                        min="1"
                        max="30"
                        required
                        aria-required="true"
                        inputMode="numeric"
                        placeholder="De 1 a 30"
                        value={v.personas == null || Number.isNaN(v.personas) ? '' : v.personas}
                        onChange={(e) =>
                            setV({ ...v, personas: e.target.value === '' ? null : e.target.valueAsNumber })
                        }
                    />
                </div>
            )}
            <div className="plv-sec">
                <label className="et" htmlFor="plv-mat">
                    Material observado
                </label>
                <select
                    id="plv-mat"
                    className="sel-in"
                    value={v.material}
                    onChange={(e) => setV({ ...v, material: e.target.value as NuevaVisita['material'] })}
                >
                    {MATERIALES.map((m) => (
                        <option key={m}>{m}</option>
                    ))}
                </select>
            </div>
            <fieldset className="plv-sec">
                <legend className="et">Estado estructural</legend>
                {segs(
                    ESTADOS.map((s) => [s, s]),
                    v.estado,
                    (x) => setV({ ...v, estado: x }),
                )}
            </fieldset>
            <fieldset className="plv-sec">
                <legend className="et">Señales observadas</legend>
                {SENALES.map((t) => (
                    <label className="plv-op" key={t}>
                        <input
                            type="checkbox"
                            checked={v.senales.includes(t)}
                            onChange={(e) =>
                                setV({
                                    ...v,
                                    senales: e.target.checked ? [...v.senales, t] : v.senales.filter((s) => s !== t),
                                })
                            }
                        />
                        {t}
                    </label>
                ))}
            </fieldset>
            <div className="plv-sec">
                <label className="et" htmlFor="plv-hog">
                    Hogares que autorizan notificaciones
                </label>
                <input
                    id="plv-hog"
                    className="sel-in"
                    type="number"
                    min="0"
                    max="500"
                    inputMode="numeric"
                    value={Number.isNaN(v.hogares) ? '' : v.hogares}
                    onChange={(e) => setV({ ...v, hogares: e.target.valueAsNumber })}
                />
            </div>
            <div className="plv-sec">
                <label className="et" htmlFor="plv-obs">
                    Observaciones
                </label>
                <textarea
                    id="plv-obs"
                    className="sel-in"
                    rows={4}
                    maxLength={1000}
                    placeholder="Lo que viste en la visita"
                    value={v.observaciones ?? ''}
                    onChange={(e) => setV({ ...v, observaciones: e.target.value || null })}
                />
                <button type="button" className="seg plv-foto">
                    Agregar foto
                </button>
            </div>
            <p className="pl-sub plv-sec">
                Funciona sin conexión: se sincroniza al volver la señal y el puntaje se recalcula con lo observado.
            </p>
            <div className="plv-acc">
                {error && (
                    <p className="plv-aviso" role="alert">
                        {error}
                    </p>
                )}
                <div>
                    <button type="button" className="seg" disabled={guardando} onClick={salir}>
                        Cancelar
                    </button>
                    <button type="button" className="prim" disabled={guardando} onClick={enviar}>
                        {guardando ? 'Guardando…' : 'Guardar visita'}
                    </button>
                </div>
            </div>
        </form>
    );
}
