//! Segunda opinión antes de aprobar (S4, S9 a S12). Un modelo servido con QVAC, por su API
//! compatible con OpenAI, interroga al motor con herramientas y ataca la estrategia elegida.
//! El modelo no escribe cifras: cita hechos con marcas `{Hn}` y aquí se ponen los valores del motor.
//! La clave sale de la configuración y solo viaja en `Authorization`; nunca a registros ni respuestas.

pub mod herramientas;

use std::time::{Duration, Instant};

use laravel::http::client;
use laravel::http::client::reqwest::redirect::Policy;
use laravel::prelude::*;
use serde::Serialize;
use serde_json::{Value, json};

use crate::config::ia::Ia;
use crate::models::Criterio;
use crate::services::decisiones::con_puntos;
use herramientas::{Contexto, Hecho, Hechos};

/// Rondas de herramientas y llamadas en total por consulta (S12).
pub const RONDAS: usize = 6;
pub const LLAMADAS: usize = 12;
const POR_PETICION: Duration = Duration::from_secs(60);
const TOTAL: Duration = Duration::from_secs(120);
/// Intentos por petición cuando el servidor responde 503, con unos segundos entre ellos.
const INTENTOS: u32 = 5;
/// El modelo gasta tokens de salida en su razonamiento aparte (Log L5): con poco margen, el JSON sale cortado.
pub const MAX_TOKENS: u32 = 3000;
const OBJECIONES: usize = 3;
/// Cotas a lo que un servidor roto puede hacer guardar a la app.
const LLAMADAS_POR_RESPUESTA: usize = 24;
const TITULO_MAX: usize = 160;
const TEXTO_MAX: usize = 1200;
const TEMPERATURA: f64 = 0.2;
const VEREDICTOS: [&str; 3] = ["aprobar", "aprobar_con_reservas", "revisar"];
const GRAVEDADES: [&str; 3] = ["alta", "media", "baja"];

pub const SISTEMA: &str = r#"Eres el contralor del plan de prevención del riesgo de una ciudad. Planeación eligió una estrategia y un monto y está por aprobarlos. No justifiques la decisión: atácala y busca sus puntos débiles.

Reglas:
- Interroga al motor con las herramientas. Cada una devuelve hechos con identificador, descripción, valor y unidad, solo agregados por zona. Todas usan ya el monto de la consulta: no conviertas ni pases montos.
- Lee la descripción de cada hecho al pie de la letra antes de usarlo y nunca afirmes lo contrario de un hecho.
- Toma cada id del resultado de herramienta cuya descripción dice lo mismo que tu frase. Los ids Hx, Hy y Hz de abajo son solo ejemplos: no existen.
- No escribas cifras. Las marcas son solo para hechos cuyo valor es un número: escribe {Hx} donde va la cifra y la app pone el número; la unidad la escribes tú después, por ejemplo {Hx} % o {Hy} miles de pesos.
- Un hecho cuyo valor es texto (sí o no, una zona, una lista de zonas, un nivel, un estado) nunca va en una marca: dilo con tus palabras y cítalo en la lista "hechos".
- No escribas identificadores de hechos en la frase: los ids van solo en marcas y en la lista "hechos".
- Los códigos de zona como ZD-01 sí puedes escribirlos.
- Se descarta toda objeción o mejora con cifras escritas por ti o que cite un hecho que no existe.
- Hasta tres objeciones, ordenadas por gravedad (alta, media, baja), y a lo sumo una mejora concreta, cada una con título, explicación en español sencillo y los hechos que la sostienen.
- Si los hechos no alcanzan para objetar, responde sin objeciones. No inventes.
- Veredicto: aprobar, aprobar_con_reservas o revisar.

Ejemplo: "De los {Hx} críticos de ZD-01, {Hy} no son firmes: el plan puede prometer más de lo que logra."

Respuesta final: solo un objeto JSON, sin texto alrededor:
{"veredicto":"aprobar_con_reservas","objeciones":[{"titulo":"…","gravedad":"alta","texto":"…","hechos":["Hx","Hy"]}],"mejora":{"titulo":"…","texto":"…","hechos":["Hz"]}}
"mejora" puede ser null y "objeciones" puede ir vacía."#;

