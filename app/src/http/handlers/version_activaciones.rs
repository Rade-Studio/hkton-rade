use laravel::auth::Auth;
use laravel::prelude::*;
use serde_json::json;

use crate::models::{PanelPolicy, User};
use crate::services::panel::Panel;
use crate::services::panel::carga;

/// «Volver a esta versión»: la recalcula desde su carpeta y la pone en uso.
pub async fn store(auth: Auth<User>, Params(v): Params<i64>) -> laravel::Result<Response> {
    auth.authorize(PanelPolicy::cargar, ()).await?;

    let panel = laravel::resolve::<Panel>().await?;
    Ok(match carga::activar(&panel, v).await? {
        Ok(version) => Json(version).into_response(),
        Err(e) => (StatusCode::UNPROCESSABLE_ENTITY, Json(json!({ "message": e }))).into_response(),
    })
}
