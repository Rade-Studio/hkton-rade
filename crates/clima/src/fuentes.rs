//! Catálogo de fuentes de datos: qué aporta cada una, en palabras simples, y cómo citarla.

use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum IdFuente {
    Sample,
    OpenMeteo,
    NasaPower,
}

/// Qué fuentes externas están encendidas. El sample del reto siempre está encendido.
#[derive(Debug, Clone, Copy)]
pub struct Encendidas {
    pub open_meteo: bool,
    pub nasa_power: bool,
}

impl Default for Encendidas {
    fn default() -> Self {
        Self {
            open_meteo: true,
            nasa_power: true,
        }
    }
}

impl Encendidas {
    pub fn esta(&self, f: IdFuente) -> bool {
        match f {
            IdFuente::Sample => true,
            IdFuente::OpenMeteo => self.open_meteo,
            IdFuente::NasaPower => self.nasa_power,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct Fuente {
    pub id: IdFuente,
    pub nombre: &'static str,
    /// Una frase para un funcionario: qué datos trae.
    pub aporta: &'static str,
    pub usado_en: &'static str,
    pub frecuencia: &'static str,
    pub detalle: &'static str,
    pub licencia: &'static str,
    pub cita: &'static str,
    pub documentacion: &'static str,
    /// El sample no se puede apagar.
    pub se_puede_apagar: bool,
    pub encendida: bool,
    /// Hora de la última consulta (ISO 8601) o `None` si no se consultó.
    pub ultima_consulta: Option<String>,
    /// `ok`, `apagada` o el error de la última consulta.
    pub estado: String,
}

pub fn catalogo(encendidas: Encendidas) -> Vec<Fuente> {
    let estado = |on: bool| if on { "ok" } else { "apagada" }.to_string();
    vec![
        Fuente {
            id: IdFuente::Sample,
            nombre: "Datos del reto",
            aporta: "Inmuebles, hogares, zonas de amenaza, emergencias pasadas y lluvia de septiembre de 2026.",
            usado_en: "Puntaje de riesgo, plan por zona y alertas de demostración.",
            frecuencia: "Se cargan una vez (archivos entregados por el organizador).",
            detalle: "Datos sintéticos: no representan un mapa oficial.",
            licencia: "Uso académico del hackatón.",
            cita: "Hackatón Territorios Inteligentes, sample_datos_reto_prevencion.",
            documentacion: "docs/sample_datos_reto_prevencion/README.md",
            se_puede_apagar: false,
            encendida: true,
            ultima_consulta: None,
            estado: "ok".into(),
        },
        Fuente {
            id: IdFuente::OpenMeteo,
            nombre: "Open-Meteo · pronóstico del tiempo",
            aporta: "Lluvia hora a hora, humedad del suelo, temperatura, humedad del aire y viento: lo que pasó en los últimos días y lo que se espera los próximos 7.",
            usado_en: "Inundación anticipada, ladera saturada y condición de incendio.",
            frecuencia: "Se actualiza cada hora.",
            detalle: "Un dato por sector de unos 10 km: describe el sector, no cada calle.",
            licencia: "CC BY 4.0. Gratis para uso no comercial; una entidad pública puede instalarlo en su propio servidor (código abierto).",
            cita: "Zippenfenig, P. (2023). Open-Meteo.com Weather API. https://open-meteo.com",
            documentacion: "https://open-meteo.com/en/docs",
            se_puede_apagar: true,
            encendida: encendidas.open_meteo,
            ultima_consulta: None,
            estado: estado(encendidas.open_meteo),
        },
        Fuente {
            id: IdFuente::NasaPower,
            nombre: "NASA POWER · clima medido por satélite",
            aporta: "Lluvia y humedad del suelo medidas por satélite en los últimos días, y la lluvia normal de cada mes desde 1981.",
            usado_en: "Calendario de lluvias del plan, comparar el mes con lo normal (incendio) y confirmar la humedad del suelo (ladera).",
            frecuencia: "Diaria, con 2 a 5 días de retraso.",
            detalle: "Un solo dato para toda la ciudad (celda de unos 50 km).",
            licencia: "Datos públicos de la NASA; se debe citar la fuente.",
            cita: "NASA Langley Research Center, POWER Project, Prediction Of Worldwide Energy Resources. https://power.larc.nasa.gov",
            documentacion: "https://power.larc.nasa.gov/docs/services/api/",
            se_puede_apagar: true,
            encendida: encendidas.nasa_power,
            ultima_consulta: None,
            estado: estado(encendidas.nasa_power),
        },
    ]
}