const SOLO_JSON: &str = "Tu respuesta no es el JSON pedido. Responde solo con el objeto JSON, sin texto alrededor.";
const LIMITE: &str = "Se alcanzó el límite de consultas. Responde con los hechos que ya tienes.";

/// Lo que devuelve una consulta completa, ya verificada.
pub struct Consulta {
    pub opinion: Opinion,
    pub consultas: Vec<String>,
    pub modelo: String,
    pub ms: i64,
}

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

/// Consulta con herramientas: hasta [`RONDAS`] rondas y [`LLAMADAS`] llamadas; después se pide la
/// respuesta final sin herramientas. Si el JSON final no se lee, se pide una vez más.
pub async fn consultar(config: &Ia, ctx: &Contexto<'_>, criterio: Criterio, monto: i64) -> Result<Consulta, Fallo> {
    let inicio = Instant::now();
    let modelo = modelo(config).await.ok_or(Fallo::Ocupado)?;
    let pedido = format!(
        "Estrategia elegida: «{}» (criterio {}). Monto: {} miles de pesos. Ataca esta estrategia antes de que se apruebe.",
        criterio.nombre(),
        criterio.clave(),
        con_puntos(monto)
    );
    let mut mensajes = vec![
        json!({ "role": "system", "content": SISTEMA }),
        json!({ "role": "user", "content": pedido }),
    ];
    let zonas = ctx.zonas_del_plan();
    let mut hechos = Hechos::default();
    let mut consultas: Vec<String> = Vec::new();
    let mut rondas = 0;
    let mut reintentado = false;

    loop {
        let con_herramientas = rondas < RONDAS && consultas.len() < LLAMADAS;
        let respuesta = chat(config, &modelo, &mensajes, con_herramientas, inicio).await?;
        let mensaje = &respuesta["choices"][0]["message"];

        if mensaje["tool_calls"].as_array().is_some_and(|l| l.len() > LLAMADAS_POR_RESPUESTA) {
            return Err(Fallo::Ilegible);
        }
        if let Some(llamadas) = mensaje["tool_calls"].as_array().filter(|l| !l.is_empty() && con_herramientas) {
            rondas += 1;
            // Sin `reasoning_content`: el razonamiento del modelo no vuelve al servidor...
            mensajes.push(json!({ "role": "assistant", "content": mensaje["content"], "tool_calls": llamadas }));
            for llamada in llamadas {
                let contenido = if consultas.len() < LLAMADAS {
                    let nombre = llamada["function"]["name"].as_str().unwrap_or_default();
                    let args = llamada["function"]["arguments"]
                        .as_str()
                        .and_then(|a| serde_json::from_str(a).ok())
                        .unwrap_or(Value::Null);
                    consultas.push(nombre.to_owned());
                    herramientas::ejecutar(ctx, nombre, &args, &mut hechos)
                } else {
                    json!({ "error": LIMITE })
                };
                mensajes.push(json!({ "role": "tool", "tool_call_id": llamada["id"], "content": contenido.to_string() }));
            }
            continue;
        }

        let contenido = mensaje["content"].as_str().unwrap_or_default();
        if let Some(opinion) = leer_json(contenido).and_then(|v| verificar(&v, hechos.lista(), &zonas)) {
            return Ok(Consulta {
                opinion,
                consultas,
                modelo,
                ms: inicio.elapsed().as_millis() as i64,
            });
        }
        if reintentado {
            return Err(Fallo::Ilegible);
        }
        reintentado = true;
        mensajes.push(json!({ "role": "assistant", "content": contenido }));
        mensajes.push(json!({ "role": "user", "content": SOLO_JSON }));
    }
}

/// El modelo de `QVAC_MODELO` o, si falta, el primero de `GET {QVAC_URL}/models`.
pub async fn modelo(config: &Ia) -> Option<String> {
    if let Some(m) = config.modelo() {
        return Some(m.to_owned());
    }
    let (url, clave) = (config.url()?, config.clave()?);
    let respuesta = client::get(format!("{url}/models"))
        .token(clave)
        .accept_json()
        .configure_transport(|t| t.redirect(Policy::none()))
        .timeout(10.seconds())
        .ensure_successful()
        .await
        .ok()?;
    respuesta.json::<Value>().ok()?["data"][0]["id"].as_str().map(str::to_owned)
}

