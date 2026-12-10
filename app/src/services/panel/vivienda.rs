//! Mi vivienda por dirección + clave de la visita (S5). Sin clave válida la respuesta no depende
//! de la dirección (no revela si está en el registro): la familia elige su zona y ve lo mismo que
//! la vista pública. Con la clave, el nivel y la medida de esa casa, nunca datos de las personas (S3).

use hmac::{Hmac, KeyInit, Mac};
use serde_json::{Value, json};
use sha2::Sha256;

/// Sin 0, 1, O ni I para que la familia no los confunda al dictarla...
const ALFABETO: &[u8; 32] = b"23456789ABCDEFGHJKLMNPQRSTUVWXYZ";
const LARGO_CLAVE: usize = 8;

pub const CLAVE_ERRADA: &str = "La clave no coincide.";
const ELIGE_ZONA: &str =
    "Para ver tu zona, elige tu barrio o tu zona abajo. Para ver tu casa, usa la clave de la visita.";
const CLAVE_ERRADA_ELIGE_ZONA: &str = "La clave no coincide con esa dirección. Revisa la clave o elige tu zona.";
const PROPOSITO: &[u8] = b"territorio-previene/clave-visita/v1";

/// Llave que firma las claves de la visita. Sale de `CLAVE_VISITA_SECRETO` o, sin ella, de una
/// subllave de `APP_KEY`. Cambiar cualquiera de las dos invalida todas las claves ya impresas...
pub fn llave_claves(dedicado: Option<&str>, app_key: &str) -> Vec<u8> {
    match dedicado.filter(|s| !s.is_empty()) {
        Some(secreto) => secreto.as_bytes().to_vec(),
        None => firmar(app_key.as_bytes(), &[PROPOSITO]).to_vec(),
    }
}

/// Clave de la visita: HMAC-SHA256 del propósito y el id con `llave_claves`, en 8 caracteres.
pub fn clave(llave: &[u8], id: &str) -> String {
    let bytes = firmar(llave, &[PROPOSITO, b"\0", id.as_bytes()]);

    let bits = bytes[..5].iter().fold(0u64, |acc, &b| (acc << 8) | u64::from(b));
    (0..LARGO_CLAVE)
        .map(|k| char::from(ALFABETO[((bits >> (35 - 5 * k)) & 31) as usize]))
        .collect()
}

fn firmar(llave: &[u8], partes: &[&[u8]]) -> [u8; 32] {
    let mut mac = Hmac::<Sha256>::new_from_slice(llave).expect("HMAC acepta llaves de cualquier largo");
    for parte in partes {
        mac.update(parte);
    }
    mac.finalize().into_bytes().into()
}

