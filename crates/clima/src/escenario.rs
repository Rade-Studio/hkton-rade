//! Simulador «¿qué pasaría si?»: la misma regla con distinta entrada.
//!
//! La entrada puede venir de las estaciones propias (lluvia cargada en «Cargar datos»), de la serie
//! por hora de Open-Meteo (historial guardado y pronóstico de 72 h, con NASA POWER para el mes seco)
//! o escribirse a mano. El resultado dice, por zona, si se alerta,
//! a cuántos inmuebles y personas afecta y cuántos hogares recibirían mensaje.

use crate::condicion::{
    Nivel, Parametros, lluvia_del_mes, nivel_fuego, regla_inundacion, regla_ladera,
};
use crate::lectura::{Error, Punto, SerieNasa, SerieOpenMeteo};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::Path;

/// Clima de entrada para una zona. Lo que falta queda en `None`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Clima {
    /// Mayor lluvia en una hora (mm).
    pub lluvia_1h: f64,
    /// Lluvia en 24 h (mm).
    pub lluvia_24h: f64,
    /// Lluvia de los 3 días anteriores (mm).
    pub lluvia_72h_pasada: f64,
    /// Humedad del suelo (m³/m³).
    pub suelo: Option<f64>,
    pub tmax: Option<f64>,
    pub hr_min: Option<f64>,
    /// km/h.
    pub viento: Option<f64>,
    pub dias_secos: u32,
    /// Mes más seco de lo normal (NASA POWER); `None` si no se sabe.
    pub mes_seco: Option<bool>,
}

/// Inmuebles, personas y hogares de una zona (del modelo de riesgo).
#[derive(Debug, Clone, Default, Serialize)]
pub struct Expuestos {
    pub inmuebles: usize,
    pub personas: u32,
    pub criticos: usize,
    pub hogares: usize,
    /// Hogares que aceptaron notificaciones (Ley 1581).
    pub hogares_con_consentimiento: usize,
}

#[derive(Debug, Clone, Serialize)]
pub struct ResultadoZona {
    pub id_zona: String,
    pub nombre_zona: String,
    pub amenaza: &'static str,
    pub nivel: Nivel,
    pub etiqueta: String,
    /// Por qué, en una frase con el dato y el umbral.
    pub motivo: String,
    pub expuestos: Expuestos,
    /// En alerta: mensaje a cada hogar con consentimiento. En atención: solo la alerta general por zona.
    pub hogares_con_mensaje: usize,
    pub alerta_general: bool,
    pub clima: Clima,
}

pub fn expuestos(
    datos: &riesgo::Datos,
    resultados: &[riesgo::Resultado],
) -> BTreeMap<String, Expuestos> {
    let mut e: BTreeMap<String, Expuestos> = BTreeMap::new();
    let zona_de: BTreeMap<&str, &str> = datos
        .inmuebles
        .iter()
        .map(|i| (i.id_inmueble.as_str(), i.id_zona.as_str()))
        .collect();
    for r in resultados {
        let z = e.entry(r.id_zona.clone()).or_default();
        z.inmuebles += 1;
        z.personas += r.personas;
        z.criticos += usize::from(r.nivel == "critico");
    }
    for h in &datos.hogares {
        if let Some(z) = zona_de
            .get(h.id_inmueble.as_str())
            .and_then(|z| e.get_mut(*z))
        {
            z.hogares += 1;
            z.hogares_con_consentimiento += usize::from(h.acepta_notificaciones);
        }
    }
    e
}

/// Umbral de lluvia en una hora por zona (del GeoJSON); las zonas de incendio no tienen.
pub fn umbrales(datos: &riesgo::Datos) -> BTreeMap<String, f64> {
    datos
        .zonas
        .values()
        .filter_map(|z| Some((z.id_zona.clone(), z.umbral_lluvia_mm_h?)))
        .collect()
}

