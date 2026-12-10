use laravel::db::Json;
use laravel::model::model;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Explicación de una combinación (amenaza, nivel, medida) de una versión de datos
/// (ia-biblioteca S8, S10). A lo sumo una `aprobada` por versión y clave.
#[model(table = "explicaciones")]
pub struct Explicacion {
    pub id: u64,
    pub version: i64,
    pub clave: String,
    pub estado: EstadoExplicacion,
    pub contenido: Json<Value>,
    pub modelo: Option<String>,
    pub origen: Option<String>,
    pub ms: i64,
    pub aprobada_por: Option<u64>,
    pub aprobada_en: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum EstadoExplicacion {
    Borrador,
    Aprobada,
    Retirada,
}
