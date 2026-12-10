//! Estrategias y decisión del plan (S3, S10). El orden de cada estrategia y las zonas financiadas
//! salen del motor (`riesgo::reordenar` y `riesgo::presupuesto`); aquí solo se convierten unidades:
//! la API y las tablas usan miles de pesos enteros y el motor millones con decimales.
//! Varios planes (planes S2): las zonas con intervención vigente no entran en una estrategia nueva.

use std::collections::{BTreeMap, BTreeSet};

use serde::Serialize;

use crate::models::{Criterio, Decision, EstadoIntervencion, Intervencion};
use crate::services::panel::Motor;

pub const SIN_PLAN: &str = "Los datos en uso todavía no tienen el plan calculado.";
pub const SIN_ZONAS: &str =
    "Todas las zonas del plan ya están en un plan aprobado. Cancela una intervención para volver a planear esa zona.";

/// Lo que se lograría con un monto y una estrategia. Montos en miles de pesos.
#[derive(Debug, Clone, Serialize)]
pub struct Estrategia {
    pub criterio: Criterio,
    pub nombre: &'static str,
    pub aprobable: bool,
    pub motivo: Option<String>,
    pub gasto: i64,
    pub zonas: Vec<ZonaFinanciada>,
    pub criticos_antes: i64,
    pub criticos_despues: i64,
    pub personas: i64,
    pub menores_5: i64,
    pub adultos_mayores: i64,
    pub discapacidad: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct ZonaFinanciada {
    pub zona: String,
    pub medida: String,
    pub costo: i64,
    pub bajan: i64,
}

/// Calcula una estrategia con el plan de la versión en uso, solo sobre las zonas sin plan vigente.
/// `ultimas` es el estado de la última intervención de cada zona en esa versión. «Críticos antes»
/// descuenta lo que ya bajarían los planes vigentes; «después» suma el plan nuevo.
pub fn calcular(
    motor: &Motor,
    criterio: Criterio,
    monto: i64,
    ultimas: &BTreeMap<String, EstadoIntervencion>,
) -> Estrategia {
    let en_plan = en_plan(ultimas);
    let orden = orden_sin_plan(motor, criterio, ultimas);
    let efecto = riesgo::presupuesto(&orden, &motor.resultados, monto as f64 / 1000.0);
    let zonas: Vec<ZonaFinanciada> = efecto
        .zonas
        .iter()
        .filter_map(|z| orden.zonas.iter().find(|p| &p.zona == z))
        .map(|p| ZonaFinanciada {
            zona: p.zona.clone(),
            medida: p.medida.clone(),
            costo: miles(p.costo),
            bajan: p.criticos_antes as i64 - p.criticos_despues as i64,
        })
        .collect();

    let motivo = match orden.zonas.first() {
        Some(primera) if efecto.zonas.first() != Some(&primera.zona) => Some(format!(
            "El monto no alcanza para la primera zona de esta estrategia ({} cuesta {} miles de pesos).",
            primera.zona,
            con_puntos(miles(primera.costo))
        )),
        Some(_) => None,
        None if motor.plan.zonas.is_empty() => Some("El plan no tiene zonas.".to_owned()),
        None => Some(SIN_ZONAS.to_owned()),
    };
    let con_el_nuevo: BTreeSet<&str> = en_plan.iter().copied().chain(efecto.zonas.iter().map(String::as_str)).collect();

    Estrategia {
        criterio,
        nombre: criterio.nombre(),
        aprobable: motivo.is_none(),
        motivo,
        gasto: miles(efecto.gasto),
        zonas,
        criticos_antes: criticos_con(motor, &en_plan),
        criticos_despues: criticos_con(motor, &con_el_nuevo),
        personas: i64::from(efecto.per),
        menores_5: i64::from(efecto.m5),
        adultos_mayores: i64::from(efecto.ma),
        discapacidad: i64::from(efecto.di),
    }
}

/// El plan en el orden de `criterio` sin las zonas que ya están en un plan vigente.
pub fn orden_sin_plan(motor: &Motor, criterio: Criterio, ultimas: &BTreeMap<String, EstadoIntervencion>) -> riesgo::Plan {
    let en_plan = en_plan(ultimas);
    let mut libres = motor.plan.clone();
    libres.zonas.retain(|z| !en_plan.contains(z.zona.as_str()));
    riesgo::reordenar(&libres, criterio.del_motor())
}

/// Zonas con intervención aprobada, en ejecución o verificada: ya están en un plan.
pub fn en_plan(ultimas: &BTreeMap<String, EstadoIntervencion>) -> BTreeSet<&str> {
    ultimas.iter().filter(|(_, e)| e.es_activa()).map(|(z, _)| z.as_str()).collect()
}

/// Críticos esperados si se ejecutan los planes de `zonas`, con el cálculo del motor.
fn criticos_con(motor: &Motor, zonas: &BTreeSet<&str>) -> i64 {
    let mut financiadas = motor.plan.clone();
    financiadas.zonas.retain(|z| zonas.contains(z.zona.as_str()));
    riesgo::presupuesto(&financiadas, &motor.resultados, f64::INFINITY).meta.crit as i64
}

/// Estado de la última intervención de cada zona entre las decisiones de la versión `v`.
pub async fn ultimas(v: i64) -> laravel::Result<BTreeMap<String, EstadoIntervencion>> {
    Ok(de_la_version(v)
        .await?
        .into_iter()
        .map(|i| (i.zona, i.estado))
        .collect())
}

/// Intervenciones de las decisiones de la versión `v`, en el orden en que se crearon.
pub async fn de_la_version(v: i64) -> laravel::Result<Vec<Intervencion>> {
    let decisiones: Vec<u64> = Decision::query()
        .filter(Decision::version.eq(v))
        .get()
        .await?
        .into_iter()
        .map(|d| d.id)
        .collect();
    if decisiones.is_empty() {
        return Ok(Vec::new());
    }
    Intervencion::query()
        .filter(Intervencion::decision_id.is_in(decisiones))
        .order_by(Intervencion::id)
        .get()
        .await
}

/// Críticos que bajan con el plan de la zona (`ca − cd`); 0 si la zona no está en el plan.
pub fn bajan(motor: &Motor, zona: &str) -> i64 {
    motor
        .plan
        .zonas
        .iter()
        .find(|p| p.zona == zona)
        .map_or(0, |p| p.criticos_antes as i64 - p.criticos_despues as i64)
}

/// Millones de pesos del motor a miles de pesos enteros.
pub fn miles(millones: f64) -> i64 {
    (millones * 1000.0).round() as i64
}

/// 39299500 → «39.299.500».
pub fn con_puntos(n: i64) -> String {
    let digitos = n.to_string();
    let mut texto = String::new();
    for (k, c) in digitos.chars().enumerate() {
        if k > 0 && (digitos.len() - k).is_multiple_of(3) {
            texto.push('.');
        }
        texto.push(c);
    }
    texto
}
