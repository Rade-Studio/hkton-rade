import isotipo from '../../../images/aguatek-isotipo.svg';
import logoJunto from '../../../images/aguatek-logo-junto.svg';

/** Marca Aguatek: la gota sola o, con `junto`, la gota con el nombre. */
export function Logo({ alto = 22, junto = false, alt = '' }: { alto?: number; junto?: boolean; alt?: string }) {
    return (
        <img src={junto ? logoJunto : isotipo} alt={alt} style={{ height: alto, width: 'auto', display: 'block' }} />
    );
}
