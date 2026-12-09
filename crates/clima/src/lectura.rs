//! Lectura de las respuestas JSON de Open-Meteo y NASA POWER (sin red: la app o el CLI las consultan).

use serde_json::Value;

pub type Error = Box<dyn std::error::Error + Send + Sync>;

/// Punto donde se consulta el clima: el centro de una zona de amenaza.
#[derive(Debug, Clone)]
pub struct Punto {
    pub id_zona: String,
    pub nombre_zona: String,
    /// `inundacion`, `ladera` (zonas de deslizamiento) o `incendio`.
    pub amenaza: &'static str,
    pub lat: f64,
    pub lon: f64,
    /// Lluvia en una hora desde la que la zona se desborda (GeoJSON); `None` en incendio.
    pub umbral_lluvia_mm_h: Option<f64>,
}

/// Variables horarias y diarias que pedimos a Open-Meteo.
pub const OM_HORARIAS: &str = "precipitation,soil_moisture_9_to_27cm";
pub const OM_DIARIAS: &str =
    "precipitation_sum,temperature_2m_max,relative_humidity_2m_min,wind_speed_10m_max";
pub const OM_DIAS_PASADOS: u32 = 30;
pub const OM_DIAS_FUTUROS: u32 = 7;
pub const NASA_PARAMETROS: &str = "PRECTOTCORR,GWETTOP,T2M_MAX,RH2M,WS2M";

/// Una sola consulta a Open-Meteo para todos los puntos.
pub fn url_open_meteo(puntos: &[Punto]) -> String {
    let lat: Vec<String> = puntos.iter().map(|p| format!("{:.4}", p.lat)).collect();
    let lon: Vec<String> = puntos.iter().map(|p| format!("{:.4}", p.lon)).collect();
    format!(
        "https://api.open-meteo.com/v1/forecast?latitude={}&longitude={}&current=temperature_2m&hourly={OM_HORARIAS}&daily={OM_DIARIAS}&past_days={OM_DIAS_PASADOS}&forecast_days={OM_DIAS_FUTUROS}&timezone=America%2FBogota",
        lat.join(","),
        lon.join(",")
    )
}

/// NASA POWER diario. `inicio` y `fin` en formato AAAAMMDD.
pub fn url_nasa_diario(lat: f64, lon: f64, inicio: &str, fin: &str) -> String {
    format!(
        "https://power.larc.nasa.gov/api/temporal/daily/point?parameters={NASA_PARAMETROS}&community=AG&longitude={lon:.4}&latitude={lat:.4}&start={inicio}&end={fin}&format=JSON"
    )
}

pub fn url_nasa_climatologia(lat: f64, lon: f64) -> String {
    format!(
        "https://power.larc.nasa.gov/api/temporal/climatology/point?parameters=PRECTOTCORR&community=AG&longitude={lon:.4}&latitude={lat:.4}&format=JSON"
    )
}

#[derive(Debug, Clone, Default)]
pub struct SerieOpenMeteo {
    /// Hora local actual según Open-Meteo, redondeada a la hora (`2026-12-09T11:00`).
    pub ahora: String,
    pub horas: Vec<String>,
    pub lluvia_h: Vec<Option<f64>>,
    pub suelo_h: Vec<Option<f64>>,
    pub dias: Vec<String>,
    pub lluvia_d: Vec<Option<f64>>,
    pub tmax_d: Vec<Option<f64>>,
    pub hrmin_d: Vec<Option<f64>>,
    pub viento_max_d: Vec<Option<f64>>,
}

impl SerieOpenMeteo {
    pub fn indice_ahora(&self) -> Option<usize> {
        self.horas.iter().position(|h| *h == self.ahora)
    }
    pub fn indice_hoy(&self) -> Option<usize> {
        self.dias
            .iter()
            .position(|d| self.ahora.starts_with(d.as_str()))
    }
}

fn numeros(v: &Value) -> Vec<Option<f64>> {
    v.as_array()
        .map(|a| a.iter().map(Value::as_f64).collect())
        .unwrap_or_default()
}

