//! Biblioteca de explicaciones para «Mi vivienda» (bloque B del reto 2; ia-biblioteca S2 a S10).
//! Una explicación por combinación (amenaza de la zona, nivel del inmueble, medida de la zona),
//! redactada de antemano con salida estructurada y sin herramientas. El modelo solo escribe
//! marcadores de una lista cerrada; los valores los pone el código al mostrarla. Las acciones salen
//! de la base de guías revisadas. Si el modelo falla, la plantilla fija.

use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::config::ia::Ia;
use crate::models::{EstadoExplicacion, Explicacion};
use crate::services::boletines::{self, MESES, PLAZOS};
use crate::services::guias::{self, Guia};
use crate::services::ia::{self, Fallo, marcas};
use crate::services::panel::{Motor, Version, nombre_de_medida};

/// Presupuesto de una petición de generación (S7): lo que no alcance queda pendiente.
pub const PRESUPUESTO: Duration = Duration::from_secs(90);

/// Combinaciones que se piden a la vez dentro del presupuesto.
pub const A_LA_VEZ: usize = 3;
const PALABRAS: usize = 60;
const FRASES: usize = 3;
const GUIAS: usize = 3;

/// Lista cerrada de marcadores (S5): nombre, qué significa y el campo de `POST /api/vivienda` del
/// que sale el valor. Todos son campos que esa ruta ya muestra a quien consulta su vivienda.
pub const MARCADORES: [(&str, &str, &str); 5] = [
    ("nivel", "El nivel de riesgo de la vivienda (crítico, alto, medio o bajo).", "vivienda.n"),
    ("puntaje", "El puntaje de riesgo de la vivienda, de cero a cien.", "vivienda.p"),
    ("medida", "La medida que el plan propone para la vivienda.", "vivienda.medida"),
    ("barrio", "El barrio de la vivienda.", "vivienda.b"),
    ("zona", "El nombre de la zona de la vivienda.", "zona.nom"),
];

/// Motivos fijos por los que un texto no pasa (S6): nunca el texto del modelo.
pub const MARCADOR: &str = "Marcador fuera de la lista.";
pub const LLAVE: &str = "Llave sin cerrar o sin abrir.";
pub const CIFRA: &str = "Dígito suelto: las cifras solo van con marcadores.";
pub const ID_GUIA: &str = "Id de guía dentro del texto.";
pub const PLAZO: &str = "Nombre de mes o promesa de plazo.";
pub const GUIA: &str = "Guías inexistentes, sin revisar, repetidas, de otra amenaza o más de tres.";
pub const LARGO: &str = "Resumen vacío o de más de sesenta palabras, o «por qué» sin frases o con más de tres.";
const FORMA: &str = "La respuesta no tiene la forma pedida.";

/// Motivos fijos de la plantilla.
pub const SIN_SERVIDOR: &str = "El servidor de IA no respondió.";
pub const NO_PASO: &str = "La respuesta de la IA no pasó la verificación dos veces.";

pub const APAGADA: &str = "La IA está apagada. Enciéndela para generar la biblioteca.";
const CORREGIR: &str = "Tu respuesta no pasó la verificación. Responde de nuevo siguiendo todas las reglas.";

pub const SISTEMA: &str = r#"Redactas, en español sencillo de Colombia, la explicación que verá una familia sobre el riesgo de su vivienda. Recibes en JSON una combinación genérica (amenaza, nivel de riesgo y medida del plan para la zona), la lista de marcadores permitidos y las guías permitidas. No conoces ninguna vivienda concreta.

Reglas:
- No escribas cifras. Para un dato de la vivienda escribe solo un marcador de la lista, entre llaves, por ejemplo {nivel}; la app pone el valor. Tampoco escribas cantidades con palabras (dos, tres, veinte, cien…): si no hay un hecho para esa cantidad, dilo sin número («varias», «las zonas financiadas»).
- No uses otras llaves ni otros marcadores.
- No escribas nombres de meses ni prometas plazos (mañana, la próxima semana, este mes, este año, en pocos días).
- No escribas ids de guías dentro de los textos.
- "resumen": hasta sesenta palabras. "por_que": entre una y tres frases, una por elemento, sobre por qué la vivienda tiene ese nivel y por qué esa medida.
- En "guias" elige hasta tres ids de la lista recibida; la app pone su texto. No inventes acciones de seguridad.
Responde solo con el objeto JSON pedido."#;

