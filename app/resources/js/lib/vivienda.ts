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

export type RespuestaVivienda =
    | { estado: 'ambigua' | 'no_encontrada' | 'error'; message: string }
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

export async function buscarVivienda(direccion: string, clave: string): Promise<RespuestaVivienda> {
    try {
        const r = await fetch('/api/vivienda', {
            method: 'POST',
            headers: { Accept: 'application/json', 'Content-Type': 'application/json' },
            body: JSON.stringify({ direccion, clave: clave.trim() || null }),
        });
        const cuerpo = (await r.json()) as RespuestaVivienda & { message?: string };
        if (r.ok) return cuerpo;
        return {
            estado: 'error',
            message: r.status === 422 ? 'Escribe la dirección de tu vivienda.' : cuerpo.message || FALLA,
        };
    } catch {
        return { estado: 'error', message: FALLA };
    }
}
