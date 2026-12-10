use laravel::auth::Auth;
use laravel::db;
use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::http::handlers::boletines::de_la_version;
use crate::models::{Boletin, EstadoBoletin, Intervencion, PanelPolicy, User};
use crate::services::boletines;

const SOLO_BORRADOR: &str = "Solo se publica un borrador.";

/// Borrador → publicado; el publicado anterior de esa decisión y zona pasa a retirado (S9).
pub async fn store(auth: Auth<User>, Params(id): Params<u64>) -> laravel::Result<Response> {
    auth.authorize(PanelPolicy::decidir, ()).await?;
    let user_id = auth.user().await?.map(|u| u.id);
    let boletin = de_la_version(id).await?;
    if boletin.estado != EstadoBoletin::Borrador {
        invalid!(estado => SOLO_BORRADOR);
    }
    if boletines::en_blanco(&boletin) {
        invalid!(estado => boletines::EN_BLANCO);
    }
    let activa = Intervencion::query()
        .filter(Intervencion::decision_id.eq(boletin.decision_id) & Intervencion::zona.eq(boletin.zona.clone()))
        .order_by(Intervencion::id.desc())
        .first()
        .await?
        .is_some_and(|i| i.estado.es_activa());
    if !activa {
        invalid!(estado => boletines::CANCELADA);
    }

    let ahora = laravel::now();
    db::transaction(async |_| {
        update!(Boletin::query().filter(
            Boletin::decision_id.eq(boletin.decision_id)
                & Boletin::zona.eq(boletin.zona.clone())
                & Boletin::estado.eq(EstadoBoletin::Publicado)
        ) {
            estado: EstadoBoletin::Retirado,
        })
        .await?;
        let cambiadas = update!(Boletin::query().filter(Boletin::id.eq(id) & Boletin::estado.eq(EstadoBoletin::Borrador)) {
            estado: EstadoBoletin::Publicado,
            publicado_por: user_id,
            publicado_en: Some(ahora),
        })
        .await?;
        if cambiadas == 0 {
            invalid!(estado => SOLO_BORRADOR);
        }
        Ok(())
    })
    .await?;

    let boletin = Boletin::find_or_fail(id).await?;
    Ok(Json(boletines::json(&boletin)).into_response())
}
