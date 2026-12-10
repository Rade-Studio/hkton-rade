use laravel::http::Created;
use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::{ValidRequest, invalid};
use serde_json::json;

use crate::models::{Consentimiento, Finalidad, Inscripcion, Rol, enmascarar_celular, normalizar_celular};
use crate::services::panel::Panel;

pub const CELULAR_ERRADO: &str = "Revisa el número: un celular en Colombia tiene 10 dígitos y empieza por 3.";
const ELIGE_ZONA: &str = "Elige tu zona.";

/// Inscripción a los avisos por SMS (paso 5). Se guarda con su consentimiento, pero el SMS real
/// sigue yendo solo a los celulares de prueba del equipo.
#[laravel::input]
#[validate(anyone)]
pub struct NuevaInscripcion {
    #[validate(required.message("Revisa el número: un celular en Colombia tiene 10 dígitos y empieza por 3."), max_length(20).message("Revisa el número: un celular en Colombia tiene 10 dígitos y empieza por 3."))]
    celular: String,
    #[validate(required_without(barrio).message("Elige tu zona."), max_length(20).message("Elige tu zona."))]
    zona: Option<String>,
    #[validate(max_length(80).message("Elige tu barrio de la lista."))]
    barrio: Option<String>,
    #[validate(accepted.message("Para seguir, acepta la política de tratamiento de datos."))]
    acepta: bool,
}

pub async fn store(nueva: ValidRequest<NuevaInscripcion>) -> laravel::Result<Response> {
    let Some(celular) = normalizar_celular(&nueva.celular) else {
        invalid!(celular => CELULAR_ERRADO);
    };
    if let Some(zona) = &nueva.zona {
        let panel = laravel::resolve::<Panel>().await?;
        if panel.vista(Rol::Publico)["zonas"].get(zona).is_none() {
            invalid!(zona => ELIGE_ZONA);
        }
    }

    let consentimiento = Consentimiento::registrar(Finalidad::Sms, nueva.request().ip()).await?;
    let inscripcion = create!(Inscripcion {
        celular: celular,
        zona: nueva.zona.clone(),
        barrio: nueva.barrio.clone(),
        consentimiento_id: consentimiento.id,
        creado_en: laravel::now(),
    })
    .await?;

    Ok(Created(json!({
        "celular": enmascarar_celular(&inscripcion.celular),
        "zona": inscripcion.zona,
        "barrio": inscripcion.barrio,
    }))
    .into_response())
}
