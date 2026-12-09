use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::ValidRequest;
use serde_json::json;

use crate::services::panel::Panel;

/// Mi vivienda: la familia escribe su dirección y, si la tiene, la clave que le dejó la visita.
#[laravel::input]
#[validate(anyone)]
pub struct Consulta {
    #[validate(
        required.message("Escribe la dirección de tu vivienda."),
        max_length(120).message("La dirección es muy larga: escríbela como aparece en el recibo.")
    )]
    direccion: String,
    #[validate(max_length(20).message("La clave de la visita tiene 8 caracteres."))]
    clave: Option<String>,
    #[validate(max_length(20))]
    zona: Option<String>,
}

const DEMASIADOS: &str = "Demasiados intentos. Espera un minuto y vuelve a intentarlo.";

/// Solo las claves erradas cuentan para el límite de 5; las consultas sin clave tienen uno más
/// amplio. La IP es la del cliente cuando el proxy está en `TRUSTED_PROXIES`.
pub async fn store(consulta: ValidRequest<Consulta>) -> laravel::Result<Response> {
    let ip = consulta.request().ip();
    let (llave_consultas, llave_claves) = (format!("vivienda:{ip}"), format!("vivienda-clave:{ip}"));
    let limite_claves = Limit::per_minute(5);

    if rate_limit::attempt(&llave_consultas, Limit::per_minute(30))
        .await?
        .is_err()
        || (consulta.clave.is_some() && rate_limit::check(&llave_claves, limite_claves).await?.is_err())
    {
        return Ok((StatusCode::TOO_MANY_REQUESTS, Json(json!({ "message": DEMASIADOS }))).into_response());
    }

    let panel = laravel::resolve::<Panel>().await?;
    let respuesta = panel.vivienda(&consulta.direccion, consulta.clave.as_deref(), consulta.zona.as_deref());
    if consulta.clave.is_some() && respuesta["estado"] != "vivienda" {
        rate_limit::hit(&llave_claves, limite_claves).await?;
    }

    Ok(Json(respuesta).into_response())
}
