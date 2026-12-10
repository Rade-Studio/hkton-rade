use laravel::config::Section;

/// Servidor de IA del reto (QVAC), con API compatible con OpenAI. La clave solo se lee aquí y
/// solo viaja en el encabezado `Authorization` hacia `QVAC_URL`.
#[derive(Clone, Section)]
pub struct Ia {
    /// Base de la API, termina en `/v1`.
    #[env("QVAC_URL")]
    pub url: Option<String>,

    #[env("QVAC_API_KEY")]
    pub clave: Option<String>,

    /// Si falta, se toma el primero de `GET {QVAC_URL}/models`.
    #[env("QVAC_MODELO")]
    pub modelo: Option<String>,

    #[env("QVAC_ORIGEN", default = "Servidor del reto")]
    pub origen: String,
}

impl std::fmt::Debug for Ia {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Ia")
            .field("url", &self.url)
            .field("clave", &self.clave.as_ref().map(|_| "[oculta]"))
            .field("modelo", &self.modelo)
            .field("origen", &self.origen)
            .finish()
    }
}

impl Ia {
    /// Disponible: hay URL y clave.
    pub fn disponible(&self) -> bool {
        self.url().is_some() && self.clave().is_some()
    }

    pub fn url(&self) -> Option<&str> {
        lleno(&self.url).map(|u| u.trim_end_matches('/'))
    }

    pub fn clave(&self) -> Option<&str> {
        lleno(&self.clave)
    }

    pub fn modelo(&self) -> Option<&str> {
        lleno(&self.modelo)
    }
}

fn lleno(valor: &Option<String>) -> Option<&str> {
    valor.as_deref().map(str::trim).filter(|v| !v.is_empty())
}
