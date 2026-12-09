use laravel::config::Section;

/// Archivos que alimentan el panel. Las rutas relativas parten de la carpeta `app/`.
#[derive(Debug, Clone, Section)]
pub struct PanelConfig {
    /// Carpeta con el sample del reto (inmuebles, hogares, zonas, lluvia...).
    #[env("PANEL_DATOS", default = "../docs/sample_datos_reto_prevencion")]
    pub datos: String,

    /// Carpeta con `condicion-11.json`, `-01`, `-10` y `-00`, salida del CLI `clima`.
    #[env("PANEL_CLIMA", default = "../design/panel-funcionario/datos")]
    pub clima: String,

    /// Calles, agua y costa de OpenStreetMap (ODbL).
    #[env("PANEL_OSM", default = "../design/panel-funcionario/datos/osm.json")]
    pub osm: String,
}

/// Contraseñas de los usuarios de demostración que crea el seeder (nunca credenciales reales).
#[derive(Debug, Clone, Section)]
pub struct UsuariosDemo {
    #[env("DEMO_CLAVE_PLANEACION", default = "password")]
    pub planeacion: String,

    #[env("DEMO_CLAVE_CAMPO", default = "password")]
    pub campo: String,

    #[env("DEMO_CLAVE_PUBLICO", default = "password")]
    pub publico: String,
}
