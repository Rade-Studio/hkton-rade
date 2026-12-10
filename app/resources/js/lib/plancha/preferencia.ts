/** Elección «reducir / ampliar» de la hoja Plan, recordada en el navegador (S2 de odd/tasks/plan-amplio.md).
 *  Sin almacenamiento, o si falla, la hoja queda ampliada y la elección dura lo que la página. */
export const CLAVE_PLAN = 'plancha.plan-reducida';

type Almacen = Pick<Storage, 'getItem' | 'setItem'> | null;

export function leerPlanReducida(a: Almacen): boolean {
    try {
        return a?.getItem(CLAVE_PLAN) === '1';
    } catch {
        return false;
    }
}

export function guardarPlanReducida(a: Almacen, reducida: boolean): void {
    try {
        a?.setItem(CLAVE_PLAN, reducida ? '1' : '0');
    } catch {
        // sin almacenamiento la elección dura lo que la página
    }
}

/** `localStorage`, o `null` si el navegador no lo deja leer. */
export function almacenLocal(): Almacen {
    try {
        return localStorage;
    } catch {
        return null;
    }
}
