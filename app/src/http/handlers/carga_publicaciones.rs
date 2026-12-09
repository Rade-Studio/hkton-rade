use laravel::auth::Auth;
use laravel::prelude::*;
use serde_json::json;

use crate::models::{PanelPolicy, User};
use crate::services::panel::Panel;
use crate::services::panel::carga;

/// Publica la carga `n`: queda en `versiones_datos` y /api/panel la sirve sin reiniciar.
pub async fn store(auth: Auth<User>, Params(n): Params<u64>) -> laravel::Result<Response> {
    auth.authorize(PanelPolicy::cargar, ()).await?;

    let panel = laravel::resolve::<Panel>().await?;
    let Some(dir) = carga::carpeta(&panel, n) else {
        return Err(laravel::abort(404));
    };

    Ok(match carga::publicar(&panel, &dir).await? {
        Ok((version, true)) => (StatusCode::CREATED, Json(version)).into_response(),
        Ok((version, false)) => Json(version).into_response(),
        Err(e) => (StatusCode::UNPROCESSABLE_ENTITY, Json(json!({ "message": e }))).into_response(),
    })
}
