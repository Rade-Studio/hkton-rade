use std::time::Instant;

use laravel::auth::Auth;
use laravel::db::Json as JsonColumna;
use laravel::http::Created;
use laravel::model::create;
use laravel::prelude::*;
use serde_json::json;

use crate::config::ia::Ia;
use crate::models::{Acta, Decision, Intervencion, InterruptorIa, PanelPolicy, User};
use crate::services::actas::{self, Datos};
use crate::services::{decisiones, ia};
use crate::services::panel::Panel;

pub const SIN_ACTA: &str = "Esta decisión todavía no tiene acta.";

/// «Redactar acta» (S7): una fila nueva por redacción. Con la IA apagada, sin configurar o caída
/// sale con plantilla: el acta no depende de la IA.
pub async fn store(auth: Auth<User>, Params(id): Params<u64>) -> laravel::Result<Response> {
    auth.authorize(PanelPolicy::decidir, ()).await?;
    let user_id = auth.user().await?.map(|u| u.id);
    let Some(decision) = Decision::find(id).await? else {
        return Err(laravel::abort(404));
    };
    let datos = datos(decision).await?;

    let config = laravel::config().section::<Ia>().clone();
    let desde = Instant::now();
    let modelo = if !config.disponible() {
        Err(actas::SIN_CONFIGURAR)
    } else if !InterruptorIa::actual().await? {
        Err(actas::APAGADA)
    } else {
        ia::modelo(&config).await.ok_or(actas::SIN_SERVIDOR)
    };
    let redaccion = match &modelo {
        Ok(modelo) => actas::redactar(&config, modelo, &datos).await,
        Err(motivo) => actas::con_plantilla(&datos, motivo, desde),
    };

    let con_ia = redaccion.texto_de == "ia";
    let acta = create!(Acta {
        decision_id: id,
        contenido: JsonColumna(actas::contenido(id, &datos, &redaccion)),
        modelo: if con_ia { modelo.ok() } else { None },
        origen: con_ia.then(|| config.origen.clone()),
        ms: redaccion.ms,
        creado_por: user_id,
    })
    .await?;
    Ok(Created(actas::json(&acta)).into_response())
}

/// La última acta de la decisión (S7).
pub async fn show(auth: Auth<User>, Params(id): Params<u64>) -> laravel::Result<Response> {
    auth.authorize(PanelPolicy::decidir, ()).await?;
    if Decision::find(id).await?.is_none() {
        return Err(laravel::abort(404));
    }
    let ultima = Acta::query().filter(Acta::decision_id.eq(id)).order_by(Acta::id.desc()).first().await?;
    Ok(match ultima {
        Some(acta) => Json(actas::json(&acta)).into_response(),
        None => (StatusCode::NOT_FOUND, Json(json!({ "message": SIN_ACTA }))).into_response(),
    })
}

/// Los datos del acta salen de la decisión guardada; los críticos que bajan por zona, del plan de
/// su versión solo si es la que está en uso (S3: nada se recalcula con otra versión).
async fn datos(decision: Decision) -> laravel::Result<Datos> {
    let intervenciones = Intervencion::query()
        .filter(Intervencion::decision_id.eq(decision.id))
        .order_by(Intervencion::id)
        .get()
        .await?;
    let actual = laravel::resolve::<Panel>().await?.actual();
    let motor = actual.motor().filter(|_| actual.v == decision.version);
    let bajan = intervenciones.iter().map(|i| motor.map(|m| decisiones::bajan(m, &i.zona))).collect();
    let aprobo = match decision.user_id {
        Some(u) => User::find(u).await?.map(|u| u.name),
        None => None,
    };
    let aprobada_en = decision.created_at.in_tz("America/Bogota")?.format("%Y-%m-%d %H:%M").to_string();
    Ok(Datos {
        objeciones: actas::objeciones(&decision).await?,
        decision,
        intervenciones,
        bajan,
        aprobo,
        aprobada_en,
    })
}
