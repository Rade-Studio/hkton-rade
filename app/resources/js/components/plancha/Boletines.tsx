import '../../../css/boletines.css';

import { useEffect, useRef, useState } from 'react';

import {
    type Boletin,
    editarBoletin,
    type ErroresBoletin,
    ESTADOS_BOLETIN,
    LIMITES,
    largo,
    listarBoletines,
    publicarBoletin,
    redactarBoletines,
    resumenRedaccion,
    retirarBoletin,
    revisarBorrador,
    textoDe,
    type TextosBoletin,
    vistaPrevia,
} from '../../lib/boletines';
import { leerIa, type EstadoIa } from '../../lib/ia';
import { TarjetaBoletin } from '../ciudadania/TarjetaBoletin';
import { EnviarAviso } from '../panel/avisos/EnviarAviso';
import { Modal } from './DecisionesPlan';

const ORDEN = { borrador: 0, publicado: 1, retirado: 2 } as const;

/** Boletines de una decisión con intervenciones activas (S12): redactar, lista, editor, publicar y retirar. */
export function BoletinesDecision({ decision }: { decision: number }) {
    const [abierto, setAbierto] = useState(false);
    const [ia, setIa] = useState<EstadoIa | null | undefined>(undefined);
    const [lista, setLista] = useState<Boletin[] | string | undefined>(undefined);
    const [esperando, setEsperando] = useState<number | null>(null);
    const [resultado, setResultado] = useState<string | null>(null);
    const [falla, setFalla] = useState<string | null>(null);
    const [editando, setEditando] = useState<number | null>(null);
    const [confirmar, setConfirmar] = useState<{ b: Boletin; que: 'publicar' | 'retirar' } | null>(null);
    const ctl = useRef<AbortController | null>(null);

    const cargar = () => {
        setLista(undefined);
        void listarBoletines(decision).then(setLista);
    };
    // Al abrir: el estado de la IA (puede haber cambiado en la segunda opinión) y la lista.
    useEffect(() => {
        if (!abierto) return;
        void leerIa().then(setIa);
        cargar();
        // eslint-disable-next-line react-hooks/exhaustive-deps
    }, [abierto, decision]);
    useEffect(() => {
        if (esperando === null) return;
        const t = setInterval(() => setEsperando((s) => (s === null ? s : s + 1)), 1000);
        return () => clearInterval(t);
    }, [esperando === null]);
    useEffect(() => () => ctl.current?.abort(), []);

    const redactar = async () => {
        ctl.current = new AbortController();
        setEsperando(0);
        setResultado(null);
        setFalla(null);
        const r = await redactarBoletines(decision, ctl.current.signal);
        setEsperando(null);
        if (typeof r === 'string') {
            setFalla(r);
            if (ctl.current.signal.aborted) cargar();
            return;
        }
        setResultado(resumenRedaccion(r.con_ia, r.con_plantilla));
        cargar();
    };
    const reemplazar = (b: Boletin) => setLista((l) => (Array.isArray(l) ? l.map((x) => (x.id === b.id ? b : x)) : l));

    const encendida = !!ia?.disponible && ia.encendida;
    const ordenados = Array.isArray(lista)
        ? [...lista].sort((a, b) => a.zona.localeCompare(b.zona) || ORDEN[a.estado] - ORDEN[b.estado] || b.id - a.id)
        : [];

    return (
        <section className="bol-plan" aria-label={`Boletines de la decisión ${decision}`}>
            <button
                type="button"
                className="seg bol-abrir"
                aria-expanded={abierto}
                onClick={() => setAbierto((x) => !x)}
            >
                {abierto ? 'Ocultar boletines para la comunidad' : 'Boletines para la comunidad'}
            </button>
            {abierto && (
                <div className="bol-cuerpo">
                    <div className="bol-redaccion">
                        {ia === undefined ? (
                            <p className="pl-nota">Consultando el estado de la IA…</p>
                        ) : !encendida ? (
                            <p className="pl-nota bol-sin-ia">
                                Redactar boletines necesita la IA encendida. Editar, publicar y retirar los boletines
                                existentes funciona sin ella.
                            </p>
                        ) : esperando !== null ? (
                            <p className="bol-progreso" role="status">
                                <span className="bol-barra" aria-hidden="true" />
                                Redactando boletines, zona por zona… {esperando} s. Con varias zonas puede tardar más de
                                un minuto.{' '}
                                <button type="button" className="sec bol-cancelar" onClick={() => ctl.current?.abort()}>
                                    Dejar de esperar
                                </button>
                            </p>
                        ) : (
                            <button type="button" className="prim bol-redactar" onClick={redactar}>
                                {falla ? 'Reintentar la redacción' : 'Redactar boletines'}
                            </button>
                        )}
                        {falla && esperando === null && (
                            <p className="dec-error" role="alert">
                                {falla}
                            </p>
                        )}
                        {resultado && (
                            <p className="pl-nota bol-resultado" role="status">
                                {resultado} Revísalos antes de publicar: nada llega a la comunidad sin publicarse.
                            </p>
                        )}
                    </div>
                    {lista === undefined ? (
                        <p className="pl-nota">Cargando boletines…</p>
                    ) : typeof lista === 'string' ? (
                        <p className="dec-error" role="alert">
                            {lista}{' '}
                            <button type="button" className="seg" onClick={cargar}>
                                Reintentar
                            </button>
                        </p>
                    ) : ordenados.length === 0 ? (
                        <p className="pl-nota">Esta decisión todavía no tiene boletines.</p>
                    ) : (
                        <ul className="bol-lista">
                            {ordenados.map((b) => (
                                <li key={b.id} className="bol-fila" data-zona={b.zona} data-estado={b.estado}>
                                    <div className="bol-cab">
                                        <b>{b.zona}</b>
                                        <span className={`pastilla bol-estado bol-${b.estado}`}>
                                            {ESTADOS_BOLETIN[b.estado]}
                                        </span>
                                        <span className="pl-sub bol-origen">{textoDe(b)}</span>
                                    </div>
                                    <p className="bol-tit-fila">{b.vista.titulo}</p>
                                    {b.estado !== 'retirado' && (
                                        <div className="bol-acc">
                                            {b.estado === 'borrador' && (
                                                <button
                                                    type="button"
                                                    className="sec bol-editar"
                                                    aria-expanded={editando === b.id}
                                                    onClick={() => setEditando((x) => (x === b.id ? null : b.id))}
                                                >
                                                    {editando === b.id ? 'Cerrar el editor' : 'Editar'}
                                                </button>
                                            )}
                                            {b.estado === 'borrador' && (
                                                <button
                                                    type="button"
                                                    className="prim bol-publicar"
                                                    onClick={() => setConfirmar({ b, que: 'publicar' })}
                                                >
                                                    Publicar
                                                </button>
                                            )}
                                            <button
                                                type="button"
                                                className="sec bol-retirar"
                                                onClick={() => setConfirmar({ b, que: 'retirar' })}
                                            >
                                                Retirar
                                            </button>
                                            {b.estado === 'publicado' ? (
                                                <div className="bol-aviso">
                                                    <EnviarAviso
                                                        zona={b.zona}
                                                        boletin={{ id: b.id, sms: b.vista.sms }}
                                                        etiqueta="Usar como aviso"
                                                    />
                                                </div>
                                            ) : (
                                                <p className="pl-sub bol-aviso-nota">
                                                    El SMS se podrá enviar cuando el boletín esté publicado.
                                                </p>
                                            )}
                                        </div>
                                    )}
                                    {editando === b.id && b.estado === 'borrador' && (
                                        <Editor
                                            b={b}
                                            guardado={(n) => {
                                                reemplazar(n);
                                            }}
                                        />
                                    )}
                                </li>
                            ))}
                        </ul>
                    )}
                </div>
            )}
            {confirmar && (
                <Confirmar
                    {...confirmar}
                    cerrar={() => setConfirmar(null)}
                    listo={() => {
                        setConfirmar(null);
                        setEditando(null);
                        cargar();
                    }}
                />
            )}
        </section>
    );
}

