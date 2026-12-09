import { tituloDe, type Seccion } from '../../../lib/panel';

/** Secciones que aún no se construyen: el mismo cascarón con el título de la pestaña. */
export default function Pendiente({ seccion }: { seccion: Seccion }) {
    return (
        <div className="pag">
            <h1>{tituloDe(seccion)}</h1>
            <p className="et">Esta sección llega en la próxima entrega.</p>
        </div>
    );
}