/// Un trío (amenaza de la zona, nivel del inmueble, medida de la zona) con las claves del motor
/// (S2); la amenaza con el nombre de las guías (`incendio`).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Combinacion {
    pub amenaza: String,
    pub nivel: String,
    pub medida: String,
}

/// El texto con marcadores: lo que guarda la base.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Texto {
    pub resumen: String,
    pub por_que: Vec<String>,
    pub guias: Vec<String>,
}

pub struct Redaccion {
    pub texto: Texto,
    pub texto_de: &'static str,
    pub motivo: Option<&'static str>,
    pub modelo: Option<String>,
    pub ms: i64,
}

impl Combinacion {
    /// `inundacion|alto|obra`.
    pub fn clave(&self) -> String {
        format!("{}|{}|{}", self.amenaza, self.nivel, self.medida)
    }

    pub fn de_clave(clave: &str) -> Option<Self> {
        let mut partes = clave.split('|');
        let (amenaza, nivel, medida) = (partes.next()?, partes.next()?, partes.next()?);
        if partes.next().is_some() || [amenaza, nivel, medida].iter().any(|p| p.is_empty()) {
            return None;
        }
        Some(Self { amenaza: amenaza.to_owned(), nivel: nivel.to_owned(), medida: medida.to_owned() })
    }

    /// Las guías revisadas de la amenaza y las `general`.
    pub fn guias(&self) -> Vec<&'static Guia> {
        guias::para(&self.amenaza)
    }

    /// El mensaje del usuario: solo lo que permite S3.
    pub fn pedido(&self) -> Value {
        json!({
            "amenaza": { "clave": self.amenaza, "nombre": nombre_de_amenaza(&self.amenaza).to_lowercase() },
            "nivel": { "clave": self.nivel, "nombre": nombre_de_nivel(&self.nivel) },
            "medida": { "clave": self.medida, "nombre": nombre_de_medida(&self.medida) },
            "marcadores": MARCADORES.iter().map(|(n, q, _)| json!({ "nombre": format!("{{{n}}}"), "que_es": q })).collect::<Vec<_>>(),
            "guias": self.guias().iter().map(|g| json!({ "id": g.id, "texto": g.texto })).collect::<Vec<_>>(),
        })
    }
}

/// Las combinaciones que existen en la versión, sin repetir y en orden (S2).
pub fn combinaciones(motor: &Motor) -> Vec<Combinacion> {
    let mut todas: Vec<Combinacion> =
        motor.resultados.iter().filter_map(|r| de_vivienda(motor, &r.id_zona, &r.nivel, r.medida.as_deref()?)).collect();
    todas.sort();
    todas.dedup();
    todas
}

/// La combinación de una vivienda: la amenaza de su zona, y su nivel y su medida, los mismos que
/// muestra `POST /api/vivienda` (así `{medida}` dice lo mismo que el texto). `None` si la zona no
/// está en el plan o falta el nivel o la medida.
pub fn de_vivienda(motor: &Motor, zona: &str, nivel: &str, medida: &str) -> Option<Combinacion> {
    let plan = motor.plan.zonas.iter().find(|p| p.zona == zona)?;
    (!nivel.is_empty() && !medida.is_empty()).then(|| Combinacion {
        amenaza: guias::clave(&plan.tipo).to_owned(),
        nivel: nivel.to_owned(),
        medida: medida.to_owned(),
    })
}

// ------------------------------------------------------------------ marcadores y verificación (S5, S6)

