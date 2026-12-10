use laravel::db;
use laravel::http::Created;
use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::{ValidRequest, invalid};
use serde_json::json;

use super::vivienda::barrio_publico;
use crate::models::{Consentimiento, Finalidad, Inscripcion, Rol, enmascarar_celular, normalizar_celular};
use crate::services::panel::Panel;

pub const CELULAR_ERRADO: &str = "Revisa el número: un celular en Colombia tiene 10 dígitos y empieza por 3.";
const ELIGE_ZONA: &str = "Elige tu zona.";
const ELIGE_BARRIO: &str = "Elige tu barrio de la lista.";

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
    let limpio = |t: &Option<String>| t.as_deref().map(str::trim).filter(|t| !t.is_empty()).map(String::from);
    let (zona, barrio) = (limpio(&nueva.zona), limpio(&nueva.barrio));
    if zona.is_none() && barrio.is_none() {
        invalid!(zona => ELIGE_ZONA);
    }
    let publico = laravel::resolve::<Panel>().await?.vista(Rol::Publico);
    if zona.as_ref().is_some_and(|z| publico["zonas"].get(z).is_none()) {
        invalid!(zona => ELIGE_ZONA);
    }
    let barrio = match barrio {
        Some(b) => match barrio_publico(&publico, &b).and_then(|b| b["b"].as_str()) {
            Some(nombre) => Some(nombre.to_owned()),
            None => invalid!(barrio => ELIGE_BARRIO),
        },
        None => None,
    };
    let respuesta = json!({ "celular": enmascarar_celular(&celular), "zona": zona, "barrio": barrio });

    let mut activa = Inscripcion::query()
        .filter(Inscripcion::celular.eq(celular.clone()))
        .filter(Inscripcion::revocado_en.is_null());
    activa = match &zona {
        Some(z) => activa.filter(Inscripcion::zona.eq(z.clone())),
        None => activa.filter(Inscripcion::zona.is_null()),
    };
    activa = match &barrio {
        Some(b) => activa.filter(Inscripcion::barrio.eq(b.clone())),
        None => activa.filter(Inscripcion::barrio.is_null()),
    };
    if activa.first().await?.is_none() {
        let ip = nueva.request().ip();
        db::transaction(async |_| {
            let consentimiento = Consentimiento::registrar(Finalidad::Sms, ip).await?;
            create!(Inscripcion {
                celular: celular,
                zona: zona,
                barrio: barrio,
                consentimiento_id: consentimiento.id,
                creado_en: laravel::now(),
            })
            .await?;
            Ok(())
        })
        .await?;
    }

    Ok(Created(respuesta).into_response())
}
