//! Robustez del puntaje: cuánto aguanta el nivel de cada inmueble si cambian
//! los pesos, los umbrales y los datos imputados.
//!
//! Cada corrida sortea, de forma uniforme e independiente, `w_fisica` (y `w_social` = 1 − `w_fisica`),
//! un factor para cada peso interno de la amenaza (luego se renormalizan a la suma original),
//! un factor para cada umbral y, para cada material o estado imputado por la limpieza,
//! su mejor o su peor categoría. El nivel se calcula con [`Pesos::puntaje`] y [`Pesos::nivel`].
//! Es una salida para funcionarios: no lleva datos de hogares.

use crate::limpieza::Calidad;
use crate::modelo::{Pesos, Resultado, redondear, valor_estado, valor_material};
use crate::salidas::NIVELES;
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

pub const CORRIDAS: usize = 200;
pub const SEMILLA: u64 = 20_261_209;

const MATERIALES: [&str; 5] = [
    "Bloque/concreto",
    "Mixto",
    "Bahareque",
    "Madera",
    "Materiales recuperados",
];
const ESTADOS: [&str; 3] = ["Bueno", "Regular", "Malo"];

/// Generador propio y determinista (SplitMix64), para no sumar dependencias.
pub struct Generador(u64);

impl Generador {
    pub fn new(semilla: u64) -> Self {
        Self(semilla)
    }