function Confirmar({
    b,
    que,
    cerrar,
    listo,
}: {
    b: Boletin;
    que: 'publicar' | 'retirar';
    cerrar: () => void;
    listo: () => void;
}) {
    const [enviando, setEnviando] = useState(false);
    const [error, setError] = useState<string | null>(null);
    const ir = async () => {
        setEnviando(true);
        setError(null);
        const r = await (que === 'publicar' ? publicarBoletin(b.id) : retirarBoletin(b.id));
        setEnviando(false);
        if (typeof r === 'string') setError(r);
        else listo();
    };
    return (
        <Modal
            titulo={que === 'publicar' ? `Publicar el boletín de ${b.zona}` : `Retirar el boletín de ${b.zona}`}
            ocupado={enviando}
            cerrar={cerrar}
        >
            <p className="pl-nota">
                {que === 'publicar'
                    ? 'La comunidad lo verá en la ficha pública de la zona y en «Mi vivienda». Si ya había uno publicado en esta zona, se retira.'
                    : 'Deja de verse en la vista pública. No se puede volver a publicar: para reemplazarlo, redacta uno nuevo.'}
            </p>
            {error && (
                <p className="dec-error" role="alert">
                    {error}
                </p>
            )}
            <div className="pl-botones">
                <button type="button" className="sec" disabled={enviando} onClick={cerrar}>
                    Cancelar
                </button>
                <button type="button" className="prim bol-confirmar" disabled={enviando} onClick={ir}>
                    {enviando ? 'Guardando…' : que === 'publicar' ? 'Publicar' : 'Retirar'}
                </button>
            </div>
        </Modal>
    );
}