fn evaluar_zona(
    punto: &Punto,
    umbral: Option<f64>,
    c: &Clima,
    p: &Parametros,
) -> (Nivel, String, String) {
    match punto.amenaza {
        "inundacion" => {
            let Some(u) = umbral else {
                return (
                    Nivel::SinDatos,
                    "Sin datos".into(),
                    "La zona no tiene umbral de lluvia.".into(),
                );
            };
            let nivel = regla_inundacion(c.lluvia_1h, u, p);
            let motivo = format!(
                "Lluvia de {:.0} mm en una hora; esta zona se desborda desde {u:.0} mm/h",
                c.lluvia_1h
            );
            (nivel, etiqueta(nivel), motivo)
        }
        "ladera" => {
            let r = regla_ladera(c.lluvia_24h, c.lluvia_72h_pasada, c.suelo, p);
            let suelo = c
                .suelo
                .map(|v| format!(", suelo al {:.0} %", v * 100.0))
                .unwrap_or_default();
            let motivo = format!(
                "{:.0} mm en 24 h y {:.0} mm en los 3 días anteriores{suelo}; la ladera se alerta desde {:.0} mm en 24 h",
                c.lluvia_24h, c.lluvia_72h_pasada, p.ladera_lluvia_24h_alerta
            );
            (r.nivel, etiqueta(r.nivel), motivo)
        }
        _ => {
            if c.tmax.is_none() && c.hr_min.is_none() && c.viento.is_none() {
                return (
                    Nivel::SinDatos,
                    "Sin datos".into(),
                    "La entrada no trae temperatura, humedad ni viento.".into(),
                );
            }
            // Texto corto del lienzo (S5): «temperatura 35 °C, …, mes más seco de lo normal».
            let r = |v: Option<f64>| v.map_or(0.0, f64::round);
            let cond = [
                (
                    c.tmax.is_some_and(|v| v >= p.incendio_tmax),
                    format!("temperatura {} °C", r(c.tmax)),
                ),
                (
                    c.hr_min.is_some_and(|v| v <= p.incendio_hr_min),
                    format!("humedad del aire {} %", r(c.hr_min)),
                ),
                (
                    c.viento.is_some_and(|v| v >= p.incendio_viento),
                    format!("viento {} km/h", r(c.viento)),
                ),
                (
                    c.dias_secos >= p.incendio_dias_secos,
                    format!("{} días sin lluvia", c.dias_secos),
                ),
                (
                    c.mes_seco == Some(true),
                    "mes más seco de lo normal".to_string(),
                ),
            ];
            let cumplen: Vec<&str> = cond.iter().filter(|x| x.0).map(|x| x.1.as_str()).collect();
            let pts = cumplen.len() as u32;
            let (nivel, etq) = nivel_fuego(pts);
            let motivo = if cumplen.is_empty() {
                format!("Se cumplen {pts} de 5 condiciones de incendio")
            } else {
                format!(
                    "Se cumplen {pts} de 5 condiciones de incendio: {}",
                    cumplen.join(", ")
                )
            };
            (nivel, etq.into(), motivo)
        }
    }
}

fn etiqueta(n: Nivel) -> String {
    match n {
        Nivel::SinDatos => "Sin datos",
        Nivel::Normal => "Normal",
        Nivel::Atencion => "Atención",
        Nivel::Alerta => "Alerta",
    }
    .into()
}

/// Corre el escenario: misma regla para cualquier entrada. Las zonas sin clima de entrada se omiten.
pub fn simular(
    puntos: &[Punto],
    umbrales: &BTreeMap<String, f64>,
    clima: &BTreeMap<String, Clima>,
    expuestos: &BTreeMap<String, Expuestos>,
    p: &Parametros,
) -> Vec<ResultadoZona> {
    puntos
        .iter()
        .filter_map(|punto| {
            let c = clima.get(&punto.id_zona)?;
            let (nivel, etiqueta, motivo) =
                evaluar_zona(punto, umbrales.get(&punto.id_zona).copied(), c, p);
            let ex = expuestos.get(&punto.id_zona).cloned().unwrap_or_default();
            Some(ResultadoZona {
                id_zona: punto.id_zona.clone(),
                nombre_zona: punto.nombre_zona.clone(),
                amenaza: punto.amenaza,
                nivel,
                etiqueta,
                motivo,
                hogares_con_mensaje: if nivel == Nivel::Alerta {
                    ex.hogares_con_consentimiento
                } else {
                    0
                },
                alerta_general: nivel >= Nivel::Atencion,
                expuestos: ex,
                clima: c.clone(),
            })
        })
        .collect()
}

// ---------------------------------------------------------------- entradas

#[derive(Debug, serde::Deserialize)]
struct Estacion {
    id_estacion: String,
    zonas_cubiertas: String,
}

#[derive(Debug, serde::Deserialize)]
struct Lectura {
    id_estacion: String,
    fecha_hora: String,
    lluvia_mm: f64,
}

