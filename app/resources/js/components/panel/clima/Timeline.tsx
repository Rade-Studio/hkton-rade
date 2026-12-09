import type { CSSProperties, ReactNode } from 'react';

/** Serie que se reproduce (tlDatos del lienzo): líneas de lluvia por hora y su leyenda. */
export interface DatosTimeline {
    n: number;
    lin: [string, number[]][];
    ley: ReactNode;
}

const MX = 50;
const y = (v: number) => (78 - (v / MX) * 76).toFixed(1);

/** ▶ y deslizador de Escenarios (fTimeline del lienzo). */
export function Timeline({
    t,
    k,
    setK,
    reproduciendo,
    alternar,
}: {
    t: DatosTimeline;
    k: number;
    setK: (k: number) => void;
    reproduciendo: boolean;
    alternar: () => void;
}) {
    return (
        <div className="tl">
            <button className="play" aria-label={reproduciendo ? 'Pausar' : 'Reproducir'} onClick={alternar}>
                {reproduciendo ? '❚❚' : '▶'}
            </button>
            <div className="tl-g">
                <svg viewBox={`0 0 ${t.n} 80`} preserveAspectRatio="none" aria-hidden="true">
                    {t.lin.map(([c, v], j) => (
                        <polyline
                            key={j}
                            style={{ stroke: c } as CSSProperties}
                            points={v.map((x, i) => i + ',' + y(x || 0)).join(' ')}
                        />
                    ))}
                    <line className="um" x1="0" x2={t.n} y1={y(20)} y2={y(20)} />
                    <line className="cur" x1={k} x2={k} y1="0" y2="80" />
                </svg>
                <input
                    type="range"
                    min="0"
                    max={t.n - 1}
                    value={k}
                    aria-label="Hora de la repetición"
                    onChange={(e) => setK(+e.target.value)}
                />
            </div>
            <div className="tl-ley">
                {t.ley}
                <span>
                    <i className="um-i"></i>Umbral más bajo: 20 mm/h
                </span>
            </div>
        </div>
    );
}
