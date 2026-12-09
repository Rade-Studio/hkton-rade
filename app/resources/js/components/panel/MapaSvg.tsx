import { useEffect, useRef, type CSSProperties, type MouseEvent, type PointerEvent } from 'react';

import { pasa } from '../../lib/panel';
import type { Inmueble, Nivel, NivelClima } from '../../types/panel';
import { useEstado } from './estado';

const NIVC: Record<NivelClima, string> = {
    normal: 'Normal',
    atencion: 'Atención',
    alerta: 'Alerta',
    sin_datos: 'Sin datos',
};

interface Props {
    label?: string;
    /** puntos atenuados y sin clic */
    tenue?: boolean;
    /** cómo se pintan las zonas: amenaza alta/media (por defecto), coroplético, estado del clima o alerta */
    zonas?: 'amenaza' | 'coro' | 'estado' | 'alerta';
    /** marca la zona elegida (coroplético) */
    selz?: boolean;
    /** nivel de clima por zona (zonas="estado") */
    niv?: Record<string, NivelClima>;
    /** zonas en alerta (zonas="alerta") */
    on?: Set<string>;
    puntos?: boolean;
    calor?: boolean;
    r?: number;
    /** nivel con que se colorea cada inmueble (por defecto el de hoy) */
    nivel?: (i: Inmueble) => Nivel;
    /** clases extra por inmueble y por zona */
    clasePunto?: (i: Inmueble) => string;
    claseZona?: (id: string) => string;
    solo?: (i: Inmueble, k: number) => boolean;
    etq?: boolean;
    /** capa de estaciones */
    est?: boolean;
    onPunto?: (k: number) => void;
    onZona?: (id: string) => void;
}

