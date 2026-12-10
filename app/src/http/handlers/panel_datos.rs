use laravel::auth::Auth;
use laravel::prelude::*;
use serde_json::json;

use crate::models::{PanelPolicy, Rol, User};
use crate::services::{boletines, decisiones};
use crate::services::panel::{Panel, agregar_estados};

#[laravel::query]
pub struct VerComo {
    ver: Option<Rol>,
}

const SIN_DATOS: &str = "No se pudieron cargar los datos del panel. Revisa PANEL_DATOS, PANEL_CLIMA y PANEL_OSM.";

/// Datos del panel con la forma de `DATA` del lienzo, recortados según el rol de la sesión.
pub async fn show(auth: Auth<User>, Query(consulta): Query<VerComo>) -> laravel::Result<Response> {
    let vista = match consulta.ver {
        Some(vista) => vista,
        None => Rol::de(auth.user().await?.as_ref()),
    };

    auth.authorize(PanelPolicy::ver, &vista).await?;

    let panel = match laravel::resolve::<Panel>().await {
        Ok(panel) => panel,
        Err(error) => {
            laravel::report(error);
            return Ok((StatusCode::INTERNAL_SERVER_ERROR, Json(json!({ "message": SIN_DATOS }))).into_response());
        }
    };

    let actual = panel.actual();
    // Si falla la consulta de estados, el panel sale sin ellos en vez de caerse...
    let ultimas = match decisiones::ultimas(actual.v).await {
        Ok(ultimas) => ultimas,
        Err(error) => {
            laravel::report(error);
            Default::default()
        }
    };
    if ultimas.is_empty() {
        return Ok(Json(actual.vista(vista)).into_response());
    }
    let mut datos = actual.vista(vista).clone();
    agregar_estados(&mut datos, &ultimas);
    if let Err(error) = boletines::agregar_publicados(&mut datos, actual.v, &ultimas).await {
        laravel::report(error);
    }
    Ok(Json(datos).into_response())
}
