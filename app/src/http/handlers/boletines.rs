use laravel::auth::Auth;
use laravel::db::Json as JsonColumna;
use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::{ValidatesRequest, invalid};
use serde_json::{Value, json};

use crate::models::{Boletin, EstadoBoletin, PanelPolicy, Rol, User};
use crate::services::boletines::{self, Texto};
use crate::services::panel::Panel;

const SIN_DECISION: &str = "Indica la decisión.";
pub const SOLO_BORRADOR: &str = "Solo se edita un borrador.";

/// `GET /api/boletines?decision={id}` (S10).
#[laravel::query]
pub struct DeLaDecision {
    decision: Option<u64>,
}

/// Edición de un borrador (S9): lo que falta queda como estaba; una cifra solo con `{H1}`.
#[laravel::input]
pub struct Edicion {
    #[validate(max_length(1000))]
    titulo: Option<String>,
    #[validate(max_length(1000))]
    resumen: Option<String>,
    que_haremos: Option<Vec<String>>,
    guias: Option<Vec<String>>,
    #[validate(max_length(1000))]
    sms: Option<String>,
}

impl ValidatesRequest for Edicion {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        Ok(Rol::de(request.user::<User>().await?.as_ref()) == Rol::Planeacion)
    }
}

pub async fn index(auth: Auth<User>, Query(consulta): Query<DeLaDecision>) -> laravel::Result<Response> {
    auth.authorize(PanelPolicy::decidir, ()).await?;
    let Some(decision) = consulta.decision else {
        invalid!(decision => SIN_DECISION);
    };
    let lista = Boletin::query()
        .filter(Boletin::decision_id.eq(decision))
        .order_by(Boletin::id)
        .get()
        .await?;
    let lista: Vec<Value> = lista.iter().map(boletines::json).collect();
    Ok(Json(json!({ "boletines": lista })).into_response())
}

pub async fn update(Params(id): Params<u64>, Valid(edicion): Valid<Edicion>) -> laravel::Result<Response> {
    let mut boletin = de_la_version(id).await?;
    if boletin.estado != EstadoBoletin::Borrador {
        invalid!(estado => SOLO_BORRADOR);
    }
    let Some(mut texto) = boletines::texto_de(&boletin) else {
        return Err(laravel::abort(404));
    };
    let Edicion { titulo, resumen, que_haremos, guias, sms } = edicion;
    let limpio = |t: String| t.trim().to_owned();
    texto = Texto {
        titulo: titulo.map_or(texto.titulo, limpio),
        resumen: resumen.map_or(texto.resumen, limpio),
        que_haremos: que_haremos.map_or(texto.que_haremos, |l| l.into_iter().map(limpio).collect()),
        guias: guias.unwrap_or(texto.guias),
        sms: sms.map_or(texto.sms, limpio),
    };
    let hechos = boletines::hechos_de(&boletin);
    if let Err(rechazo) = boletines::verificar(&texto, &boletin.zona, boletines::tipo_de(&boletin), &hechos) {
        invalid!(rechazo.campo => rechazo.motivo);
    }

    let mut contenido = boletin.contenido.0.clone();
    contenido["plantilla"] = json!(texto);
    let cambiadas = update!(Boletin::query().filter(Boletin::id.eq(id) & Boletin::estado.eq(EstadoBoletin::Borrador)) {
        contenido: JsonColumna(contenido.clone()),
    })
    .await?;
    if cambiadas == 0 {
        invalid!(estado => SOLO_BORRADOR);
    }
    boletin.contenido = JsonColumna(contenido);
    Ok(Json(boletines::json(&boletin)).into_response())
}

/// El boletín si es de la versión de datos activa; si no, 404.
pub async fn de_la_version(id: u64) -> laravel::Result<Boletin> {
    let v = laravel::resolve::<Panel>().await?.actual().v;
    match Boletin::find(id).await? {
        Some(b) if b.version == v => Ok(b),
        _ => Err(laravel::abort(404)),
    }
}
