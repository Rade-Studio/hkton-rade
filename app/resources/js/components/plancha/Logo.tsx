import isotipo from '../../../images/jiala-isotipo.svg';
import logoJunto from '../../../images/jiala-logo-junto.svg';

/** Marca Jiala: la diana sola o, con `junto`, la diana con el nombre. */
export function Logo({ alto = 22, junto = false, alt = '' }: { alto?: number; junto?: boolean; alt?: string }) {
    return (
        <img src={junto ? logoJunto : isotipo} alt={alt} style={{ height: alto, width: 'auto', display: 'block' }} />
    );
}
