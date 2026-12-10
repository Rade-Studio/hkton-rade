use laravel::auth::Auth;
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::models::{Explicacion, PanelPolicy, User};
use crate::services::explicaciones;
use crate::services::panel::Panel;

/// `GET /api/explicaciones` (S8): las de la versión activa y cuántas combinaciones faltan.
pub async fn index(auth: Auth<User>) -> laravel::Result<Response> {
    auth.authorize(PanelPolicy::decidir, ()).await?;
    let actual = laravel::resolve::<Panel>().await?.actual();
    Ok(Json(lista(actual.v, actual.motor()).await?).into_response())
}

/// `{ "explicaciones": [...], "pendientes": n }` de la versión `v`.
pub async fn lista(v: i64, motor: Option<&crate::services::panel::Motor>) -> laravel::Result<Value> {
    let todas = Explicacion::query().filter(Explicacion::version.eq(v)).order_by(Explicacion::id).get().await?;
    let vigentes = explicaciones::vigentes(v).await?;
    let pendientes = motor
        .map(|m| explicaciones::combinaciones(m).iter().filter(|c| !vigentes.contains(&c.clave())).count())
        .unwrap_or(0);
    let lista: Vec<Value> = todas.iter().map(explicaciones::json).collect();
    Ok(json!({ "explicaciones": lista, "pendientes": pendientes }))
}

/// La explicación si es de la versión de datos activa; si no, 404.
pub async fn de_la_version(id: u64) -> laravel::Result<Explicacion> {
    let v = laravel::resolve::<Panel>().await?.actual().v;
    match Explicacion::find(id).await? {
        Some(e) if e.version == v => Ok(e),
        _ => Err(laravel::abort(404)),
    }
}