async fn chat(config: &Ia, modelo: &str, mensajes: &[Value], con_herramientas: bool, inicio: Instant) -> Result<Value, Fallo> {
    let (Some(url), Some(clave)) = (config.url(), config.clave()) else {
        return Err(Fallo::Ocupado);
    };
    let restante = TOTAL.saturating_sub(inicio.elapsed());
    if restante.is_zero() {
        return Err(Fallo::Tiempo);
    }
    let cuerpo = json!({
        "model": modelo,
        "messages": mensajes,
        "max_tokens": MAX_TOKENS,
        "temperature": TEMPERATURA,
        "tools": herramientas::definiciones(),
        "tool_choice": if con_herramientas { "auto" } else { "none" },
    });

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
            tracing::warn!(?estado, timeout = error.is_timeout(), "La segunda opinión no obtuvo respuesta del servidor de IA.");
            Err(if error.is_timeout() { Fallo::Tiempo } else { Fallo::Ocupado })
        }
    }
}

// ------------------------------------------------------------------ verificación por código (S9)

/// Una objeción (con gravedad) o la mejora (sin gravedad), con los valores ya puestos.
#[derive(Debug, Clone, Serialize)]
pub struct Punto {
    pub titulo: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gravedad: Option<String>,
    pub texto: String,
    /// `texto` troceado en orden; unir los `t` y los `v` da `texto` (plan-amplio S5).
    pub partes: Vec<Parte>,
    pub hechos: Vec<String>,
}

/// Un trozo del texto: texto llano (`{ "t": … }`) o una cifra puesta por la app (`{ "h": "H7", "v": "3" }`).
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum Parte {
    Texto { t: String },
    Hecho { h: String, v: String },
}

#[derive(Debug, Clone, Serialize)]
pub struct Opinion {
    pub veredicto: String,
    pub objeciones: Vec<Punto>,
    pub mejora: Option<Punto>,
    /// Solo los hechos citados, en el orden en que aparecen.
    pub hechos: Vec<Hecho>,
    pub descartadas: usize,
}

/// Verifica la respuesta final del modelo contra los hechos de la consulta. `None` si no tiene la
/// forma pedida (sin veredicto válido). Descarta y cuenta cada objeción o mejora que cite un
/// hecho inexistente, que no cite ninguno, sin forma válida o con dígitos fuera de una marca `{Hn}`
/// (los códigos de zona como `ZD-01` se permiten). Las válidas de más de tres se recortan sin contarse.
pub fn verificar(respuesta: &Value, hechos: &[Hecho], zonas: &[String]) -> Option<Opinion> {
    let veredicto = respuesta["veredicto"].as_str().filter(|v| VEREDICTOS.contains(v))?;
    let mut descartadas = 0;

    let mut objeciones = Vec::new();
    for o in respuesta["objeciones"].as_array().into_iter().flatten() {
        let gravedad = o["gravedad"].as_str().filter(|g| GRAVEDADES.contains(g));
        match gravedad.ok_or(FORMA).and_then(|g| Ok((g, punto(o, hechos, zonas)?))) {
            Ok((g, mut p)) => {
                p.gravedad = Some(g.to_owned());
                objeciones.push(p);
            }
            Err(motivo) => descartar(&mut descartadas, motivo),
        }
    }
    objeciones.sort_by_key(|p| GRAVEDADES.iter().position(|g| Some(*g) == p.gravedad.as_deref()));
    objeciones.truncate(OBJECIONES);

    let mejora = match &respuesta["mejora"] {
        Value::Null => None,
        m => punto(m, hechos, zonas).map_err(|motivo| descartar(&mut descartadas, motivo)).ok(),
    };

    let mut citados: Vec<&str> = Vec::new();
    for id in objeciones.iter().chain(&mejora).flat_map(|p| &p.hechos) {
        if !citados.contains(&id.as_str()) {
            citados.push(id);
        }
    }
    let hechos = citados
        .iter()
        .filter_map(|id| hechos.iter().find(|h| h.id == *id).cloned())
        .collect();

    Some(Opinion {
        veredicto: veredicto.to_owned(),
        objeciones,
        mejora,
        hechos,
        descartadas,
    })
}