/// Pone el valor de cada marcador; error si hay un marcador fuera de la lista (o sin valor), una
/// llave sin cerrar o sin abrir, o un dígito fuera de un marcador.
pub fn llenar(texto: &str, valor: impl Fn(&str) -> Option<String>) -> Result<String, &'static str> {
    let mut salida = String::with_capacity(texto.len());
    let mut resto = texto.chars();
    while let Some(c) = resto.next() {
        match c {
            '{' => {
                let mut nombre = String::new();
                loop {
                    match resto.next() {
                        Some('}') => break,
                        Some('{') | None => return Err(LLAVE),
                        Some(x) => nombre.push(x),
                    }
                }
                if !MARCADORES.iter().any(|(n, _, _)| *n == nombre) {
                    return Err(MARCADOR);
                }
                salida.push_str(&valor(&nombre).ok_or(MARCADOR)?);
            }
            '}' => return Err(LLAVE),
            c if c.is_numeric() => return Err(CIFRA),
            c => salida.push(c),
        }
    }
    Ok(salida)
}

/// S6 sobre cada texto (marcadores, llaves, dígitos, ids de guía, meses y plazos), las longitudes
/// de S4 y las guías elegidas.
pub fn verificar(texto: &Texto, amenaza: &str) -> Result<(), &'static str> {
    for t in std::iter::once(&texto.resumen).chain(&texto.por_que) {
        revisar(t)?;
    }
    let palabras = llenar(&texto.resumen, |_| Some("x".to_owned()))?.split_whitespace().count();
    if palabras == 0
        || palabras > PALABRAS
        || texto.por_que.is_empty()
        || texto.por_que.len() > FRASES
        || texto.por_que.iter().any(|f| f.trim().is_empty())
    {
        return Err(LARGO);
    }
    let validas = guias::para(amenaza);
    let mut vistas: Vec<&str> = Vec::new();
    for id in &texto.guias {
        if vistas.contains(&id.as_str()) || !validas.iter().any(|g| &g.id == id) {
            return Err(GUIA);
        }
        vistas.push(id);
    }
    if texto.guias.len() > GUIAS {
        return Err(GUIA);
    }
    Ok(())
}

fn revisar(texto: &str) -> Result<(), &'static str> {
    llenar(texto, |_| Some(String::new()))?;
    let minusculas = texto.to_lowercase();
    if guias::ids().iter().any(|id| minusculas.contains(&id.to_lowercase())) {
        return Err(ID_GUIA);
    }
    let palabras: Vec<&str> = minusculas.split(|c: char| !c.is_alphabetic()).filter(|p| !p.is_empty()).collect();
    let frase = format!(" {} ", palabras.join(" "));
    if palabras.iter().any(|p| MESES.contains(p)) || PLAZOS.iter().any(|p| frase.contains(&format!(" {p} "))) {
        return Err(PLAZO);
    }
    marcas::sin_cifras_en_palabras(texto)
}

/// Plantilla fija (principio 6): sin IA, determinista, con las mismas reglas de S6.
pub fn plantilla(c: &Combinacion) -> Texto {
    let amenaza = nombre_de_amenaza(&c.amenaza).to_lowercase();
    let medida = nombre_de_medida(&c.medida).to_lowercase();
    let por_nivel = match c.nivel.as_str() {
        "critico" => "La amenaza de la zona y la forma de la vivienda la ponen entre las de mayor riesgo.",
        "alto" => "La amenaza de la zona y la vivienda suman un riesgo alto que conviene atender.",
        "medio" => "El riesgo es moderado: conviene prepararse y seguir las recomendaciones.",
        _ => "El riesgo es bajo, pero la amenaza de la zona sigue presente.",
    };
    let por_medida = match c.medida.as_str() {
        "reubicar" => "Reubicar es la medida que más protege a las familias cuando el terreno no es seguro.",
        "obra" => "Una obra en la zona reduce la amenaza para tu vivienda y las cercanas.",
        "mejoramiento" => "Reforzar las viviendas más frágiles reduce el daño si llega una emergencia.",
        "vigilar" => "Vigilar la zona evita que se construya donde el terreno no es seguro.",
        _ => "Informar a las familias ayuda a actuar a tiempo ante una emergencia.",
    };
    Texto {
        resumen: format!(
            "Tu vivienda en el barrio {{barrio}} tiene riesgo {{nivel}} por {amenaza}, con un puntaje de riesgo de {{puntaje}}. Para tu vivienda, el plan propone: {medida}."
        ),
        por_que: vec![
            por_nivel.to_owned(),
            por_medida.to_owned(),
            "Las recomendaciones de abajo vienen de fuentes oficiales.".to_owned(),
        ],
        guias: c.guias().iter().take(GUIAS).map(|g| g.id.clone()).collect(),
    }
}

