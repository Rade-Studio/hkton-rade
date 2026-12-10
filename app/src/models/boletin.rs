use laravel::db::Json;
use laravel::model::model;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Boletín de una zona de una decisión (ia-boletin S9). A lo sumo un `borrador` y un `publicado`
/// por decisión y zona; `contenido` lleva el texto con marcas `{H1}` y los hechos de la redacción.
#[model(table = "boletines")]
pub struct Boletin {
    pub id: u64,
    pub version: i64,
    pub decision_id: u64,
    pub zona: String,
    pub estado: EstadoBoletin,
    pub contenido: Json<Value>,
    pub modelo: Option<String>,
    pub origen: Option<String>,
    pub ms: i64,
    pub creado_por: Option<u64>,
    pub publicado_por: Option<u64>,
    pub publicado_en: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum EstadoBoletin {
    Borrador,
    Publicado,
    Retirado,
}
