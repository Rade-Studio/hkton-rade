use laravel::auth::Auth;
use laravel::prelude::*;
use serde_json::Value;

use crate::models::{PanelPolicy, Rol, User};
use crate::services::panel::Panel;

#[laravel::query]
pub struct VerComo {
    ver: Option<Rol>,
}

/// Datos del panel con la forma de `DATA` del lienzo, recortados según el rol de la sesión.
pub async fn show(
    auth: Auth<User>,
    panel: Inject<Panel>,
    Query(consulta): Query<VerComo>,
) -> laravel::Result<Json<Value>> {
    let vista = match consulta.ver {
        Some(vista) => vista,
        None => Rol::de(auth.user().await?.as_ref()),
    };

    auth.authorize(PanelPolicy::ver, &vista).await?;

    Ok(Json(panel.vista(vista).clone()))
}
