use laravel::model::model;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

/// Un reporte de riesgo de la ciudadanía. `numero` (R-2026-000123) es lo que la persona guarda
/// para preguntar por él; `contacto` es un celular opcional en E.164.
#[model(table = "reportes")]
pub struct Reporte {
    pub id: u64,
    pub numero: String,
    pub tipo: TipoReporte,
    pub zona: Option<String>,
    pub barrio: Option<String>,
    pub referencia: Option<String>,
    pub descripcion: Option<String>,
    pub contacto: Option<String>,
    pub consentimiento_id: u64,
    pub estado: EstadoReporte,
    pub creado_en: Timestamp,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum TipoReporte {
    Agua,
    Tierra,
    Fuego,
    Obra,
    Otro,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum EstadoReporte {
    Nuevo,
}

/// R-<año>-<id con 6 cifras>.
pub fn numero_reporte(anio: i16, id: u64) -> String {
    format!("R-{anio}-{id:06}")
}