pub fn con_plantilla(c: &Combinacion, motivo: &'static str, desde: Instant) -> Redaccion {
    tracing::info!(motivo, clave = c.clave(), "Explicación con plantilla fija.");
    Redaccion { texto: plantilla(c), texto_de: "plantilla", motivo: Some(motivo), modelo: None, ms: desde.elapsed().as_millis() as i64 }
}

// ------------------------------------------------------------------ generación (S4, S7)

/// De a [`A_LA_VEZ`], en el orden recibido, mientras quede presupuesto y la IA siga encendida;
/// `None` es pendiente. Un fallo del servidor en una deja esa con plantilla y sigue con las demás.
pub async fn generar(config: &Ia, combinaciones: &[Combinacion], presupuesto: Duration) -> Vec<Option<Redaccion>> {
    let inicio = Instant::now();
    let mut modelo: Option<Option<String>> = None;
    let mut salida = Vec::with_capacity(combinaciones.len());
    for tanda in combinaciones.chunks(A_LA_VEZ) {
        if inicio.elapsed() >= presupuesto || !boletines::sigue_encendida().await {
            salida.extend(tanda.iter().map(|_| None));
            continue;
        }
        if modelo.is_none() {
            modelo = Some(ia::modelo(config).await);
        }
        let Some(m) = modelo.clone().flatten() else {
            salida.extend(tanda.iter().map(|c| Some(con_plantilla(c, SIN_SERVIDOR, Instant::now()))));
            continue;
        };
        let una = |k: usize| {
            let m = m.clone();
            async move {
                match tanda.get(k) {
                    Some(c) => Some(redactar(config, &m, c, inicio, presupuesto).await),
                    None => None,
                }
            }
        };
        let (a, b, c) = tokio::join!(una(0), una(1), una(2));
        salida.extend([a, b, c].into_iter().flatten());
    }
    salida
}

/// Una petición con `json_schema` estricto; si no pasa, un reintento; si vuelve a fallar, plantilla.
/// `None` si se acabó el presupuesto.
async fn redactar(config: &Ia, modelo: &str, c: &Combinacion, inicio: Instant, presupuesto: Duration) -> Option<Redaccion> {
    let desde = Instant::now();
    let mut mensajes = vec![
        json!({ "role": "system", "content": SISTEMA }),
        json!({ "role": "user", "content": c.pedido().to_string() }),
    ];
    for intento in 0..2 {
        let mut cuerpo = ia::cuerpo(modelo, &mensajes);
        cuerpo["response_format"] = formato(c);
        let respuesta = match ia::chat(config, cuerpo, inicio, presupuesto).await {
            Ok(r) => r,
            Err(Fallo::Tiempo) => return None,
            Err(_) => return Some(con_plantilla(c, SIN_SERVIDOR, desde)),
        };
        let contenido = respuesta["choices"][0]["message"]["content"].as_str().unwrap_or_default();
        let leido = marcas::leer_json(contenido).and_then(|v| serde_json::from_value::<Texto>(v).ok()).ok_or(FORMA);
        match leido.and_then(|t| verificar(&t, &c.amenaza).map(|()| t)) {
            Ok(texto) => {
                let ms = desde.elapsed().as_millis() as i64;
                return Some(Redaccion { texto, texto_de: "ia", motivo: None, modelo: Some(modelo.to_owned()), ms });
            }
            Err(motivo) => tracing::info!(motivo, clave = c.clave(), "Explicación: la respuesta de la IA se descartó."),
        }
        if intento == 0 {
            mensajes.push(json!({ "role": "assistant", "content": contenido }));
            mensajes.push(json!({ "role": "user", "content": CORREGIR }));
        }
    }
    Some(con_plantilla(c, NO_PASO, desde))
}

