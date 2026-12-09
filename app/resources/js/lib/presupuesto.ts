import type { FilaPlan, Inmueble, Nivel } from '../types/panel';

import { RN } from './panel';

/**
 * Plan según presupuesto: la misma cuenta del lienzo (generar_artboards.py `recalcular`, `nivelPlan`,
 * `metaPres`, `efectoPres`). Se hace en el navegador hasta que el motor entregue `presupuesto`.
 */

export interface Financiacion {
    /** zonas que alcanzan, en el orden del plan */
    fin: Set<string>;
    /** millones de pesos gastados */
    gasto: number;
}

/** Recorre el plan en orden y financia cada zona completa mientras alcance el dinero. */
export function financiar(plan: FilaPlan[], pres: number): Financiacion {
    const fin = new Set<string>();
    let gasto = 0;
    for (const r of plan) {
        if (gasto + r.costo <= pres + 1e-6) {
            fin.add(r.z);
            gasto += r.costo;
        }
    }
    return { fin, gasto };
}

export const nivelPlan = (fin: Set<string>, i: Inmueble): Nivel => (fin.has(i.z) ? i.np : i.n);

export interface MetaPresupuesto {
    crit: number;
    pcrit: number;
    m5: number;
    ma: number;
    di: number;
}

/** Inmuebles y personas que siguen en crítico con las zonas financiadas. */
export function metaPres(inm: Inmueble[], fin: Set<string>): MetaPresupuesto {
    const t = { crit: 0, pcrit: 0, m5: 0, ma: 0, di: 0 };
    for (const i of inm) {
        if (nivelPlan(fin, i) === 'critico') {
            t.crit++;
            t.pcrit += i.pe;
            t.m5 += i.m5;
            t.ma += i.ma;
            t.di += i.di;
        }
    }
    return t;
}

export interface EfectoPresupuesto {
    zonas: string[];
    bajan: number;
    crit: number;
    per: number;
    m5: number;
    ma: number;
    di: number;
}

/** Qué se logra: viviendas que bajan de nivel y las que dejan de ser críticas. */
export function efectoPres(plan: FilaPlan[], inm: Inmueble[], fin: Set<string>): EfectoPresupuesto {
    const e = {
        zonas: plan.filter((r) => fin.has(r.z)).map((r) => r.z),
        bajan: 0,
        crit: 0,
        per: 0,
        m5: 0,
        ma: 0,
        di: 0,
    };
    for (const i of inm) {
        const n = nivelPlan(fin, i);
        if (RN[n] > RN[i.n]) e.bajan++;
        if (i.n === 'critico' && n !== 'critico') {
            e.crit++;
            e.per += i.pe;
            e.m5 += i.m5;
            e.ma += i.ma;
            e.di += i.di;
        }
    }
    return e;
}
