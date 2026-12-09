use laravel::model::model;
use laravel::time::Timestamp;

/// Versión publicada de los datos del reto (Cargar datos). `carpeta` nunca sale en la API...
#[model(table = "versiones_datos")]
pub struct VersionDatos {
    pub id: u64,
    pub v: i64,
    pub origen: String,
    pub viviendas: i64,
    pub criticas: i64,
    #[default]
    pub activa: bool,
    #[serde(skip)]
    pub carpeta: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
