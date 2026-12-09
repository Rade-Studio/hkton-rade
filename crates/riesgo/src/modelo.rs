//! Modelo de riesgo explicable (Ley 1523: amenaza, vulnerabilidad y exposición), sección 4 del plan
//! de implementación de la Etapa 1.
//!
//! Riesgo = 100 × A^α × V^β × E^γ, con V = w1·VF + w2·VS (media geométrica ponderada; 0 si E = 0)
//!
//! * A  amenaza del sitio, 0–1: nivel, factor físico del sitio y recurrencia de la zona
//! * VF vulnerabilidad física de la construcción, 0–1
//! * VS vulnerabilidad social de los hogares, 0–1, ponderada por personas
//! * E  exposición de las personas, 0–1
//!
//! Todos los pesos y umbrales viven en [`Pesos`] para poder ajustarlos y justificarlos.

use crate::datos::{Datos, Hogar, Inmueble};
use serde::Serialize;
use std::collections::BTreeMap;

#[derive(Debug, Clone, Serialize)]
pub struct Pesos {
    // Amenaza: A = a_nivel·nivel + a_fisico·físico + a_recurrencia·recurrencia
    pub a_nivel: f64,
    pub a_fisico: f64,
    pub a_recurrencia: f64,
    pub nivel_alta: f64,
    pub nivel_media: f64,
    pub nivel_baja: f64,
    /// Máximos reales del sample con los que se normaliza el factor físico de cada amenaza.
    pub cauce_max_m: f64,
    pub pendiente_max_pct: f64,
    pub vegetacion_max_m: f64,
    /// Eventos de la zona con los que la recurrencia llega a 1 (máximo real: ZI-05).
    pub eventos_zona_max: f64,

    // Vulnerabilidad física
    pub vf_estado: f64,
    pub vf_material: f64,
    pub vf_infraestructura: f64,
    pub vf_historial: f64,
    /// Eventos previos del inmueble con los que su parte del historial llega a 1.
    pub eventos_previos_tope: f64,
    pub historial_eventos: f64,
    pub historial_nueva_sin_visita: f64,

    // Vulnerabilidad social
    pub vs_sisben: f64,
    pub vs_poblacion_vulnerable: f64,
    pub vs_tenencia: f64,
    pub vulnerable_proporcion: f64,
    pub vulnerable_discapacidad: f64,

    // Combinación
    pub w_fisica: f64,
    pub w_social: f64,
    pub alfa_amenaza: f64,
    pub beta_vulnerabilidad: f64,
    pub gamma_exposicion: f64,

    // Exposición: E = min(1, e_base + (1 − e_base)·ln(1 + personas)/ln(1 + personas_tope))
    pub e_base: f64,
    pub personas_tope: f64,

    // Niveles (puntaje mínimo para cada nivel, intervalos semiabiertos)
    pub umbral_critico: f64,
    pub umbral_alto: f64,
    pub umbral_medio: f64,

    // Simulador (sección 4.4 del plan): reducción de amenaza ΔA de cada obra de mitigación
    pub delta_canalizacion: f64,
    pub delta_muro: f64,
    pub delta_cortafuego: f64,
    /// ΔA más bajo del rango de sensibilidad (limpieza de cauce): banda inferior de la meta.
    pub delta_minimo: f64,
    /// Reubicación costeada por hogar (`true`, por defecto) o por inmueble.
    pub reubicacion_por_hogar: bool,
}

