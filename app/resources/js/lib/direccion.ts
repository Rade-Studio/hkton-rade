import type { Barrio } from '../types/panel';

/**
 * Constructor de dirección colombiana (S9): tipo de vía, número # cruce - placa. Lee lo que la familia pegue o
 * escriba («Cra 28 No. 60-12», «cl60 #28 12») y lo escribe como el registro: «Carrera 28 # 60-12». El servidor
 * compara con `normalizar_direccion`, que trata igual las dos formas. No se autocompleta la dirección (S3).
 */
export const VIAS = [
    'Calle',
    'Carrera',
    'Avenida Calle',
    'Avenida Carrera',
    'Avenida',
    'Diagonal',
    'Transversal',
    'Autopista',
    'Circular',
    'Kilómetro',
] as const;

export interface Direccion {
    via: string;
    num: string;
    letra: string;
    cruce: string;
    letraCruce: string;
    placa: string;
}

export const DIR_VACIA: Direccion = { via: 'Calle', num: '', letra: '', cruce: '', letraCruce: '', placa: '' };

const ALIAS: Record<string, string> = {
    cl: 'Calle',
    cll: 'Calle',
    call: 'Calle',
    calle: 'Calle',
    kr: 'Carrera',
    kra: 'Carrera',
    cr: 'Carrera',
    cra: 'Carrera',
    carr: 'Carrera',
    carrera: 'Carrera',
    ac: 'Avenida Calle',
    ak: 'Avenida Carrera',
    av: 'Avenida',
    avd: 'Avenida',
    avda: 'Avenida',
    avenida: 'Avenida',
    dg: 'Diagonal',
    diag: 'Diagonal',
    diagonal: 'Diagonal',
    tv: 'Transversal',
    tr: 'Transversal',
    trans: 'Transversal',
    transv: 'Transversal',
    transversal: 'Transversal',
    aut: 'Autopista',
    autop: 'Autopista',
    autopista: 'Autopista',
    cq: 'Circular',
    cir: 'Circular',
    circ: 'Circular',
    circular: 'Circular',
    km: 'Kilómetro',
    kilometro: 'Kilómetro',
};
const NUMERO = new Set(['#', 'no', 'nro', 'num', 'numero']);
const CARDINAL: Record<string, string> = { sur: 'Sur', norte: 'Norte', este: 'Este', oeste: 'Oeste' };

/** Minúsculas y sin tildes, letra por letra (mismo largo que el original, para resaltar coincidencias). */
export function plegar(texto: string): string {
    return texto.replace(/[\s\S]/g, (c) => c.normalize('NFD')[0].toLowerCase());
}

export function leerDireccion(texto: string): Direccion {
    return leer(texto)[0];
}

