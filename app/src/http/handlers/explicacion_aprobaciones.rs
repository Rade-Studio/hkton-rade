use laravel::auth::Auth;
use laravel::db;
use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::http::handlers::explicaciones::de_la_version;
use crate::models::{EstadoExplicacion, Explicacion, PanelPolicy, User};
use crate::services::explicaciones;

const SOLO_BORRADOR: &str = "Solo se aprueba un borrador.";

/// Borrador → aprobada; la aprobada anterior de esa combinación y versión pasa a retirada (S8).
/// No depende de la IA.
pub async fn store(auth: Auth<User>, Params(id): Params<u64>) -> laravel::Result<Response> {
    auth.authorize(PanelPolicy::decidir, ()).await?;
    let user_id = auth.user().await?.map(|u| u.id);
    let explicacion = de_la_version(id).await?;
    if explicacion.estado != EstadoExplicacion::Borrador {
        invalid!(estado => SOLO_BORRADOR);
    }

    let ahora = laravel::now();
    db::transaction(async |_| {
        update!(Explicacion::query().filter(
            Explicacion::version.eq(explicacion.version)
                & Explicacion::clave.eq(explicacion.clave.clone())
                & Explicacion::estado.eq(EstadoExplicacion::Aprobada)
        ) {
            estado: EstadoExplicacion::Retirada,
        })
        .await?;
        let cambiadas = update!(Explicacion::query().filter(Explicacion::id.eq(id) & Explicacion::estado.eq(EstadoExplicacion::Borrador)) {
            estado: EstadoExplicacion::Aprobada,
            aprobada_por: user_id,
            aprobada_en: Some(ahora),
        })
        .await?;
        if cambiadas == 0 {
            invalid!(estado => SOLO_BORRADOR);
        }
        Ok(())
    })
    .await?;

    let explicacion = Explicacion::find_or_fail(id).await?;
    Ok(Json(explicaciones::json(&explicacion)).into_response())
}
