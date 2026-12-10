use laravel::auth::Auth;
use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::http::handlers::boletines::de_la_version;
use crate::models::{Boletin, EstadoBoletin, PanelPolicy, User};
use crate::services::boletines;

const YA_RETIRADO: &str = "El boletín ya está retirado.";

/// Borrador o publicado → retirado (S9).
pub async fn store(auth: Auth<User>, Params(id): Params<u64>) -> laravel::Result<Response> {
    auth.authorize(PanelPolicy::decidir, ()).await?;
    let boletin = de_la_version(id).await?;
    if boletin.estado == EstadoBoletin::Retirado {
        invalid!(estado => YA_RETIRADO);
    }
    update!(Boletin::query().filter(Boletin::id.eq(id)) {
        estado: EstadoBoletin::Retirado,
    })
    .await?;

    let boletin = Boletin::find_or_fail(id).await?;
    Ok(Json(boletines::json(&boletin)).into_response())
}
