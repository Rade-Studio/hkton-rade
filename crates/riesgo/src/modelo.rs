//! Modelo de riesgo explicable (Ley 1523: amenaza, vulnerabilidad y exposición).
//!
//! Riesgo = 100 × A × (w1·VF + w2·VS) × E
//!
//! * A  amenaza del sitio, 0–1
//! * VF vulnerabilidad física de la construcción, 0–1
//! * VS vulnerabilidad social del hogar, 0–1
//! * E  exposición (personas o bienes), 0–1
//!
//! Todos los pesos y umbrales viven en [`Pesos`] para poder ajustarlos y justificarlos.

use crate::datos::{Datos, Hogar, Inmueble};
use serde::Serialize;
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize)]
pub struct Pesos {
    /// Peso de la vulnerabilidad física frente a la social.
    pub w_fisica: f64,
    pub w_social: f64,

    // Amenaza
    pub a_nivel: f64,
    pub a_intensidad: f64,
    pub a_historial: f64,
    pub nivel_alta: f64,
    pub nivel_media: f64,
    pub nivel_baja: f64,
    /// Intensidad mínima (sitio lejos del cauce, poca pendiente, lejos de la vegetación).
    pub intensidad_min: f64,
    /// Inundación: a esta distancia o menos la intensidad es 1; a `cauce_lejos_m` o más es la mínima.
    pub cauce_cerca_m: f64,
    pub cauce_lejos_m: f64,
    /// Deslizamiento: pendiente a partir de la cual la intensidad es 1, y por debajo de la cual es mínima.
    pub pendiente_alta_pct: f64,
    pub pendiente_baja_pct: f64,
    /// Factor que aplica un muro de contención sobre la intensidad de deslizamiento.
    pub factor_muro: f64,
    pub vegetacion_cerca_m: f64,
    pub vegetacion_lejos_m: f64,
    /// Peso de las viviendas destruidas frente a las afectadas en el historial de la zona.
    pub peso_destruidas: f64,

    // Vulnerabilidad física
    pub vf_material: f64,
    pub vf_estado: f64,
    pub vf_informal: f64,
    pub vf_alcantarillado: f64,
    pub vf_eventos: f64,
    /// Eventos previos con los que el factor llega a 1.
    pub eventos_tope: f64,

    // Vulnerabilidad social
    pub vs_menores: f64,
    pub vs_mayores: f64,
    pub vs_discapacidad: f64,
    pub vs_sisben: f64,
    pub vs_tenencia: f64,

    // Exposición
    pub e_base: f64,
    /// Personas con las que la exposición llega a 1.
    pub personas_tope: f64,
    /// Exposición de un inmueble sin personas (solo bienes).
    pub e_sin_poblacion: f64,

    // Niveles (puntaje mínimo para cada nivel)
    pub umbral_critico: f64,
    pub umbral_alto: f64,
    pub umbral_medio: f64,
}

impl Default for Pesos {
    fn default() -> Self {
        Self {
            w_fisica: 0.55,
            w_social: 0.45,
            a_nivel: 0.5,
            a_intensidad: 0.35,
            a_historial: 0.15,
            nivel_alta: 1.0,
            nivel_media: 0.6,
            nivel_baja: 0.3,
            intensidad_min: 0.2,
            cauce_cerca_m: 25.0,
            cauce_lejos_m: 300.0,
            pendiente_alta_pct: 40.0,
            pendiente_baja_pct: 5.0,
            factor_muro: 0.7,
            vegetacion_cerca_m: 20.0,
            vegetacion_lejos_m: 250.0,
            peso_destruidas: 3.0,
            vf_material: 0.35,
            vf_estado: 0.35,
            vf_informal: 0.15,
            vf_alcantarillado: 0.05,
            vf_eventos: 0.10,
            eventos_tope: 4.0,
            vs_menores: 0.25,
            vs_mayores: 0.20,
            vs_discapacidad: 0.20,
            vs_sisben: 0.20,
            vs_tenencia: 0.15,
            e_base: 0.5,
            personas_tope: 8.0,
            e_sin_poblacion: 0.3,
            umbral_critico: 45.0,
            umbral_alto: 30.0,
            umbral_medio: 18.0,
        }
    }
}

