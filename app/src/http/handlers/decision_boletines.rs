use laravel::auth::Auth;
use laravel::prelude::*;
use laravel::validation::invalid;
use serde_json::{Value, json};

use crate::config::ia::Ia;
use crate::http::handlers::ia::NO_DISPONIBLE;
use crate::models::{Decision, Intervencion, InterruptorIa, PanelPolicy, User};
use crate::services::boletines::{self, Zona};
use crate::services::decisiones;
use crate::services::ia;
use crate::services::panel::Panel;

pub const APAGADA: &str = "La IA está apagada. Enciéndela para redactar boletines.";
pub const SIN_ACTIVAS: &str = "Esta decisión no tiene intervenciones activas.";

/// «Redactar boletines» (S9): un borrador por zona con intervención activa, zona por zona y en
/// una sola petición. Redactar de nuevo retira el borrador anterior; nunca toca el publicado.
pub async fn store(auth: Auth<User>, Params(id): Params<u64>) -> laravel::Result<Response> {
    auth.authorize(PanelPolicy::decidir, ()).await?;
    let user_id = auth.user().await?.map(|u| u.id);
    let config = laravel::config().section::<Ia>().clone();
    if !config.disponible() {
        invalid!(ia => NO_DISPONIBLE);
    }
    if !InterruptorIa::actual().await? {
        invalid!(ia => APAGADA);
    }
    let actual = laravel::resolve::<Panel>().await?.actual();
    let Some(decision) = Decision::find(id).await?.filter(|d| d.version == actual.v) else {
        return Err(laravel::abort(404));
    };
    let Some(motor) = actual.motor() else {
        invalid!(decision => decisiones::SIN_PLAN);
    };
    let activas: Vec<Intervencion> = Intervencion::query()
        .filter(Intervencion::decision_id.eq(decision.id))
        .order_by(Intervencion::id)
        .get()
        .await?
        .into_iter()
        .filter(|i| i.estado.es_activa())
        .collect();
    if activas.is_empty() {
        invalid!(decision => SIN_ACTIVAS);
    }

    let modelo = ia::modelo(&config).await;
    let zonas: Vec<Zona> = activas.iter().map(|i| Zona::de(motor, i)).collect();
    let redactadas = boletines::redactar_lote(&config, modelo.as_deref(), zonas, boletines::TOTAL).await;
    let (guardados, sin_boletin) = boletines::guardar(&decision, redactadas, user_id).await?;

    let con_ia = guardados.iter().filter(|b| b.contenido.0["texto_de"] == "ia").count();
    let lista: Vec<Value> = guardados.iter().map(boletines::json).collect();
    Ok(Json(json!({
        "boletines": lista,
        "con_ia": con_ia,
        "con_plantilla": guardados.len() - con_ia,
        "sin_boletin": sin_boletin,
    }))
    .into_response())
}
