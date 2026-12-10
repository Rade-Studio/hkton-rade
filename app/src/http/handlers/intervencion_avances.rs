use laravel::auth::Auth;
use laravel::db;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::{ValidatesRequest, invalid};
use serde_json::json;

use crate::models::{Boletin, Decision, EstadoBoletin, EstadoIntervencion, Intervencion, IntervencionEvento, Rol, User};
use crate::services::panel::Panel;

/// Mover una intervención al siguiente estado (S10.6). Público y sin sesión: 403 siempre.
#[laravel::input]
pub struct Avance {
    #[validate(
        required.message("Elige el estado: en_ejecucion, cancelada o verificada."),
        max_length(20).message("Elige el estado: en_ejecucion, cancelada o verificada.")
    )]
    a: String,
    #[validate(max_length(500).message("La nota puede tener hasta 500 caracteres."))]
    nota: Option<String>,
}

impl ValidatesRequest for Avance {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        Ok(Rol::de(request.user::<User>().await?.as_ref()) != Rol::Publico)
    }
}

pub async fn store(auth: Auth<User>, Params(id): Params<u64>, Valid(avance): Valid<Avance>) -> laravel::Result<Response> {
    let Some(user) = auth.user().await? else {
        return Err(laravel::abort(403));
    };
    let panel = laravel::resolve::<Panel>().await?;
    // El mismo candado que aprobar, publicar y activar: la versión no cambia entre la revisión y el cambio...
    let _cambio = panel.cambio.lock().await;
    let v = panel.actual().v;
    let Some(intervencion) = Intervencion::find(id).await? else {
        return Err(laravel::abort(404));
    };
    let decision = Decision::find(intervencion.decision_id).await?;
    if decision.is_none_or(|d| d.version != v) {
        return Err(laravel::abort(404));
    }

    let de = intervencion.estado;
    let a = EstadoIntervencion::de(&avance.a);
    let Some((a, quien)) = a.and_then(|a| Some((a, de.quien_pasa_a(a)?))) else {
        invalid!(a => format!("No se puede pasar de {} a {}.", de.clave(), avance.a));
    };
    if quien != user.rol {
        return Err(laravel::abort(403));
    }
    let nota = avance.nota.filter(|n| !n.trim().is_empty());
    if a == EstadoIntervencion::Verificada && nota.is_none() {
        invalid!(nota => "Escribe qué se verificó en campo.");
    }

    db::transaction(async |_| {
        let cambiadas = update!(Intervencion::query().filter(Intervencion::id.eq(id) & Intervencion::estado.eq(de)) {
            estado: a,
        })
        .await?;
        if cambiadas == 0 {
            invalid!(a => "La intervención ya cambió de estado. Recarga la página.");
        }
        create!(IntervencionEvento {
            intervencion_id: id,
            de: Some(de),
            a,
            nota: nota.clone(),
            user_id: Some(user.id),
            created_at: laravel::now(),
        })
        .await?;
        // Cancelar retira sus boletines (S9); avanzar y verificar no llaman al modelo...
        if a == EstadoIntervencion::Cancelada {
            update!(Boletin::query().filter(
                Boletin::decision_id.eq(intervencion.decision_id)
                    & Boletin::zona.eq(intervencion.zona.clone())
                    & Boletin::estado.is_in([EstadoBoletin::Borrador, EstadoBoletin::Publicado])
            ) {
                estado: EstadoBoletin::Retirado,
            })
            .await?;
        }
        Ok(())
    })
    .await?;

    Ok(Json(json!({ "id": intervencion.id, "zona": intervencion.zona, "medida": intervencion.medida, "estado": a })).into_response())
}
