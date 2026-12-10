use std::time::Instant;

use laravel::auth::Auth;
use laravel::db;
use laravel::db::Json as JsonColumna;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::invalid;
use serde_json::{Value, json};

use crate::config::ia::Ia;
use crate::http::handlers::ia::NO_DISPONIBLE;
use crate::models::{Boletin, Decision, EstadoBoletin, Intervencion, InterruptorIa, PanelPolicy, User};
use crate::services::boletines::{self, Redaccion, Zona};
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

    let inicio = Instant::now();
    let modelo = ia::modelo(&config).await;
    let mut servidor_vivo = modelo.is_some();
    let mut redactadas: Vec<(Zona, Redaccion)> = Vec::new();
    for intervencion in &activas {
        let zona = Zona::de(motor, intervencion);
        let desde = Instant::now();
        let redaccion = match &modelo {
            _ if !servidor_vivo => boletines::con_plantilla(&zona, boletines::SIN_SERVIDOR, desde),
            _ if inicio.elapsed() >= boletines::TOTAL => boletines::con_plantilla(&zona, boletines::SIN_TIEMPO, desde),
            _ if !boletines::sigue_encendida().await => boletines::con_plantilla(&zona, boletines::APAGADA, desde),
            Some(modelo) => {
                let (redaccion, vivo) = boletines::redactar(&config, modelo, &zona, inicio).await;
                servidor_vivo = vivo;
                redaccion
            }
            None => boletines::con_plantilla(&zona, boletines::SIN_SERVIDOR, desde),
        };
        redactadas.push((zona, redaccion));
    }

    let guardados = db::transaction(async |_| {
        let mut guardados = Vec::new();
        for (zona, redaccion) in &redactadas {
            update!(Boletin::query().filter(
                Boletin::decision_id.eq(decision.id)
                    & Boletin::zona.eq(zona.codigo.clone())
                    & Boletin::estado.eq(EstadoBoletin::Borrador)
            ) {
                estado: EstadoBoletin::Retirado,
            })
            .await?;
            let con_ia = redaccion.texto_de == "ia";
            guardados.push(
                create!(Boletin {
                    version: decision.version,
                    decision_id: decision.id,
                    zona: zona.codigo.clone(),
                    estado: EstadoBoletin::Borrador,
                    contenido: JsonColumna(boletines::contenido(zona, redaccion)),
                    modelo: if con_ia { modelo.clone() } else { None },
                    origen: con_ia.then(|| config.origen.clone()),
                    ms: redaccion.ms,
                    creado_por: user_id,
                    publicado_por: None,
                    publicado_en: None,
                })
                .await?,
            );
        }
        Ok(guardados)
    })
    .await?;

    let con_ia = redactadas.iter().filter(|(_, r)| r.texto_de == "ia").count();
    let lista: Vec<Value> = guardados.iter().map(boletines::json).collect();
    Ok(Json(json!({ "boletines": lista, "con_ia": con_ia, "con_plantilla": redactadas.len() - con_ia })).into_response())
}
