//! Plan por zona y meta de reducción (entregable 3).
//!
//! Reglas aprobadas en el lienzo de gentle-design (`scripts/design/generar_artboards.py`):
//!
//! * Medida por inmueble: **reubicar** (crítico, amenaza alta, intensidad ≥ 0,85, vivienda frágil y con
//!   personas), **obra** de mitigación de la zona (crítico o alto donde domina la amenaza),
//!   **mejoramiento** (crítico o alto donde domina la fragilidad), **vigilar** (construcción 2026 o
//!   informal sin visita en amenaza alta) o **comunicar**.
//! * Puntaje y nivel con el plan: se recalcula la amenaza (obra) o se quitan los aportes de material y
//!   estado (mejoramiento); la reubicación deja el puntaje en 0.
//! * Orden: primero críticos atendidos, luego personas vulnerables, luego personas y, al final, el costo
//!   (decisión del líder, 2026-12-09).
//!
//! Los costos están en millones de pesos y salen de `costos_referencia.csv`.
//! Las claves JSON son las del lienzo (`DATA.plan`, `DATA.meta`), que es el contrato con el frontend.

use crate::datos::Datos;
use crate::modelo::{self, Pesos, Resultado, Tipo, Variables};
use serde::Serialize;
use std::collections::{BTreeMap, HashMap, HashSet};

const NIVELES: [&str; 4] = ["critico", "alto", "medio", "bajo"];
const MEDIDAS: [&str; 5] = ["reubicar", "obra", "mejoramiento", "vigilar", "comunicar"];

/// Obra de mitigación de una zona: canalización, muro y drenaje, o franja cortafuego.
#[derive(Debug, Clone, Serialize)]
pub struct Obra {
    pub nombre: String,
    /// Metros de cauce o de ladera, o hectáreas de franja.
    pub cant: f64,
    pub unidad: String,
    /// Millones de pesos.
    pub costo: f64,
}

/// Inmuebles de la zona por medida.
#[derive(Debug, Clone, Default, Serialize)]
pub struct MedidasZona {
    pub reubicar: usize,
    pub obra: usize,
    pub mejoramiento: usize,
    pub vigilar: usize,
    pub comunicar: usize,
}

impl MedidasZona {
    fn get(&self, m: &str) -> usize {
        match m {
            "reubicar" => self.reubicar,
            "obra" => self.obra,
            "mejoramiento" => self.mejoramiento,
            "vigilar" => self.vigilar,
            _ => self.comunicar,
        }
    }
}

/// Una fila del plan por zona.
#[derive(Debug, Clone, Serialize)]
pub struct PlanZona {
    #[serde(rename = "z")]
    pub zona: String,
    pub tipo: String,
    /// Medida principal: la que cubre más personas en críticos y altos.
    #[serde(rename = "med")]
    pub medida: String,
    #[serde(rename = "mez")]
    pub medidas: MedidasZona,
    pub obra: Option<Obra>,
    /// Costo del plan de la zona, millones de pesos.
    pub costo: f64,
    /// Inmuebles críticos o altos, y lo que costaría reubicarlos todos.
    #[serde(rename = "ncrub")]
    pub criticos_altos: usize,
    #[serde(rename = "creub")]
    pub costo_reubicar_todos: f64,
    #[serde(rename = "ca")]
    pub criticos_antes: usize,
    #[serde(rename = "cd")]
    pub criticos_despues: usize,
    #[serde(rename = "pa")]
    pub personas_criticas_antes: u32,
    #[serde(rename = "pd")]
    pub personas_criticas_despues: u32,
    /// Menores de 5, adultos mayores y personas con discapacidad en inmuebles críticos.
    #[serde(rename = "va")]
    pub vulnerables_antes: u32,
    #[serde(rename = "vd")]
    pub vulnerables_despues: u32,
    /// Personas de críticos y altos cuyo inmueble baja de nivel.
    #[serde(rename = "pprot")]
    pub personas_protegidas: u32,
    /// Σ (puntaje − puntaje con plan) × (1 + vulnerables).
    pub beneficio: f64,
    /// Beneficio por millón invertido.
    pub ratio: f64,
    pub regla: String,
    pub orden: usize,
}

