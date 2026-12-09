//! Mi vivienda por dirección + clave de la visita (S5). Sin clave válida solo sale el agregado
//! de la zona, lo mismo que ya ve el público; con la clave, el nivel y la medida de esa casa,
//! nunca datos de las personas (S3).

use hmac::{Hmac, KeyInit, Mac};
use serde_json::{Value, json};
use sha2::Sha256;

/// Sin 0, 1, O ni I para que la familia no los confunda al dictarla...
const ALFABETO: &[u8; 32] = b"23456789ABCDEFGHJKLMNPQRSTUVWXYZ";
const LARGO_CLAVE: usize = 8;

pub const CLAVE_ERRADA: &str = "La clave no coincide.";
const AMBIGUA: &str =
    "Esa dirección coincide con varias viviendas. Escríbela completa, por ejemplo «Calle 60 # 28-12».";
const NO_ENCONTRADA: &str =
    "No encontramos esa dirección. Escríbela como aparece en el recibo, por ejemplo «Calle 60 # 28-12».";

/// Clave de la visita: HMAC-SHA256 del id con la llave de la app, en 8 caracteres.
pub fn clave(secreto: &[u8], id: &str) -> String {
    let mut mac = Hmac::<Sha256>::new_from_slice(secreto).expect("HMAC acepta llaves de cualquier largo");
    mac.update(id.as_bytes());
    let bytes = mac.finalize().into_bytes();

    let bits = bytes[..5].iter().fold(0u64, |acc, &b| (acc << 8) | u64::from(b));
    (0..LARGO_CLAVE)
        .map(|k| char::from(ALFABETO[((bits >> (35 - 5 * k)) & 31) as usize]))
        .collect()
}

/// Agrega la clave (`cl`) a cada inmueble; solo la reciben las vistas de planeación y campo.
pub fn agregar_claves(completo: &mut Value, secreto: &[u8]) {
    if let Some(inm) = completo["inm"].as_array_mut() {
        for i in inm {
            let cl = i["id"].as_str().map(|id| clave(secreto, id));
            i["cl"] = json!(cl);
        }
    }
}

pub fn normalizar_direccion(direccion: &str) -> String {
    let limpio: String = direccion
        .to_lowercase()
        .chars()
        .map(|c| match c {
            'á' | 'à' | 'ä' => 'a',
            'é' | 'è' | 'ë' => 'e',
            'í' | 'ì' | 'ï' => 'i',
            'ó' | 'ò' | 'ö' => 'o',
            'ú' | 'ù' | 'ü' => 'u',
            'º' | '°' => ' ',
            c if c.is_alphanumeric() => c,
            _ => ' ',
        })
        .collect();

    limpio
        .split_whitespace()
        .filter(|t| !matches!(*t, "no" | "n" | "nro" | "num" | "numero"))
        .map(|t| match t {
            "cl" | "cll" | "calle" => "calle",
            "cra" | "kra" | "kr" | "cr" | "carrera" => "carrera",
            "av" | "avda" | "avenida" => "avenida",
            "dg" | "diag" | "diagonal" => "diagonal",
            "tv" | "trans" | "transv" | "transversal" => "transversal",
            otro => otro,
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// Respuesta de `POST /api/vivienda` a partir de los datos completos del panel.
pub fn buscar(completo: &Value, direccion: &str, clave: Option<&str>) -> Value {
    let buscada = normalizar_direccion(direccion);
    let inm = completo["inm"].as_array().map(Vec::as_slice).unwrap_or_default();
    let candidatas: Vec<&Value> = inm
        .iter()
        .filter(|i| i["dir"].as_str().is_some_and(|d| normalizar_direccion(d) == buscada))
        .collect();

    if candidatas.is_empty() {
        let prefijo = format!("{buscada} ");
        let parcial = !buscada.is_empty()
            && inm.iter().any(|i| {
                i["dir"]
                    .as_str()
                    .is_some_and(|d| normalizar_direccion(d).starts_with(&prefijo))
            });
        return if parcial {
            json!({ "estado": "ambigua", "message": AMBIGUA })
        } else {
            json!({ "estado": "no_encontrada", "message": NO_ENCONTRADA })
        };
    }

    let clave = clave.map(|c| c.trim().to_uppercase()).filter(|c| !c.is_empty());
    if let Some(c) = &clave
        && let Some(i) = candidatas.iter().find(|i| i["cl"].as_str() == Some(c.as_str()))
    {
        return vivienda(completo, i);
    }

    let mut zonas: Vec<&str> = candidatas.iter().filter_map(|i| i["z"].as_str()).collect();
    zonas.sort_unstable();
    zonas.dedup();
    let [zona] = zonas[..] else {
        return json!({ "estado": "ambigua", "message": AMBIGUA });
    };

    let mut respuesta = json!({
        "estado": "zona",
        "zona": resumen_zona(completo, zona),
        "que_hacer": que_hacer(completo, zona),
    });
    if clave.is_some() {
        respuesta["message"] = json!(CLAVE_ERRADA);
    }
    respuesta
}

fn vivienda(completo: &Value, i: &Value) -> Value {
    let zona = i["z"].as_str().unwrap_or_default();
    json!({
        "estado": "vivienda",
        "zona": resumen_zona(completo, zona),
        "que_hacer": que_hacer(completo, zona),
        "vivienda": {
            "id": i["id"], "b": i["b"], "t": i["t"], "n": i["n"], "p": i["p"],
            "me": i["me"], "mo": i["mo"], "medida": medida(i["me"].as_str().unwrap_or_default()),
        },
    })
}

/// Lo mismo que muestra la Consulta pública de la zona.
fn resumen_zona(completo: &Value, id: &str) -> Value {
    let z = &completo["zonas"][id];
    json!({ "id": id, "nom": z["nom"], "tipo": z["tipo"], "loc": z["loc"], "pca": z["pca"], "umbral": z["umbral"] })
}

fn que_hacer(completo: &Value, zona: &str) -> Value {
    let tipo = completo["zonas"][zona]["tipo"].as_str().unwrap_or_default();
    completo["fichas"][tipo].clone()
}

fn medida(me: &str) -> &'static str {
    match me {
        "reubicar" => "Reubicar",
        "obra" => "Mitigar con obra",
        "mejoramiento" => "Mitigar: mejoramiento",
        "vigilar" => "Vigilar y controlar ocupación",
        "comunicar" => "Comunicar",
        _ => "",
    }
}
