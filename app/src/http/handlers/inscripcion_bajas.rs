use laravel::db::values;
use laravel::prelude::*;
use laravel::validation::invalid;
use serde_json::json;

use super::inscripciones::CELULAR_ERRADO;
use crate::models::{Inscripcion, normalizar_celular};

/// Siempre la misma respuesta, exista o no la inscripción: así nadie averigua qué números están inscritos.
const DADO_DE_BAJA: &str = "Si ese celular estaba inscrito, ya no recibirá avisos.";

#[laravel::input]
#[validate(anyone)]
pub struct Baja {
    #[validate(required.message("Revisa el número: un celular en Colombia tiene 10 dígitos y empieza por 3."), max_length(20).message("Revisa el número: un celular en Colombia tiene 10 dígitos y empieza por 3."))]
    celular: String,
}

pub async fn store(Valid(baja): Valid<Baja>) -> laravel::Result<Response> {
    let Some(celular) = normalizar_celular(&baja.celular) else {
        invalid!(celular => CELULAR_ERRADO);
    };

    Inscripcion::query()
        .filter(Inscripcion::celular.eq(celular))
        .filter(Inscripcion::revocado_en.is_null())
        .update_values(values! { revocado_en: laravel::now() })
        .await?;

    Ok(Json(json!({ "message": DADO_DE_BAJA })).into_response())
}