/// El JSON de la respuesta final, aunque venga entre ```json o con texto alrededor.
pub fn leer_json(texto: &str) -> Option<Value> {
    let texto = texto.trim();
    if let Ok(v) = serde_json::from_str(texto) {
        return Some(v);
    }
    let (desde, hasta) = (texto.find('{')?, texto.rfind('}')?);
    serde_json::from_str(texto.get(desde..=hasta)?).ok()
}

const FORMA: &str = "forma inválida";
const INEXISTENTE: &str = "hecho inexistente";
const SUELTA: &str = "cifra suelta";
const SIN_HECHOS: &str = "sin hechos";
const TEXTO: &str = "marca de texto";
const MAL_MARCA: &str = "marca inválida";

/// Cuenta un descarte y anota solo su motivo fijo: nunca el texto del modelo.
fn descartar(descartadas: &mut usize, motivo: &'static str) {
    *descartadas += 1;
    tracing::info!(motivo, "Segunda opinión: se descartó una objeción o mejora.");
}

fn punto(v: &Value, hechos: &[Hecho], zonas: &[String]) -> Result<Punto, &'static str> {
    let titulo = v["titulo"].as_str().map(str::trim).filter(|t| t.chars().count() <= TITULO_MAX).ok_or(FORMA)?;
    let texto = v["texto"].as_str().map(str::trim).filter(|t| t.chars().count() <= TEXTO_MAX).ok_or(FORMA)?;
    let mut citados = Vec::new();
    let (titulo, _) = sustituir(titulo, hechos, zonas, &mut citados)?;
    let (texto, partes) = sustituir(texto, hechos, zonas, &mut citados)?;
    if titulo.is_empty() || texto.is_empty() {
        return Err(FORMA);
    }
    for id in v["hechos"].as_array().into_iter().flatten() {
        let id = id.as_str().ok_or(FORMA)?;
        if !hechos.iter().any(|h| h.id == id) {
            return Err(INEXISTENTE);
        }
        if !citados.iter().any(|c| c == id) {
            citados.push(id.to_owned());
        }
    }
    if citados.is_empty() {
        return Err(SIN_HECHOS);
    }
    Ok(Punto {
        titulo,
        gravedad: None,
        texto,
        partes,
        hechos: citados,
    })
}

/// Pone el valor de cada `{Hn}`; error si cita un hecho que no está, si una marca no está suelta
/// si marca un hecho de texto, si trae algo que empieza como marca y no lo es, o si queda un
/// dígito fuera de una marca o de un código de zona del plan. Devuelve también el
/// texto en partes, con una parte `h` por cada marca puesta.
fn sustituir(
    texto: &str,
    hechos: &[Hecho],
    zonas: &[String],
    citados: &mut Vec<String>,
) -> Result<(String, Vec<Parte>), &'static str> {
    let c: Vec<char> = texto.chars().collect();
    let mut salida = String::with_capacity(texto.len());
    let mut partes: Vec<Parte> = Vec::new();
    let llano = |partes: &mut Vec<Parte>, s: &str| match partes.last_mut() {
        Some(Parte::Texto { t }) => t.push_str(s),
        _ => partes.push(Parte::Texto { t: s.to_owned() }),
    };
    let mut k = 0;
    while k < c.len() {
        if let Some((id, fin)) = marca(&c, k) {
            let hecho = hechos.iter().find(|h| h.id == id).ok_or(INEXISTENTE)?;
            if !suelta(&c, k, fin) {
                return Err(SUELTA);
            }
            if !hecho.numerico {
                return Err(TEXTO);
            }
            salida.push_str(&hecho.valor);
            partes.push(Parte::Hecho { h: id.clone(), v: hecho.valor.clone() });
            if !citados.contains(&id) {
                citados.push(id);
            }
            k = fin;
        } else if c[k] == '{' && matches!(c.get(k + 1), Some('H' | 'h')) {
            // `{Hn}`, `{H}`, `{H 3}`, `{h3}`, `{H3 }` o `{H3` sin cerrar: lo que queda de una marca.
            return Err(MAL_MARCA);
        } else if let Some((ids, fin)) = cita(&c, k) {
            for id in ids {
                if !hechos.iter().any(|h| h.id == id) {
                    return Err(INEXISTENTE);
                }
                if !citados.contains(&id) {
                    citados.push(id);
                }
            }
            salida.truncate(salida.trim_end_matches(' ').len());
            // La cita no deja parte; el espacio de antes sale también del último trozo llano.
            if let Some(Parte::Texto { t }) = partes.last_mut() {
                t.truncate(t.trim_end_matches(' ').len());
                if t.is_empty() {
                    partes.pop();
                }
            }
            k = fin;
        } else if let Some(fin) = codigo_de_zona(&c, k, zonas) {
            let codigo: String = c[k..fin].iter().collect();
            salida.push_str(&codigo);
            llano(&mut partes, &codigo);
            k = fin;
        } else if c[k].is_numeric() {
            return Err(SUELTA);
        } else {
            salida.push(c[k]);
            llano(&mut partes, c[k].encode_utf8(&mut [0; 4]));
            k += 1;
        }
    }
    Ok((salida, partes))
}

