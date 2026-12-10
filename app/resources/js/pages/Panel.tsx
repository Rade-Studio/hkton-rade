import { Head } from '@inertiajs/react';

import Ciudadania from '../components/ciudadania/Ciudadania';
import Plancha from '../components/plancha/Plancha';
import PanelLayout from '../layouts/PanelLayout';
import { rolDe, type Seccion } from '../lib/panel';

export interface Usuario {
    nombre: string;
    email: string;
    rol: string;
}

interface Props {
    seccion: Seccion;
    auth: { usuario: Usuario | null };
}

export default function Panel({ seccion }: Props) {
    const rol = rolDe(seccion);
    if (rol === 'publico')
        return (
            <>
                <Head title="Ciudadanía — Territorio Previene" />
                <Ciudadania seccion={seccion} />
            </>
        );
    return (
        <>
            <Head title={`${rol === 'campo' ? 'Campo' : 'Planeación'} — Territorio Previene`} />
            <Plancha seccion={seccion} rol={rol} />
        </>
    );
}

Panel.layout = PanelLayout;
