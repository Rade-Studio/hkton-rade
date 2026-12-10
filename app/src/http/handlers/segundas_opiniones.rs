use laravel::auth::Auth;
use laravel::db::Json as JsonColumna;
use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::{ValidatesRequest, invalid};
use serde_json::json;

use crate::config::ia::Ia;
use crate::http::handlers::ia::NO_DISPONIBLE;
use crate::http::handlers::decisiones::{MENSAJE_MONTO, MONTO_MAXIMO};
use crate::models::{Criterio, InterruptorIa, PanelPolicy, Rol, SegundaOpinion, User};
use crate::services::decisiones;
use crate::services::panel::Panel;
use crate::services::segunda_opinion::herramientas::Contexto;
use crate::services::segunda_opinion::{self, Fallo};

pub const APAGADA: &str = "La IA está apagada. Enciéndela para pedir una segunda opinión.";
pub const SIN_GUARDADA: &str = "Todavía no hay una opinión guardada para esta versión de datos.";
const MENSAJE_CRITERIO: &str = "Elige una estrategia: criticos, vulnerables o costo_beneficio.";

/// «Ver la última guardada» (ia-comunidad RF-C1): mismos parámetros que el POST.
#[laravel::query]
pub struct UltimaGuardada {
    criterio: Option<String>,
    monto: Option<i64>,
}

/// «Pedir segunda opinión» para la estrategia y el monto elegidos, con las reglas de la decisión.
#[laravel::input]
pub struct PedidoSegundaOpinion {
    #[validate(
        required.message("Escribe un monto entre 1 y 2.000.000.000 miles de pesos."),
        min_value(1).message("Escribe un monto entre 1 y 2.000.000.000 miles de pesos."),
        max_value(2_000_000_000).message("Escribe un monto entre 1 y 2.000.000.000 miles de pesos.")
    )]
    monto: i64,
    #[validate(
        required.message("Elige una estrategia: criticos, vulnerables o costo_beneficio."),
        one_of("criticos", "vulnerables", "costo_beneficio")
            .message("Elige una estrategia: criticos, vulnerables o costo_beneficio.")
    )]
    criterio: String,
}

impl ValidatesRequest for PedidoSegundaOpinion {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        Ok(Rol::de(request.user::<User>().await?.as_ref()) == Rol::Planeacion)
    }
}

/// Consulta al servidor de IA y guarda la opinión (S13). No toca decisiones: aprobar nunca depende de esto.
pub async fn store(auth: Auth<User>, Valid(pedido): Valid<PedidoSegundaOpinion>) -> laravel::Result<Response> {
    let Some(criterio) = Criterio::de(&pedido.criterio) else {
        invalid!(criterio => "Elige una estrategia: criticos, vulnerables o costo_beneficio.");
    };
    let config = laravel::config().section::<Ia>().clone();
    if !config.disponible() {
        invalid!(ia => NO_DISPONIBLE);
    }
    if !InterruptorIa::actual().await? {
        invalid!(ia => APAGADA);
    }
    let actual = laravel::resolve::<Panel>().await?.actual();
    let Some(motor) = actual.motor() else {
        invalid!(monto => decisiones::SIN_PLAN);
    };
    let ultimas = decisiones::ultimas(actual.v).await?;
    let ctx = Contexto::new(motor, actual.vista(Rol::Planeacion), ultimas, pedido.monto, criterio);

    let consulta = match segunda_opinion::consultar(&config, &ctx, criterio, pedido.monto).await {
        Ok(c) => c,
        Err(fallo) => return Ok(no_disponible(fallo)),
    };
    let o = &consulta.opinion;
    let contenido = json!({
        "veredicto": o.veredicto,
        "objeciones": o.objeciones,
        "mejora": o.mejora,
        "hechos": o.hechos,
        "consultas": consulta.consultas,
        "descartadas": o.descartadas,
        "modelo": consulta.modelo,
        "origen": config.origen,
        "ms": consulta.ms,
    });
    let guardada = create!(SegundaOpinion {
        version: actual.v,
        criterio,
        monto: pedido.monto,
        contenido: JsonColumna(contenido.clone()),
        modelo: consulta.modelo.clone(),
        origen: config.origen.clone(),
        ms: consulta.ms,
        user_id: auth.user().await?.map(|u| u.id),
        created_at: laravel::now(),
    })
    .await?;

    let mut cuerpo = contenido;
    cuerpo["id"] = json!(guardada.id);
    Ok(Json(cuerpo).into_response())
}

/// Lee de la base, nunca del servidor de IA: sirve con la IA apagada, sin configurar o caída (principio 5).
pub async fn show(auth: Auth<User>, Query(consulta): Query<UltimaGuardada>) -> laravel::Result<Response> {
    auth.authorize(PanelPolicy::decidir, ()).await?;
    let Some(monto) = consulta.monto.filter(|m| (1..=MONTO_MAXIMO).contains(m)) else {
        invalid!(monto => MENSAJE_MONTO);
    };
    let Some(criterio) = consulta.criterio.as_deref().and_then(Criterio::de) else {
        invalid!(criterio => MENSAJE_CRITERIO);
    };

    let version = laravel::resolve::<Panel>().await?.actual().v;
    let de_la_version = || SegundaOpinion::query().filter(SegundaOpinion::version.eq(version)).order_by(SegundaOpinion::id.desc());
    let exacta = de_la_version()
        .filter(SegundaOpinion::criterio.eq(criterio) & SegundaOpinion::monto.eq(monto))
        .first()
        .await?;
    let guardada = match exacta {
        Some(g) => g,
        None => match de_la_version().first().await? {
            Some(g) => g,
            None => return Ok((StatusCode::NOT_FOUND, Json(json!({ "message": SIN_GUARDADA }))).into_response()),
        },
    };

    let mut cuerpo = guardada.contenido.0;
    cuerpo["id"] = json!(guardada.id);
    cuerpo["guardada"] = json!(true);
    cuerpo["guardada_en"] = json!(guardada.created_at);
    cuerpo["criterio"] = json!(guardada.criterio.clave());
    cuerpo["monto"] = json!(guardada.monto);
    cuerpo["coincide"] = json!(guardada.criterio == criterio && guardada.monto == monto);
    Ok(Json(cuerpo).into_response())
}

fn no_disponible(fallo: Fallo) -> Response {
    (StatusCode::SERVICE_UNAVAILABLE, Json(json!({ "message": fallo.mensaje() }))).into_response()
}
