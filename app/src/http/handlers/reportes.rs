use laravel::auth::Auth;
use laravel::db;
use laravel::http::Created;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::{ValidRequest, invalid};
use serde_json::{Value, json};

use super::inscripciones::CELULAR_ERRADO;
use crate::models::{
    Consentimiento, EstadoReporte, Finalidad, PanelPolicy, Reporte, Rol, TipoReporte, User, enmascarar_celular,
    normalizar_celular, numero_reporte,
};
use crate::services::panel::Panel;

const LISTA: u64 = 200;

/// «Reporta un riesgo»: lo que pasa, dónde y, si quiere, un celular para escribirle.
#[laravel::input]
#[validate(anyone)]
pub struct NuevoReporte {
    #[validate(required.message("Elige qué pasa."))]
    tipo: TipoReporte,
    #[validate(
        required.message("Escribe el barrio."),
        max_length(80).message("Elige tu barrio de la lista.")
    )]
    barrio: String,
    #[validate(max_length(20).message("Elige tu zona."))]
    zona: Option<String>,
    #[validate(max_length(160).message("La referencia puede tener hasta 160 caracteres."))]
    referencia: Option<String>,
    #[validate(max_length(1000).message("La descripción puede tener hasta 1000 caracteres."))]
    descripcion: Option<String>,
    #[validate(max_length(20).message("Revisa el número: un celular en Colombia tiene 10 dígitos y empieza por 3."))]
    contacto: Option<String>,
    #[validate(accepted.message("Para seguir, acepta la política de tratamiento de datos."))]
    acepta: bool,
}

/// Los últimos reportes, con el celular enmascarado. Solo Planeación y Campo.
pub async fn index(auth: Auth<User>) -> laravel::Result<Response> {
    auth.authorize(PanelPolicy::reportes, ()).await?;

    let reportes: Vec<Value> = Reporte::query()
        .filter(Reporte::numero.ne(String::new()))
        .latest(Reporte::creado_en)
        .order_by(Reporte::id.desc())
        .limit(LISTA)
        .get()
        .await?
        .iter()
        .map(|r| {
            json!({
                "numero": r.numero,
                "tipo": r.tipo,
                "zona": r.zona,
                "barrio": r.barrio,
                "referencia": r.referencia,
                "descripcion": r.descripcion,
                "contacto": r.contacto.as_deref().map(enmascarar_celular),
                "estado": r.estado,
                "creado_en": r.creado_en,
            })
        })
        .collect();

    Ok(Json(json!({ "reportes": reportes })).into_response())
}

pub async fn store(nuevo: ValidRequest<NuevoReporte>) -> laravel::Result<Response> {
    let contacto = match nuevo.contacto.as_deref().map(str::trim).filter(|c| !c.is_empty()) {
        Some(texto) => match normalizar_celular(texto) {
            Some(celular) => Some(celular),
            None => invalid!(contacto => CELULAR_ERRADO),
        },
        None => None,
    };
    let barrio = nuevo.barrio.trim();
    if barrio.is_empty() {
        invalid!(barrio => "Escribe el barrio.");
    }
    let zona = match nuevo.zona.as_deref().map(str::trim).filter(|z| !z.is_empty()) {
        Some(zona) => {
            let panel = laravel::resolve::<Panel>().await?;
            if panel.vista(Rol::Publico)["zonas"].get(zona).is_none() {
                invalid!(zona => "Elige tu zona.");
            }
            Some(zona.to_owned())
        }
        None => None,
    };
    let limpio = |t: &Option<String>| t.as_deref().map(str::trim).filter(|t| !t.is_empty()).map(String::from);

    let ip = nuevo.request().ip();
    let (referencia, descripcion) = (limpio(&nuevo.referencia), limpio(&nuevo.descripcion));
    // El número sale del id: se crea y se numera en la misma transacción, así nadie ve uno vacío.
    let reporte = db::transaction(async |_| {
        let consentimiento = Consentimiento::registrar(Finalidad::Reporte, ip).await?;
        let ahora = laravel::now();
        let mut reporte = create!(Reporte {
            numero: String::new(),
            tipo: nuevo.tipo,
            zona: zona,
            barrio: Some(barrio.to_owned()),
            referencia: referencia,
            descripcion: descripcion,
            contacto: contacto,
            consentimiento_id: consentimiento.id,
            estado: EstadoReporte::Nuevo,
            creado_en: ahora.clone(),
        })
        .await?;
        let numero = numero_reporte(ahora.year(), reporte.id);
        update!(reporte { numero: numero }).await?;
        Ok(reporte)
    })
    .await?;

    Ok(Created(json!({ "numero": reporte.numero, "estado": reporte.estado })).into_response())
}