/// Inmuebles y personas por nivel crítico y alto.
#[derive(Debug, Clone, Default, Serialize)]
pub struct Totales {
    pub crit: usize,
    pub pcrit: u32,
    pub m5: u32,
    pub ma: u32,
    pub di: u32,
    pub alto: usize,
    pub palto: u32,
}

#[derive(Debug, Clone, Serialize)]
pub struct Meta {
    pub antes: Totales,
    pub despues: Totales,
    /// Costo total del plan, millones de pesos.
    pub costo: f64,
    /// Inmuebles por medida.
    pub medidas: BTreeMap<String, usize>,
    /// Sensibilidad de la meta al ΔA de las obras (sección 4.4 del plan).
    pub banda: Banda,
}

/// Críticos que quedarían con el plan si las obras solo lograran el ΔA más bajo del rango.
#[derive(Debug, Clone, Serialize)]
pub struct Banda {
    pub delta_minimo: f64,
    pub crit: usize,
}

/// Nivel con el plan si las obras solo lograran `delta_minimo` (las demás medidas no cambian).
fn nivel_con_delta_minimo<'a>(r: &'a Resultado, pesos: &Pesos) -> &'a str {
    if medida_de(r) != "obra" {
        return nivel_plan(r);
    }
    let mut v: Variables = pesos.intervenir(&r.variables, Intervencion::Obra);
    v.reduccion_amenaza = pesos.delta_minimo;
    pesos.nivel(modelo::redondear(pesos.puntaje(&v)))
}

#[derive(Debug, Clone, Serialize)]
pub struct Plan {
    #[serde(rename = "plan")]
    pub zonas: Vec<PlanZona>,
    pub meta: Meta,
}

/// Críticos que quedan con un presupuesto.
#[derive(Debug, Clone, Default, Serialize)]
pub struct Criticos {
    pub crit: usize,
    pub pcrit: u32,
    pub m5: u32,
    pub ma: u32,
    pub di: u32,
}

/// Lo que se logra con un presupuesto: zonas que se financian en el orden del plan.
#[derive(Debug, Clone, Default, Serialize)]
pub struct EfectoPresupuesto {
    pub zonas: Vec<String>,
    /// Millones de pesos gastados.
    pub gasto: f64,
    /// Inmuebles que bajan de nivel.
    pub bajan: usize,
    /// Inmuebles que dejan de ser críticos, con sus personas, menores de 5, adultos mayores y discapacidad.
    pub crit: usize,
    pub per: u32,
    pub m5: u32,
    pub ma: u32,
    pub di: u32,
    /// Críticos que quedan.
    pub meta: Criticos,
}

/// Un decimal como `round(x, 1)` de Python (empate al par sobre el valor binario exacto),
/// para que las cifras sean las del lienzo: 26,25 → 26,2.
fn redondear(x: f64) -> f64 {
    format!("{x:.1}").parse().unwrap_or(x)
}

fn nivel_plan(r: &Resultado) -> &str {
    r.nivel_con_plan.as_deref().unwrap_or(&r.nivel)
}

fn medida_de(r: &Resultado) -> &str {
    r.medida.as_deref().unwrap_or("comunicar")
}

fn rango(nivel: &str) -> usize {
    NIVELES
        .iter()
        .position(|n| *n == nivel)
        .unwrap_or(NIVELES.len())
}

struct Costos {
    reubicar: f64,
    mejorar: f64,
    visita: f64,
    canal: f64,
    muro: f64,
    franja: f64,
}

impl Costos {
    fn de(datos: &Datos) -> Costos {
        let c = |nombre: &str| {
            datos
                .costos
                .iter()
                .find(|c| c.intervencion == nombre)
                .map_or(0.0, |c| c.costo_referencia_cop / 1e6)
        };
        Costos {
            reubicar: c("Reubicación de vivienda (VIP/VIS)"),
            mejorar: c("Mejoramiento estructural de vivienda"),
            visita: c("Visita técnica de evaluación"),
            canal: c("Obra de control de inundaciones (canalización de cauce)"),
            muro: c("Muro de contención en ladera") + c("Drenaje y manejo de aguas en ladera"),
            franja: c("Franja cortafuego y limpieza de vegetación"),
        }
    }
}

