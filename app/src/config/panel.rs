use std::path::{Path, PathBuf};

use laravel::config::Section;

/// Archivos que alimentan el panel. Sin variable, se usan las carpetas del repositorio
/// (relativas a `app/` al compilar), así el binario no depende del directorio de trabajo.
#[derive(Debug, Clone, Section)]
pub struct PanelConfig {
    /// Carpeta con el sample del reto (inmuebles, hogares, zonas, lluvia...).
    #[env("PANEL_DATOS")]
    pub datos: Option<String>,

    /// Carpeta con `condicion-11.json`, `-01`, `-10` y `-00`, salida del CLI `clima`.
    #[env("PANEL_CLIMA")]
    pub clima: Option<String>,

    /// Calles, agua y costa de OpenStreetMap (ODbL).
    #[env("PANEL_OSM")]
    pub osm: Option<String>,

    /// Dónde quedan las cargas de «Cargar datos» (`{n}/` por carga). Incluye hogares.csv: nunca pública.
    #[env("PANEL_CARGAS")]
    pub cargas: Option<String>,
}

impl PanelConfig {
    pub fn ruta_datos(&self) -> PathBuf {
        ruta(&self.datos, "../docs/sample_datos_reto_prevencion")
    }

    pub fn ruta_clima(&self) -> PathBuf {
        ruta(&self.clima, "../design/panel-funcionario/datos")
    }

    pub fn ruta_osm(&self) -> PathBuf {
        ruta(&self.osm, "../design/panel-funcionario/datos/osm.json")
    }

    pub fn ruta_cargas(&self) -> PathBuf {
        ruta(&self.cargas, "storage/app/cargas")
    }
}

fn ruta(variable: &Option<String>, por_defecto: &str) -> PathBuf {
    match variable {
        Some(ruta) => PathBuf::from(ruta),
        None => Path::new(env!("CARGO_MANIFEST_DIR")).join(por_defecto),
    }
}

/// Contraseñas de los usuarios de demostración que crea el seeder (nunca credenciales reales).
/// `password` solo vale fuera de producción.
#[derive(Debug, Clone, Section)]
pub struct UsuariosDemo {
    #[env("DEMO_CLAVE_PLANEACION", default = "password")]
    pub planeacion: String,

    #[env("DEMO_CLAVE_CAMPO", default = "password")]
    pub campo: String,

    #[env("DEMO_CLAVE_PUBLICO", default = "password")]
    pub publico: String,
}

/// Firma la clave de la visita de cada vivienda: `CLAVE_VISITA_SECRETO` o, sin ella, `APP_KEY`.
/// Cambiar el secreto en uso invalida todas las claves ya entregadas a las familias.
#[derive(Debug, Clone, Section)]
pub struct LlaveApp {
    #[env("APP_KEY")]
    pub key: String,

    #[env("CLAVE_VISITA_SECRETO")]
    pub clave_visita: Option<String>,
}

/// Proxies (IPs o redes separadas por comas) cuyos `X-Forwarded-For` se creen, como el de Coolify.
#[derive(Debug, Clone, Section)]
pub struct Proxies {
    #[env("TRUSTED_PROXIES")]
    pub confiables: Option<String>,
}
