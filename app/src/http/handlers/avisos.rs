use laravel::auth::Auth;
use laravel::http::Created;
use laravel::prelude::*;
use laravel::validation::{ValidatesRequest, invalid};
use serde_json::{Value, json};

use crate::config::avisos::Avisos;
use crate::models::{Aviso, Boletin, EstadoBoletin, AvisoEnvio, NivelAviso, OrigenAviso, PanelPolicy, Rol, User};
use crate::services::avisos::{self, Zona};
use crate::services::boletines;
use crate::services::panel::Panel;

/// «Enviar aviso» de Condición de hoy y Escenarios. Sin nivel, el de Condición de hoy.
/// `condicion` es la variante que ve Planeación (fuentes encendidas); con ella, el nivel debe coincidir.
#[laravel::input]
pub struct NuevoAviso {
    #[validate(required, max_length(20))]
    zona: String,
    nivel: Option<NivelAviso>,
    #[validate(max_length(300))]
    motivo: Option<String>,
    condicion: Option<String>,
    /// «Usar como aviso» (RF-A7): el SMS es el `sms` de este boletín publicado.
    boletin_id: Option<u64>,
}

impl ValidatesRequest for NuevoAviso {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        Ok(Rol::de(request.user::<User>().await?.as_ref()) == Rol::Planeacion)
    }
}

const RECIENTES: u64 = 30;
pub const BOLETIN_NO_PUBLICADO: &str = "Solo se puede usar como aviso un boletín publicado de los datos en uso.";
pub const BOLETIN_OTRA_ZONA: &str = "El boletín no es de esta zona.";

/// Últimos avisos, con el estado de cada SMS de prueba.
pub async fn index(auth: Auth<User>) -> laravel::Result<Response> {
    auth.authorize(PanelPolicy::avisar, ()).await?;

    let lista = Aviso::query().order_by(Aviso::id.desc()).limit(RECIENTES).get().await?;
    let envios = if lista.is_empty() {
        Vec::new()
    } else {
        AvisoEnvio::query()
            .filter(AvisoEnvio::aviso_id.is_in(lista.iter().map(|a| a.id)))
            .order_by(AvisoEnvio::id)
            .get()
            .await?
    };
    let lista: Vec<Value> = lista
        .iter()
        .map(|a| respuesta(a, envios.iter().filter(|e| e.aviso_id == a.id)))
        .collect();

    let config = laravel::config().section::<Avisos>().clone();
    Ok(Json(json!({
        "avisos": lista,
        "modo_registro": config.modo_registro(),
        "destinos": config.destinos().len(),
    }))
    .into_response())
}

pub async fn store(auth: Auth<User>, Valid(nuevo): Valid<NuevoAviso>) -> laravel::Result<Response> {
    let condicion = nuevo.condicion.as_deref().unwrap_or(avisos::CONDICION);
    if !avisos::CONDICIONES.contains(&condicion) {
        invalid!(condicion => "La condición debe ser 00, 01, 10 u 11.");
    }
    let panel = laravel::resolve::<Panel>().await?;
    let Some(zona) = Zona::de(&panel, &nuevo.zona, condicion) else {
        invalid!(zona => format!("La zona {} no existe.", nuevo.zona));
    };
    if nuevo.condicion.is_some() && nuevo.nivel.is_some_and(|n| n != zona.nivel_hoy) {
        invalid!(nivel => "El nivel no coincide con Condición de hoy de la zona.");
    }
    let propio = match nuevo.boletin_id {
        Some(id) => {
            let v = panel.actual().v;
            let boletin = Boletin::find(id).await?.filter(|b| b.estado == EstadoBoletin::Publicado && b.version == v);
            let Some(boletin) = boletin else {
                invalid!(boletin_id => BOLETIN_NO_PUBLICADO);
            };
            if boletin.zona != zona.id {
                invalid!(boletin_id => BOLETIN_OTRA_ZONA);
            }
            if boletines::en_blanco(&boletin) {
                invalid!(boletin_id => boletines::EN_BLANCO);
            }
            boletines::vista(&boletin)["sms"].as_str().map(str::to_owned)
        }
        None => None,
    };
    let user = auth.user().await?;

    let nivel = nuevo.nivel.unwrap_or(zona.nivel_hoy);
    let motivo = nuevo.motivo.or_else(|| zona.resumen_hoy.clone());
    let (aviso, envios) = avisos::enviar(&zona, nivel, OrigenAviso::Manual, motivo, user.map(|u| u.id), propio).await?;

    let mut cuerpo = respuesta(&aviso, envios.iter());
    cuerpo["modo_registro"] = json!(modo_registro());
    Ok(Created(cuerpo).into_response())
}

fn respuesta<'a>(aviso: &Aviso, envios: impl Iterator<Item = &'a AvisoEnvio>) -> Value {
    let mut v = json!(aviso);
    v["envios"] = json!(envios.collect::<Vec<_>>());
    v
}

fn modo_registro() -> bool {
    laravel::config().section::<Avisos>().modo_registro()
}
