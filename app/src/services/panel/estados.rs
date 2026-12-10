//! Estado de la intervención de cada zona en `/api/panel` (S10.9).

use std::collections::BTreeMap;

use serde_json::{Value, json};

use crate::models::EstadoIntervencion;

/// Pone `zonas[id].estado` en las zonas cuya última intervención no está cancelada.
/// Solo inserta `aprobada`, `en_ejecucion` o `verificada`: nada de montos, notas ni decisiones,
/// porque la vista pública también pasa por aquí.
pub fn agregar_estados(vista: &mut Value, ultimas: &BTreeMap<String, EstadoIntervencion>) {
    let Some(zonas) = vista["zonas"].as_object_mut() else {
        return;
    };
    for (zona, estado) in ultimas {
        let visible = match estado {
            EstadoIntervencion::Aprobada => "aprobada",
            EstadoIntervencion::EnEjecucion => "en_ejecucion",
            EstadoIntervencion::Verificada => "verificada",
            EstadoIntervencion::Cancelada => continue,
        };
        if let Some(z) = zonas.get_mut(zona).and_then(Value::as_object_mut) {
            z.insert("estado".to_owned(), json!(visible));
        }
    }
}
