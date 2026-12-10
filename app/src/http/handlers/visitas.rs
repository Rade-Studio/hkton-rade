use std::collections::BTreeMap;

use laravel::auth::Auth;
use laravel::db::Json as JsonColumna;
use laravel::http::Created;
use laravel::model::create;
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::validation::{ValidatesRequest, invalid};
use serde_json::json;

use crate::models::{PanelPolicy, Rol, User, Visita};
use crate::services::panel::Panel;

/// Lo que pide el formulario de «Visitas de campo» (sin fotos).
#[laravel::input]
pub struct NuevaVisita {
    #[validate(
        required.message("Elige la vivienda que visitaste."),
        max_length(20).message("El código de la vivienda tiene la forma INM-00001.")
    )]
    id_inmueble: String,
    hay_personas: bool,
    #[validate(
        required_if(hay_personas, true).message("Escribe cuántas personas hay en la vivienda."),
        prohibited_if(hay_personas, false).message("Si no hay personas, deja vacío cuántas hay."),
        min_value(1).message("El número de personas va de 1 a 30."),
        max_value(30).message("El número de personas va de 1 a 30.")
    )]
    personas: Option<i64>,
    #[validate(
        required.message("Elige el material de la lista."),
        one_of("Bloque/concreto", "Mixto", "Bahareque", "Madera", "Materiales recuperados")
            .message("Elige el material de la lista.")
    )]
    material: String,
    #[validate(
        required.message("Elige el estado estructural: Bueno, Regular o Malo."),
        one_of("Bueno", "Regular", "Malo").message("Elige el estado estructural: Bueno, Regular o Malo.")
    )]
    estado: String,
    #[validate(
        max_items(4).message("Marca solo señales de la lista."),
        each(
            one_of(
                "Grietas nuevas en muros o piso",
                "Humedad o agua estancada",
                "Muro o árbol inclinado",
                "Construcción o ampliación en curso"
            )
            .message("Marca solo señales de la lista.")
        )
    )]
    senales: Vec<String>,
    #[validate(
        min_value(0).message("El número de hogares no puede ser negativo."),
        max_value(500).message("El número de hogares no puede pasar de 500.")
    )]
    hogares: i64,
    #[validate(max_length(1000).message("Las observaciones pueden tener hasta 1000 caracteres."))]
    observaciones: Option<String>,
}

impl ValidatesRequest for NuevaVisita {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        Ok(Rol::de(request.user::<User>().await?.as_ref()).hace_visitas())
    }
}

/// Inmuebles con al menos una visita guardada en la versión de datos activa
/// y, en `ultimas` y `personas`, cuándo se guardó la última visita de cada uno y cuántas personas anotó.
pub async fn index(auth: Auth<User>) -> laravel::Result<Response> {
    auth.authorize(PanelPolicy::visitar, ()).await?;

    let v = laravel::resolve::<Panel>().await?.actual().v;
    let mut ultimas: BTreeMap<String, Timestamp> = BTreeMap::new();
    let mut personas: BTreeMap<String, Option<i64>> = BTreeMap::new();
    for visita in Visita::query().filter(Visita::version.eq(v)).get().await? {
        let ultima = ultimas.get(&visita.id_inmueble);
        if ultima.is_none_or(|u| visita.created_at > *u) {
            personas.insert(visita.id_inmueble.clone(), visita.personas);
            ultimas.insert(visita.id_inmueble, visita.created_at);
        }
    }
    let inmuebles: Vec<&String> = ultimas.keys().collect();

    Ok(Json(json!({ "version": v, "inmuebles": inmuebles, "ultimas": ultimas, "personas": personas })).into_response())
}

pub async fn store(auth: Auth<User>, Valid(nueva): Valid<NuevaVisita>) -> laravel::Result<Response> {
    let actual = laravel::resolve::<Panel>().await?.actual();
    let existe = actual.vista(Rol::Planeacion)["inm"]
        .as_array()
        .is_some_and(|inm| inm.iter().any(|i| i["id"] == nueva.id_inmueble.as_str()));
    if !existe {
        invalid!(id_inmueble => format!("La vivienda {} no está en los datos en uso.", nueva.id_inmueble));
    }
    let user = auth.user().await?;

    let visita = create!(Visita {
        version: actual.v,
        id_inmueble: nueva.id_inmueble,
        hay_personas: nueva.hay_personas,
        personas: nueva.personas,
        material: nueva.material,
        estado: nueva.estado,
        senales: JsonColumna(nueva.senales),
        hogares: nueva.hogares,
        observaciones: nueva.observaciones,
        user_id: user.map(|u| u.id),
    })
    .await?;

    Ok(Created(json!(visita)).into_response())
}
