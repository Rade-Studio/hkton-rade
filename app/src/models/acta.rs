use laravel::db::Json;
use laravel::model::model;
use laravel::time::Timestamp;
use serde_json::Value;

/// Acta de una decisión (ia-acta S7). Append-only: cada redacción es una fila nueva y vale la última.
#[model(table = "actas")]
pub struct Acta {
    pub id: u64,
    pub decision_id: u64,
    pub contenido: Json<Value>,
    pub modelo: Option<String>,
    pub origen: Option<String>,
    pub ms: i64,
    pub creado_por: Option<u64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
