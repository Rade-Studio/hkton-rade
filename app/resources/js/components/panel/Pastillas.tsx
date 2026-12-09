import { MED, NOM } from '../../lib/panel';
import type { Fuente, Medida, Nivel } from '../../types/panel';
import { useEstado } from './estado';

export const NOMF: Record<Fuente['id'], string> = {
    sample: 'Datos del reto',
    open_meteo: 'Open-Meteo',
    nasa_power: 'NASA POWER',
};

export function PN({ n }: { n: Nivel }) {
    return <span className={`pastilla niv-${n}`}>{NOM[n]}</span>;
}

export function PM({ m }: { m: Medida }) {
    return <span className={`pastilla med-${m}`}>{MED[m]}</span>;
}

/** «ⓘ Fuente · detalle»: abre de dónde sale el dato. */
export function Origen({ f, extra }: { f: Fuente['id']; extra?: string }) {
    const { abrirOrigen } = useEstado();
    return (
        <button className="origen" title="¿De dónde sale este dato?" onClick={() => abrirOrigen(f)}>
            <span aria-hidden="true">ⓘ</span> {NOMF[f]}
            {extra ? ' · ' + extra : ''}
        </button>
    );
}
