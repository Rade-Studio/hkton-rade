use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use laravel::http::NoContent;
use laravel::model::update;
use laravel::prelude::*;
use ring::signature::{ED25519, UnparsedPublicKey};
use serde_json::Value;

use crate::config::avisos::Avisos;
use crate::models::{AvisoEnvio, EstadoEnvio};

/// Firmas más viejas que esto se rechazan (reenvío de un webhook capturado)...
const TOLERANCIA_SEGUNDOS: i64 = 300;

/// Estado de entrega de Telnyx (`message.finalized`). Con `TELNYX_PUBLIC_KEY` se exige la firma;
/// con Telnyx configurado y sin ella, se rechaza todo (401). Solo en modo registro se aceptan
/// sin firma, y solo ids de mensajes que la app envió. Nunca devuelve datos.
pub async fn store(request: Request) -> laravel::Result<Response> {
    let cuerpo = request.content().or_abort(400)?;
    let config = laravel::config().section::<Avisos>().clone();
    match config.llave_publica() {
        Some(llave) if !firma_valida(&request, cuerpo, llave) => {
            return Ok(StatusCode::FORBIDDEN.into_response());
        }
        None if !config.modo_registro() => {
            tracing::warn!("Webhook de Telnyx rechazado (401): falta TELNYX_PUBLIC_KEY con el envío configurado.");
            return Ok(StatusCode::UNAUTHORIZED.into_response());
        }
        _ => {}
    }

    let evento: Value = serde_json::from_slice(cuerpo).map_err(|_| laravel::abort(400))?;
    let payload = &evento["data"]["payload"];
    let Some(id) = payload["id"].as_str() else {
        return Ok(StatusCode::NOT_FOUND.into_response());
    };
    let Some(mut envio) = AvisoEnvio::first_where(AvisoEnvio::telnyx_id.eq(id)).await? else {
        return Ok(StatusCode::NOT_FOUND.into_response());
    };

    if let Some(estado) = estado(payload["to"][0]["status"].as_str()) {
        update!(envio { estado: estado }).await?;
    }
    Ok(NoContent.into_response())
}

fn estado(telnyx: Option<&str>) -> Option<EstadoEnvio> {
    match telnyx? {
        "delivered" => Some(EstadoEnvio::Entregado),
        "delivery_failed" | "sending_failed" | "delivery_unconfirmed" => Some(EstadoEnvio::Fallido),
        _ => None,
    }
}

/// Telnyx firma `{telnyx-timestamp}|{cuerpo}` con Ed25519 y manda la firma en base64.
fn firma_valida(request: &Request, cuerpo: &[u8], llave: &str) -> bool {
    let (Some(firma), Some(momento)) = (
        request.header("telnyx-signature-ed25519"),
        request.header("telnyx-timestamp"),
    ) else {
        return false;
    };
    let Ok(segundos) = momento.parse::<i64>() else {
        return false;
    };
    if (laravel::now().timestamp().as_second() - segundos).abs() > TOLERANCIA_SEGUNDOS {
        return false;
    }
    let (Ok(llave), Ok(firma)) = (STANDARD.decode(llave), STANDARD.decode(firma)) else {
        return false;
    };

    let mut mensaje = format!("{momento}|").into_bytes();
    mensaje.extend_from_slice(cuerpo);
    UnparsedPublicKey::new(&ED25519, llave).verify(&mensaje, &firma).is_ok()
}
