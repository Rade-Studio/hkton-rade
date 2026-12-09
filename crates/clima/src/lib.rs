//! Condición de hoy por zona con Open-Meteo y NASA POWER.
//!
//! La biblioteca no consulta la red: recibe las respuestas JSON (las consulta la app o el CLI)
//! y devuelve, por zona, un nivel con sus motivos, su fuente y los próximos días.
//! No modifica el puntaje de riesgo ni el plan.

pub mod condicion;
pub mod escenario;
pub mod fuentes;
pub mod lectura;

pub use condicion::{CondicionZona, Dia, Mes, Motivo, Nivel, Parametros, evaluar, temporada};
pub use fuentes::{Encendidas, Fuente, IdFuente, catalogo};
pub use lectura::{
    Punto, SerieNasa, SerieOpenMeteo, leer_nasa_climatologia, leer_nasa_diario, leer_open_meteo,
};

use serde::Serialize;

/// Centro de cada zona (inundación, ladera o incendio) (promedio de los vértices de su polígono de amenaza media).
pub fn puntos(datos: &riesgo::Datos) -> Vec<Punto> {
    datos
        .zonas
        .values()
        .filter_map(|z| {
            let amenaza = match z.tipo_amenaza.as_str() {
                "deslizamiento" => "ladera",
                "incendio_forestal" => "incendio",
                _ => "inundacion",
            };
            let anillo = z.poligono_media.as_ref()?;
            let n = anillo.len() as f64;
            Some(Punto {
                id_zona: z.id_zona.clone(),
                nombre_zona: z.nombre_zona.clone(),
                amenaza,
                lon: anillo.iter().map(|c| c.0).sum::<f64>() / n,
                lat: anillo.iter().map(|c| c.1).sum::<f64>() / n,
                umbral_lluvia_mm_h: z.umbral_lluvia_mm_h,
            })
        })
        .collect()
}

/// Centro del territorio: NASA POWER tiene una sola celda para toda la ciudad.
pub fn centro(puntos: &[Punto]) -> (f64, f64) {
    let n = puntos.len().max(1) as f64;
    (
        puntos.iter().map(|p| p.lat).sum::<f64>() / n,
        puntos.iter().map(|p| p.lon).sum::<f64>() / n,
    )
}

/// Lo que se guarda y se muestra: fuentes (con su estado) y condición por zona.
#[derive(Debug, Clone, Serialize)]
pub struct Condicion {
    pub generado_en: String,
    pub fuentes: Vec<Fuente>,
    pub zonas: Vec<CondicionZona>,
    /// Entrada «API» del simulador de escenarios: el clima de cada zona según las APIs.
    pub entrada_api: std::collections::BTreeMap<String, escenario::Clima>,
    /// Entradas «Historial guardado» y «Pronóstico 72 h»: la serie por hora de Open-Meteo por zona.
    pub serie_api: Option<escenario::SerieApi>,
    /// Lluvia normal de cada mes (NASA POWER desde 1981): temporada seca, de transición o de lluvias.
    pub temporada: Vec<Mes>,
    pub parametros: Parametros,
}