fn textos(v: &Value) -> Vec<String> {
    v.as_array()
        .map(|a| {
            a.iter()
                .filter_map(|x| x.as_str().map(String::from))
                .collect()
        })
        .unwrap_or_default()
}

/// Open-Meteo devuelve un objeto con un punto o una lista con varios. Respeta el orden pedido.
pub fn leer_open_meteo(json: &Value) -> Result<Vec<SerieOpenMeteo>, Error> {
    if let Some(razon) = json.get("reason").and_then(Value::as_str) {
        return Err(format!("Open-Meteo respondió con error: {razon}").into());
    }
    let lista: Vec<&Value> = match json.as_array() {
        Some(a) => a.iter().collect(),
        None => vec![json],
    };
    lista
        .into_iter()
        .map(|p| {
            let actual = p["current"]["time"]
                .as_str()
                .ok_or("Open-Meteo sin hora actual")?;
            let h = &p["hourly"];
            let d = &p["daily"];
            Ok(SerieOpenMeteo {
                ahora: format!("{}:00", &actual[..actual.len().min(13)]),
                horas: textos(&h["time"]),
                lluvia_h: numeros(&h["precipitation"]),
                suelo_h: numeros(&h["soil_moisture_9_to_27cm"]),
                dias: textos(&d["time"]),
                lluvia_d: numeros(&d["precipitation_sum"]),
                tmax_d: numeros(&d["temperature_2m_max"]),
                hrmin_d: numeros(&d["relative_humidity_2m_min"]),
                viento_max_d: numeros(&d["wind_speed_10m_max"]),
            })
        })
        .collect()
}

/// Serie diaria de NASA POWER. Los días sin dato (-999) quedan en `None`.
#[derive(Debug, Clone, Default)]
pub struct SerieNasa {
    /// Fechas AAAAMMDD en orden.
    pub fechas: Vec<String>,
    pub lluvia: Vec<Option<f64>>,
    pub suelo: Vec<Option<f64>>,
    pub tmax: Vec<Option<f64>>,
    pub hr: Vec<Option<f64>>,
    /// m/s, promedio del día.
    pub viento: Vec<Option<f64>>,
}

impl SerieNasa {
    /// Último índice con lluvia válida (NASA publica con días de retraso).
    pub fn ultimo_valido(&self) -> Option<usize> {
        self.lluvia.iter().rposition(Option::is_some)
    }
}

fn parametro<'a>(json: &'a Value, nombre: &str) -> &'a Value {
    &json["properties"]["parameter"][nombre]
}

pub fn leer_nasa_diario(json: &Value) -> Result<SerieNasa, Error> {
    let lluvia = parametro(json, "PRECTOTCORR")
        .as_object()
        .ok_or("NASA POWER sin PRECTOTCORR")?;
    let mut fechas: Vec<String> = lluvia.keys().cloned().collect();
    fechas.sort();
    let serie = |nombre: &str| -> Vec<Option<f64>> {
        let p = parametro(json, nombre);
        fechas
            .iter()
            .map(|f| p[f.as_str()].as_f64().filter(|v| *v > -900.0))
            .collect()
    };
    Ok(SerieNasa {
        lluvia: serie("PRECTOTCORR"),
        suelo: serie("GWETTOP"),
        tmax: serie("T2M_MAX"),
        hr: serie("RH2M"),
        viento: serie("WS2M"),
        fechas,
    })
}

/// Lluvia normal por mes (mm por día), enero = 0.
pub fn leer_nasa_climatologia(json: &Value) -> Result<[f64; 12], Error> {
    const MESES: [&str; 12] = [
        "JAN", "FEB", "MAR", "APR", "MAY", "JUN", "JUL", "AUG", "SEP", "OCT", "NOV", "DEC",
    ];
    let p = parametro(json, "PRECTOTCORR");
    let mut r = [0.0; 12];
    for (k, m) in MESES.iter().enumerate() {
        r[k] = p[*m]
            .as_f64()
            .ok_or_else(|| format!("NASA POWER sin climatología de {m}"))?;
    }
    Ok(r)
}
