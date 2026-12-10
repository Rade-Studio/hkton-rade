use laravel::auth::Auth;
use laravel::prelude::*;
use laravel::validation::invalid;
use serde_json::json;

use crate::http::handlers::decisiones::{MENSAJE_MONTO, MONTO_MAXIMO};
use crate::models::{Criterio, PanelPolicy, User};
use crate::services::decisiones;
use crate::services::panel::Panel;

#[laravel::query]
pub struct ConMonto {
    monto: Option<i64>,
}

/// Las tres estrategias con el mismo monto (miles de pesos), calculadas con el plan de la versión en uso
/// sobre las zonas sin plan vigente; `en_plan` y `sin_plan` dicen cuáles quedan fuera (planes S2).
pub async fn index(auth: Auth<User>, Query(consulta): Query<ConMonto>) -> laravel::Result<Response> {
    auth.authorize(PanelPolicy::decidir, ()).await?;
    let Some(monto) = consulta.monto.filter(|m| (1..=MONTO_MAXIMO).contains(m)) else {
        invalid!(monto => MENSAJE_MONTO);
    };

    let actual = laravel::resolve::<Panel>().await?.actual();
    let Some(motor) = actual.motor() else {
        invalid!(monto => decisiones::SIN_PLAN);
    };
    let ultimas = decisiones::ultimas(actual.v).await?;
    let estrategias: Vec<_> = Criterio::TODOS
        .into_iter()
        .map(|c| decisiones::calcular(motor, c, monto, &ultimas))
        .collect();
    let en_plan: Vec<_> = ultimas
        .iter()
        .filter(|(_, e)| e.es_activa())
        .map(|(zona, estado)| json!({ "zona": zona, "estado": estado }))
        .collect();
    let ocupadas = decisiones::en_plan(&ultimas);
    let sin_plan = motor.plan.zonas.iter().filter(|z| !ocupadas.contains(z.zona.as_str())).count();

    Ok(Json(json!({
        "version": actual.v,
        "monto": monto,
        "criticos_antes": motor.plan.meta.antes.crit,
        "estrategias": estrategias,
        "en_plan": en_plan,
        "sin_plan": sin_plan,
    }))
    .into_response())
}
