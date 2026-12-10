use std::fmt::Write as _;

use hmac::{Hmac, KeyInit, Mac};
use laravel::model::{create, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};
use sha2::Sha256;

use crate::config::panel::LlaveApp;

/// Versión de la «Política de tratamiento de datos» que se acepta hoy.
pub const POLITICA_VERSION: &str = "2026-12-10";

/// Lo que dice la casilla que no se marcó.
pub const SIN_ACEPTAR: &str = "Para seguir, acepta la política de tratamiento de datos.";

/// Una aceptación de la política (Ley 1581): qué se aceptó, qué versión y cuándo. `marcador` es un
/// resumen recortado de la IP con una llave derivada de la de la app, nunca la IP.
#[model(table = "consentimientos")]
pub struct Consentimiento {
    pub id: u64,
    pub finalidad: Finalidad,
    pub version_politica: String,
    pub aceptado_en: Timestamp,
    pub marcador: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Finalidad {
    Vivienda,
    Sms,
    Reporte,
}

impl Consentimiento {
    /// Anota que quien hace la petición desde `ip` aceptó la política para `finalidad`.
    pub async fn registrar(finalidad: Finalidad, ip: impl ToString) -> laravel::Result<Self> {
        create!(Consentimiento {
            finalidad: finalidad,
            version_politica: POLITICA_VERSION.to_owned(),
            aceptado_en: laravel::now(),
            marcador: Some(marcador(&ip.to_string())),
        })
        .await
    }
}

/// 12 caracteres de un HMAC de la IP: distingue abusos sin guardar la IP. La llave es propia,
/// derivada de la llave de la app, que así no se usa directamente sobre la IP.
fn marcador(ip: &str) -> String {
    let llave_app = laravel::config().section::<LlaveApp>().key.clone();
    let mut derivada =
        Hmac::<Sha256>::new_from_slice(llave_app.as_bytes()).expect("HMAC acepta llaves de cualquier largo");
    derivada.update(b"consentimiento-marcador");
    let llave = derivada.finalize().into_bytes();
    let mut mac = Hmac::<Sha256>::new_from_slice(&llave).expect("HMAC acepta llaves de cualquier largo");
    mac.update(ip.as_bytes());
    mac.finalize().into_bytes()[..6].iter().fold(String::new(), |mut s, b| {
        let _ = write!(s, "{b:02x}");
        s
    })
}