/// Entrada «Archivo»: lluvia de las estaciones del reto a una hora dada (`2026-09-20 13:00`).
/// El archivo no trae temperatura, humedad ni viento: las zonas de incendio quedan «Sin datos».
pub fn clima_archivo(dir: &Path, hora: &str) -> Result<BTreeMap<String, Clima>, Error> {
    let estaciones: Vec<Estacion> = csv::Reader::from_path(dir.join("estaciones_lluvia.csv"))?
        .deserialize()
        .collect::<Result<_, _>>()?;
    let lecturas: Vec<Lectura> = csv::Reader::from_path(dir.join("lluvia_horaria_sep2026.csv"))?
        .deserialize()
        .collect::<Result<_, _>>()?;
    let mut por_estacion: BTreeMap<&str, Vec<&Lectura>> = BTreeMap::new();
    for l in &lecturas {
        por_estacion
            .entry(l.id_estacion.as_str())
            .or_default()
            .push(l);
    }
    let mut r = BTreeMap::new();
    for e in &estaciones {
        let serie = por_estacion
            .get(e.id_estacion.as_str())
            .ok_or_else(|| format!("{} sin lecturas", e.id_estacion))?;
        let i = serie
            .iter()
            .position(|l| l.fecha_hora == hora)
            .ok_or_else(|| format!("la hora {hora} no está en el archivo"))?;
        let suma = |desde: usize, hasta: usize| {
            serie[desde..=hasta]
                .iter()
                .map(|l| l.lluvia_mm)
                .sum::<f64>()
        };
        let c = Clima {
            lluvia_1h: serie[i].lluvia_mm,
            lluvia_24h: suma(i.saturating_sub(23), i),
            lluvia_72h_pasada: if i >= 24 {
                suma(i.saturating_sub(95), i - 24)
            } else {
                0.0
            },
            ..Clima::default()
        };
        for z in e.zonas_cubiertas.split(',').map(str::trim) {
            r.insert(z.to_string(), c.clone());
        }
    }
    Ok(r)
}

/// Resumen de la serie de Open-Meteo desde la hora actual:
/// (lluvia de las 72 h pasadas, mayor lluvia en 24 h de las próximas 72 h, mayor lluvia en una hora
/// de las próximas 24 h, mayor humedad del suelo de las próximas 72 h).
pub fn resumen_open_meteo(s: &SerieOpenMeteo) -> Option<(f64, f64, f64, Option<f64>)> {
    let i = s.indice_ahora()?;
    // Si la API dejó de enviar una variable, la serie llega vacía o corta: nunca cortar fuera de rango.
    if i >= s.lluvia_h.len() {
        return None;
    }
    let fin = (i + 72).min(s.lluvia_h.len() - 1);
    let suma = |a: usize, b: usize| s.lluvia_h[a..=b].iter().flatten().sum::<f64>();
    let pasada = suma(i.saturating_sub(71), i);
    let proxima24 = (i + 1..=fin.saturating_sub(23))
        .map(|a| suma(a, a + 23))
        .fold(0.0, f64::max);
    let max1h = s.lluvia_h[(i + 1).min(fin)..=(i + 24).min(fin)]
        .iter()
        .flatten()
        .copied()
        .fold(0.0, f64::max);
    let suelo = s
        .suelo_h
        .get(i..=fin.min(s.suelo_h.len().saturating_sub(1)))
        .and_then(|v| v.iter().flatten().copied().reduce(f64::max));
    Some((pasada, proxima24, max1h, suelo))
}

/// Entrada «API»: lo que dicen Open-Meteo (próximas horas y hoy) y NASA POWER (mes seco) para una zona.
pub fn clima_api(s: &SerieOpenMeteo, mes_seco: Option<bool>, p: &Parametros) -> Option<Clima> {
    let (pasada, proxima24, max1h, suelo) = resumen_open_meteo(s)?;
    let h = s.indice_hoy()?;
    let secos = s
        .lluvia_d
        .get(..=h)?
        .iter()
        .rev()
        .take_while(|v| v.is_some_and(|x| x < p.incendio_lluvia_dia_seco))
        .count() as u32;
    Some(Clima {
        lluvia_1h: max1h,
        lluvia_24h: proxima24,
        lluvia_72h_pasada: pasada,
        suelo,
        tmax: s.tmax_d.get(h).copied().flatten(),
        hr_min: s.hrmin_d.get(h).copied().flatten(),
        viento: s.viento_max_d.get(h).copied().flatten(),
        dias_secos: secos,
        mes_seco,
    })
}

