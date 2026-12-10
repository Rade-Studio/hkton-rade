use laravel::db;
use laravel::db::Json as JsonColumna;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::{ValidatesRequest, invalid};
use serde_json::{Value, json};

use crate::config::ia::Ia;
use crate::http::handlers::explicaciones::lista;
use crate::http::handlers::ia::NO_DISPONIBLE;
use crate::models::{EstadoExplicacion, Explicacion, InterruptorIa, Rol, User};
use crate::services::decisiones;
use crate::services::explicaciones::{self, Combinacion};
use crate::services::panel::Panel;

const DESCONOCIDA: &str = "Alguna combinación no existe en la versión de datos activa.";

/// «Generar biblioteca» (S7). Sin `claves`, las combinaciones sin borrador ni aprobada; con
/// `claves`, esas, de nuevo (un borrador nuevo; la aprobada no se toca).
#[laravel::input]
pub struct Generacion {
    claves: Option<Vec<String>>,
}

impl ValidatesRequest for Generacion {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        Ok(Rol::de(request.user::<User>().await?.as_ref()) == Rol::Planeacion)
    }
}

pub async fn store(Valid(generacion): Valid<Generacion>) -> laravel::Result<Response> {
    let config = laravel::config().section::<Ia>().clone();
    if !config.disponible() {
        invalid!(ia => NO_DISPONIBLE);
    }
    if !InterruptorIa::actual().await? {
        invalid!(ia => explicaciones::APAGADA);
    }
    let actual = laravel::resolve::<Panel>().await?.actual();
    let Some(motor) = actual.motor() else {
        invalid!(version => decisiones::SIN_PLAN);
    };
    let todas = explicaciones::combinaciones(motor);
    let objetivo: Vec<Combinacion> = match generacion.claves {
        Some(claves) => {
            if claves.iter().any(|k| !todas.iter().any(|c| &c.clave() == k)) {
                invalid!(claves => DESCONOCIDA);
            }
            todas.into_iter().filter(|c| claves.contains(&c.clave())).collect()
        }
        None => {
            let vigentes = explicaciones::vigentes(actual.v).await?;
            todas.into_iter().filter(|c| !vigentes.contains(&c.clave())).collect()
        }
    };

    let redacciones = explicaciones::generar(&config, &objetivo, explicaciones::PRESUPUESTO).await;

    db::transaction(async |_| {
        for (c, redaccion) in objetivo.iter().zip(&redacciones) {
            let Some(r) = redaccion else { continue };
            update!(Explicacion::query().filter(
                Explicacion::version.eq(actual.v)
                    & Explicacion::clave.eq(c.clave())
                    & Explicacion::estado.eq(EstadoExplicacion::Borrador)
            ) {
                estado: EstadoExplicacion::Retirada,
            })
            .await?;
            create!(Explicacion {
                version: actual.v,
                clave: c.clave(),
                estado: EstadoExplicacion::Borrador,
                contenido: JsonColumna(explicaciones::contenido(c, r)),
                modelo: r.modelo.clone(),
                origen: r.modelo.as_ref().map(|_| config.origen.clone()),
                ms: r.ms,
                aprobada_por: None,
                aprobada_en: None,
            })
            .await?;
        }
        Ok(())
    })
    .await?;

    let resultado: Vec<Value> = objetivo
        .iter()
        .zip(&redacciones)
        .map(|(c, r)| {
            let estado = match r {
                None => "pendiente",
                Some(r) if r.texto_de == "ia" => "generada",
                Some(_) => "plantilla",
            };
            json!({ "clave": c.clave(), "estado": estado })
        })
        .collect();
    let mut cuerpo = lista(actual.v, Some(motor)).await?;
    cuerpo["resultado"] = json!(resultado);
    Ok(Json(cuerpo).into_response())
}