/** El mapa SVG del lienzo (svgMapa): calles de OpenStreetMap, zonas, cauces, inmuebles o calor; zoom y desplazamiento. */
export function MapaSvg(o: Props) {
    const { d, f, sel, zona, vb, vb0, setVb, arrastro } = useEstado();
    const ref = useRef<SVGSVGElement>(null);
    const vista = useRef(vb);
    vista.current = vb;

    useEffect(() => {
        const s = ref.current;
        if (!s) return;
        const rueda = (e: WheelEvent) => {
            e.preventDefault();
            const p = aSvg(s, e.clientX, e.clientY);
            setVb(zoomEn(vista.current, vb0, e.deltaY > 0 ? 1.25 : 0.8, p.x, p.y));
        };
        s.addEventListener('wheel', rueda, { passive: false });
        return () => s.removeEventListener('wheel', rueda);
    }, [setVb, vb0]);

    function empezarPan(e: PointerEvent<SVGSVGElement>) {
        const s = e.currentTarget;
        if (e.pointerType === 'touch' || e.button !== 0) return;
        const m = s.getScreenCTM()?.inverse();
        if (!m) return;
        const x0 = e.clientX,
            y0 = e.clientY,
            vb1 = vista.current.slice();
        let mov = false;
        const mover = (ev: globalThis.PointerEvent) => {
            const dx = ev.clientX - x0,
                dy = ev.clientY - y0;
            if (!mov && Math.hypot(dx, dy) < 5) return;
            mov = true;
            s.classList.add('moviendo');
            setVb([vb1[0] - dx * m.a, vb1[1] - dy * m.d, vb1[2], vb1[3]]);
        };
        const soltar = () => {
            document.removeEventListener('pointermove', mover);
            document.removeEventListener('pointerup', soltar);
            if (mov) {
                s.classList.remove('moviendo');
                arrastro.current = true;
                setTimeout(() => {
                    arrastro.current = false;
                }, 0);
            }
        };
        document.addEventListener('pointermove', mover);
        document.addEventListener('pointerup', soltar);
    }

    function clic(e: MouseEvent<SVGSVGElement>) {
        if (arrastro.current) {
            arrastro.current = false;
            return;
        }
        const t = e.target as Element;
        const ii = t.closest<SVGElement>('[data-i]');
        if (ii) {
            o.onPunto?.(Number(ii.dataset.i));
            return;
        }
        const zz = t.closest<SVGElement>('[data-zona]');
        if (zz?.dataset.zona) o.onZona?.(zz.dataset.zona);
    }

    const lv = o.nivel ?? ((i: Inmueble) => i.n);
    const r = o.r ?? 4;
    const cz = (id: string) => (o.claseZona ? ' ' + o.claseZona(id) : '');
    const cp = (i: Inmueble) => (o.clasePunto ? o.clasePunto(i) : '');

    return (
        <svg
            ref={ref}
            viewBox={vb.join(' ')}
            style={{ '--z': vb0[2] / vb[2] } as CSSProperties}
            className={'mapa-svg' + (o.tenue ? ' tenue' : '')}
            preserveAspectRatio="xMidYMid meet"
            role="img"
            aria-label={o.label || 'Mapa'}
            onPointerDown={empezarPan}
            onClick={clic}
        >
            <g dangerouslySetInnerHTML={{ __html: d.base }} />
            {Object.entries(d.zonas).map(([id, z]) => (
                <g key={id}>
                    {o.zonas === 'coro' ? (
                        <polygon
                            className={'z-coro' + (zona === id && o.selz ? ' sel' : '') + cz(id)}
                            data-zona={id}
                            style={{ fill: z.coro }}
                            points={z.media}
                        >
                            <title>{`${id} · ${z.nom}`}</title>
                        </polygon>
                    ) : o.zonas === 'estado' ? (
                        <polygon
                            className={`z-e z-e-${o.niv?.[id] || 'ninguna'}` + cz(id)}
                            data-zona={id}
                            points={z.media}
                        >
                            <title>{`${id} · ${z.nom}${o.niv?.[id] ? ' · ' + NIVC[o.niv[id]] : ''}`}</title>
                        </polygon>
                    ) : o.zonas === 'alerta' ? (
                        <polygon
                            className={'z-al' + (o.on?.has(id) ? ' on' : '') + cz(id)}
                            data-zona={id}
                            points={z.media}
                        />
                    ) : (
                        <>
                            <polygon className={'z-media' + cz(id)} data-zona={id} points={z.media} />
                            <polygon className={'z-alta' + cz(id)} data-zona={id} points={z.alta} />
                        </>
                    )}
                    {z.cauce && <polyline className="cauce" points={z.cauce} />}
                </g>
            ))}
            {o.calor && (
                <>
                    <defs>
                        <filter id="difuso" x="-20%" y="-20%" width="140%" height="140%">
                            <feGaussianBlur stdDeviation="16" />
                        </filter>
                    </defs>
                    <g filter="url(#difuso)">
                        {d.inm.map((i, k) =>
                            pasa(f, i) ? (
                                <circle
                                    key={k}
                                    cx={i.x}
                                    cy={i.y}
                                    r="20"
                                    fill="#B91C1C"
                                    fillOpacity={(0.03 + 0.45 * (i.p / 100) ** 1.5).toFixed(3)}
                                />
                            ) : null,
                        )}
                    </g>
                </>
            )}
            {o.puntos &&
                d.od.map((k) => {
                    const i = d.inm[k];
                    if (o.solo && !o.solo(i, k)) return null;
                    return (
                        <circle
                            key={k}
                            className={`p n-${lv(i)}${cp(i)}${pasa(f, i) ? '' : ' oculto'}`}
                            data-i={k}
                            cx={i.x}
                            cy={i.y}
                            r={r}
                        />
                    );
                })}
            {o.puntos && sel != null && !o.tenue && d.inm[sel] && (
                <circle
                    className={`p sel n-${lv(d.inm[sel])}${cp(d.inm[sel])}`}
                    data-i={sel}
                    cx={d.inm[sel].x}
                    cy={d.inm[sel].y}
                    r={r * 1.7}
                />
            )}
            {o.etq &&
                Object.entries(d.zonas).map(([id, z]) => (
                    <text key={id} className="etq" x={z.cx} y={z.cy}>
                        {id}
                    </text>
                ))}
            {o.est &&
                d.est.map((e) => (
                    <g key={e.id} className="est">
                        <circle cx={e.x} cy={e.y} r="9" />
                        <text x={e.x} y={e.y + 28}>
                            {e.id}
                        </text>
                    </g>
                ))}
        </svg>
    );
}

/** Botones de zoom (+, −, ver todo) que comparten la vista de todos los mapas. */
export function ZoomCtl() {
    const { vb, vb0, setVb } = useEstado();
    const [x, y, w, h] = vb;
    return (
        <div className="zoom" role="group" aria-label="Acercar o alejar el mapa">
            <button
                aria-label="Acercar"
                title="Acercar"
                onClick={() => setVb(zoomEn(vb, vb0, 0.67, x + w / 2, y + h / 2))}
            >
                +
            </button>
            <button
                aria-label="Alejar"
                title="Alejar"
                onClick={() => setVb(zoomEn(vb, vb0, 1.5, x + w / 2, y + h / 2))}
            >
                −
            </button>
            <button aria-label="Ver todo el territorio" title="Ver todo" onClick={() => setVb(vb0.slice())}>
                ⟲
            </button>
        </div>
    );
}

function zoomEn(vb: number[], vb0: number[], f: number, px: number, py: number): number[] {
    const [x, y, w, h] = vb,
        nw = Math.min(vb0[2], Math.max(vb0[2] / 10, w * f)),
        k = nw / w;
    return nw >= vb0[2] ? vb0.slice() : [px - (px - x) * k, py - (py - y) * k, nw, h * k];
}

function aSvg(svg: SVGSVGElement, cx: number, cy: number) {
    const p = svg.createSVGPoint();
    p.x = cx;
    p.y = cy;
    return p.matrixTransform(svg.getScreenCTM()?.inverse());
}
