use laravel::auth::Auth;
use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::{ValidatesRequest, invalid};
use serde_json::{Value, json};

use crate::config::ia::Ia;
use crate::models::{InterruptorIa, PanelPolicy, Rol, User};
use crate::services::segunda_opinion;

pub const NO_DISPONIBLE: &str = "La IA no está disponible: falta configurar QVAC_URL y QVAC_API_KEY en el servidor.";

/// Interruptor de la IA (S7): solo Planeación lo ve y lo mueve.
#[laravel::input]
pub struct Interruptor {
    #[validate(required.message("Indica si la IA queda encendida."))]
    encendida: bool,
}

impl ValidatesRequest for Interruptor {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        Ok(Rol::de(request.user::<User>().await?.as_ref()) == Rol::Planeacion)
    }
}

pub async fn index(auth: Auth<User>) -> laravel::Result<Response> {
    auth.authorize(PanelPolicy::decidir, ()).await?;
    Ok(Json(estado().await?).into_response())
}

pub async fn store(auth: Auth<User>, Valid(interruptor): Valid<Interruptor>) -> laravel::Result<Response> {
    if interruptor.encendida && !laravel::config().section::<Ia>().disponible() {
        invalid!(encendida => NO_DISPONIBLE);
    }
    create!(InterruptorIa {
        encendida: interruptor.encendida,
        user_id: auth.user().await?.map(|u| u.id),
        created_at: laravel::now(),
    })
    .await?;
    Ok(Json(estado().await?).into_response())
}

/// Sin configuración la IA no está disponible ni encendida, y no se llama a nadie (S6).
async fn estado() -> laravel::Result<Value> {
    let config = laravel::config().section::<Ia>().clone();
    let disponible = config.disponible();
    let encendida = disponible && InterruptorIa::actual().await?;
    let (modelo, capacidades) = segunda_opinion::servidor(&config).await;
    Ok(json!({
        "disponible": disponible,
        "encendida": encendida,
        "modelo": modelo,
        "origen": config.origen,
        "capacidades": capacidades,
    }))
}
