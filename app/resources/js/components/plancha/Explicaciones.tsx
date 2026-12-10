import '../../../css/boletines.css';
import '../../../css/explicaciones.css';

import { useEffect, useRef, useState } from 'react';

import {
    aprobables,
    aprobarExplicacion,
    ESTADOS_EXPLICACION,
    ESTADOS_GENERACION,
    esperaMs,
    type EstadoGeneracion,
    type Explicacion,
    generarExplicaciones,
    listaParaAprobar,
    listarExplicaciones,
    pasoAprobacion,
    progresoGeneracion,
    type ResultadoClave,
    resumenAprobacion,
    textoDe,
} from '../../lib/explicaciones';
import { leerIa, type EstadoIa } from '../../lib/ia';
import { ExplicacionCasa } from '../ciudadania/ExplicacionCasa';

const ORDEN = { borrador: 0, aprobada: 1, retirada: 2 } as const;
const dormir = (ms: number, signal: AbortSignal) =>
    new Promise<void>((ok) => {
        const t = setTimeout(ok, ms);
        signal.addEventListener('abort', () => {
            clearTimeout(t);
            ok();
        });
    });

/** Biblioteca de explicaciones para «Mi vivienda» (S11): generar por tandas, revisar y aprobar. */
export function BibliotecaExplicaciones() {
    const [ia, setIa] = useState<EstadoIa | null | undefined>(undefined);
    const [lista, setLista] = useState<Explicacion[] | string | undefined>(undefined);
    const [generando, setGenerando] = useState(false);
    const [espera, setEspera] = useState(0);
    const [progreso, setProgreso] = useState<{ por: Record<string, EstadoGeneracion>; pendientes: number } | null>(
        null,
    );
    const [falla, setFalla] = useState<string | null>(null);
    const [leidas, setLeidas] = useState<Set<number>>(new Set());
    const [ejemplo, setEjemplo] = useState<number | null>(null);
    const [aprobando, setAprobando] = useState(false);
    const [resumen, setResumen] = useState<string | null>(null);
    const ctl = useRef<AbortController | null>(null);
    const envios = useRef<number[]>([]);
    const ctlAprobar = useRef<AbortController | null>(null);
    const [pausa, setPausa] = useState<{ hechas: number; total: number; s: number } | null>(null);

    const cargar = () => {
        setLista(undefined);
        void listarExplicaciones().then(setLista);
    };
    useEffect(() => {
        void leerIa().then(setIa);
        cargar();
        return () => {
            ctl.current?.abort();
            ctlAprobar.current?.abort();
        };
    }, []);

    const generar = async () => {
        const c = new AbortController();
        ctl.current = c;
        setGenerando(true);
        setFalla(null);
        setProgreso(null);
        let por: Record<string, EstadoGeneracion> = {};
        while (!c.signal.aborted) {
            let falta = esperaMs(envios.current, Date.now());
            while (falta > 0 && !c.signal.aborted) {
                setEspera(Math.ceil(falta / 1000));
                await dormir(Math.min(falta, 1000), c.signal);
                falta = esperaMs(envios.current, Date.now());
            }
            setEspera(0);
            if (c.signal.aborted) break;
            envios.current.push(Date.now());
            const r = await generarExplicaciones(c.signal);
            if (typeof r === 'string') {
                if (!c.signal.aborted) setFalla(r);
                break;
            }
            if ('esperar' in r) continue;
            const antes = Object.values(por).filter((e) => e !== 'pendiente').length;
            por = { ...por, ...Object.fromEntries(r.resultado.map((x: ResultadoClave) => [x.clave, x.estado])) };
            setProgreso({ por, pendientes: r.pendientes });
            if (r.explicaciones.length) setLista(r.explicaciones);
            if (r.pendientes === 0) break;
            if (Object.values(por).filter((e) => e !== 'pendiente').length === antes) {
                setFalla('La última tanda no avanzó. Reintenta en un momento.');
                break;
            }
        }
        if (c.signal.aborted) setFalla('Cancelaste la generación. Lo ya generado quedó guardado.');
        setGenerando(false);
        setEspera(0);
        cargar();
    };

    const aprobar = async (ids: number[]) => {
        if (!Array.isArray(lista)) return;
        const c = new AbortController();
        ctlAprobar.current = c;
        setAprobando(true);
        setResumen(null);
        const ok: string[] = [];
        const fallas: { clave: string; motivo: string }[] = [];
        // Una sola: reintenta una vez tras un 429. Varias: espera cuantas veces haga falta.
        const reintentos = ids.length === 1 ? 1 : Infinity;
        fuera: for (const id of ids) {
            const clave = lista.find((e) => e.id === id)?.clave ?? String(id);
            for (let intento = 0; ; intento++) {
                const r = await aprobarExplicacion(id);
                const p = pasoAprobacion(r, c.signal.aborted, Date.now());
                if (p.paso === 'parar') break fuera;
                if (p.paso === 'falla') fallas.push({ clave, motivo: p.motivo });
                if (p.paso === 'siguiente') ok.push(clave);
                if (p.paso !== 'esperar') break;
                if (intento >= reintentos) {
                    fallas.push({ clave, motivo: 'El servidor sigue ocupado.' });
                    break;
                }
                setPausa({ hechas: ok.length + fallas.length, total: ids.length, s: Math.ceil(p.ms / 1000) });
                const fin = Date.now() + p.ms;
                while (Date.now() < fin && !c.signal.aborted) {
                    setPausa((x) => x && { ...x, s: Math.ceil((fin - Date.now()) / 1000) });
                    await dormir(Math.min(1000, fin - Date.now()), c.signal);
                }
                setPausa(null);
                if (c.signal.aborted) break fuera;
            }
        }
        setPausa(null);
        setResumen(
            resumenAprobacion(ok, fallas) +
                (c.signal.aborted
                    ? ` Cancelaste: quedaron ${ids.length - ok.length - fallas.length} sin aprobar.`
                    : ''),
        );
        setLeidas(new Set());
        setAprobando(false);
        cargar();
    };

    const encendida = !!ia?.disponible && ia.encendida;
    const ordenadas = Array.isArray(lista)
        ? [...lista].sort((a, b) => a.clave.localeCompare(b.clave) || ORDEN[a.estado] - ORDEN[b.estado] || b.id - a.id)
        : [];
    const revisadas = aprobables(ordenadas, leidas);
    const pendientesProg = progreso ? Object.entries(progreso.por).map(([clave, estado]) => ({ clave, estado })) : [];

    return (
        <section className="bol-plan exp-biblioteca" aria-labelledby="exp-titulo">
            <h3 id="exp-titulo" className="exp-titulo">
                Biblioteca de explicaciones
            </h3>
            <p className="pl-nota">
                Textos para «Mi vivienda», uno por combinación de amenaza, nivel y medida. Nada llega a la comunidad sin
                aprobarse.
            </p>
            <div className="bol-redaccion">
                {ia === undefined ? (
                    <p className="pl-nota">Consultando el estado de la IA…</p>
                ) : !encendida ? (
                    <p className="pl-nota bol-sin-ia">
                        Generar la biblioteca necesita la IA encendida. Revisar y aprobar funciona sin ella.
                    </p>
                ) : generando ? (
                    <div className="bol-progreso exp-progreso" role="status">
                        <span className="bol-barra" aria-hidden="true" />
                        <span>
                            {espera > 0
                                ? `Esperando ${espera} s: el servidor admite 2 tandas por minuto.`
                                : 'Generando una tanda de combinaciones…'}
                        </span>
                        <button type="button" className="sec exp-cancelar" onClick={() => ctl.current?.abort()}>
                            Cancelar
                        </button>
                    </div>
                ) : (
                    <button type="button" className="prim exp-generar" onClick={() => void generar()}>
                        {falla ? 'Reintentar la generación' : 'Generar biblioteca'}
                    </button>
                )}
                {falla && !generando && (
                    <p className="dec-error" role="alert">
                        {falla}
                    </p>
                )}
                {progreso && (
                    <div className="exp-avance">
                        <p className="pl-nota exp-avance-texto" role="status">
                            {progresoGeneracion(
                                pendientesProg.filter((x) => x.estado !== 'pendiente'),
                                progreso.pendientes,
                            )}
                        </p>
                        <ul className="exp-avance-lista">
                            {pendientesProg.map((x) => (
                                <li key={x.clave} data-clave={x.clave} data-estado={x.estado}>
                                    <code>{x.clave}</code> {ESTADOS_GENERACION[x.estado]}
                                </li>
                            ))}
                        </ul>
                    </div>
                )}
            </div>
            {lista === undefined ? (
                <p className="pl-nota">Cargando explicaciones…</p>
            ) : typeof lista === 'string' ? (
                <p className="dec-error" role="alert">
                    {lista}{' '}
                    <button type="button" className="seg" onClick={cargar}>
                        Reintentar
                    </button>
                </p>
            ) : ordenadas.length === 0 ? (
                <p className="pl-nota">Todavía no hay explicaciones para la versión de datos activa.</p>
            ) : (
                <>
                    <div className="pl-botones exp-lote">
                        <button
                            type="button"
                            className="prim exp-aprobar-revisadas"
                            disabled={aprobando || revisadas.length === 0}
                            onClick={() => void aprobar(revisadas)}
                        >
                            {aprobando ? 'Aprobando…' : `Aprobar las revisadas (${revisadas.length})`}
                        </button>
                        {aprobando && (
                            <span className="pl-nota exp-espera" role="status" aria-live="polite">
                                {pausa
                                    ? pausa.total === 1
                                        ? `Espera un momento… (${pausa.s} s)`
                                        : `Esperando el límite del servidor: ${pausa.s} s. Van ${pausa.hechas} de ${pausa.total}.`
                                    : 'Aprobando…'}{' '}
                                <button
                                    type="button"
                                    className="sec exp-cancelar-aprobar"
                                    onClick={() => ctlAprobar.current?.abort()}
                                >
                                    Cancelar
                                </button>
                            </span>
                        )}
                        {resumen && (
                            <span className="pl-nota exp-resumen" role="status">
                                {resumen}
                            </span>
                        )}
                    </div>
                    <ul className="bol-lista">
                        {ordenadas.map((e) => (
                            <li key={e.id} className="bol-fila exp-fila" data-clave={e.clave} data-estado={e.estado}>
                                <div className="bol-cab">
                                    <b>
                                        {e.amenaza} · {e.nivel} · {e.medida}
                                    </b>
                                    <span className={`pastilla bol-estado exp-${e.estado}`}>
                                        {ESTADOS_EXPLICACION[e.estado]}
                                    </span>
                                    <span className="pl-sub bol-origen">{textoDe(e)}</span>
                                </div>
                                <div className="bol-acc exp-acc">
                                    <button
                                        type="button"
                                        className="exp-ver"
                                        aria-expanded={ejemplo === e.id}
                                        onClick={() => setEjemplo((x) => (x === e.id ? null : e.id))}
                                    >
                                        {ejemplo === e.id ? 'Ocultar el ejemplo' : 'Ver como la vería un residente'}
                                    </button>
                                    {listaParaAprobar(e) && (
                                        <span className="exp-revisar">
                                            <label className="exp-leida">
                                                <input
                                                    type="checkbox"
                                                    checked={leidas.has(e.id)}
                                                    onChange={() =>
                                                        setLeidas((s) => {
                                                            const n = new Set(s);
                                                            if (n.has(e.id)) n.delete(e.id);
                                                            else n.add(e.id);
                                                            return n;
                                                        })
                                                    }
                                                />
                                                La revisé
                                            </label>
                                            <button
                                                type="button"
                                                className="prim exp-aprobar"
                                                disabled={aprobando}
                                                onClick={() => void aprobar([e.id])}
                                            >
                                                Aprobar
                                            </button>
                                        </span>
                                    )}
                                </div>
                                {ejemplo === e.id && (
                                    <div className="exp-ejemplo">
                                        <p className="et">Ejemplo con valores de muestra</p>
                                        {e.ejemplo ? (
                                            <ExplicacionCasa
                                                e={{
                                                    resumen: e.ejemplo.resumen,
                                                    por_que: e.ejemplo.por_que ?? [],
                                                    acciones: e.ejemplo.acciones ?? [],
                                                    con_ia: e.texto_de === 'ia',
                                                }}
                                            />
                                        ) : (
                                            <p className="pl-nota">El servidor no envió el ejemplo.</p>
                                        )}
                                        {!!e.marcadores?.length && (
                                            <ul className="exp-marcadores">
                                                {e.marcadores.map((m) => (
                                                    <li key={m.nombre}>
                                                        <code>{m.nombre}</code> {m.que_es}
                                                    </li>
                                                ))}
                                            </ul>
                                        )}
                                    </div>
                                )}
                            </li>
                        ))}
                    </ul>
                </>
            )}
        </section>
    );
}