/// `response_format` de S4; las palabras y frases se revisan después.
pub fn formato(c: &Combinacion) -> Value {
    let ids: Vec<&str> = c.guias().iter().map(|g| g.id.as_str()).collect();
    json!({
        "type": "json_schema",
        "json_schema": {
            "name": "explicacion",
            "strict": true,
            "schema": {
                "type": "object",
                "additionalProperties": false,
                "required": ["resumen", "por_que", "guias"],
                "properties": {
                    "resumen": { "type": "string" },
                    "por_que": { "type": "array", "minItems": 1, "maxItems": FRASES, "items": { "type": "string" } },
                    "guias": { "type": "array", "maxItems": GUIAS, "items": { "type": "string", "enum": ids } },
                },
            },
        },
    })
}

// ------------------------------------------------------------------ guardado y contrato (S8, S9)

/// Lo que se guarda en `contenido`.
pub fn contenido(c: &Combinacion, r: &Redaccion) -> Value {
    json!({
        "amenaza": c.amenaza,
        "nivel": c.nivel,
        "medida": c.medida,
        "texto_de": r.texto_de,
        "motivo_plantilla": r.motivo,
        "plantilla": r.texto,
    })
}

fn texto_de(e: &Explicacion) -> Option<Texto> {
    serde_json::from_value(e.contenido.0["plantilla"].clone()).ok()
}

/// Las claves de la versión `v` que ya tienen un borrador o una aprobada.
pub async fn vigentes(v: i64) -> laravel::Result<Vec<String>> {
    let lista = Explicacion::query()
        .filter(Explicacion::version.eq(v) & Explicacion::estado.ne(EstadoExplicacion::Retirada))
        .get()
        .await?;
    Ok(lista.into_iter().map(|e| e.clave).collect())
}

/// El texto con los valores puestos y las acciones con su fuente; `None` si algún marcador no tiene valor.
fn vista(e: &Explicacion, valor: impl Fn(&str) -> Option<String>) -> Option<Value> {
    let texto = texto_de(e)?;
    let amenaza = e.contenido.0["amenaza"].as_str().unwrap_or_default();
    let por_que = texto.por_que.iter().map(|f| llenar(f, &valor)).collect::<Result<Vec<_>, _>>().ok()?;
    let validas = guias::para(amenaza);
    let acciones: Vec<Value> = texto
        .guias
        .iter()
        .filter_map(|id| validas.iter().find(|g| &g.id == id))
        .map(|g| json!({ "texto": g.texto, "fuente": g.fuente, "url": g.url }))
        .collect();
    Some(json!({ "resumen": llenar(&texto.resumen, &valor).ok()?, "por_que": por_que, "acciones": acciones }))
}

/// Valores de muestra para la vista de ejemplo de Planeación.
fn de_ejemplo(c: &Combinacion, nombre: &str) -> Option<String> {
    Some(match nombre {
        "nivel" => nombre_de_nivel(&c.nivel).to_owned(),
        "puntaje" => match c.nivel.as_str() {
            "critico" => "85,0",
            "alto" => "65,0",
            "medio" => "45,0",
            _ => "20,0",
        }
        .to_owned(),
        "medida" => nombre_de_medida(&c.medida).to_owned(),
        "barrio" => "Barrio de ejemplo".to_owned(),
        "zona" => "Zona de ejemplo".to_owned(),
        _ => return None,
    })
}