// ------------------------------------------------------------------ geometría de la obra

const LAT0: f64 = 10.98;

fn metros(&(lon, lat): &(f64, f64)) -> (f64, f64) {
    (lon * 111320.0 * LAT0.to_radians().cos(), lat * 110574.0)
}

fn largo(linea: &[(f64, f64)]) -> f64 {
    let p: Vec<_> = linea.iter().map(metros).collect();
    p.windows(2)
        .map(|w| (w[1].0 - w[0].0).hypot(w[1].1 - w[0].1))
        .sum()
}

fn area_ha(anillo: &[(f64, f64)]) -> f64 {
    let p: Vec<_> = anillo.iter().map(metros).collect();
    let n = p.len();
    (0..n)
        .map(|k| {
            let ((x1, y1), (x2, y2)) = (p[k], p[(k + 1) % n]);
            x1 * y2 - x2 * y1
        })
        .sum::<f64>()
        .abs()
        / 2.0
        / 10000.0
}

fn lado_mayor(anillo: &[(f64, f64)]) -> f64 {
    let p: Vec<_> = anillo.iter().map(metros).collect();
    let ext = |f: fn(&(f64, f64)) -> f64| {
        let v = p.iter().map(f);
        v.clone().fold(f64::MIN, f64::max) - v.fold(f64::MAX, f64::min)
    };
    ext(|q| q.0).max(ext(|q| q.1))
}

/// Cauce (LineString) de la zona en el GeoJSON original.
fn cauce(datos: &Datos, id_zona: &str) -> Vec<(f64, f64)> {
    datos.geojson["features"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|f| {
            f["properties"]["id_zona"].as_str() == Some(id_zona)
                && f["properties"]["elemento"].as_str() != Some("zona")
        })
        .filter_map(|f| f["geometry"]["coordinates"].as_array())
        .flatten()
        .filter_map(|c| Some((c[0].as_f64()?, c[1].as_f64()?)))
        .collect()
}

fn obra_zona(datos: &Datos, id_zona: &str, tipo: &str, c: &Costos) -> Obra {
    let zona = datos.zonas.get(id_zona).cloned().unwrap_or_default();
    let alta = zona.poligono_alta.unwrap_or_default();
    let (nombre, cant, unidad, costo) = match tipo {
        "inundacion" => {
            let m = largo(&cauce(datos, id_zona));
            (
                "Canalización de cauce",
                m.round_ties_even(),
                "m",
                m * c.canal,
            )
        }
        "deslizamiento" => {
            let m = lado_mayor(&alta);
            (
                "Muro de contención y drenaje",
                m.round_ties_even(),
                "m",
                m * c.muro,
            )
        }
        _ => {
            let ha = area_ha(&zona.poligono_media.unwrap_or_default()) - area_ha(&alta);
            ("Franja cortafuego", redondear(ha), "ha", ha * c.franja)
        }
    };
    Obra {
        nombre: nombre.into(),
        cant,
        unidad: unidad.into(),
        costo,
    }
}

/// Cantidad como la escribe el lienzo: miles con punto y decimales solo en hectáreas.
fn cantidad(x: f64, unidad: &str) -> String {
    let entero = x.trunc() as i64;
    let digitos = entero.to_string();
    let mut miles = String::new();
    for (k, ch) in digitos.chars().enumerate() {
        if k > 0 && (digitos.len() - k).is_multiple_of(3) {
            miles.push('.');
        }
        miles.push(ch);
    }
    if unidad == "m" {
        miles
    } else {
        format!("{miles}.{}", ((x - x.trunc()) * 10.0).round() as i64)
    }
}

// ------------------------------------------------------------------ medida por inmueble

/// Intervención del simulador: modifica atributos del inmueble y se recalcula el modelo completo.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Intervencion {
    /// Obra de mitigación del tipo de amenaza: ΔA de la obra y, en ladera, muro de contención.
    Obra,
    /// Solo una reducción de amenaza ΔA (análisis de sensibilidad).
    ReduccionAmenaza(f64),
    /// Estado estructural Bueno y material Bloque/concreto.
    Mejoramiento,
    /// Obra y mejoramiento juntos.
    ObraYMejoramiento,
    /// La familia sale del sitio: exposición 0.
    Reubicacion,
}

