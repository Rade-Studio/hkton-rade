use laravel::http::UploadedFile;
use laravel::prelude::*;
use laravel::validation::{ValidatesRequest, invalid};

use crate::models::{Rol, User};
use crate::services::panel::Panel;
use crate::services::panel::carga::{self, ESPERADOS};

/// Archivos nuevos de «Cargar datos». Con `muestra`, se prueba con los datos del reto.
#[laravel::input]
pub struct NuevaCarga {
    #[validate(extensions("csv", "geojson"), max_kilobytes(5120), max_items(7))]
    archivos: Option<Vec<UploadedFile>>,
    muestra: Option<bool>,
}

impl ValidatesRequest for NuevaCarga {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        Ok(Rol::de(request.user::<User>().await?.as_ref()) == Rol::Planeacion)
    }
}

/// Sube la carga y devuelve su revisión; no cambia la versión en uso.
pub async fn store(Valid(carga): Valid<NuevaCarga>) -> laravel::Result<Response> {
    let muestra = carga.muestra.unwrap_or(false);
    let archivos = carga.archivos.unwrap_or_default();
    if let Some(a) = archivos
        .iter()
        .find(|a| !ESPERADOS.iter().any(|(n, _)| *n == a.client_name()))
    {
        invalid!(archivos => format!("{} no es un archivo de la carga.", a.client_name()));
    }
    if archivos.is_empty() && !muestra {
        invalid!(archivos => "Sube al menos un archivo.");
    }

    let panel = laravel::resolve::<Panel>().await?;
    let revision = carga::guardar(&panel, &archivos, muestra).await?;

    Ok(Json(revision).into_response())
}
