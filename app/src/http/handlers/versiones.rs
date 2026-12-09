use laravel::auth::Auth;
use laravel::prelude::*;

use crate::models::{PanelPolicy, User};
use crate::services::panel::Panel;
use crate::services::panel::carga;

/// Versiones publicadas (tabla de Cargar datos).
pub async fn index(auth: Auth<User>) -> laravel::Result<Response> {
    auth.authorize(PanelPolicy::cargar, ()).await?;

    let panel = laravel::resolve::<Panel>().await?;
    Ok(Json(carga::versiones(&panel).await?).into_response())
}
