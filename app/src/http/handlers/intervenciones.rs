use laravel::auth::Auth;
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::http::handlers::decisiones::{decision_json, intervencion_json};
use crate::models::{Decision, EstadoIntervencion, IntervencionEvento, Rol, User};
use crate::services::decisiones;
use crate::services::panel::Panel;

/// Planeación: decisiones de la versión en uso con sus intervenciones, cronología y las tres cifras.
/// Campo: solo zona, medida y estado de las intervenciones aprobadas o en ejecución.
pub async fn index(auth: Auth<User>) -> laravel::Result<Response> {
    let rol = Rol::de(auth.user().await?.as_ref());
    if rol == Rol::Publico {
        return Err(laravel::abort(403));
    }

    let actual = laravel::resolve::<Panel>().await?.actual();
    let intervenciones = decisiones::de_la_version(actual.v).await?;
    if rol == Rol::Campo {
        let activas: Vec<Value> = intervenciones
            .iter()
            .filter(|i| matches!(i.estado, EstadoIntervencion::Aprobada | EstadoIntervencion::EnEjecucion))
            .map(|i| json!({ "id": i.id, "zona": i.zona, "medida": i.medida, "estado": i.estado }))
            .collect();
        return Ok(Json(json!({ "version": actual.v, "intervenciones": activas })).into_response());
    }

    let motor = actual.motor();
    let lista = Decision::query()
        .filter(Decision::version.eq(actual.v))
        .order_by(Decision::id)
        .get()
        .await?;
    let eventos = if intervenciones.is_empty() {
        Vec::new()
    } else {
        IntervencionEvento::query()
            .filter(IntervencionEvento::intervencion_id.is_in(intervenciones.iter().map(|i| i.id)))
            .order_by(IntervencionEvento::id)
            .get()
            .await?
    };

    // Sin el plan del motor no se sabe cuántos críticos baja cada zona: las cifras van nulas...
    let resumen = match motor {
        Some(motor) => {
            let (mut esperados, mut en_ejecucion, mut verificados) = (0, 0, 0);
            for i in &intervenciones {
                let bajan = decisiones::bajan(motor, &i.zona);
                match i.estado {
                    EstadoIntervencion::Cancelada => continue,
                    EstadoIntervencion::EnEjecucion => en_ejecucion += bajan,
                    EstadoIntervencion::Verificada => verificados += bajan,
                    EstadoIntervencion::Aprobada => {}
                }
                esperados += bajan;
            }
            let criticos_hoy = motor.plan.meta.antes.crit as i64;
            json!({
                "criticos_hoy": criticos_hoy,
                "criticos_esperados": criticos_hoy - esperados,
                "bajan_esperados": esperados,
                "bajan_en_ejecucion": en_ejecucion,
                "bajan_verificados": verificados,
            })
        }
        None => json!({
            "criticos_hoy": null,
            "criticos_esperados": null,
            "bajan_esperados": null,
            "bajan_en_ejecucion": null,
            "bajan_verificados": null,
        }),
    };

    let decisiones: Vec<Value> = lista
        .iter()
        .map(|d| {
            let mut cuerpo = decision_json(d);
            cuerpo.as_object_mut().map(|c| c.remove("version"));
            cuerpo["intervenciones"] = intervenciones
                .iter()
                .filter(|i| i.decision_id == d.id)
                .map(|i| {
                    let mut fila = intervencion_json(i);
                    fila["bajan"] = json!(motor.map(|m| decisiones::bajan(m, &i.zona)));
                    fila["eventos"] = eventos
                        .iter()
                        .filter(|e| e.intervencion_id == i.id)
                        .map(|e| json!({ "de": e.de, "a": e.a, "nota": e.nota, "user_id": e.user_id, "created_at": e.created_at }))
                        .collect();
                    fila
                })
                .collect();
            cuerpo
        })
        .collect();

    let mut cuerpo = json!({ "version": actual.v, "resumen": resumen, "decisiones": decisiones });
    if motor.is_none() {
        cuerpo["mensaje"] = json!(decisiones::SIN_PLAN);
    }
    Ok(Json(cuerpo).into_response())
}
