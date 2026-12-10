//! Base de guías verificadas (reto 2, sección 5; ia-boletin S2). El archivo va dentro del binario:
//! una prueba lo lee entero, así que uno inválido falla en las pruebas y no al atender una petición.
//! Solo salen las guías con `revisado_por` lleno, que llena una persona.

use std::sync::LazyLock;

use serde::{Deserialize, Serialize};

const ARCHIVO: &str = include_str!("../../data/guias.json");

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Guia {
    pub id: String,
    pub amenaza: String,
    pub texto: String,
    pub fuente: String,
    pub url: String,
    pub consultado: String,
    pub cita: String,
    pub leida_en_la_pagina: bool,
    pub revisado_por: Option<String>,
}

#[derive(Deserialize)]
struct Archivo {
    guias: Vec<Guia>,
}

static REVISADAS: LazyLock<Vec<Guia>> = LazyLock::new(|| revisadas(ARCHIVO).expect("app/data/guias.json no es válido"));

/// Las guías revisadas de un archivo con la forma de `guias.json`.
pub fn revisadas(archivo: &str) -> Result<Vec<Guia>, String> {
    let archivo: Archivo = serde_json::from_str(archivo).map_err(|e| e.to_string())?;
    Ok(archivo
        .guias
        .into_iter()
        .filter(|g| g.revisado_por.as_deref().is_some_and(|r| !r.trim().is_empty()))
        .collect())
}

static IDS: LazyLock<Vec<String>> = LazyLock::new(|| {
    let archivo: serde_json::Value = serde_json::from_str(ARCHIVO).expect("app/data/guias.json no es válido");
    archivo["guias"].as_array().into_iter().flatten().filter_map(|g| g["id"].as_str().map(str::to_owned)).collect()
});

/// Los ids de todas las guías del archivo, revisadas o no: ninguno puede ir dentro de un texto.
pub fn ids() -> &'static [String] {
    &IDS
}

/// Todas las guías revisadas.
pub fn todas() -> &'static [Guia] {
    &REVISADAS
}

/// Las revisadas que valen para una zona con esa amenaza: las suyas y las `general`, en el orden del archivo.
pub fn para(amenaza: &str) -> Vec<&'static Guia> {
    let amenaza = clave(amenaza);
    todas().iter().filter(|g| g.amenaza == amenaza || g.amenaza == "general").collect()
}

/// Si hay al menos una guía revisada de la amenaza misma (sin contar las `general`).
pub fn hay_de(amenaza: &str) -> bool {
    let amenaza = clave(amenaza);
    todas().iter().any(|g| g.amenaza == amenaza)
}

/// El tipo de zona del motor (`incendio_forestal`) con el nombre de amenaza de las guías (`incendio`).
pub fn clave(tipo: &str) -> &str {
    match tipo {
        "incendio_forestal" => "incendio",
        otro => otro,
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn el_archivo_real_tiene_al_menos_seis_revisadas_por_amenaza() {
        let guias = revisadas(ARCHIVO).expect("guias.json debe ser válido");
        for amenaza in ["inundacion", "deslizamiento", "incendio", "general"] {
            let n = guias.iter().filter(|g| g.amenaza == amenaza).count();
            assert!(n >= 6, "{amenaza} tiene {n} guías revisadas");
        }
        for g in &guias {
            assert!(!g.id.chars().any(|c| c.is_ascii_digit()), "el id {} tiene dígitos", g.id);
            assert!(g.texto.chars().count() <= 140, "{} pasa de 140 caracteres", g.id);
            assert!(!g.fuente.is_empty() && g.url.starts_with("http"), "{} sin fuente", g.id);
        }
    }

    #[test]
    fn ninguna_guia_sin_revisar_sale() {
        let archivo = r#"{"guias":[
            {"id":"a-revisada","amenaza":"inundacion","texto":"t","fuente":"f","url":"https://x","consultado":"c","cita":"c","leida_en_la_pagina":true,"revisado_por":"alguien"},
            {"id":"a-nula","amenaza":"inundacion","texto":"t","fuente":"f","url":"https://x","consultado":"c","cita":"c","leida_en_la_pagina":true,"revisado_por":null},
            {"id":"a-vacia","amenaza":"general","texto":"t","fuente":"f","url":"https://x","consultado":"c","cita":"c","leida_en_la_pagina":false,"revisado_por":"  "}
        ]}"#;
        let ids: Vec<String> = revisadas(archivo).unwrap().into_iter().map(|g| g.id).collect();
        assert_eq!(ids, ["a-revisada"]);

        let sin_revisar = serde_json::from_str::<serde_json::Value>(ARCHIVO).unwrap()["guias"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|g| g["revisado_por"].as_str().is_none_or(|r| r.trim().is_empty()))
            .map(|g| g["id"].as_str().unwrap().to_owned())
            .collect::<Vec<_>>();
        assert!(!sin_revisar.is_empty());
        for amenaza in ["inundacion", "deslizamiento", "incendio_forestal", "general"] {
            assert!(para(amenaza).iter().all(|g| !sin_revisar.contains(&g.id)));
        }
    }

    #[test]
    fn una_zona_recibe_su_amenaza_y_las_generales() {
        let guias = para("incendio_forestal");
        assert!(guias.iter().any(|g| g.amenaza == "incendio"));
        assert!(guias.iter().any(|g| g.amenaza == "general"));
        assert!(guias.iter().all(|g| g.amenaza == "incendio" || g.amenaza == "general"));
        assert!(hay_de("deslizamiento"));
        assert!(!hay_de("sequia"));
    }

    #[test]
    fn un_archivo_invalido_falla() {
        assert!(revisadas(r#"{"guias":[{"id":"x"}]}"#).is_err());
    }
}
