use laravel::model::model;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

/// Un aviso por SMS a una zona. `hogares` es a cuántos hogares con consentimiento llegaría;
/// el SMS real solo va a los celulares de prueba del equipo (`destinatarios`).
#[model(table = "avisos")]
pub struct Aviso {
    pub id: u64,
    pub zona: String,
    pub nivel: NivelAviso,
    pub origen: OrigenAviso,
    pub motivo: Option<String>,
    pub texto: String,
    pub hogares: i64,
    pub destinatarios: i64,
    pub estado: EstadoAviso,
    pub user_id: Option<u64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum NivelAviso {
    Alerta,
    Atencion,
    Normal,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum OrigenAviso {
    Manual,
    Automatico,
}

/// `Registro`: sin Telnyx configurado, el aviso queda anotado y no sale ningún SMS.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum EstadoAviso {
    Enviado,
    Error,
    Registro,
}

/// Un SMS a un celular de prueba. `destino` va enmascarado; `estado` lo actualiza el webhook de Telnyx.
/// `Incierto`: Telnyx no respondió (p. ej. timeout), así que pudo haberlo aceptado y no se reenvía.
#[model(table = "aviso_envios")]
pub struct AvisoEnvio {
    pub id: u64,
    pub aviso_id: u64,
    pub destino: String,
    pub estado: EstadoEnvio,
    pub telnyx_id: Option<String>,
    pub error: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum EstadoEnvio {
    Enviado,
    Error,
    Entregado,
    Fallido,
    Incierto,
}
