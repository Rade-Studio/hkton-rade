use laravel::auth::Auth;
use laravel::db;
use laravel::http::Created;
use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::{ValidatesRequest, invalid};
use serde_json::{Value, json};

use crate::models::{Criterio, Decision, EstadoIntervencion, Intervencion, IntervencionEvento, Rol, User};
use crate::services::decisiones;
use crate::services::panel::Panel;

pub const MONTO_MAXIMO: i64 = 2_000_000_000;
pub const MENSAJE_MONTO: &str = "Escribe un monto entre 1 y 2.000.000.000 miles de pesos.";

/// «Aprobar esta estrategia»: el cliente manda solo monto, criterio y nota; el resto lo calcula el servidor.
#[laravel::input]
pub struct NuevaDecision {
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
    #[validate(max_length(500).message("La nota puede tener hasta 500 caracteres."))]
    nota: Option<String>,
}

impl ValidatesRequest for NuevaDecision {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        Ok(Rol::de(request.user::<User>().await?.as_ref()) == Rol::Planeacion)
    }
}

/// Guarda la decisión, una intervención `aprobada` por zona financiada y su evento de creación.
pub async fn store(auth: Auth<User>, Valid(nueva): Valid<NuevaDecision>) -> laravel::Result<Response> {
    let Some(criterio) = Criterio::de(&nueva.criterio) else {
        invalid!(criterio => "Elige una estrategia: criticos, vulnerables o costo_beneficio.");
    };
    let user_id = auth.user().await?.map(|u| u.id);
    let panel = laravel::resolve::<Panel>().await?;
    // Sin activar otra versión a mitad de camino, y una aprobación a la vez...
    let _cambio = panel.cambio.lock().await;
    let actual = panel.actual();
    let Some(motor) = actual.motor() else {
        invalid!(monto => decisiones::SIN_PLAN);
    };

    let (decision, intervenciones) = db::transaction(async |_| {
        let ultimas = decisiones::ultimas(actual.v).await?;
        let estrategia = decisiones::calcular(motor, criterio, nueva.monto, &ultimas);
        if let Some(motivo) = estrategia.motivo {
            if estrategia.zona_ocupada {
                invalid!(criterio => motivo);
            }
            invalid!(monto => motivo);
        }

        let decision = create!(Decision {
            version: actual.v,
            criterio,
            monto: nueva.monto,
            gasto: estrategia.gasto,
            criticos_antes: estrategia.criticos_antes,
            criticos_despues: estrategia.criticos_despues,
            personas: estrategia.personas,
            menores_5: estrategia.menores_5,
            adultos_mayores: estrategia.adultos_mayores,
            discapacidad: estrategia.discapacidad,
            nota: nueva.nota.clone(),
            user_id,
        })
        .await?;
        let mut intervenciones = Vec::new();
        for z in estrategia.zonas {
            let intervencion = create!(Intervencion {
                decision_id: decision.id,
                zona: z.zona,
                medida: z.medida,
                costo: z.costo,
                estado: EstadoIntervencion::Aprobada,
            })
            .await?;
            create!(IntervencionEvento {
                intervencion_id: intervencion.id,
                de: None::<EstadoIntervencion>,
                a: EstadoIntervencion::Aprobada,
                nota: None::<String>,
                user_id,
                created_at: laravel::now(),
            })
            .await?;
            intervenciones.push(intervencion);
        }
        Ok((decision, intervenciones))
    })
    .await?;

    let intervenciones: Vec<Value> = intervenciones.iter().map(intervencion_json).collect();
    Ok(Created(json!({ "decision": decision_json(&decision), "intervenciones": intervenciones })).into_response())
}

/// La decisión con las claves del contrato (S10.11), sin `updated_at`: es append-only.
pub fn decision_json(d: &Decision) -> Value {
    json!({
        "id": d.id,
        "version": d.version,
        "criterio": d.criterio,
        "monto": d.monto,
        "gasto": d.gasto,
        "criticos_antes": d.criticos_antes,
        "criticos_despues": d.criticos_despues,
        "personas": d.personas,
        "menores_5": d.menores_5,
        "adultos_mayores": d.adultos_mayores,
        "discapacidad": d.discapacidad,
        "nota": d.nota,
        "user_id": d.user_id,
        "created_at": d.created_at,
    })
}

pub fn intervencion_json(i: &Intervencion) -> Value {
    json!({ "id": i.id, "zona": i.zona, "medida": i.medida, "costo": i.costo, "estado": i.estado })
}
