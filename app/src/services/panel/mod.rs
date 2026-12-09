mod armado;

use serde_json::{Map, Value, json};

use crate::config::panel::PanelConfig;
use crate::models::Rol;

pub use armado::{Rutas, armar};

/// Datos del panel calculados una vez al arrancar, con la vista de cada rol ya recortada.
pub struct Panel {
    planeacion: Value,
    campo: Value,
    publico: Value,
}

const CLAVES_CAMPO: [&str; 9] = ["vb", "base", "inm", "od", "op", "zonas", "fil", "umbrales", "fichas"];
const CAMPOS_INMUEBLE_CAMPO: [&str; 15] = [
    "id", "x", "y", "n", "p", "pr", "z", "t", "b", "l", "v", "q", "dir", "me", "mo",
];
const CLAVES_PUBLICO: [&str; 8] = ["vb", "base", "zonas", "barrios", "fichas", "pca", "fil", "umbrales"];
const CAMPOS_ZONA_PUBLICO: [&str; 14] = [
    "nom", "tipo", "loc", "bar", "umbral", "est", "alta", "media", "cauce", "cx", "cy", "pca", "coro", "inm",
];
/// Grupos con menos viviendas que esto se ocultan en la vista pública (Ley 1581)...
const MINIMO_PUBLICO: u64 = 5;

impl Panel {
    pub fn cargar(config: &PanelConfig) -> laravel::Result<Self> {
        let rutas = Rutas {
            datos: config.datos.as_ref(),
            clima: config.clima.as_ref(),
            osm: config.osm.as_ref(),
        };
        let completo =
            armar(&rutas).map_err(|e| laravel::Error::msg(format!("no se pudieron armar los datos del panel: {e}")))?;

        Ok(Self::desde(completo))
    }

    pub fn desde(completo: Value) -> Self {
        Self {
            campo: vista_campo(&completo),
            publico: vista_publico(&completo),
            planeacion: completo,
        }
    }

    pub fn vista(&self, rol: Rol) -> &Value {
        match rol {
            Rol::Planeacion => &self.planeacion,
            Rol::Campo => &self.campo,
            Rol::Publico => &self.publico,
        }
    }
}

fn vista_campo(completo: &Value) -> Value {
    let mut vista = solo(completo, &CLAVES_CAMPO);
    if let Some(inm) = vista["inm"].as_array_mut() {
        for i in inm {
            *i = solo(i, &CAMPOS_INMUEBLE_CAMPO);
        }
    }
    vista
}

fn vista_publico(completo: &Value) -> Value {
    let mut vista = solo(completo, &CLAVES_PUBLICO);
    if let Some(zonas) = vista["zonas"].as_object_mut() {
        for z in zonas.values_mut() {
            *z = solo(z, &CAMPOS_ZONA_PUBLICO);
        }
    }
    if let Some(barrios) = vista["barrios"].as_array_mut() {
        for b in barrios {
            if b["n"].as_u64().is_some_and(|n| n < MINIMO_PUBLICO) {
                b["n"] = json!(null);
                b["pca"] = json!(null);
            }
        }
    }
    vista
}

fn solo(objeto: &Value, claves: &[&str]) -> Value {
    let Some(objeto) = objeto.as_object() else {
        return Value::Null;
    };
    Value::Object(
        claves
            .iter()
            .filter_map(|&k| Some((k.to_owned(), objeto.get(k)?.clone())))
            .collect::<Map<_, _>>(),
    )
}