/// Agrega la clave (`cl`) a cada inmueble; solo la reciben las vistas de planeación y campo.
pub fn agregar_claves(completo: &mut Value, llave: &[u8]) {
    if let Some(inm) = completo["inm"].as_array_mut() {
        for i in inm {
            let cl = i["id"].as_str().map(|id| clave(llave, id));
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
            'ó' | 'ò' | 'ö' | 'º' | '°' => 'o',
            'ú' | 'ù' | 'ü' => 'u',
            '#' => '#',
            c if c.is_alphanumeric() => c,
            _ => ' ',
        })
        .collect();
    // «60A» y «60 A» son la misma dirección: se separan números y letras.
    let mut separado = String::with_capacity(limpio.len());
    let mut previo: Option<char> = None;
    for c in limpio.chars() {
        if previo
            .is_some_and(|p| p.is_ascii_digit() != c.is_ascii_digit() && p.is_alphanumeric() && c.is_alphanumeric())
        {
            separado.push(' ');
        }
        separado.push(c);
        previo = Some(c);
    }
    let limpio = separado.replace('#', " # ");
    let tokens: Vec<&str> = limpio.split_whitespace().collect();

    tokens
        .iter()
        .enumerate()
        .filter_map(|(k, &t)| match t {
            // «Calle 5 N # 3-2»: la N seguida de «#» o «No», o al final, es Norte, no «número»...
            "n" if tokens.get(k + 1).is_none_or(|s| es_numero(s)) => Some("norte"),
            t if es_numero(t) || t == "n" => None,
            // Mismas abreviaturas que el constructor de dirección de la app (lib/direccion.ts).
            "cl" | "cll" | "call" | "calle" => Some("calle"),
            "cra" | "kra" | "kr" | "cr" | "carr" | "carrera" => Some("carrera"),
            "ac" => Some("avenida calle"),
            "ak" => Some("avenida carrera"),
            "av" | "avd" | "avda" | "avenida" => Some("avenida"),
            "dg" | "diag" | "diagonal" => Some("diagonal"),
            "tv" | "tr" | "trans" | "transv" | "transversal" => Some("transversal"),
            "aut" | "autop" | "autopista" => Some("autopista"),
            "cq" | "cir" | "circ" | "circular" => Some("circular"),
            "km" | "kilometro" => Some("kilometro"),
            otro => Some(otro),
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn es_numero(t: &str) -> bool {
    matches!(t, "#" | "no" | "nro" | "num" | "numero")
}

/// Respuesta de `POST /api/vivienda`: `completo` resuelve la clave; todo lo que se muestra sale
/// de `publico`, la misma vista que recibe la Consulta pública.
pub fn buscar(completo: &Value, publico: &Value, direccion: &str, clave: Option<&str>, zona: Option<&str>) -> Value {
    let buscada = normalizar_direccion(direccion);
    let clave = clave.map(|c| c.trim().to_uppercase()).filter(|c| !c.is_empty());

    if let Some(c) = &clave
        && let Some(i) = completo["inm"].as_array().into_iter().flatten().find(|i| {
            i["cl"].as_str() == Some(c.as_str())
                && i["dir"].as_str().is_some_and(|d| normalizar_direccion(d) == buscada)
        })
    {
        return vivienda(publico, i);
    }

    let Some(zona) = zona.filter(|z| publico["zonas"].get(z).is_some()) else {
        return json!({
            "estado": "elige_zona",
            "message": if clave.is_some() { CLAVE_ERRADA_ELIGE_ZONA } else { ELIGE_ZONA },
            "zonas": zonas(publico),
        });
    };

    let mut respuesta = json!({
        "estado": "zona",
        "zona": resumen_zona(publico, zona),
        "que_hacer": que_hacer(publico, zona),
    });
    if clave.is_some() {
        respuesta["message"] = json!(CLAVE_ERRADA);
    }
    respuesta
}

fn zonas(publico: &Value) -> Vec<Value> {
    publico["zonas"]
        .as_object()
        .into_iter()
        .flatten()
        .map(|(id, z)| json!({ "id": id, "nom": z["nom"], "tipo": z["tipo"], "pca": z["pca"] }))
        .collect()
}

fn vivienda(publico: &Value, i: &Value) -> Value {
    let zona = i["z"].as_str().unwrap_or_default();
    json!({
        "estado": "vivienda",
        "zona": resumen_zona(publico, zona),
        "que_hacer": que_hacer(publico, zona),
        "vivienda": {
            "id": i["id"], "b": i["b"], "t": i["t"], "n": i["n"], "p": i["p"],
            "me": i["me"], "mo": i["mo"], "medida": medida(i["me"].as_str().unwrap_or_default()),
        },
    })
}

/// Lo mismo que muestra la Consulta pública de la zona.
fn resumen_zona(publico: &Value, id: &str) -> Value {
    let z = &publico["zonas"][id];
    json!({ "id": id, "nom": z["nom"], "tipo": z["tipo"], "loc": z["loc"], "pca": z["pca"], "umbral": z["umbral"] })
}

fn que_hacer(publico: &Value, zona: &str) -> Value {
    let tipo = publico["zonas"][zona]["tipo"].as_str().unwrap_or_default();
    publico["fichas"][tipo].clone()
}

pub fn medida(me: &str) -> &'static str {
    match me {
        "reubicar" => "Reubicar",
        "obra" => "Mitigar con obra",
        "mejoramiento" => "Mitigar: mejoramiento",
        "vigilar" => "Vigilar y controlar ocupación",
        "comunicar" => "Comunicar",
        _ => "",
    }
}
