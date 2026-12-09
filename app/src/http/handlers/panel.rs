use laravel::auth::Auth;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde::{Deserialize, Serialize};

use crate::models::{Rol, User};

/// Pestañas del lienzo aprobado; cualquier otra ruta es 404.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Seccion {
    Mapa,
    Plan,
    Condicion,
    Escenarios,
    Cargar,
    Calidad,
    Fuentes,
    Visitas,
    Publico,
    Familia,
}

impl Seccion {
    fn inicial(rol: Rol) -> Self {
        match rol {
            Rol::Planeacion => Seccion::Mapa,
            Rol::Campo => Seccion::Visitas,
            Rol::Publico => Seccion::Publico,
        }
    }
}

pub async fn show(auth: Auth<User>, Params(seccion): Params<Option<Seccion>>) -> laravel::Result<Page> {
    let seccion = match seccion {
        Some(seccion) => seccion,
        None => Seccion::inicial(Rol::de(auth.user().await?.as_ref())),
    };

    Ok(inertia::render("Panel", props! { seccion }))
}
