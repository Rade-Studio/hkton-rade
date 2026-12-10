//! Segunda opinión antes de aprobar (S4, S9 a S12). Un modelo servido con QVAC, por su API
//! compatible con OpenAI, interroga al motor con herramientas y ataca la estrategia elegida.
//! El modelo no escribe cifras: cita hechos con marcas `{Hn}` y aquí se ponen los valores del motor.
//! La clave sale de la configuración y solo viaja en `Authorization`; nunca a registros ni respuestas.

pub mod herramientas;

use std::time::{Duration, Instant};

use serde::Serialize;
use serde_json::{Value, json};

use crate::config::ia::Ia;
use crate::models::Criterio;
use crate::services::decisiones::con_puntos;
use crate::services::ia::marcas::{FORMA, INEXISTENTE, SIN_HECHOS, sustituir};
use crate::services::ia;
pub use crate::services::ia::marcas::{Parte, leer_json};
pub use crate::services::ia::{Fallo, MAX_TOKENS, modelo};
use herramientas::{Contexto, Hecho, Hechos};

/// Rondas de herramientas y llamadas en total por consulta (S12).
pub const RONDAS: usize = 6;
pub const LLAMADAS: usize = 12;
const TOTAL: Duration = Duration::from_secs(120);
const OBJECIONES: usize = 3;
/// Cotas a lo que un servidor roto puede hacer guardar a la app.
const LLAMADAS_POR_RESPUESTA: usize = 24;
const TITULO_MAX: usize = 160;
const TEXTO_MAX: usize = 1200;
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
        let mut cuerpo = ia::cuerpo(&modelo, &mensajes);
        cuerpo["tools"] = herramientas::definiciones();
        cuerpo["tool_choice"] = json!(if con_herramientas { "auto" } else { "none" });
        let respuesta = ia::chat(config, cuerpo, inicio, TOTAL).await?;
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