impl Default for Pesos {
    fn default() -> Self {
        Self {
            a_nivel: 0.50,
            a_fisico: 0.30,
            a_recurrencia: 0.20,
            nivel_alta: 1.00,
            nivel_media: 0.60,
            nivel_baja: 0.25,
            cauce_max_m: 388.0,
            pendiente_max_pct: 54.6,
            vegetacion_max_m: 241.0,
            eventos_zona_max: 15.0,
            vf_estado: 0.30,
            vf_material: 0.25,
            vf_infraestructura: 0.25,
            vf_historial: 0.20,
            eventos_previos_tope: 6.0,
            historial_eventos: 0.70,
            historial_nueva_sin_visita: 0.30,
            vs_sisben: 0.40,
            vs_poblacion_vulnerable: 0.40,
            vs_tenencia: 0.20,
            vulnerable_proporcion: 0.70,
            vulnerable_discapacidad: 0.30,
            w_fisica: 0.50,
            w_social: 0.50,
            alfa_amenaza: 0.45,
            beta_vulnerabilidad: 0.40,
            gamma_exposicion: 0.15,
            e_base: 0.35,
            personas_tope: 19.0,
            umbral_critico: 70.0,
            umbral_alto: 56.0,
            umbral_medio: 42.0,
            delta_canalizacion: 0.45,
            delta_muro: 0.40,
            delta_cortafuego: 0.45,
            delta_minimo: 0.15,
            reubicacion_por_hogar: true,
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
/// Las intervenciones del simulador modifican estas variables y se recalcula el puntaje completo.
#[derive(Debug, Clone)]
pub struct Variables {
    pub tipo: Tipo,
    pub nivel_amenaza: String,
    /// Distancia al cauce o a la vegetación, o pendiente, según el tipo.
    pub medida_sitio: Option<f64>,
    pub tiene_muro: bool,
    /// Eventos históricos de la zona / `eventos_zona_max`, 0–1.
    pub recurrencia_zona: f64,
    pub material: String,
    pub estado: String,
    pub informal: bool,
    pub sin_alcantarillado: bool,
    pub eventos_previos: u32,
    /// Construcción de 2026 que nunca tuvo visita técnica.
    pub nueva_sin_visita: bool,
    pub menores_5: u32,
    pub adultos_mayores: u32,
    pub discapacidad: u32,
    /// Valor SISBÉN de los hogares ponderado por personas, 0–1.
    pub sisben: f64,
    /// Valor de tenencia de los hogares ponderado por personas, 0–1.
    pub tenencia: f64,
    /// Grupos SISBÉN y tenencias presentes, para la explicación.
    pub grupos_sisben: String,
    pub tenencias: String,
    pub personas: u32,
    /// `false` cuando la familia fue reubicada: no queda exposición.
    pub expuesto: bool,
    /// Reducción de amenaza por una obra de mitigación (ΔA del simulador).
    pub reduccion_amenaza: f64,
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

pub(crate) fn valor_material(m: &str) -> f64 {
    match m {
        "Materiales recuperados" => 1.0,
        "Bahareque" => 0.85,
        "Madera" => 0.75,
        "Mixto" => 0.45,
        "Bloque/concreto" => 0.20,
        _ => 0.45,
    }
}

pub(crate) fn valor_estado(e: &str) -> f64 {
    match e {
        "Malo" => 1.0,
        "Regular" => 0.55,
        "Bueno" => 0.15,
        _ => 0.55,
    }
}

fn valor_sisben(g: &str) -> f64 {
    match g {
        "A" => 1.0,
        "B" => 0.75,
        "Sin encuesta" => 0.65,
        "C" => 0.40,
        "D" => 0.15,
        _ => 0.65,
    }
}

fn valor_tenencia(t: &str) -> f64 {
    match t {
        "Posesión sin título" => 1.0,
        "Familiar/cedida" => 0.60,
        "Arriendo" => 0.50,
        "Propia" => 0.20,
        _ => 0.60,
    }
}

/// Valor de menor riesgo de cada escala, para la explicación.
const SISBEN_MINIMO: f64 = 0.15;
const TENENCIA_MINIMA: f64 = 0.20;

fn indicador(b: bool) -> f64 {
    f64::from(u8::from(b))
}

impl Pesos {
    pub(crate) fn nivel_amenaza(&self, n: &str) -> f64 {
        match n {
            "alta" => self.nivel_alta,
            "media" => self.nivel_media,
            _ => self.nivel_baja,
        }
    }

    /// Factor físico del sitio, 0–1: cercanía al cauce, pendiente o cercanía a la vegetación.
    pub fn fisico(&self, v: &Variables) -> f64 {
        let Some(x) = v.medida_sitio else {
            return 0.5;
        };
        let f = match v.tipo {
            Tipo::Inundacion => 1.0 - x / self.cauce_max_m,
            Tipo::Deslizamiento => x / self.pendiente_max_pct,
            Tipo::Incendio => 1.0 - x / self.vegetacion_max_m,
        };
        f.clamp(0.0, 1.0)
    }

    /// Infraestructura y ocupación: promedio de los indicadores que aplican al inmueble.
    fn infraestructura(&self, v: &Variables) -> f64 {
        let base = indicador(v.informal) + indicador(v.sin_alcantarillado);
        if v.tipo == Tipo::Deslizamiento {
            (base + indicador(!v.tiene_muro)) / 3.0
        } else {
            base / 2.0
        }
    }

    fn historial(&self, v: &Variables) -> f64 {
        (f64::from(v.eventos_previos) / self.eventos_previos_tope * self.historial_eventos
            + self.historial_nueva_sin_visita * indicador(v.nueva_sin_visita))
        .min(1.0)
    }

    fn poblacion_vulnerable(&self, v: &Variables) -> f64 {
        if v.personas == 0 {
            return 0.0;
        }
        let vulnerables = f64::from(v.menores_5 + v.adultos_mayores + v.discapacidad);
        (self.vulnerable_proporcion * (vulnerables / f64::from(v.personas)).min(1.0)
            + self.vulnerable_discapacidad * indicador(v.discapacidad > 0))
        .min(1.0)
    }

    pub fn componentes(&self, v: &Variables) -> Componentes {
        let amenaza = (self.a_nivel * self.nivel_amenaza(&v.nivel_amenaza)
            + self.a_fisico * self.fisico(v)
            + self.a_recurrencia * v.recurrencia_zona)
            * (1.0 - v.reduccion_amenaza);

        let vf = self.vf_estado * valor_estado(&v.estado)
            + self.vf_material * valor_material(&v.material)
            + self.vf_infraestructura * self.infraestructura(v)
            + self.vf_historial * self.historial(v);

        let vs = if v.personas == 0 {
            0.0
        } else {
            self.vs_sisben * v.sisben
                + self.vs_poblacion_vulnerable * self.poblacion_vulnerable(v)
                + self.vs_tenencia * v.tenencia
        };

        let exposicion = if !v.expuesto || v.personas == 0 {
            0.0
        } else {
            (self.e_base
                + (1.0 - self.e_base) * f64::from(v.personas).ln_1p() / self.personas_tope.ln_1p())
            .min(1.0)
        };

        Componentes {
            amenaza,
            vulnerabilidad_fisica: vf,
            vulnerabilidad_social: vs,
            exposicion,
        }
    }

    /// Puntaje sin redondear.
    pub fn puntaje(&self, v: &Variables) -> f64 {
        let c = self.componentes(v);
        if c.exposicion == 0.0 {
            return 0.0;
        }
        let vulnerabilidad =
            self.w_fisica * c.vulnerabilidad_fisica + self.w_social * c.vulnerabilidad_social;
        (100.0
            * c.amenaza.powf(self.alfa_amenaza)
            * vulnerabilidad.powf(self.beta_vulnerabilidad)
            * c.exposicion.powf(self.gamma_exposicion))
        .clamp(0.0, 100.0)
    }
}

/// Lista legible de valores distintos en orden: «A y B», «Propia, Arriendo y Familiar/cedida».
fn enumerar<'a>(valores: impl Iterator<Item = &'a str>) -> String {
    let mut vistos: Vec<&str> = Vec::new();
    for v in valores {
        if !vistos.contains(&v) {
            vistos.push(v);
        }
    }
    match vistos.split_last() {
        None => String::new(),
        Some((ultimo, [])) => (*ultimo).to_string(),
        Some((ultimo, resto)) => format!("{} y {ultimo}", resto.join(", ")),
    }
}

/// Promedio de `valor` sobre los hogares, ponderado por personas.
fn ponderado(hogares: &[&Hogar], valor: impl Fn(&Hogar) -> f64) -> f64 {
    let personas: u32 = hogares.iter().map(|h| h.num_personas).sum();
    if personas == 0 {
        return 0.0;
    }
    hogares
        .iter()
        .map(|h| valor(h) * f64::from(h.num_personas))
        .sum::<f64>()
        / f64::from(personas)
}

fn variables(i: &Inmueble, hogares: &[&Hogar], recurrencia_zona: f64) -> Variables {
    let tipo = Tipo::desde(&i.tipo_amenaza);
    let medida_sitio = match tipo {
        Tipo::Inundacion => i.distancia_cauce_m,
        Tipo::Deslizamiento => i.pendiente_terreno_pct,
        Tipo::Incendio => i.distancia_vegetacion_m,
    };
    Variables {
        tipo,
        nivel_amenaza: i.nivel_amenaza.clone(),
        medida_sitio,
        tiene_muro: i.tiene_muro_contencion.unwrap_or(false),
        recurrencia_zona,
        material: i.material_predominante.clone().unwrap_or_default(),
        estado: i.estado_estructural.clone().unwrap_or_default(),
        informal: i.tipo_ocupacion == "Informal",
        sin_alcantarillado: !i.tiene_alcantarillado,
        eventos_previos: i.eventos_previos,
        nueva_sin_visita: i.calidad.iter().any(|m| m == "construccion_nueva_sin_visita"),
        menores_5: hogares.iter().map(|h| h.menores_5).sum(),
        adultos_mayores: hogares.iter().map(|h| h.adultos_mayores).sum(),
        discapacidad: hogares.iter().map(|h| h.personas_discapacidad).sum(),
        sisben: ponderado(hogares, |h| valor_sisben(&h.grupo_sisben)),
        tenencia: ponderado(hogares, |h| valor_tenencia(&h.tenencia)),
        grupos_sisben: enumerar(hogares.iter().map(|h| h.grupo_sisben.as_str())),
        tenencias: enumerar(hogares.iter().map(|h| h.tenencia.as_str())),
        personas: hogares.iter().map(|h| h.num_personas).sum(),
        expuesto: true,
        reduccion_amenaza: 0.0,
    }
}

/// Recurrencia de cada zona (0–1): eventos históricos de la zona / `eventos_zona_max`.
pub fn recurrencia_por_zona(datos: &Datos, pesos: &Pesos) -> BTreeMap<String, f64> {
    let mut eventos: BTreeMap<String, f64> = BTreeMap::new();
    for e in &datos.eventos {
        *eventos.entry(e.id_zona.clone()).or_default() += 1.0;
    }
    eventos
        .into_iter()
        .map(|(zona, n)| (zona, (n / pesos.eventos_zona_max).min(1.0)))
        .collect()
}

/// Redondeo como `round(x, n)` de Python (sobre el valor binario exacto, empate al par),
/// para que el motor y el generador del lienzo publiquen las mismas cifras.
pub fn redondear_a(x: f64, decimales: usize) -> f64 {
    format!("{x:.decimales$}").parse().unwrap_or(x)
}

/// Puntaje publicado: dos decimales, y el nivel se asigna sobre este valor.
pub fn redondear(x: f64) -> f64 {
    redondear_a(x, 2)
}

/// Calcula puntaje, nivel, explicación y prioridad de todos los inmuebles (datos ya limpios).
pub fn puntuar(datos: &Datos, pesos: &Pesos) -> Vec<Resultado> {
    let recurrencia = recurrencia_por_zona(datos, pesos);
    let mut por_inmueble: BTreeMap<&str, Vec<&Hogar>> = BTreeMap::new();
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
                recurrencia.get(&i.id_zona).copied().unwrap_or(0.0),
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
            .then_with(|| b.personas.cmp(&a.personas))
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
            "vulnerabilidad_fisica",
            "false".into(),
            "Sin muro de contención".into(),
            |x| x.tiene_muro = true,
        ));
    }
    candidatos.extend([
        (
            "recurrencia_zona",
            "amenaza",
            format!("{:.2}", v.recurrencia_zona),
            "Zona con emergencias registradas".to_string(),
            (|x: &mut Variables| x.recurrencia_zona = 0.0) as Ajuste,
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
            "construccion_nueva_sin_visita",
            "vulnerabilidad_fisica",
            v.nueva_sin_visita.to_string(),
            "Construcción de 2026 sin visita técnica".into(),
            |x| x.nueva_sin_visita = false,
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
            format!("{:.2}", v.sisben),
            format!("SISBÉN {}", v.grupos_sisben),
            |x| x.sisben = SISBEN_MINIMO,
        ),
        (
            "tenencia",
            "vulnerabilidad_social",
            format!("{:.2}", v.tenencia),
            format!("Tenencia: {}", v.tenencias.to_lowercase()),
            |x| x.tenencia = TENENCIA_MINIMA,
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