impl Pesos {
    /// ΔA de la obra de mitigación de cada tipo de amenaza.
    pub fn delta_obra(&self, tipo: Tipo) -> f64 {
        match tipo {
            Tipo::Inundacion => self.delta_canalizacion,
            Tipo::Deslizamiento => self.delta_muro,
            Tipo::Incendio => self.delta_cortafuego,
        }
    }

    /// Variables del inmueble después de una intervención.
    pub fn intervenir(&self, v: &Variables, intervencion: Intervencion) -> Variables {
        let mut x = v.clone();
        let obra = |x: &mut Variables| {
            x.reduccion_amenaza = self.delta_obra(x.tipo);
            if x.tipo == Tipo::Deslizamiento {
                x.tiene_muro = true;
            }
        };
        let mejorar = |x: &mut Variables| {
            x.estado = "Bueno".into();
            x.material = "Bloque/concreto".into();
        };
        match intervencion {
            Intervencion::Obra => obra(&mut x),
            Intervencion::ReduccionAmenaza(delta) => x.reduccion_amenaza = delta,
            Intervencion::Mejoramiento => mejorar(&mut x),
            Intervencion::ObraYMejoramiento => {
                obra(&mut x);
                mejorar(&mut x);
            }
            Intervencion::Reubicacion => x.expuesto = false,
        }
        x
    }
}

/// Decide la medida de un inmueble y devuelve su puntaje con el plan (sin redondear).
fn medida(r: &Resultado, sin_visita: bool, pesos: &Pesos) -> (&'static str, f64) {
    let v = &r.variables;
    let c = pesos.componentes(v);
    let vulnerabilidad = pesos.w_fisica * c.vulnerabilidad_fisica + pesos.w_social * c.vulnerabilidad_social;
    let critico_o_alto = r.nivel == "critico" || r.nivel == "alto";
    let con = |i: Intervencion| pesos.puntaje(&pesos.intervenir(v, i));
    if r.nivel == "critico"
        && r.nivel_amenaza == "alta"
        && pesos.fisico(v) >= 0.85
        && c.vulnerabilidad_fisica >= 0.6
        && r.personas > 0
    {
        ("reubicar", con(Intervencion::Reubicacion))
    } else if critico_o_alto && c.amenaza >= vulnerabilidad {
        ("obra", con(Intervencion::Obra))
    } else if critico_o_alto {
        ("mejoramiento", con(Intervencion::Mejoramiento))
    } else if r.calidad.iter().any(|m| m == "construccion_nueva")
        || (r.tipo_ocupacion == "Informal" && sin_visita && r.nivel_amenaza == "alta")
    {
        ("vigilar", pesos.puntaje(v))
    } else {
        ("comunicar", pesos.puntaje(v))
    }
}

fn totales<'a>(xs: impl Iterator<Item = (&'a Resultado, &'a str)>) -> Totales {
    let mut t = Totales::default();
    for (r, nivel) in xs {
        match nivel {
            "critico" => {
                t.crit += 1;
                t.pcrit += r.personas;
                t.m5 += r.menores_5;
                t.ma += r.adultos_mayores;
                t.di += r.discapacidad;
            }
            "alto" => {
                t.alto += 1;
                t.palto += r.personas;
            }
            _ => {}
        }
    }
    t
}

fn regla(m: &MedidasZona, obra: Option<&Obra>) -> String {
    let mut partes = Vec::new();
    if m.reubicar > 0 {
        partes.push(format!(
            "{} reubicaciones: viviendas críticas en amenaza alta, sitio no mitigable y vivienda frágil",
            m.reubicar
        ));
    }
    if let Some(o) = obra {
        partes.push(format!(
            "{} ({} {}): la amenaza domina en {} inmuebles críticos o altos",
            o.nombre.to_lowercase(),
            cantidad(o.cant, &o.unidad),
            o.unidad,
            m.obra
        ));
    }
    if m.mejoramiento > 0 {
        partes.push(format!(
            "{} mejoramientos: domina la fragilidad de la vivienda",
            m.mejoramiento
        ));
    }
    if m.vigilar > 0 {
        partes.push(format!(
            "{} visitas de control de ocupación (construcciones 2026 o informales sin visita)",
            m.vigilar
        ));
    }
    let texto = if partes.is_empty() {
        "Sin inmuebles críticos ni altos: comunicar a las familias".to_string()
    } else {
        partes.join("; ")
    } + ".";
    let mut c = texto.chars();
    c.next()
        .map(|p| p.to_uppercase().chain(c).collect())
        .unwrap_or_default()
}