/// Mes más seco de lo normal según NASA POWER (lluvia de 30 días contra el promedio desde 1981).
pub fn mes_seco(nasa: &SerieNasa, clima: &[f64; 12], p: &Parametros) -> Option<bool> {
    let (llovio, normal, _) = lluvia_del_mes(nasa, clima)?;
    Some(normal > 0.0 && llovio < p.incendio_deficit * normal)
}

// ------------------------------------------------- serie por hora (historial y pronóstico)

/// Serie de Open-Meteo de una zona: por hora (lluvia y suelo) y por día.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct SerieZona {
    pub lluvia: Vec<Option<f64>>,
    pub suelo: Vec<Option<f64>>,
    pub lluvia_dia: Vec<Option<f64>>,
    pub tmax: Vec<Option<f64>>,
    pub hr_min: Vec<Option<f64>>,
    /// km/h, máximo del día.
    pub viento: Vec<Option<f64>>,
}

/// Entradas «Historial guardado» (horas antes de `ahora`) y «Pronóstico 72 h» (desde `ahora`):
/// toda la ventana consultada a Open-Meteo, hora a hora, para reproducirla con la misma regla.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct SerieApi {
    /// Horas locales (`2026-12-09T11:00`), comunes a todas las zonas.
    pub horas: Vec<String>,
    /// Índice de la hora actual en `horas`.
    pub ahora: usize,
    pub dias: Vec<String>,
    /// Mes más seco de lo normal (NASA POWER); `None` si NASA está apagada o falló.
    pub mes_seco: Option<bool>,
    pub zonas: BTreeMap<String, SerieZona>,
}

impl SerieApi {
    /// Une las series de Open-Meteo (una por punto, en el mismo orden) en una sola.
    pub fn desde(
        series: &[SerieOpenMeteo],
        puntos: &[Punto],
        mes_seco: Option<bool>,
    ) -> Option<Self> {
        let primera = series.first()?;
        Some(SerieApi {
            horas: primera.horas.clone(),
            ahora: primera.indice_ahora()?,
            dias: primera.dias.clone(),
            mes_seco,
            zonas: series
                .iter()
                .zip(puntos)
                .map(|(s, p)| {
                    (
                        p.id_zona.clone(),
                        SerieZona {
                            lluvia: s.lluvia_h.clone(),
                            suelo: s.suelo_h.clone(),
                            lluvia_dia: s.lluvia_d.clone(),
                            tmax: s.tmax_d.clone(),
                            hr_min: s.hrmin_d.clone(),
                            viento: s.viento_max_d.clone(),
                        },
                    )
                })
                .collect(),
        })
    }

    /// Clima de una zona en la hora `t`, con las mismas ventanas que las estaciones:
    /// lluvia de la hora, de las 24 h que terminan en `t` y de las 72 h anteriores a esas;
    /// suelo de la hora; temperatura, humedad y viento del día; días secos hasta ese día.
    pub fn clima(&self, zona: &str, t: usize, p: &Parametros) -> Option<Clima> {
        let z = self.zonas.get(zona)?;
        let hora = self.horas.get(t)?;
        let suma = |a: usize, b: usize| {
            z.lluvia
                .get(a..=b.min(z.lluvia.len().saturating_sub(1)))
                .map(|v| v.iter().flatten().sum::<f64>())
                .unwrap_or(0.0)
        };
        let d = self.dias.iter().position(|d| hora.starts_with(d.as_str()));
        let dia = |v: &Vec<Option<f64>>| d.and_then(|d| v.get(d).copied().flatten());
        let secos = d
            .and_then(|d| z.lluvia_dia.get(..=d))
            .map(|v| {
                v.iter()
                    .rev()
                    .take_while(|x| x.is_some_and(|x| x < p.incendio_lluvia_dia_seco))
                    .count() as u32
            })
            .unwrap_or(0);
        Some(Clima {
            lluvia_1h: z.lluvia.get(t).copied().flatten().unwrap_or(0.0),
            lluvia_24h: suma(t.saturating_sub(23), t),
            lluvia_72h_pasada: if t >= 24 {
                suma(t.saturating_sub(95), t - 24)
            } else {
                0.0
            },
            suelo: z.suelo.get(t).copied().flatten(),
            tmax: dia(&z.tmax),
            hr_min: dia(&z.hr_min),
            viento: dia(&z.viento),
            dias_secos: secos,
            mes_seco: self.mes_seco,
        })
    }
}