/// Una cita `(H19)`, `(H1, H2)` o `(H1 y H2)` en `k`: sus ids y dónde termina. Solo ids con `H`
/// mayúscula, sin espacios junto a los paréntesis; lo demás no es cita y sus dígitos quedan sueltos.
fn cita(c: &[char], k: usize) -> Option<(Vec<String>, usize)> {
    if c.get(k) != Some(&'(') {
        return None;
    }
    let mut ids = Vec::new();
    let mut i = k + 1;
    loop {
        if c.get(i) != Some(&'H') {
            return None;
        }
        let digitos: String = c[i + 1..].iter().take_while(|d| d.is_ascii_digit()).collect();
        if digitos.is_empty() {
            return None;
        }
        ids.push(format!("H{digitos}"));
        i += 1 + digitos.len();
        let resto: String = c[i..c.len().min(i + 3)].iter().collect();
        if resto.starts_with(')') {
            return Some((ids, i + 1));
        } else if resto.starts_with(", ") {
            i += 2;
        } else if resto.starts_with(',') {
            i += 1;
        } else if resto == " y " {
            i += 3;
        } else {
            return None;
        }
    }
}

/// `{H12}` en `k`: el id y dónde termina.
fn marca(c: &[char], k: usize) -> Option<(String, usize)> {
    if c.get(k) != Some(&'{') || c.get(k + 1) != Some(&'H') {
        return None;
    }
    let digitos: String = c[k + 2..].iter().take_while(|d| d.is_ascii_digit()).collect();
    let fin = k + 2 + digitos.len();
    (!digitos.is_empty() && c.get(fin) == Some(&'}')).then(|| (format!("H{digitos}"), fin + 1))
}

/// Una marca en `c[k..fin]` está suelta si no toca letra, dígito ni otra marca, no lleva `-`
/// delante y ningún `.` o `,` la une a un dígito o a otra marca: así no se arman cifras como
/// `{H1}{H2}`, `{H2}.{H1}` o `-{H1}`...
fn suelta(c: &[char], k: usize, fin: usize) -> bool {
    let pega = |x: Option<&char>| x.is_some_and(|x| x.is_alphanumeric() || *x == '{' || *x == '}');
    let antes = k.checked_sub(1).and_then(|i| c.get(i));
    let antes2 = k.checked_sub(2).and_then(|i| c.get(i));
    let separador = |x: Option<&char>| matches!(x, Some('.' | ','));
    !(pega(antes)
        || antes == Some(&'-')
        || (separador(antes) && pega(antes2))
        || pega(c.get(fin))
        || (separador(c.get(fin)) && pega(c.get(fin + 1))))
}

/// Un código de zona del plan (`ZD-01`), como palabra suelta, en `k`: dónde termina.
fn codigo_de_zona(c: &[char], k: usize, zonas: &[String]) -> Option<usize> {
    let suelto = |i: usize| c.get(i).is_none_or(|x| !x.is_alphanumeric());
    if c[k] != 'Z' || (k > 0 && !suelto(k - 1)) {
        return None;
    }
    let letras = c[k + 1..].iter().take_while(|x| x.is_ascii_uppercase()).count();
    let guion = k + 1 + letras;
    if !(1..=2).contains(&letras) || c.get(guion) != Some(&'-') {
        return None;
    }
    let digitos = c[guion + 1..].iter().take_while(|x| x.is_ascii_digit()).count();
    let fin = guion + 1 + digitos;
    let codigo: String = c[k..fin].iter().collect();
    ((1..=3).contains(&digitos) && suelto(fin) && zonas.contains(&codigo)).then_some(fin)
}