/// Decide la medida de cada inmueble (llena `medida`, `puntaje_con_plan` y `nivel_con_plan`),
/// arma el plan por zona en orden de intervención y la meta de reducción.
pub fn planear(datos: &Datos, resultados: &mut [Resultado], pesos: &Pesos) -> Plan {
    let sin_visita: HashSet<&str> = datos
        .inmuebles
        .iter()
        .filter(|i| i.fecha_ultima_visita.is_none())
        .map(|i| i.id_inmueble.as_str())
        .collect();
    for r in resultados.iter_mut() {
        let (m, pp) = medida(r, sin_visita.contains(r.id.as_str()), pesos);
        let pp = modelo::redondear(pp);
        r.medida = Some(m.to_string());
        r.puntaje_con_plan = Some(pp);
        r.nivel_con_plan = Some(pesos.nivel(pp).to_string());
    }
    let resultados: &[Resultado] = resultados;

    // Zonas en el orden en que aparecen por prioridad (desempata el orden del plan como en el lienzo).
    let mut por_prioridad: Vec<&Resultado> = resultados.iter().collect();
    por_prioridad.sort_by_key(|r| r.prioridad);
    let mut orden_zonas: Vec<&str> = Vec::new();
    let mut por_zona: HashMap<&str, Vec<&Resultado>> = HashMap::new();
    for r in por_prioridad {
        let xs = por_zona.entry(r.id_zona.as_str()).or_default();
        if xs.is_empty() {
            orden_zonas.push(r.id_zona.as_str());
        }
        xs.push(r);
    }

    let costos = Costos::de(datos);
    let mut filas: Vec<PlanZona> = orden_zonas
        .into_iter()
        .map(|zid| {
            let xs = &por_zona[zid];
            let tipo = datos
                .zonas
                .get(zid)
                .map_or_else(|| xs[0].tipo_amenaza.clone(), |z| z.tipo_amenaza.clone());
            let mut mez = MedidasZona::default();
            for r in xs {
                match medida_de(r) {
                    "reubicar" => mez.reubicar += 1,
                    "obra" => mez.obra += 1,
                    "mejoramiento" => mez.mejoramiento += 1,
                    "vigilar" => mez.vigilar += 1,
                    _ => mez.comunicar += 1,
                }
            }
            let ca_al: Vec<&Resultado> = xs
                .iter()
                .copied()
                .filter(|r| r.nivel == "critico" || r.nivel == "alto")
                .collect();
            let base = if ca_al.is_empty() { xs } else { &ca_al };
            let personas_med = |m: &str| -> u32 {
                base.iter()
                    .filter(|r| medida_de(r) == m)
                    .map(|r| r.personas)
                    .sum()
            };
            // La de más personas; en empate, la primera de MEDIDAS.
            let principal = MEDIDAS
                .iter()
                .copied()
                .rev()
                .max_by_key(|m| personas_med(m))
                .unwrap_or("comunicar");
            let obra = (mez.get("obra") > 0).then(|| obra_zona(datos, zid, &tipo, &costos));
            let unidades = |rs: &mut dyn Iterator<Item = &&Resultado>| -> f64 {
                rs.map(|r| if pesos.reubicacion_por_hogar { f64::from(r.hogares) } else { 1.0 })
                    .sum()
            };
            let reubicados = unidades(&mut xs.iter().filter(|r| medida_de(r) == "reubicar"));
            let costo = reubicados * costos.reubicar
                + mez.mejoramiento as f64 * costos.mejorar
                + mez.vigilar as f64 * costos.visita
                + obra.as_ref().map_or(0.0, |o| o.costo);
            let beneficio: f64 = xs
                .iter()
                .map(|r| {
                    (r.puntaje - r.puntaje_con_plan.unwrap_or(r.puntaje))
                        * f64::from(1 + r.vulnerables())
                })
                .sum();
            let crit_a: Vec<_> = xs.iter().filter(|r| r.nivel == "critico").collect();
            let crit_d: Vec<_> = xs.iter().filter(|r| nivel_plan(r) == "critico").collect();
            let pprot = ca_al
                .iter()
                .filter(|r| rango(nivel_plan(r)) > rango(&r.nivel))
                .map(|r| r.personas)
                .sum();
            PlanZona {
                zona: zid.to_string(),
                tipo,
                medida: principal.to_string(),
                regla: regla(&mez, obra.as_ref()),
                medidas: mez,
                obra,
                costo: redondear(costo),
                criticos_altos: ca_al.len(),
                costo_reubicar_todos: redondear(unidades(&mut ca_al.iter()) * costos.reubicar),
                criticos_antes: crit_a.len(),
                criticos_despues: crit_d.len(),
                personas_criticas_antes: crit_a.iter().map(|r| r.personas).sum(),
                personas_criticas_despues: crit_d.iter().map(|r| r.personas).sum(),
                vulnerables_antes: crit_a.iter().map(|r| r.vulnerables()).sum(),
                vulnerables_despues: crit_d.iter().map(|r| r.vulnerables()).sum(),
                personas_protegidas: pprot,
                beneficio,
                ratio: if costo != 0.0 { beneficio / costo } else { 0.0 },
                orden: 0,
            }
        })
        .collect();
    // Decisión del líder: primero críticos atendidos; el costo se muestra pero solo desempata.
    filas.sort_by(|a, b| {
        b.criticos_antes
            .cmp(&a.criticos_antes)
            .then(b.vulnerables_antes.cmp(&a.vulnerables_antes))
            .then(b.personas_criticas_antes.cmp(&a.personas_criticas_antes))
            .then(a.costo.total_cmp(&b.costo))
    });
    for (k, f) in filas.iter_mut().enumerate() {
        f.orden = k + 1;
    }

    let mut medidas = BTreeMap::new();
    for r in resultados {
        *medidas.entry(medida_de(r).to_string()).or_insert(0) += 1;
    }
    let banda = Banda {
        delta_minimo: pesos.delta_minimo,
        crit: resultados
            .iter()
            .filter(|r| nivel_con_delta_minimo(r, pesos) == "critico")
            .count(),
    };
    let meta = Meta {
        antes: totales(resultados.iter().map(|r| (r, r.nivel.as_str()))),
        despues: totales(resultados.iter().map(|r| (r, nivel_plan(r)))),
        costo: redondear(filas.iter().map(|f| f.costo).sum()),
        medidas,
        banda,
    };
    Plan { zonas: filas, meta }
}

