import type { Medida, Nivel, TipoAmenaza } from '../types/panel';

/** Respuesta de `POST /api/vivienda` (Mi vivienda por dirección + clave de la visita). */
export interface ZonaVivienda {
    id: string;
    nom: string;
    tipo: TipoAmenaza;
    loc: string;
    pca: number;
    umbral: number | null;
}

/** Zona que la familia puede elegir: solo datos de la vista pública. */
export interface ZonaElegible {
    id: string;
    nom: string;
    tipo: TipoAmenaza;
    pca: number;
}

export type RespuestaVivienda =
    | { estado: 'error'; message: string }
    | { estado: 'elige_zona'; message: string; zonas: ZonaElegible[] }
    | {
          estado: 'zona';
          zona: ZonaVivienda;
          que_hacer: { antes: string[]; durante: string[] };
          message?: string;
      }
    | {
          estado: 'vivienda';
          zona: ZonaVivienda;
          que_hacer: { antes: string[]; durante: string[] };
          vivienda: {
              id: string;
              b: string;
              t: TipoAmenaza;
              n: Nivel;
              p: number;
              me: Medida;
              mo: string;
              medida: string;
          };
      };

const FALLA = 'No pudimos consultar tu vivienda. Intenta de nuevo en un momento.';

export interface ConsultaVivienda {
    barrio: string;
    direccion: string;
    clave: string;
    zona?: string;
}

export async function buscarVivienda(c: ConsultaVivienda): Promise<RespuestaVivienda> {
    const o = (t: string) => t.trim() || null;
    try {
        const r = await fetch('/api/vivienda', {
            method: 'POST',
            headers: { Accept: 'application/json', 'Content-Type': 'application/json' },
            body: JSON.stringify({
                barrio: o(c.barrio),
                direccion: o(c.direccion),
                clave: o(c.clave),
                zona: c.zona ?? null,
            }),
        });
        const cuerpo = (await r.json()) as RespuestaVivienda & { message?: string };
        if (r.ok) return cuerpo;
        return { estado: 'error', message: cuerpo.message || FALLA };
    } catch {
        return { estado: 'error', message: FALLA };
    }
}
