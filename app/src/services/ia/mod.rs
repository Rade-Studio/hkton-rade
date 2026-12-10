//! Cliente común del servidor de IA del reto (QVAC, API compatible con OpenAI), que usan la
//! segunda opinión y el boletín (reto 2, regla 8). La clave sale de la configuración y solo viaja
//! en `Authorization`; nunca a registros ni respuestas. De un error solo se registra el estado HTTP.

pub mod marcas;

use std::collections::BTreeMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use laravel::http::client;
use laravel::http::client::reqwest::redirect::Policy;
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::config::ia::Ia;

pub const POR_PETICION: Duration = Duration::from_secs(60);
/// Intentos por petición cuando el servidor responde 503, con unos segundos entre ellos.
const INTENTOS: u32 = 5;
/// El modelo gasta tokens de salida en su razonamiento aparte (Log L5): con poco margen, el JSON sale cortado.
pub const MAX_TOKENS: u32 = 3000;
const TEMPERATURA: f64 = 0.2;

/// Por qué no hubo segunda opinión. Los mensajes nunca llevan texto del servidor de IA.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fallo {
    Ocupado,
    Ilegible,
    Tiempo,
}

impl Fallo {
    pub fn mensaje(self) -> &'static str {
        match self {
            Fallo::Ocupado => {
                "El servidor de IA está ocupado o no responde. Intenta de nuevo en unos minutos; puedes aprobar sin la segunda opinión."
            }
            Fallo::Ilegible => {
                "El servidor de IA respondió algo que no se pudo leer. Intenta de nuevo; puedes aprobar sin la segunda opinión."
            }
            Fallo::Tiempo => {
                "La segunda opinión tardó más de 120 segundos y se canceló. Intenta de nuevo; puedes aprobar sin ella."
            }
        }
    }
}

/// El modelo de `QVAC_MODELO` o, si falta, el primero de `GET {QVAC_URL}/models` que no es de
/// embeddings ni de voz.
pub async fn modelo(config: &Ia) -> Option<String> {
    if let Some(m) = config.modelo() {
        return Some(m.to_owned());
    }
    de_texto(&modelos(config).await?)
}

/// El primer id que no es de embeddings ni de voz.
fn de_texto(lista: &[String]) -> Option<String> {
    lista.iter().find(|id| !es(id, &EMBEDDINGS) && !es(id, &VOZ)).cloned()
}

fn es(id: &str, marcas: &[&str]) -> bool {
    let id = id.to_lowercase();
    marcas.iter().any(|m| id.contains(m))
}

/// Qué ofrece el servidor de IA, según los modelos que publica (ia-comunidad S4).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, serde::Serialize)]
pub struct Capacidades {
    pub texto: bool,
    pub embeddings: bool,
    pub voz: bool,
}

const EMBEDDINGS: [&str; 4] = ["embed", "gte", "bge", "e5"];
const VOZ: [&str; 4] = ["tts", "speech", "supertonic", "chatterbox"];

/// El modelo de texto y las capacidades, con una sola consulta a la lista. Sin configuración no se
/// consulta nada; si la lista no se obtiene, solo cuenta el modelo fijado.
pub async fn servidor(config: &Ia) -> (Option<String>, Capacidades) {
    if !config.disponible() {
        return (None, Capacidades::default());
    }
    let lista = modelos(config).await.unwrap_or_default();
    let modelo = config.modelo().map(str::to_owned).or_else(|| de_texto(&lista));
    (modelo, capacidades(config, &lista))
}

fn capacidades(config: &Ia, lista: &[String]) -> Capacidades {
    Capacidades {
        texto: config.modelo().is_some() || de_texto(lista).is_some(),
        embeddings: lista.iter().any(|id| es(id, &EMBEDDINGS)),
        voz: lista.iter().any(|id| es(id, &VOZ)),
    }
}

/// Ids de `GET {QVAC_URL}/models`, una vez por proceso y por URL. Un fallo o una lista vacía no se guarda.
async fn modelos(config: &Ia) -> Option<Vec<String>> {
    static LISTAS: Mutex<BTreeMap<String, Vec<String>>> = Mutex::new(BTreeMap::new());
    let (url, clave) = (config.url()?, config.clave()?);
    if let Some(lista) = LISTAS.lock().ok()?.get(url) {
        return Some(lista.clone());
    }
    let respuesta = client::get(format!("{url}/models"))
        .token(clave)
        .accept_json()
        .configure_transport(|t| t.redirect(Policy::none()))
        .timeout(10.seconds())
        .ensure_successful()
        .await
        .ok()?;
    let lista: Vec<String> = respuesta.json::<Value>().ok()?["data"]
        .as_array()?
        .iter()
        .filter_map(|m| m["id"].as_str().map(str::to_owned))
        .collect();
    // Una lista vacía cuenta como consulta fallida: no se guarda.
    if lista.is_empty() {
        return None;
    }
    LISTAS.lock().ok()?.insert(url.to_owned(), lista.clone());
    Some(lista)
}

/// Lo común de toda petición; quien llama agrega herramientas o `response_format`.
pub fn cuerpo(modelo: &str, mensajes: &[Value]) -> Value {
    json!({
        "model": modelo,
        "messages": mensajes,
        "max_tokens": MAX_TOKENS,
        "temperature": TEMPERATURA,
    })
}

/// Una petición a `{QVAC_URL}/chat/completions`, sin redirecciones, con hasta [`POR_PETICION`] y
/// lo que quede de `total` desde `inicio`; ante 503 se reintenta.
pub async fn chat(config: &Ia, cuerpo: Value, inicio: Instant, total: Duration) -> Result<Value, Fallo> {
    let (Some(url), Some(clave)) = (config.url(), config.clave()) else {
        return Err(Fallo::Ocupado);
    };
    let restante = total.saturating_sub(inicio.elapsed());
    if restante.is_zero() {
        return Err(Fallo::Tiempo);
    }

    let respuesta = client::post(format!("{url}/chat/completions"))
        .token(clave)
        .accept_json()
        .configure_transport(|t| t.redirect(Policy::none()))
        .json(cuerpo)
        .timeout((restante.min(POR_PETICION).as_millis() as i64).milliseconds())
        .retry(INTENTOS, 3.seconds())
        .retry_when(|error, _| error.response().is_some_and(|r| r.status() == 503))
        .total_timeout((restante.as_millis() as i64).milliseconds())
        .await;

    match respuesta {
        Ok(r) => r.json::<Value>().map_err(|_| Fallo::Ilegible),
        Err(error) => {
            // Solo el estado: el cuerpo de un error podría repetir lo que se le mandó...
            let estado = error.response().map(|r| r.status().as_u16());
            tracing::warn!(?estado, timeout = error.is_timeout(), "La consulta no obtuvo respuesta del servidor de IA.");
            Err(if error.is_timeout() { Fallo::Tiempo } else { Fallo::Ocupado })
        }
    }
}