/// Financia zonas completas en el orden del plan mientras alcance `monto` (millones de pesos)
/// y calcula qué se logra. `resultados` debe venir de [`planear`].
pub fn presupuesto(plan: &Plan, resultados: &[Resultado], monto: f64) -> EfectoPresupuesto {
    let mut e = EfectoPresupuesto::default();
    for z in &plan.zonas {
        if e.gasto + z.costo <= monto + 1e-6 {
            e.zonas.push(z.zona.clone());
            e.gasto += z.costo;
        }
    }
    let financiadas: HashSet<&str> = e.zonas.iter().map(String::as_str).collect();
    for r in resultados {
        let n = match r.nivel_con_plan.as_deref() {
            Some(np) if financiadas.contains(r.id_zona.as_str()) => np,
            _ => r.nivel.as_str(),
        };
        if n == "critico" {
            e.meta.crit += 1;
            e.meta.pcrit += r.personas;
            e.meta.m5 += r.menores_5;
            e.meta.ma += r.adultos_mayores;
            e.meta.di += r.discapacidad;
        }
        if rango(n) > rango(&r.nivel) {
            e.bajan += 1;
        }
        if r.nivel == "critico" && n != "critico" {
            e.crit += 1;
            e.per += r.personas;
            e.m5 += r.menores_5;
            e.ma += r.adultos_mayores;
            e.di += r.discapacidad;
        }
    }
    e
}
