use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::ValidRequest;
use serde_json::{Value, json};

use crate::models::{Consentimiento, Finalidad, Rol};
use crate::services::explicaciones;
use crate::services::panel::Panel;

/// Mi vivienda: la familia elige su barrio y, si tiene la clave que le dejó la visita, escribe
/// también su dirección.
#[laravel::input]
#[validate(anyone)]
pub struct Consulta {
    #[validate(
        required_with(clave).message("Escribe la dirección de tu vivienda."),
        max_length(120).message("La dirección es muy larga: escríbela como aparece en el recibo.")
    )]
    direccion: Option<String>,
    #[validate(max_length(20).message("La clave de la visita tiene 8 caracteres."))]
    clave: Option<String>,
    #[validate(max_length(20))]
    zona: Option<String>,
    #[validate(max_length(80).message("Elige tu barrio de la lista."))]
    barrio: Option<String>,
    #[validate(accepted.message("Para seguir, acepta la política de tratamiento de datos."))]
    acepta: bool,
}

const BARRIO_DESCONOCIDO: &str = "Elige tu barrio de la lista.";
const ELIGE_TU_ZONA: &str = "Elige la zona donde está tu vivienda.";
const BARRIO_EN_VARIAS_ZONAS: &str = "Tu barrio está en varias zonas. Elige la tuya.";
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
    let zonas_barrio = match consulta.barrio.as_deref() {
        Some(barrio) => match zonas_del_barrio(&panel.vista(Rol::Publico), barrio) {
            // Un barrio sin zonas públicas ofrece todas, no una lista vacía.
            Some(zonas) => (!zonas.is_empty()).then_some(zonas),
            None => {
                let errores = json!({ "message": BARRIO_DESCONOCIDO, "errors": { "barrio": [BARRIO_DESCONOCIDO] } });
                return Ok((StatusCode::UNPROCESSABLE_ENTITY, Json(errores)).into_response());
            }
        },
        None => None,
    };
    let zona = consulta.zona.clone().or_else(|| match zonas_barrio.as_deref() {
        Some([unica]) => Some(unica.clone()),
        _ => None,
    });

    let mut respuesta = panel.vivienda(
        consulta.direccion.as_deref().unwrap_or_default(),
        consulta.clave.as_deref(),
        zona.as_deref(),
    );
    if respuesta["estado"] == "elige_zona" {
        if let (Some(zonas), Some(ofrecidas)) = (&zonas_barrio, respuesta["zonas"].as_array_mut()) {
            ofrecidas.retain(|z| z["id"].as_str().is_some_and(|id| zonas.iter().any(|b| b == id)));
        }
        if consulta.clave.is_none() && zonas_barrio.is_some() {
            respuesta["message"] = json!(BARRIO_EN_VARIAS_ZONAS);
        } else if consulta.clave.is_none() && consulta.barrio.is_some() {
            respuesta["message"] = json!(ELIGE_TU_ZONA);
        }
    }
    if consulta.clave.is_some() && respuesta["estado"] != "vivienda" {
        rate_limit::hit(&llave_claves, limite_claves).await?;
    } else {
        Consentimiento::registrar(Finalidad::Vivienda, ip).await?;
    }

    if let Some(explicacion) = explicaciones::para_vivienda(&panel.actual(), &respuesta).await? {
        respuesta["explicacion"] = explicacion;
    }

    Ok(Json(respuesta).into_response())
}

/// Zonas públicas del barrio, según la lista que recibe la Consulta pública; sin mayúsculas ni tildes.
fn zonas_del_barrio(publico: &Value, barrio: &str) -> Option<Vec<String>> {
    let b = barrio_publico(publico, barrio)?;

    Some(
        b["z"]
            .as_array()?
            .iter()
            .filter_map(Value::as_str)
            .filter(|z| publico["zonas"].get(z).is_some())
            .map(String::from)
            .collect(),
    )
}

/// El barrio de la lista pública que coincide con `barrio`, sin mayúsculas ni tildes.
pub(crate) fn barrio_publico<'a>(publico: &'a Value, barrio: &str) -> Option<&'a Value> {
    let buscado = plegar(barrio);
    publico["barrios"]
        .as_array()?
        .iter()
        .find(|b| b["b"].as_str().is_some_and(|n| plegar(n) == buscado))
}

fn plegar(texto: &str) -> String {
    texto
        .trim()
        .to_lowercase()
        .chars()
        .map(|c| match c {
            'á' | 'à' | 'ä' => 'a',
            'é' | 'è' | 'ë' => 'e',
            'í' | 'ì' | 'ï' => 'i',
            'ó' | 'ò' | 'ö' => 'o',
            'ú' | 'ù' | 'ü' => 'u',
            c => c,
        })
        .collect()
}
