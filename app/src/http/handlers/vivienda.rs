use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::ValidRequest;
use serde_json::json;

use crate::services::panel::Panel;

/// Mi vivienda: la familia escribe su dirección y, si la tiene, la clave que le dejó la visita.
#[laravel::input]
#[validate(anyone)]
pub struct Consulta {
    #[validate(required, max_length(120))]
    direccion: String,
    #[validate(max_length(20))]
    clave: Option<String>,
}

const DEMASIADOS: &str = "Demasiados intentos. Espera un minuto y vuelve a intentarlo.";

pub async fn store(consulta: ValidRequest<Consulta>) -> laravel::Result<Response> {
    let llave = format!("vivienda:{}", consulta.request().ip());
    if rate_limit::attempt(&llave, Limit::per_minute(5)).await?.is_err() {
        return Ok((StatusCode::TOO_MANY_REQUESTS, Json(json!({ "message": DEMASIADOS }))).into_response());
    }

    let panel = laravel::resolve::<Panel>().await?;
    Ok(Json(panel.vivienda(&consulta.direccion, consulta.clave.as_deref())).into_response())
}