impl Pesos {
    pub fn nivel(&self, puntaje: f64) -> &'static str {
        if puntaje >= self.umbral_critico {
            "critico"
        } else if puntaje >= self.umbral_alto {
            "alto"
        } else if puntaje >= self.umbral_medio {
            "medio"
        } else {
            "bajo"
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tipo {
    Inundacion,
    Deslizamiento,
    Incendio,
}

impl Tipo {
    fn desde(s: &str) -> Tipo {
        match s {
            "deslizamiento" => Tipo::Deslizamiento,
            "incendio_forestal" => Tipo::Incendio,
            _ => Tipo::Inundacion,
        }
    }
}

/// Variables de un inmueble ya traducidas a valores del modelo.
/// Las medidas del plan modifican estas variables y se recalcula el puntaje.
#[derive(Debug, Clone)]
pub struct Variables {
    pub tipo: Tipo,
    pub nivel_amenaza: String,
    /// Distancia al cauce o a la vegetación, o pendiente, según el tipo.
    pub medida_sitio: Option<f64>,
    pub tiene_muro: bool,
    pub historial_zona: f64,
    pub material: String,
    pub estado: String,
    pub informal: bool,
    pub sin_alcantarillado: bool,
    pub eventos_previos: u32,
    pub menores_5: u32,
    pub adultos_mayores: u32,
    pub discapacidad: u32,
    pub prop_sisben_ab: f64,
    pub prop_tenencia_precaria: f64,
    pub personas: u32,
    /// `false` cuando la familia fue reubicada: no queda exposición.
    pub expuesto: bool,
}

#[derive(Debug, Clone, Copy, Serialize, PartialEq)]
pub struct Componentes {
    pub amenaza: f64,
    pub vulnerabilidad_fisica: f64,
    pub vulnerabilidad_social: f64,
    pub exposicion: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct Aporte {
    pub variable: String,
    pub componente: String,
    pub valor: String,
    /// Puntos que bajaría el puntaje si esta variable tuviera su valor de menor riesgo.
    pub puntos: f64,
    pub texto: String,
}

/// Resultado por inmueble, con la forma del contrato de la API (`/api/inmuebles`).
#[derive(Debug, Clone, Serialize)]
pub struct Resultado {
    pub id: String,
    pub lat: f64,
    pub lon: f64,
    pub id_zona: String,
    pub barrio: String,
    pub localidad: String,
    pub tipo_amenaza: String,
    pub nivel_amenaza: String,
    pub puntaje: f64,
    pub nivel: String,
    pub prioridad: usize,
    pub componentes: Componentes,
    pub aportes: Vec<Aporte>,
    pub hogares: u32,
    pub personas: u32,
    pub menores_5: u32,
    pub adultos_mayores: u32,
    pub discapacidad: u32,
    pub tipo_ocupacion: String,
    pub requiere_visita: bool,
    pub medida: Option<String>,
    pub puntaje_con_plan: Option<f64>,
    pub nivel_con_plan: Option<String>,
    pub calidad: Vec<String>,
    #[serde(skip)]
    pub variables: Variables,
}

impl Resultado {
    pub fn vulnerables(&self) -> u32 {
        self.menores_5 + self.adultos_mayores + self.discapacidad
    }
}

fn lineal(x: f64, cerca: f64, lejos: f64, minimo: f64) -> f64 {
    // cerca → 1.0, lejos → minimo; vale tanto para distancias (cerca < lejos) como para pendientes (cerca > lejos).
    let t = ((x - cerca) / (lejos - cerca)).clamp(0.0, 1.0);
    1.0 - t * (1.0 - minimo)
}

pub(crate) fn valor_material(m: &str) -> f64 {
    match m {
        "Bloque/concreto" => 0.2,
        "Mixto" => 0.5,
        "Bahareque" => 0.7,
        "Madera" => 0.8,
        "Materiales recuperados" => 1.0,
        _ => 0.5,
    }
}

pub(crate) fn valor_estado(e: &str) -> f64 {
    match e {
        "Bueno" => 0.1,
        "Regular" => 0.5,
        "Malo" => 1.0,
        _ => 0.5,
    }
}

impl Pesos {
    pub(crate) fn nivel_amenaza(&self, n: &str) -> f64 {
        match n {
            "alta" => self.nivel_alta,
            "media" => self.nivel_media,
            _ => self.nivel_baja,
        }
    }

    pub(crate) fn intensidad(&self, v: &Variables) -> f64 {
        let Some(x) = v.medida_sitio else {
            return 0.5 * (1.0 + self.intensidad_min);
        };
        match v.tipo {
            Tipo::Inundacion => lineal(
                x,
                self.cauce_cerca_m,
                self.cauce_lejos_m,
                self.intensidad_min,
            ),
            Tipo::Deslizamiento => {
                let base = lineal(
                    x,
                    self.pendiente_alta_pct,
                    self.pendiente_baja_pct,
                    self.intensidad_min,
                );
                if v.tiene_muro {
                    base * self.factor_muro
                } else {
                    base
                }
            }
            Tipo::Incendio => lineal(
                x,
                self.vegetacion_cerca_m,
                self.vegetacion_lejos_m,
                self.intensidad_min,
            ),
        }
    }

    pub fn componentes(&self, v: &Variables) -> Componentes {
        let amenaza = self.a_nivel * self.nivel_amenaza(&v.nivel_amenaza)
            + self.a_intensidad * self.intensidad(v)
            + self.a_historial * v.historial_zona;

        let cuenta_alcantarillado = v.tipo == Tipo::Inundacion;
        let pesos_vf = self.vf_material
            + self.vf_estado
            + self.vf_informal
            + self.vf_eventos
            + if cuenta_alcantarillado {
                self.vf_alcantarillado
            } else {
                0.0
            };
        let vf = (self.vf_material * valor_material(&v.material)
            + self.vf_estado * valor_estado(&v.estado)
            + self.vf_informal * f64::from(u8::from(v.informal))
            + self.vf_eventos * (f64::from(v.eventos_previos) / self.eventos_tope).min(1.0)
            + if cuenta_alcantarillado {
                self.vf_alcantarillado * f64::from(u8::from(v.sin_alcantarillado))
            } else {
                0.0
            })
            / pesos_vf;

        let hay = |n: u32| f64::from(u8::from(n > 0));
        let vs = self.vs_menores * hay(v.menores_5)
            + self.vs_mayores * hay(v.adultos_mayores)
            + self.vs_discapacidad * hay(v.discapacidad)
            + self.vs_sisben * v.prop_sisben_ab
            + self.vs_tenencia * v.prop_tenencia_precaria;

        let exposicion = if !v.expuesto {
            0.0
        } else if v.personas == 0 {
            self.e_sin_poblacion
        } else {
            self.e_base
                + (1.0 - self.e_base) * (f64::from(v.personas) / self.personas_tope).min(1.0)
        };

        Componentes {
            amenaza,
            vulnerabilidad_fisica: vf,
            vulnerabilidad_social: vs,
            exposicion,
        }
    }

    pub fn puntaje(&self, v: &Variables) -> f64 {
        let c = self.componentes(v);
        let total = 100.0
            * c.amenaza
            * (self.w_fisica * c.vulnerabilidad_fisica + self.w_social * c.vulnerabilidad_social)
            * c.exposicion;
        total.clamp(0.0, 100.0)
    }
}

fn variables(i: &Inmueble, hogares: &[&Hogar], historial_zona: f64) -> Variables {
    let tipo = Tipo::desde(&i.tipo_amenaza);
    let medida_sitio = match tipo {
        Tipo::Inundacion => i.distancia_cauce_m,
        Tipo::Deslizamiento => i.pendiente_terreno_pct,
        Tipo::Incendio => i.distancia_vegetacion_m,
    };
    let n = hogares.len().max(1) as f64;
    let proporcion =
        |f: &dyn Fn(&Hogar) -> bool| hogares.iter().filter(|h| f(h)).count() as f64 / n;
    Variables {
        tipo,
        nivel_amenaza: i.nivel_amenaza.clone(),
        medida_sitio,
        tiene_muro: i.tiene_muro_contencion.unwrap_or(false),
        historial_zona,
        material: i.material_predominante.clone().unwrap_or_default(),
        estado: i.estado_estructural.clone().unwrap_or_default(),
        informal: i.tipo_ocupacion == "Informal",
        sin_alcantarillado: !i.tiene_alcantarillado,
        eventos_previos: i.eventos_previos,
        menores_5: hogares.iter().map(|h| h.menores_5).sum(),
        adultos_mayores: hogares.iter().map(|h| h.adultos_mayores).sum(),
        discapacidad: hogares.iter().map(|h| h.personas_discapacidad).sum(),
        prop_sisben_ab: if hogares.is_empty() {
            0.0
        } else {
            proporcion(&|h| matches!(h.grupo_sisben.as_str(), "A" | "B"))
        },
        prop_tenencia_precaria: if hogares.is_empty() {
            0.0
        } else {
            proporcion(&|h| matches!(h.tenencia.as_str(), "Posesión sin título" | "Arriendo"))
        },
        personas: hogares.iter().map(|h| h.num_personas).sum(),
        expuesto: true,
    }
}

/// Historial de la zona (0–1): viviendas afectadas + destruidas × peso, normalizado por la zona más golpeada.
pub fn historial_por_zona(datos: &Datos, pesos: &Pesos) -> HashMap<String, f64> {
    let mut crudo: HashMap<String, f64> = HashMap::new();
    for e in &datos.eventos {
        *crudo.entry(e.id_zona.clone()).or_default() += f64::from(e.viviendas_afectadas)
            + pesos.peso_destruidas * f64::from(e.viviendas_destruidas);
    }
    let max = crudo.values().copied().fold(0.0, f64::max).max(1.0);
    crudo.into_iter().map(|(k, v)| (k, v / max)).collect()
}

pub(crate) fn redondear(x: f64) -> f64 {
    (x * 10.0).round() / 10.0
}

/// Calcula puntaje, nivel, explicación y prioridad de todos los inmuebles (datos ya limpios).
pub fn puntuar(datos: &Datos, pesos: &Pesos) -> Vec<Resultado> {
    let historial = historial_por_zona(datos, pesos);
    let mut por_inmueble: HashMap<&str, Vec<&Hogar>> = HashMap::new();
    for h in &datos.hogares {
        por_inmueble
            .entry(h.id_inmueble.as_str())
            .or_default()
            .push(h);
    }
    let mut resultados: Vec<Resultado> = datos
        .inmuebles
        .iter()
        .map(|i| {
            let hogares = por_inmueble
                .get(i.id_inmueble.as_str())
                .cloned()
                .unwrap_or_default();
            let v = variables(
                i,
                &hogares,
                historial.get(&i.id_zona).copied().unwrap_or(0.0),
            );
            let crudo = pesos.puntaje(&v);
            // El nivel sale del puntaje publicado (redondeado), para que número y nivel nunca se contradigan.
            let puntaje = redondear(crudo);
            Resultado {
                id: i.id_inmueble.clone(),
                lat: i.latitud,
                lon: i.longitud,
                id_zona: i.id_zona.clone(),
                barrio: i.barrio.clone(),
                localidad: i.localidad.clone(),
                tipo_amenaza: i.tipo_amenaza.clone(),
                nivel_amenaza: i.nivel_amenaza.clone(),
                puntaje,
                nivel: pesos.nivel(puntaje).to_string(),
                prioridad: 0,
                componentes: redondear_componentes(pesos.componentes(&v)),
                aportes: explicar(&v, pesos, crudo),
                hogares: hogares.len() as u32,
                personas: v.personas,
                menores_5: v.menores_5,
                adultos_mayores: v.adultos_mayores,
                discapacidad: v.discapacidad,
                tipo_ocupacion: i.tipo_ocupacion.clone(),
                requiere_visita: i.calidad.iter().any(|m| m == "requiere_visita")
                    || i.fecha_ultima_visita.is_none(),
                medida: None,
                puntaje_con_plan: None,
                nivel_con_plan: None,
                calidad: i.calidad.clone(),
                variables: v,
            }
        })
        .collect();
    resultados.sort_by(|a, b| {
        b.puntaje
            .total_cmp(&a.puntaje)
            .then_with(|| b.vulnerables().cmp(&a.vulnerables()))
            .then_with(|| a.id.cmp(&b.id))
    });
    for (pos, r) in resultados.iter_mut().enumerate() {
        r.prioridad = pos + 1;
    }
    resultados
}

fn redondear_componentes(c: Componentes) -> Componentes {
    let r = |x: f64| (x * 1000.0).round() / 1000.0;
    Componentes {
        amenaza: r(c.amenaza),
        vulnerabilidad_fisica: r(c.vulnerabilidad_fisica),
        vulnerabilidad_social: r(c.vulnerabilidad_social),
        exposicion: r(c.exposicion),
    }
}

fn plural(n: u32, uno: &str, varios: &str) -> String {
    if n == 1 {
        format!("1 {uno}")
    } else {
        format!("{n} {varios}")
    }
}

/// Para cada variable: cuántos puntos bajaría el puntaje si tuviera su valor de menor riesgo.
pub fn explicar(v: &Variables, pesos: &Pesos, puntaje: f64) -> Vec<Aporte> {
    type Ajuste = fn(&mut Variables);
    let mut candidatos: Vec<(&str, &str, String, String, Ajuste)> = vec![(
        "nivel_amenaza",
        "amenaza",
        v.nivel_amenaza.clone(),
        format!("Amenaza {} en el sitio", v.nivel_amenaza),
        |x| x.nivel_amenaza = "baja".into(),
    )];
    if let Some(m) = v.medida_sitio {
        let (variable, texto): (&str, String) = match v.tipo {
            Tipo::Inundacion => ("distancia_cauce_m", format!("A {m:.0} m del cauce")),
            Tipo::Deslizamiento => ("pendiente_terreno_pct", format!("Pendiente del {m:.1} %")),
            Tipo::Incendio => (
                "distancia_vegetacion_m",
                format!("A {m:.0} m de la cobertura vegetal"),
            ),
        };
        candidatos.push((variable, "amenaza", format!("{m}"), texto, |x| {
            x.medida_sitio = Some(match x.tipo {
                Tipo::Deslizamiento => 0.0,
                _ => 1.0e6,
            })
        }));
    }
    if v.tipo == Tipo::Deslizamiento && !v.tiene_muro {
        candidatos.push((
            "tiene_muro_contencion",
            "amenaza",
            "false".into(),
            "Sin muro de contención".into(),
            |x| x.tiene_muro = true,
        ));
    }
    candidatos.extend([
        (
            "historial_zona",
            "amenaza",
            format!("{:.2}", v.historial_zona),
            "Zona con emergencias registradas".to_string(),
            (|x: &mut Variables| x.historial_zona = 0.0) as Ajuste,
        ),
        (
            "material_predominante",
            "vulnerabilidad_fisica",
            v.material.clone(),
            v.material.clone(),
            |x| x.material = "Bloque/concreto".into(),
        ),
        (
            "estado_estructural",
            "vulnerabilidad_fisica",
            v.estado.clone(),
            format!("Estado estructural {}", v.estado.to_lowercase()),
            |x| x.estado = "Bueno".into(),
        ),
        (
            "tipo_ocupacion",
            "vulnerabilidad_fisica",
            "Informal".into(),
            "Ocupación informal".into(),
            |x| x.informal = false,
        ),
        (
            "tiene_alcantarillado",
            "vulnerabilidad_fisica",
            "false".into(),
            "Sin alcantarillado".into(),
            |x| x.sin_alcantarillado = false,
        ),
        (
            "eventos_previos",
            "vulnerabilidad_fisica",
            v.eventos_previos.to_string(),
            plural(
                v.eventos_previos,
                "evento previo en el inmueble",
                "eventos previos en el inmueble",
            ),
            |x| x.eventos_previos = 0,
        ),
        (
            "menores_5",
            "vulnerabilidad_social",
            v.menores_5.to_string(),
            plural(v.menores_5, "menor de 5 años", "menores de 5 años"),
            |x| x.menores_5 = 0,
        ),
        (
            "adultos_mayores",
            "vulnerabilidad_social",
            v.adultos_mayores.to_string(),
            plural(v.adultos_mayores, "adulto mayor", "adultos mayores"),
            |x| x.adultos_mayores = 0,
        ),
        (
            "personas_discapacidad",
            "vulnerabilidad_social",
            v.discapacidad.to_string(),
            plural(
                v.discapacidad,
                "persona con discapacidad",
                "personas con discapacidad",
            ),
            |x| x.discapacidad = 0,
        ),
        (
            "grupo_sisben",
            "vulnerabilidad_social",
            format!("{:.0} %", v.prop_sisben_ab * 100.0),
            "Hogares en SISBÉN A o B".into(),
            |x| x.prop_sisben_ab = 0.0,
        ),
        (
            "tenencia",
            "vulnerabilidad_social",
            format!("{:.0} %", v.prop_tenencia_precaria * 100.0),
            "Tenencia sin título o en arriendo".into(),
            |x| x.prop_tenencia_precaria = 0.0,
        ),
        (
            "num_personas",
            "exposicion",
            v.personas.to_string(),
            plural(
                v.personas,
                "persona en la vivienda",
                "personas en la vivienda",
            ),
            |x| {
                if x.personas > 0 {
                    x.personas = 1
                }
            },
        ),
    ]);

    let mut aportes: Vec<Aporte> = candidatos
        .into_iter()
        .filter_map(|(variable, componente, valor, texto, ajuste)| {
            let mut mejor = v.clone();
            ajuste(&mut mejor);
            let puntos = puntaje - pesos.puntaje(&mejor);
            (puntos >= 0.05).then(|| Aporte {
                variable: variable.into(),
                componente: componente.into(),
                valor,
                puntos: redondear(puntos),
                texto,
            })
        })
        .collect();
    aportes.sort_by(|a, b| {
        b.puntos
            .total_cmp(&a.puntos)
            .then_with(|| a.variable.cmp(&b.variable))
    });
    aportes
}
