//! Escenarios «¿qué pasaría si?»: la regla de `clima::escenario::simular` hora a hora para las
//! entradas Estaciones propias, Historial guardado y Pronóstico 72 h, o con un clima escrito a mano.
//! La app solo elige la entrada y la ventana; la regla es la del motor.

use std::collections::BTreeMap;

use clima::escenario::{self, Clima, Expuestos, ResultadoZona, SerieApi};
use clima::{Nivel, Parametros, Punto};
use laravel::config::Section;
use laravel::container::singleton;
use laravel::prelude::*;
use serde::{Deserialize, Serialize};

use crate::config::panel::PanelConfig;
use crate::models::Rol;
use crate::services::panel::Panel;

/// Entrada que se reproduce hora a hora.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Entrada {
    /// Lluvia de las estaciones cargadas en «Cargar datos».
    Estaciones,
    /// Open-Meteo guardado, desde el inicio de la serie hasta la hora actual.
    Historial,
    /// Open-Meteo desde la hora actual hasta 72 h después.
    Pronostico,
}

/// Resultado de una zona en una hora: solo conteos, nunca hogares individuales (Ley 1581).
#[derive(Debug, Clone, Serialize)]
pub struct Fila {
    pub id_zona: String,
    pub nivel: Nivel,
    pub etiqueta: String,
    pub motivo: String,
    pub personas: u32,
    pub hogares_con_mensaje: usize,
    pub alerta_general: bool,
}

#[derive(Debug, Serialize)]
pub struct Serie {
    pub horas: Vec<String>,
    pub por_hora: Vec<Vec<Fila>>,
}

pub struct Escenarios {
    puntos: Vec<Punto>,
    umbrales: BTreeMap<String, f64>,
    expuestos: BTreeMap<String, Expuestos>,
    parametros: Parametros,
    horas_estaciones: Vec<String>,
    clima_estaciones: Vec<BTreeMap<String, Clima>>,
    serie: SerieApi,
}

const HORAS_PRONOSTICO: usize = 73;

#[singleton]
async fn escenarios(config: Section<PanelConfig>, panel: Inject<Panel>) -> laravel::Result<Escenarios> {
    Escenarios::cargar(&config, &panel)
        .map_err(|e| laravel::Error::msg(format!("no se pudieron preparar los escenarios: {e}")))
}

impl Escenarios {
    /// Las horas de las estaciones y la serie de Open-Meteo salen de los datos del panel ya armados.
    pub fn cargar(config: &PanelConfig, panel: &Panel) -> Result<Self, String> {
        let dir = config.ruta_datos();
        let (datos, _, resultados) = riesgo::calcular(&dir, &riesgo::Pesos::default()).map_err(|e| e.to_string())?;
        let completo = panel.vista(Rol::Planeacion);
        let horas_estaciones: Vec<String> =
            serde_json::from_value(completo["ll"]["H"].clone()).map_err(|e| e.to_string())?;
        let serie: SerieApi = serde_json::from_value(completo["cond"]["serie"].clone()).map_err(|e| e.to_string())?;
        let clima_estaciones = horas_estaciones
            .iter()
            .map(|h| escenario::clima_archivo(&dir, h))
            .collect::<Result<_, _>>()
            .map_err(|e| e.to_string())?;

        Ok(Self {
            puntos: clima::puntos(&datos),
            umbrales: escenario::umbrales(&datos),
            expuestos: escenario::expuestos(&datos, &resultados),
            parametros: clima::Parametros::default().con_eventos(&datos),
            horas_estaciones,
            clima_estaciones,
            serie,
        })
    }

    /// Resultado de cada hora de la entrada. Sin NASA POWER no se sabe si el mes es seco.
    pub fn serie(&self, entrada: Entrada, nasa_power: bool) -> Serie {
        if entrada == Entrada::Estaciones {
            return Serie {
                horas: self.horas_estaciones.clone(),
                por_hora: self.clima_estaciones.iter().map(|c| self.simular(c)).collect(),
            };
        }

        let s = &self.serie;
        let ventana = match entrada {
            Entrada::Historial => 0..s.ahora + 1,
            _ => s.ahora..(s.ahora + HORAS_PRONOSTICO).min(s.horas.len()),
        };
        let por_hora = ventana
            .clone()
            .map(|t| {
                let clima: BTreeMap<String, Clima> = s
                    .zonas
                    .keys()
                    .filter_map(|z| {
                        let mut c = s.clima(z, t, &self.parametros)?;
                        if !nasa_power {
                            c.mes_seco = None;
                        }
                        Some((z.clone(), c))
                    })
                    .collect();
                self.simular(&clima)
            })
            .collect();

        Serie {
            horas: s.horas[ventana].to_vec(),
            por_hora,
        }
    }

    /// «Lo escribo yo»: el mismo clima para una zona o, sin zona, para todas.
    pub fn manual(&self, zona: Option<&str>, clima: &Clima) -> Vec<Fila> {
        let climas = self
            .puntos
            .iter()
            .filter(|p| zona.is_none_or(|z| p.id_zona == z))
            .map(|p| (p.id_zona.clone(), clima.clone()))
            .collect();
        self.simular(&climas)
    }

    pub fn tiene_zona(&self, zona: &str) -> bool {
        self.puntos.iter().any(|p| p.id_zona == zona)
    }

    fn simular(&self, clima: &BTreeMap<String, Clima>) -> Vec<Fila> {
        escenario::simular(&self.puntos, &self.umbrales, clima, &self.expuestos, &self.parametros)
            .into_iter()
            .map(Fila::from)
            .collect()
    }
}

impl From<ResultadoZona> for Fila {
    fn from(r: ResultadoZona) -> Self {
        Self {
            id_zona: r.id_zona,
            nivel: r.nivel,
            etiqueta: r.etiqueta,
            motivo: r.motivo,
            personas: r.expuestos.personas,
            hogares_con_mensaje: r.hogares_con_mensaje,
            alerta_general: r.alerta_general,
        }
    }
}
