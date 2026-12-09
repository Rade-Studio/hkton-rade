use clima::escenario::Clima;
use laravel::auth::Auth;
use laravel::prelude::*;
use laravel::validation::{ValidatesRequest, invalid};
use serde_json::json;

use crate::models::{PanelPolicy, Rol, User};
use crate::services::escenarios::Entrada;
use crate::services::panel::Panel;

#[laravel::query]
pub struct Consulta {
    entrada: Entrada,
    #[default = true]
    open_meteo: bool,
    #[default = true]
    nasa_power: bool,
}

/// Clima escrito a mano («Lo escribo yo»).
#[laravel::input]
pub struct EscenarioManual {
    /// Sin zona, el clima se aplica a todas.
    zona: Option<String>,
    clima: ClimaManual,
}

#[laravel::input]
pub struct ClimaManual {
    #[validate(required, min_value(0))]
    lluvia_1h: f64,
    #[validate(required, min_value(0))]
    lluvia_24h: f64,
    #[validate(required, min_value(0))]
    lluvia_72h_pasada: f64,
    #[validate(min_value(0), max_value(1))]
    suelo: Option<f64>,
    #[validate(min_value(0))]
    tmax: Option<f64>,
    #[validate(min_value(0))]
    hr_min: Option<f64>,
    #[validate(min_value(0))]
    viento: Option<f64>,
    #[validate(required, min_value(0))]
    dias_secos: u32,
    mes_seco: Option<bool>,
}

impl ValidatesRequest for EscenarioManual {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        Ok(Rol::de(request.user::<User>().await?.as_ref()) == Rol::Planeacion)
    }
}

const SIN_PRONOSTICO: &str = "Open-Meteo está apagada: no hay pronóstico de 72 h.";

/// Resultado por zona de cada hora de la entrada (Estaciones propias, Historial guardado o Pronóstico 72 h).
pub async fn index(auth: Auth<User>, Query(consulta): Query<Consulta>) -> laravel::Result<Response> {
    auth.authorize(PanelPolicy::ver, &Rol::Planeacion).await?;

    if consulta.entrada == Entrada::Pronostico && !consulta.open_meteo {
        return Ok((StatusCode::CONFLICT, Json(json!({ "message": SIN_PRONOSTICO }))).into_response());
    }

    let escenarios = laravel::resolve::<Panel>().await?.escenarios()?;
    Ok(Json(escenarios.serie(consulta.entrada, consulta.nasa_power)).into_response())
}

/// «Lo escribo yo»: la misma regla con el clima que escribe el usuario, para una zona o para todas.
pub async fn store(Valid(escenario): Valid<EscenarioManual>) -> laravel::Result<Response> {
    let escenarios = laravel::resolve::<Panel>().await?.escenarios()?;
    let zona = escenario.zona.as_deref().filter(|z| !z.is_empty());
    if let Some(z) = zona
        && !escenarios.tiene_zona(z)
    {
        invalid!(zona => format!("La zona {z} no existe."));
    }

    let c = escenario.clima;
    let clima = Clima {
        lluvia_1h: c.lluvia_1h,
        lluvia_24h: c.lluvia_24h,
        lluvia_72h_pasada: c.lluvia_72h_pasada,
        suelo: c.suelo,
        tmax: c.tmax,
        hr_min: c.hr_min,
        viento: c.viento,
        dias_secos: c.dias_secos,
        mes_seco: c.mes_seco,
    };

    Ok(Json(json!({ "zonas": escenarios.manual(zona, &clima) })).into_response())
}
