use laravel::db::Json;
use laravel::model::model;
use laravel::time::Timestamp;

/// Una visita de campo guardada. `version` es la versión de datos activa al guardarla:
/// al activar otra versión, la visita no se arrastra.
#[model(table = "visitas")]
pub struct Visita {
    pub id: u64,
    pub version: i64,
    pub id_inmueble: String,
    pub hay_personas: bool,
    pub personas: Option<i64>,
    pub material: String,
    pub estado: String,
    pub senales: Json<Vec<String>>,
    pub hogares: i64,
    pub observaciones: Option<String>,
    pub user_id: Option<u64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
