use laravel::auth::Auth;
use laravel::db;
use laravel::prelude::*;
use serde_json::{Map, json};

use crate::config::demo::Demo;
use crate::models::{PanelPolicy, User};

/// Tablas de los planes, de hijas a madres para respetar las llaves foráneas.
const TABLAS: [&str; 5] = ["actas", "boletines", "intervencion_eventos", "intervenciones", "decisiones"];

/// Borra los planes para ensayar la demostración y responde cuántas filas salieron de cada tabla.
pub async fn store(auth: Auth<User>) -> laravel::Result<Response> {
    if !laravel::config().section::<Demo>().reinicio {
        return Err(laravel::abort(404));
    }
    auth.authorize(PanelPolicy::decidir, ()).await?;

    let borradas = db::transaction(async |_| {
        let mut borradas = Map::new();
        for tabla in TABLAS {
            let n = db::table(tabla).delete().await?;
            borradas.insert(tabla.to_owned(), json!(n));
        }
        Ok(borradas)
    })
    .await?;

    Ok(Json(json!({ "borradas": borradas })).into_response())
}
