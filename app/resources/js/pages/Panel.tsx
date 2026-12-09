import { Head } from '@inertiajs/react';

import { SECCIONES_DATOS } from '../components/panel/datos';
import Condicion from '../components/panel/secciones/Condicion';
import Escenarios from '../components/panel/secciones/Escenarios';
import Mapa from '../components/panel/secciones/Mapa';
import Pendiente from '../components/panel/secciones/Pendiente';
import Plan from '../components/panel/secciones/Plan';
import PanelLayout from '../layouts/PanelLayout';
import { tituloDe, type Seccion } from '../lib/panel';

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
    const Datos = SECCIONES_DATOS[seccion];
    return (
        <>
            <Head title={`${tituloDe(seccion)} — Territorio Previene`} />
            {seccion === 'mapa' ? (
                <Mapa />
            ) : seccion === 'plan' ? (
                <Plan />
            ) : seccion === 'condicion' ? (
                <Condicion />
            ) : seccion === 'escenarios' ? (
                <Escenarios />
            ) : Datos ? (
                <Datos />
            ) : (
                <Pendiente seccion={seccion} />
            )}
        </>
    );
}

Panel.layout = PanelLayout;
