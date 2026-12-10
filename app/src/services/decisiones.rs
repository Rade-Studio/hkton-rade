//! Estrategias y decisión del plan (S3, S10). El orden de cada estrategia y las zonas financiadas
//! salen del motor (`riesgo::reordenar` y `riesgo::presupuesto`); aquí solo se convierten unidades:
//! la API y las tablas usan miles de pesos enteros y el motor millones con decimales.

use std::collections::BTreeMap;

use serde::Serialize;

use crate::models::{Criterio, Decision, EstadoIntervencion, Intervencion};
use crate::services::panel::Motor;

pub const SIN_PLAN: &str = "Los datos en uso todavía no tienen el plan calculado.";

/// Lo que se lograría con un monto y una estrategia. Montos en miles de pesos.
#[derive(Debug, Clone, Serialize)]
pub struct Estrategia {
    pub criterio: Criterio,
    pub nombre: &'static str,
    pub aprobable: bool,
    pub motivo: Option<String>,
    /// El motivo es una zona con intervención (S10.7), no un monto insuficiente.
    #[serde(skip)]
    pub zona_ocupada: bool,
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

/// Calcula una estrategia con el plan de la versión en uso. `ultimas` es el estado de la última
/// intervención de cada zona en esa versión: una zona ocupada hace la estrategia no aprobable.
pub fn calcular(
    motor: &Motor,
    criterio: Criterio,
    monto: i64,
    ultimas: &BTreeMap<String, EstadoIntervencion>,
) -> Estrategia {
    let orden = riesgo::reordenar(&motor.plan, criterio.del_motor());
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

    let ocupada = zonas.iter().find_map(|z| {
        let estado = ultimas.get(&z.zona).filter(|e| e.es_activa())?;
        Some(format!("La zona {} ya tiene una intervención {}.", z.zona, estado.etiqueta()))
    });
    let no_alcanza = match orden.zonas.first() {
        Some(primera) if efecto.zonas.first() != Some(&primera.zona) => Some(format!(
            "El monto no alcanza para la primera zona de esta estrategia ({} cuesta {} miles de pesos).",
            primera.zona,
            con_puntos(miles(primera.costo))
        )),
        Some(_) => None,
        None => Some("El plan no tiene zonas.".to_owned()),
    };
    let zona_ocupada = no_alcanza.is_none() && ocupada.is_some();
    let motivo = no_alcanza.or(ocupada);

    Estrategia {
        criterio,
        nombre: criterio.nombre(),
        aprobable: motivo.is_none(),
        motivo,
        zona_ocupada,
        gasto: miles(efecto.gasto),
        zonas,
        criticos_antes: motor.plan.meta.antes.crit as i64,
        criticos_despues: efecto.meta.crit as i64,
        personas: i64::from(efecto.per),
        menores_5: i64::from(efecto.m5),
        adultos_mayores: i64::from(efecto.ma),
        discapacidad: i64::from(efecto.di),
    }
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
