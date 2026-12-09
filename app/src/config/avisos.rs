use laravel::config::Section;

/// Avisos por SMS con Telnyx. La clave, el número y el perfil arman el remitente `avisos`
/// (`src/app.rs`); sin clave, número o celulares de prueba, los avisos quedan en «modo registro».
#[derive(Debug, Clone, Section)]
pub struct Avisos {
    #[env("TELNYX_API_KEY")]
    pub clave: Option<String>,

    /// Número E.164 comprado en Telnyx, con SMS.
    #[env("TELNYX_FROM")]
    pub desde: Option<String>,

    /// Id del perfil de mensajería («hkton-rade»).
    #[env("TELNYX_PERFIL")]
    pub perfil: Option<String>,

    /// Celulares del equipo (E.164, separados por comas): los únicos que reciben SMS reales.
    #[env("TELNYX_DESTINOS_PRUEBA")]
    pub destinos_prueba: Option<String>,

    /// Llave pública de Telnyx (base64) para verificar la firma del webhook.
    #[env("TELNYX_PUBLIC_KEY")]
    pub llave_publica: Option<String>,

    #[env("AVISOS_AUTOMATICOS", default = true)]
    pub automaticos: bool,
}

impl Avisos {
    pub fn destinos(&self) -> Vec<String> {
        self.destinos_prueba
            .as_deref()
            .unwrap_or_default()
            .split(',')
            .map(str::trim)
            .filter(|d| !d.is_empty())
            .map(str::to_owned)
            .collect()
    }

    /// Sin clave, número o celulares de prueba no sale ningún SMS: el aviso solo se anota.
    pub fn modo_registro(&self) -> bool {
        let falta = |v: &Option<String>| v.as_deref().is_none_or(|v| v.trim().is_empty());
        falta(&self.clave) || falta(&self.desde) || self.destinos().is_empty()
    }

    pub fn llave_publica(&self) -> Option<&str> {
        self.llave_publica.as_deref().map(str::trim).filter(|v| !v.is_empty())
    }
}