    fn siguiente(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// Uniforme en [a, b].
    fn uniforme(&mut self, [a, b]: [f64; 2]) -> f64 {
        let u = (self.siguiente() >> 11) as f64 / (1u64 << 53) as f64;
        a + (b - a) * u
    }

    fn moneda(&mut self) -> bool {
        self.siguiente() >> 63 == 1
    }
}

/// Rangos de la perturbación; se escriben en la salida.
#[derive(Debug, Clone, Serialize)]
pub struct Rangos {
    pub w_fisica: [f64; 2],
    pub factor_pesos_amenaza: [f64; 2],
    pub factor_umbrales: [f64; 2],
    /// Si los datos imputados toman su mejor o peor categoría.
    pub imputados_mejor_o_peor: bool,
}

impl Default for Rangos {
    fn default() -> Self {
        Self {
            w_fisica: [0.45, 0.65],
            factor_pesos_amenaza: [0.8, 1.2],
            factor_umbrales: [0.9, 1.1],
            imputados_mejor_o_peor: true,
        }
    }
}

impl Rangos {
    /// Sin perturbación: cada corrida reproduce el modelo por defecto.
    pub fn sin_perturbacion() -> Self {
        let w = Pesos::default().w_fisica;
        Self {
            w_fisica: [w, w],
            factor_pesos_amenaza: [1.0, 1.0],
            factor_umbrales: [1.0, 1.0],
            imputados_mejor_o_peor: false,
        }
    }
}

/// Pesos de una corrida.
pub fn perturbar(base: &Pesos, rangos: &Rangos, g: &mut Generador) -> Pesos {
    let mut p = base.clone();
    p.w_fisica = g.uniforme(rangos.w_fisica);
    p.w_social = 1.0 - p.w_fisica;
    let suma = base.a_nivel + base.a_intensidad + base.a_historial;
    let a = [
        base.a_nivel * g.uniforme(rangos.factor_pesos_amenaza),
        base.a_intensidad * g.uniforme(rangos.factor_pesos_amenaza),
        base.a_historial * g.uniforme(rangos.factor_pesos_amenaza),
    ];
    let k = suma / (a[0] + a[1] + a[2]);
    (p.a_nivel, p.a_intensidad, p.a_historial) = (a[0] * k, a[1] * k, a[2] * k);
    p.umbral_critico = base.umbral_critico * g.uniforme(rangos.factor_umbrales);
    p.umbral_alto = base.umbral_alto * g.uniforme(rangos.factor_umbrales);
    p.umbral_medio = base.umbral_medio * g.uniforme(rangos.factor_umbrales);
    p
}

/// Inmuebles con material o estado rellenado por la limpieza (no los vacíos sin imputar).
pub struct Imputados {
    material: BTreeSet<String>,
    estado: BTreeSet<String>,
}

impl Imputados {
    pub fn desde(calidad: &Calidad, resultados: &[Resultado]) -> Self {
        let ids = |regla: &str| -> BTreeSet<String> {
            calidad
                .regla(regla)
                .map(|r| r.ids.iter().cloned().collect())
                .unwrap_or_default()
        };
        let (material, estado) = (ids("material_vacio"), ids("estado_estructural_vacio"));
        Self {
            material: resultados
                .iter()
                .filter(|r| material.contains(&r.id) && !r.variables.material.is_empty())
                .map(|r| r.id.clone())
                .collect(),
            estado: resultados
                .iter()
                .filter(|r| estado.contains(&r.id) && !r.variables.estado.is_empty())
                .map(|r| r.id.clone())
                .collect(),
        }
    }
}

fn extremo(categorias: &[&str], escala: fn(&str) -> f64, peor: bool) -> String {
    let orden = |a: &&&str, b: &&&str| escala(a).total_cmp(&escala(b));
    let c = if peor {
        categorias.iter().max_by(orden)
    } else {
        categorias.iter().min_by(orden)
    };
    c.copied().unwrap_or_default().to_string()
}

/// Puntajes de una corrida, en el orden de `resultados`.
pub fn puntajes(
    resultados: &[Resultado],
    imputados: &Imputados,
    pesos: &Pesos,
    rangos: &Rangos,
    g: &mut Generador,
) -> Vec<f64> {
    resultados
        .iter()
        .map(|r| {
            let mut v = r.variables.clone();
            if rangos.imputados_mejor_o_peor {
                if imputados.material.contains(&r.id) {
                    v.material = extremo(&MATERIALES, valor_material, g.moneda());
                }
                if imputados.estado.contains(&r.id) {
                    v.estado = extremo(&ESTADOS, valor_estado, g.moneda());
                }
            }
            pesos.puntaje(&v)
        })
        .collect()
}

#[derive(Debug, Clone, Serialize)]
pub struct RangoNivel {
    pub minimo: String,
    pub maximo: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct InmuebleRobustez {
    pub id: String,
    pub nivel_base: String,
    pub estabilidad: f64,
    pub rango_nivel: RangoNivel,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct ResumenNivel {
    pub total: usize,
    pub firmes: usize,
}

#[derive(Debug, Clone, Serialize)]
pub struct Robustez {
    pub semilla: u64,
    pub corridas: usize,
    pub rangos: Rangos,
    /// Firme: mantiene su nivel base en al menos el 90 % de las corridas.
    pub umbral_firme: f64,
    pub resumen: BTreeMap<String, ResumenNivel>,
    pub criticos_nunca_bajan_de_alto: usize,
    pub inmuebles: Vec<InmuebleRobustez>,
}

const UMBRAL_FIRME: f64 = 0.9;

/// Rango del nivel: 0 bajo … 3 crítico.
fn rango(nivel: &str) -> usize {
    NIVELES.len() - 1 - NIVELES.iter().position(|n| *n == nivel).unwrap_or(3)
}

/// Corre el análisis sobre los resultados normales (su nivel es el nivel base).
pub fn analizar(
    resultados: &[Resultado],
    calidad: &Calidad,
    pesos: &Pesos,
    semilla: u64,
    corridas: usize,
    rangos: &Rangos,
) -> Robustez {
    let mut orden: Vec<&Resultado> = resultados.iter().collect();
    orden.sort_by(|a, b| a.id.cmp(&b.id));
    let ordenados: Vec<Resultado> = orden.into_iter().cloned().collect();
    let imputados = Imputados::desde(calidad, &ordenados);
    let base: Vec<usize> = ordenados.iter().map(|r| rango(&r.nivel)).collect();
    let mut iguales = vec![0usize; ordenados.len()];
    let mut extremos: Vec<(usize, usize)> = base.iter().map(|&b| (b, b)).collect();

    let mut g = Generador::new(semilla);
    for _ in 0..corridas {
        let p = perturbar(pesos, rangos, &mut g);
        for (k, x) in puntajes(&ordenados, &imputados, &p, rangos, &mut g)
            .into_iter()
            .enumerate()
        {
            // Igual que en `puntuar`: el nivel sale del puntaje redondeado.
            let n = rango(p.nivel(redondear(x)));
            iguales[k] += usize::from(n == base[k]);
            extremos[k] = (extremos[k].0.min(n), extremos[k].1.max(n));
        }
    }

    let nombre = |n: usize| NIVELES[NIVELES.len() - 1 - n].to_string();
    let inmuebles: Vec<InmuebleRobustez> = ordenados
        .iter()
        .enumerate()
        .map(|(k, r)| InmuebleRobustez {
            id: r.id.clone(),
            nivel_base: r.nivel.clone(),
            estabilidad: if corridas == 0 {
                1.0
            } else {
                iguales[k] as f64 / corridas as f64
            },
            rango_nivel: RangoNivel {
                minimo: nombre(extremos[k].0),
                maximo: nombre(extremos[k].1),
            },
        })
        .collect();

    let mut resumen: BTreeMap<String, ResumenNivel> = NIVELES
        .iter()
        .map(|n| (n.to_string(), ResumenNivel::default()))
        .collect();
    for i in &inmuebles {
        let e = resumen.entry(i.nivel_base.clone()).or_default();
        e.total += 1;
        e.firmes += usize::from(i.estabilidad >= UMBRAL_FIRME);
    }
    let criticos_nunca_bajan_de_alto = inmuebles
        .iter()
        .filter(|i| i.nivel_base == "critico" && rango(&i.rango_nivel.minimo) >= rango("alto"))
        .count();

    Robustez {
        semilla,
        corridas,
        rangos: rangos.clone(),
        umbral_firme: UMBRAL_FIRME,
        resumen,
        criticos_nunca_bajan_de_alto,
        inmuebles,
    }
}
