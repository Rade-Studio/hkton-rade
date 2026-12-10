//! Verificación de marcas `{Hn}` común a todo texto que redacta la IA (reto 2, regla 8): la
//! segunda opinión y el boletín. El modelo no escribe cifras: cita hechos y aquí se ponen los valores.

use serde::Serialize;
use serde_json::Value;

/// Un hecho del motor: el modelo lo cita como `{H3}` y la app pone `valor`.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Hecho {
    pub id: String,
    pub texto: String,
    /// Ya formateado, sin la unidad.
    pub valor: String,
    pub unidad: String,
    pub herramienta: String,
    /// `"estrategia"`, `"zona"` o `"general"` (plan-amplio S5).
    pub tipo: String,
    /// El nombre de la estrategia o el código de zona; `None` en los generales.
    pub sujeto: Option<String>,
    /// La descripción sin el sujeto, por ejemplo «Críticos que quedan».
    pub medida: String,
    /// Si el valor es una cifra. Solo una cifra puede ir en una marca `{Hn}`; los de texto (sí o
    /// no, una zona, una lista de zonas, un nivel, un estado) solo se citan. Nunca sale del servidor.
    #[serde(skip)]
    pub numerico: bool,
}

/// Un trozo del texto: texto llano (`{ "t": … }`) o una cifra puesta por la app (`{ "h": "H7", "v": "3" }`).
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum Parte {
    Texto { t: String },
    Hecho { h: String, v: String },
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

pub const FORMA: &str = "forma inválida";
pub const INEXISTENTE: &str = "hecho inexistente";
pub const SUELTA: &str = "cifra suelta";
pub const SIN_HECHOS: &str = "sin hechos";
pub const TEXTO: &str = "marca de texto";
pub const MAL_MARCA: &str = "marca inválida";

/// Pone el valor de cada `{Hn}`; error si cita un hecho que no está, si una marca no está suelta
/// si marca un hecho de texto, si trae algo que empieza como marca y no lo es, o si queda un
/// dígito fuera de una marca o de un código de zona del plan. Devuelve también el
/// texto en partes, con una parte `h` por cada marca puesta.
pub fn sustituir(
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

/// Motivo fijo de una cifra escrita con palabras.
pub const EN_PALABRAS: &str = "cifra en palabras";

/// Lista cerrada de cardinales desde «dos», sin tildes: ni «un», «una», «uno» (artículos) ni ordinales.
const CARDINALES: [&str; 61] = [
    "dos", "tres", "cuatro", "cinco", "seis", "siete", "ocho", "nueve", "diez", "once", "doce", "trece", "catorce",
    "quince", "dieciseis", "diecisiete", "dieciocho", "diecinueve", "veinte", "veintiun", "veintiuno", "veintiuna",
    "veintidos", "veintitres", "veinticuatro", "veinticinco", "veintiseis", "veintisiete", "veintiocho", "veintinueve",
    "treinta", "cuarenta", "cincuenta", "sesenta", "setenta", "ochenta", "noventa", "cien", "ciento", "doscientos",
    "doscientas", "trescientos", "trescientas", "cuatrocientos", "cuatrocientas", "quinientos", "quinientas",
    "seiscientos", "seiscientas", "setecientos", "setecientas", "ochocientos", "ochocientas", "novecientos",
    "novecientas", "mil", "millon", "millones", "docena", "decena", "centenar",
];

/// Minúsculas y sin tildes, para comparar palabras.
pub fn sin_tildes(texto: &str) -> String {
    texto
        .to_lowercase()
        .chars()
        .map(|c| match c {
            'á' | 'à' | 'ä' => 'a',
            'é' | 'è' | 'ë' => 'e',
            'í' | 'ì' | 'ï' => 'i',
            'ó' | 'ò' | 'ö' => 'o',
            'ú' | 'ù' | 'ü' => 'u',
            otra => otra,
        })
        .collect()
}

/// Las palabras del texto, en minúsculas y sin tildes.
pub fn palabras(texto: &str) -> Vec<String> {
    sin_tildes(texto).split(|c: char| !c.is_alphabetic()).filter(|p| !p.is_empty()).map(str::to_owned).collect()
}

/// Error si el texto trae una cifra escrita con palabras («ochenta y cinco», «doscientas»), como
/// palabra entera, sin importar mayúsculas ni tildes. Vale para lo que escribe el modelo y lo que edita una persona.
pub fn sin_cifras_en_palabras(texto: &str) -> Result<(), &'static str> {
    if palabras(texto).iter().any(|p| CARDINALES.contains(&p.as_str())) { Err(EN_PALABRAS) } else { Ok(()) }
}