const NOMBRES: Record<keyof TextosBoletin, string> = {
    titulo: 'Título',
    resumen: 'Resumen',
    que_haremos: 'Qué haremos',
    guias: 'Qué hacer mientras',
    sms: 'SMS',
};

function Contador({ n, max }: { n: number; max: number }) {
    return (
        <span className={'bol-contador' + (n > max ? ' bol-pasa' : '')} aria-live="polite">
            {n}/{max}
        </span>
    );
}

/** Editor del borrador con la vista previa en vivo. La revisión local avisa; el servidor decide (422). */
function Editor({ b, guardado }: { b: Boletin; guardado: (b: Boletin) => void }) {
    const [p, setP] = useState<TextosBoletin>(() => ({
        ...b.plantilla,
        que_haremos: [0, 1, 2].map((i) => b.plantilla.que_haremos[i] ?? ''),
    }));
    const [servidor, setServidor] = useState<ErroresBoletin>({});
    const [general, setGeneral] = useState<string | null>(null);
    const [estado, setEstado] = useState<'libre' | 'guardando' | 'guardado'>('libre');
    const hechos = b.hechos ?? [];
    const guias = b.guias_disponibles ?? [];
    const limpio: TextosBoletin = { ...p, que_haremos: p.que_haremos.filter((t) => t.trim()) };
    const local = revisarBorrador(limpio, hechos);
    const error = (k: keyof TextosBoletin) => servidor[k] ?? local[k];
    const cambiar = (x: Partial<TextosBoletin>) => {
        setP((v) => ({ ...v, ...x }));
        setEstado('libre');
        setServidor((s) => {
            const n = { ...s };
            for (const k of Object.keys(x)) delete n[k as keyof TextosBoletin];
            return n;
        });
    };
    const guardar = async () => {
        setEstado('guardando');
        setGeneral(null);
        const r = await editarBoletin(b.id, limpio);
        if (typeof r === 'string') {
            setGeneral(r);
            setEstado('libre');
        } else if ('errores' in r) {
            setServidor(r.errores);
            setEstado('libre');
        } else {
            setEstado('guardado');
            guardado(r);
        }
    };
    const h1 = hechos.find((h) => h.id === 'H1');
    const id = `bol-${b.id}`;
    const msg = (k: keyof TextosBoletin) =>
        error(k) ? (
            <p className="dec-error bol-error" id={`${id}-${k}-e`} role="alert">
                {error(k)}
            </p>
        ) : null;
    const desc = (k: keyof TextosBoletin) => (error(k) ? `${id}-${k}-e` : undefined);

    return (
        <div className="bol-editor">
            <div className="bol-campos">
                <p className="bol-leyenda">
                    {h1 ? (
                        <>
                            Escribe <code>{'{H1}'}</code> donde va la cifra: {h1.texto} ={' '}
                            <b>
                                {h1.valor}
                                {h1.unidad ? ` ${h1.unidad}` : ''}
                            </b>
                            . Ninguna otra cifra se admite.
                        </>
                    ) : (
                        'Esta zona no tiene una cifra publicable: el texto no puede llevar números.'
                    )}
                </p>
                <label className="et" htmlFor={`${id}-titulo`}>
                    {NOMBRES.titulo} <Contador n={largo(p.titulo, hechos)} max={LIMITES.titulo} />
                </label>
                <input
                    id={`${id}-titulo`}
                    className="sel-in"
                    value={p.titulo}
                    aria-invalid={!!error('titulo')}
                    aria-describedby={desc('titulo')}
                    onChange={(e) => cambiar({ titulo: e.target.value })}
                />
                {msg('titulo')}
                <label className="et" htmlFor={`${id}-resumen`}>
                    {NOMBRES.resumen} <Contador n={largo(p.resumen, hechos)} max={LIMITES.resumen} />
                </label>
                <textarea
                    id={`${id}-resumen`}
                    className="sel-in"
                    rows={4}
                    value={p.resumen}
                    aria-invalid={!!error('resumen')}
                    aria-describedby={desc('resumen')}
                    onChange={(e) => cambiar({ resumen: e.target.value })}
                />
                {msg('resumen')}
                <fieldset className="bol-grupo">
                    <legend className="et">Qué haremos (hasta tres acciones)</legend>
                    {p.que_haremos.map((t, i) => (
                        <div key={i} className="bol-item-ed">
                            <input
                                className="sel-in"
                                aria-label={`Acción ${i + 1} de «Qué haremos»`}
                                value={t}
                                aria-describedby={desc('que_haremos')}
                                onChange={(e) =>
                                    cambiar({
                                        que_haremos: p.que_haremos.map((x, j) => (j === i ? e.target.value : x)),
                                    })
                                }
                            />
                            <Contador n={largo(t, hechos)} max={LIMITES.que_haremos} />
                        </div>
                    ))}
                    {msg('que_haremos')}
                </fieldset>
                <fieldset className="bol-grupo">
                    <legend className="et">
                        Qué hacer mientras: elige hasta tres guías ({p.guias.length}/{LIMITES.items})
                    </legend>
                    {guias.length === 0 ? (
                        <p className="pl-nota">No hay guías revisadas para la amenaza de esta zona.</p>
                    ) : (
                        guias.map((g) => {
                            const on = p.guias.includes(g.id);
                            return (
                                <label key={g.id} className="bol-guia">
                                    <input
                                        type="checkbox"
                                        checked={on}
                                        disabled={!on && p.guias.length >= LIMITES.items}
                                        onChange={() =>
                                            cambiar({
                                                guias: on ? p.guias.filter((x) => x !== g.id) : [...p.guias, g.id],
                                            })
                                        }
                                    />
                                    <span>
                                        {g.texto} <span className="pl-sub">Fuente: {g.fuente}</span>
                                    </span>
                                </label>
                            );
                        })
                    )}
                    {msg('guias')}
                </fieldset>
                <label className="et" htmlFor={`${id}-sms`}>
                    {NOMBRES.sms} <Contador n={largo(p.sms, hechos)} max={LIMITES.sms} />
                </label>
                <textarea
                    id={`${id}-sms`}
                    className="sel-in"
                    rows={2}
                    value={p.sms}
                    aria-invalid={!!error('sms')}
                    aria-describedby={desc('sms')}
                    onChange={(e) => cambiar({ sms: e.target.value })}
                />
                {msg('sms')}
                {general && (
                    <p className="dec-error" role="alert">
                        {general}
                    </p>
                )}
                <div className="pl-botones">
                    <button
                        type="button"
                        className="prim bol-guardar"
                        disabled={estado === 'guardando' || Object.keys(local).length > 0}
                        onClick={guardar}
                    >
                        {estado === 'guardando' ? 'Guardando…' : 'Guardar borrador'}
                    </button>
                    {estado === 'guardado' && (
                        <span className="pl-nota" role="status">
                            Borrador guardado.
                        </span>
                    )}
                </div>
            </div>
            <div className="bol-vista">
                <p className="et">Así lo verá la comunidad</p>
                <TarjetaBoletin
                    b={vistaPrevia(limpio, hechos, guias, b.vista.cuando_llamar)}
                    conIa={b.texto_de === 'ia'}
                />
                <p className="et">SMS</p>
                <p className="bol-sms">{vistaPrevia(limpio, hechos, guias, '').sms}</p>
            </div>
        </div>
    );
}
