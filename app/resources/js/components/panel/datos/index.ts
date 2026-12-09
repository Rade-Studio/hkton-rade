import type { ComponentType } from 'react';

import type { Seccion } from '../../../lib/panel';
import Calidad from '../secciones/Calidad';
import Cargar from '../secciones/Cargar';
import Familia from '../secciones/Familia';
import Fuentes from '../secciones/Fuentes';
import Publico from '../secciones/Publico';
import Visitas from '../secciones/Visitas';

/** Pestañas de Datos, Campo y Ciudadanía. */
export const SECCIONES_DATOS: Partial<Record<Seccion, ComponentType>> = {
    cargar: Cargar,
    calidad: Calidad,
    fuentes: Fuentes,
    visitas: Visitas,
    publico: Publico,
    familia: Familia,
};