/// El contrato de Planeación.
pub fn json(e: &Explicacion) -> Value {
    let c = &e.contenido.0;
    let combinacion = Combinacion::de_clave(&e.clave);
    let ejemplo = combinacion.as_ref().and_then(|k| vista(e, |n| de_ejemplo(k, n)));
    let campo = |k: &str| c[k].as_str().unwrap_or_default().to_owned();
    json!({
        "id": e.id,
        "clave": e.clave,
        "amenaza": nombre_de_amenaza(&campo("amenaza")),
        "nivel": capitalizar(nombre_de_nivel(&campo("nivel"))),
        "medida": nombre_de_medida(&campo("medida")),
        "estado": e.estado,
        "texto_de": c["texto_de"],
        "motivo_plantilla": c["motivo_plantilla"],
        "plantilla": c["plantilla"],
        "ejemplo": ejemplo,
        "marcadores": MARCADORES.iter().map(|(n, q, _)| json!({ "nombre": format!("{{{n}}}"), "que_es": q })).collect::<Vec<_>>(),
        "modelo": e.modelo,
        "ms": e.ms,
        "creada_en": e.created_at,
        "aprobada_en": e.aprobada_en,
    })
}

/// `explicacion` de `POST /api/vivienda` (S9): la aprobada de la versión activa para la
/// combinación de la vivienda, con los marcadores llenos desde la misma respuesta. Nunca llama al modelo.
pub async fn para_vivienda(version: &Version, respuesta: &Value) -> laravel::Result<Option<Value>> {
    let Some(motor) = version.motor() else {
        return Ok(None);
    };
    if respuesta["estado"] != "vivienda" {
        return Ok(None);
    }
    let campo = |grupo: &str, clave: &str| respuesta[grupo][clave].as_str().unwrap_or_default();
    let Some(c) = de_vivienda(motor, campo("zona", "id"), campo("vivienda", "n"), campo("vivienda", "me")) else {
        return Ok(None);
    };
    let aprobada = Explicacion::query()
        .filter(
            Explicacion::version.eq(version.v)
                & Explicacion::clave.eq(c.clave())
                & Explicacion::estado.eq(EstadoExplicacion::Aprobada),
        )
        .order_by(Explicacion::id.desc())
        .first()
        .await?;
    let Some(e) = aprobada else {
        return Ok(None);
    };
    let Some(mut publica) = vista(&e, |n| valor_de_vivienda(respuesta, n)) else {
        tracing::warn!(clave = e.clave, "La explicación aprobada no se pudo llenar para esta vivienda.");
        return Ok(None);
    };
    publica["con_ia"] = json!(e.contenido.0["texto_de"] == "ia");
    Ok(Some(publica))
}

/// El valor de un marcador, tomado del campo de la respuesta de `POST /api/vivienda` que indica `MARCADORES`.
fn valor_de_vivienda(respuesta: &Value, nombre: &str) -> Option<String> {
    let (_, _, campo) = MARCADORES.iter().find(|(n, _, _)| *n == nombre)?;
    let (grupo, clave) = campo.split_once('.')?;
    let valor = &respuesta[grupo][clave];
    let texto = match valor {
        Value::String(s) if nombre == "nivel" => nombre_de_nivel(s).to_owned(),
        Value::String(s) => s.clone(),
        // Como lo muestra la app (`toLocaleString('es-CO')` con un decimal): «83,7».
        Value::Number(n) => format!("{:.1}", n.as_f64()?).replace('.', ","),
        _ => return None,
    };
    (!texto.trim().is_empty()).then_some(texto)
}

fn nombre_de_nivel(nivel: &str) -> &str {
    match nivel {
        "critico" => "crítico",
        otro => otro,
    }
}

fn nombre_de_amenaza(amenaza: &str) -> &str {
    match amenaza {
        "inundacion" => "Inundación",
        "deslizamiento" => "Deslizamiento",
        "incendio" => "Incendio forestal",
        otro => otro,
    }
}

fn capitalizar(texto: &str) -> String {
    let mut letras = texto.chars();
    letras.next().map(|p| p.to_uppercase().chain(letras).collect()).unwrap_or_default()
}