/** La dirección leída y si el texto nombra la vía (sin ella es parte de una dirección). */
function leer(texto: string): [Direccion, boolean] {
    const tokens = plegar(texto)
        .replace(/n\s*[°º]/g, ' # ')
        .replace(/[°º]/g, ' # ')
        .replace(/[#]/g, ' # ')
        .replace(/[-–]/g, ' - ')
        .replace(/(\d)([a-z])/g, '$1 $2')
        .replace(/([a-z])(\d)/g, '$1 $2')
        .replace(/[.,;:]/g, ' ')
        .split(/\s+/)
        .filter(Boolean);
    const d: Direccion = { ...DIR_VACIA };

    let k = 0;
    const palabras: string[] = [];
    while (k < tokens.length && /^[a-z]+$/.test(tokens[k]) && !NUMERO.has(tokens[k])) palabras.push(tokens[k++]);
    const [a, b] = palabras.map((p) => ALIAS[p]);
    if (a === 'Avenida' && (b === 'Calle' || b === 'Carrera')) d.via = `Avenida ${b}`;
    else if (a) d.via = a;

    let etapa = 0;
    const palabra = (t: string) => (t === 'bis' ? 'Bis' : (CARDINAL[t] ?? t.toUpperCase()));
    const letra = (campo: 'letra' | 'letraCruce', t: string) =>
        (d[campo] = [d[campo], palabra(t)].filter(Boolean).join(' '));
    for (; k < tokens.length; k++) {
        const t = tokens[k];
        const siguiente = tokens[k + 1];
        if (etapa === 5) {
            // Después de la placa todo se conserva al final: «12A», «15 Sur», «12 Este 2».
            if (t === '#' || t === '-') continue;
            const pegada = /^[a-z]$/.test(t) && t !== 'n' && /\d$/.test(d.placa);
            d.placa = pegada ? `${d.placa}${t.toUpperCase()}` : `${d.placa} ${palabra(t === 'n' ? 'norte' : t)}`;
            continue;
        }
        const marca = NUMERO.has(t) || (t === 'n' && siguiente !== '#' && siguiente !== 'no');
        if (/^\d+$/.test(t)) {
            if (etapa === 0) [d.num, etapa] = [t, 1];
            else if (etapa <= 2) [d.cruce, etapa] = [t, 3];
            else [d.placa, etapa] = [t, 5];
        } else if (marca) {
            if (etapa === 1) etapa = 2;
        } else if (t === '-') {
            if (etapa === 3) etapa = 4;
        } else if (t === 'n') {
            if (etapa === 1) letra('letra', 'norte');
        } else if (/^[a-z]$/.test(t) || t === 'bis' || CARDINAL[t]) {
            if (etapa === 1) letra('letra', t);
            else if (etapa === 3) letra('letraCruce', t);
        }
    }
    return [d, Boolean(a)];
}

export type Campo = 'num' | 'letra' | 'cruce' | 'letraCruce' | 'placa';
const SALTO: Record<string, Campo> = { '#': 'cruce', '-': 'placa' };

/**
 * Lo que la familia escribe o pega en una casilla. Lee el valor y no la tecla, porque los teclados
 * virtuales no dicen cuál fue: «#» al final salta al cruce y «-» a la placa; una dirección se reparte
 * sola. Sin la vía es una parte y no borra lo ya elegido; con la vía reemplaza la dirección.
 */
export function escribir(valor: Direccion, campo: Campo, crudo: string): { dir: Direccion; foco?: Campo } {
    const [, texto = crudo, separador] = crudo.match(/^([\s\S]*?)\s*([#-])\s*$/) ?? [];
    const salto = separador ? SALTO[separador] : undefined;

    if (campo !== 'placa' && /[#-]|\d\s+\d|[a-z]{2,}.*\d/i.test(texto.trim())) {
        const enCruce = campo === 'cruce' || campo === 'letraCruce';
        const [d, conVia] = leer(enCruce && !texto.includes('#') ? `0 # ${texto}` : texto);
        if (d.num) {
            if (conVia) return { dir: d, foco: salto ?? ultimo(d) };
            const partes = (enCruce ? (['cruce', 'letraCruce', 'placa'] as const) : CAMPOS).filter((c) => d[c]);
            const dir = { ...valor, ...Object.fromEntries(partes.map((c) => [c, d[c]])) };
            return { dir, foco: salto ?? ultimo(d) };
        }
    }

    if (campo === 'num' || campo === 'cruce') {
        const letra = campo === 'num' ? 'letra' : 'letraCruce';
        const [, digitos = '', resto = ''] = texto.match(/^(\d*)\s*(.*)$/) ?? [];
        const dir = { ...valor, [campo]: digitos, ...(resto ? { [letra]: resto.toUpperCase() } : {}) };
        return { dir, foco: salto ?? (resto ? letra : undefined) };
    }
    return { dir: { ...valor, [campo]: texto }, foco: salto };
}

const CAMPOS = ['num', 'letra', 'cruce', 'letraCruce', 'placa'] as const;
const ultimo = (d: Direccion): Campo => (d.placa ? 'placa' : d.cruce ? 'cruce' : 'num');

function conLetra(num: string, letra: string): string {
    const [primera, ...resto] = letra.split(' ').filter(Boolean);
    if (!primera) return num;
    const pegada = primera.length === 1 ? `${num}${primera}` : `${num} ${primera}`;
    return [pegada, ...resto].join(' ');
}

/** «Calle 60A Bis Sur # 28B-12»; vacía hasta que haya número de la vía. */
export function formatear(d: Direccion): string {
    if (!d.num) return '';
    const cruce = d.cruce ? ` # ${conLetra(d.cruce, d.letraCruce)}` : '';
    return `${d.via} ${conLetra(d.num, d.letra)}${cruce}${d.placa ? `-${d.placa}` : ''}`;
}

export const completa = (d: Direccion) => Boolean(d.num && d.cruce && d.placa);

/** Barrios públicos que coinciden: primero los que empiezan así, luego por palabra, luego los que lo contienen. */
export function filtrarBarrios(barrios: Barrio[], texto: string): Barrio[] {
    const q = plegar(texto).trim();
    const orden = (b: Barrio) => {
        const n = plegar(b.b);
        if (!q) return 0;
        if (n.startsWith(q)) return 1;
        const palabras = n.split(/\s+/);
        if (q.split(/\s+/).every((t) => palabras.some((p) => p.startsWith(t)))) return 2;
        return n.includes(q) ? 3 : 9;
    };
    return barrios
        .map((b) => [orden(b), b] as const)
        .filter(([o]) => o < 9)
        .sort((x, y) => x[0] - y[0] || x[1].b.localeCompare(y[1].b, 'es'))
        .map(([, b]) => b);
}

export const mismoBarrio = (a: string, b: string) => plegar(a).trim() === plegar(b).trim();
