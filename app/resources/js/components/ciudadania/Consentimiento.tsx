/** Ruta pública de la «Política de tratamiento de datos». */
export const POLITICA = '/politica-de-datos';

/**
 * Casilla de aceptación (Ley 1581): sin marcar por defecto y con enlace a la política. La política se abre
 * en otra pestaña para no perder lo que la persona ya escribió.
 */
export function Consentimiento({
    id,
    acepta,
    setAcepta,
    children,
}: {
    id: string;
    acepta: boolean;
    setAcepta: (v: boolean) => void;
    children: React.ReactNode;
}) {
    return (
        <label className="civ-check" htmlFor={id}>
            <input id={id} type="checkbox" checked={acepta} onChange={(e) => setAcepta(e.target.checked)} />
            <span>
                {children} Acepto la{' '}
                <a href={POLITICA} target="_blank" rel="noopener">
                    política de tratamiento de datos
                </a>
                .
            </span>
        </label>
    );
}
