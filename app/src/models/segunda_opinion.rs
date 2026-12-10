use laravel::db::Json;
use laravel::model::model;
use laravel::time::Timestamp;
use serde_json::Value;

use crate::models::Criterio;

/// Una segunda opinión de la IA tal como se devolvió (S13). Append-only. `monto` en miles de pesos;
/// `version` es la versión de datos activa al pedirla.
#[model(table = "segundas_opiniones")]
pub struct SegundaOpinion {
    pub id: u64,
    pub version: i64,
    pub criterio: Criterio,
    pub monto: i64,
    pub contenido: Json<Value>,
    pub modelo: String,
    pub origen: String,
    pub ms: i64,
    pub user_id: Option<u64>,
    pub created_at: Timestamp,
}

/// Cada vez que Planeación mueve el interruptor de la IA (S7). Append-only: manda la última fila.
#[model(table = "ia_interruptor")]
pub struct InterruptorIa {
    pub id: u64,
    pub encendida: bool,
    pub user_id: Option<u64>,
    pub created_at: Timestamp,
}

impl InterruptorIa {
    /// Sin filas, apagada.
    pub async fn actual() -> laravel::Result<bool> {
        Ok(Self::query()
            .order_by(Self::id.desc())
            .first()
            .await?
            .is_some_and(|i| i.encendida))
    }
}
