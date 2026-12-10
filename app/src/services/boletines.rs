//! Boletín por zona (bloque A del reto 2; ia-boletin S4 a S11). El modelo solo redacta con salida
//! estructurada y sin herramientas; las cifras van con la marca `{H1}`, las acciones salen de la
//! base de guías revisadas y «cuándo llamar» es fijo. Si el modelo falla, la plantilla fija.

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::config::ia::Ia;
use laravel::db;
use laravel::db::Json as JsonColumna;
use laravel::model::{create, update};

use crate::models::{Boletin, Decision, EstadoBoletin, EstadoIntervencion, Intervencion, InterruptorIa};
use crate::services::avisos::gsm;
use crate::services::guias::{self, Guia};
use crate::services::ia::marcas::{self, Hecho};
use crate::services::ia::{self, Fallo};
use crate::services::panel::{MINIMO_PUBLICO, Motor, nombre_de_medida};

/// S8: el único texto público con dígitos que no pasa por marcas.
pub const CUANDO_LLAMAR: &str = "En una emergencia llama al 123. Para reportes y trámites del Distrito, Línea 195.";
pub const H1_TEXTO: &str = "Inmuebles en riesgo crítico que bajarían de nivel en la zona";
/// Presupuesto de un lote: las zonas que no alcancen salen con plantilla (S9).
pub const TOTAL: Duration = Duration::from_secs(100);

const TITULO: usize = 80;
const RESUMEN: usize = 280;
const ITEM: usize = 120;
const ITEMS: usize = 3;
const GUIAS: usize = 3;
const SMS: usize = 160;

pub const MESES: [&str; 13] = [
    "enero", "febrero", "marzo", "abril", "mayo", "junio", "julio", "agosto", "septiembre", "setiembre", "octubre",
    "noviembre", "diciembre",
];
pub const PLAZOS: [&str; 5] = ["mañana", "la próxima semana", "este mes", "este año", "en pocos días"];

/// Motivos fijos por los que un texto no pasa (S6): nunca el texto del modelo.
pub const CIFRA: &str = "Las cifras solo van con la marca {H1} y el único código de zona permitido es el de esta zona.";
pub const MARCA: &str = "Marca inválida: la única marca es {H1} y solo cuando la zona la ofrece.";
pub const PLAZO: &str = "Quita los nombres de mes y las promesas de plazo.";
pub const ID_GUIA: &str = "No escribas el id de una guía dentro del texto: elígela en la lista de guías.";
pub const GUIA: &str = "Elige hasta tres guías revisadas de la lista de esta zona, sin repetir.";
const FORMA: &str = "La respuesta no tiene la forma pedida.";

/// Motivos fijos de la plantilla.
pub const EN_BLANCO: &str = "El boletín tiene el título, el resumen o el SMS vacío: edítalo antes de usarlo.";
pub const CANCELADA: &str = "La intervención de esta zona está cancelada: su boletín no se puede publicar.";
pub const NO_ACTIVA: &str = "La intervención de esta zona ya no está activa.";
pub const SIN_PLANTILLA: &str = "Ni la plantilla fija produjo un boletín válido para esta zona.";
pub const SIN_SERVIDOR: &str = "El servidor de IA no respondió.";
pub const NO_PASO: &str = "La respuesta de la IA no pasó la verificación dos veces.";
pub const SIN_TIEMPO: &str = "No alcanzó el tiempo del lote.";
pub const APAGADA: &str = "La IA se apagó durante la redacción.";
const CORREGIR: &str = "Tu respuesta no pasó la verificación. Responde de nuevo siguiendo todas las reglas.";

pub const SISTEMA: &str = r#"Redactas el boletín de una zona para la comunidad, en español sencillo de Colombia, con frases cortas y amables. Recibes en JSON la zona, su amenaza, la medida aprobada, el estado de la intervención, el nivel de riesgo, los hechos y las guías permitidas.

Reglas:
- No escribas cifras. Si existe el hecho H1 y lo quieres usar, escribe {H1} donde va la cifra; la app pone el número. Tampoco escribas cantidades con palabras (dos, tres, veinte, cien…): si no hay un hecho para esa cantidad, dilo sin número («varias», «las zonas financiadas»).
- H1 dice cuántos inmuebles que hoy están en riesgo crítico bajarían de nivel con la medida. No es el total de inmuebles en riesgo crítico de la zona: no escribas «hay {H1} inmuebles en riesgo crítico». Escríbelo así: «con la medida, {H1} inmuebles en riesgo crítico bajarían de nivel».
- El único código de zona que puedes escribir es el de esta zona. No nombres otras zonas.
- No escribas nombres de meses ni prometas plazos (mañana, la próxima semana, este mes, este año, en pocos días).
- No escribas montos, costos ni ids de guías dentro de los textos.
- En "guias" elige hasta tres ids de la lista recibida; la app pone su texto. No inventes acciones de seguridad.
- "titulo" hasta 80 caracteres, "resumen" hasta 280, "que_haremos" hasta tres frases de hasta 120 sobre la medida, "sms" hasta 160.
Responde solo con el objeto JSON pedido."#;

/// Lo que se sabe de una zona para su boletín. Solo esto sale al modelo (S4).
#[derive(Debug, Clone)]
pub struct Zona {
    pub codigo: String,
    /// Tipo de amenaza del motor (`incendio_forestal`).
    pub tipo: String,
    /// Clave de la medida del motor (`obra`).
    pub medida: String,
    pub estado: EstadoIntervencion,
    pub nivel: Option<&'static str>,
    pub hechos: Vec<Hecho>,
}

/// El texto de un boletín con marcas: lo que guarda la base y lo que edita Planeación.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Texto {
    pub titulo: String,
    pub resumen: String,
    pub que_haremos: Vec<String>,
    pub guias: Vec<String>,
    pub sms: String,
}

/// Un texto que no pasa: el campo y el motivo fijo.
#[derive(Debug, Clone, PartialEq)]
pub struct Rechazo {
    pub campo: String,
    pub motivo: String,
}

pub struct Redaccion {
    pub texto: Texto,
    /// El modelo que redactó; `None` con la plantilla.
    pub modelo: Option<String>,
    pub texto_de: &'static str,
    pub motivo: Option<&'static str>,
    pub ms: i64,
}

impl Zona {
    pub fn de(motor: &Motor, intervencion: &Intervencion) -> Self {
        let codigo = intervencion.zona.clone();
        let tipo = motor.plan.zonas.iter().find(|p| p.zona == codigo).map(|p| p.tipo.clone()).unwrap_or_default();
        let puntajes: Vec<f64> = motor.resultados.iter().filter(|r| r.id_zona == codigo).map(|r| r.puntaje).collect();
        let nivel = (!puntajes.is_empty()).then(|| motor.pesos.nivel(puntajes.iter().sum::<f64>() / puntajes.len() as f64));
        let bajan = crate::services::decisiones::bajan(motor, &codigo);
        Self {
            hechos: hechos(&codigo, bajan),
            codigo,
            tipo,
            medida: intervencion.medida.clone(),
            estado: intervencion.estado,
            nivel,
        }
    }

    /// Las guías revisadas que valen para la zona; ninguna si su amenaza no tiene guías revisadas (S2).
    pub fn guias(&self) -> Vec<&'static Guia> {
        guias_de(&self.tipo)
    }

    /// El mensaje del usuario: solo lo que permite S4.
    pub fn pedido(&self) -> Value {
        json!({
            "zona": self.codigo,
            "amenaza": amenaza(&self.tipo),
            "medida": nombre_de_medida(&self.medida),
            "estado_intervencion": self.estado.etiqueta(),
            "nivel": self.nivel,
            "hechos": self.hechos.iter().map(|h| json!({ "id": h.id, "descripcion": h.texto, "valor": h.valor, "unidad": h.unidad })).collect::<Vec<_>>(),
            "guias": self.guias().iter().map(|g| json!({ "id": g.id, "texto": g.texto })).collect::<Vec<_>>(),
        })
    }
}

/// `H1` solo si su valor alcanza `MINIMO_PUBLICO` (ia-boletin L3).
pub fn hechos(zona: &str, bajan: i64) -> Vec<Hecho> {
    if bajan < MINIMO_PUBLICO as i64 {
        return Vec::new();
    }
    vec![Hecho {
        id: "H1".to_owned(),
        texto: H1_TEXTO.to_owned(),
        valor: bajan.to_string(),
        unidad: "inmuebles".to_owned(),
        herramienta: "boletin".to_owned(),
        tipo: "zona".to_owned(),
        sujeto: Some(zona.to_owned()),
        medida: H1_TEXTO.to_owned(),
        numerico: true,
    }]
}

fn guias_de(tipo: &str) -> Vec<&'static Guia> {
    if guias::hay_de(tipo) { guias::para(tipo) } else { Vec::new() }
}

// ------------------------------------------------------------------ redacción (S5, S6, S7)

/// Una zona: una petición con `json_schema` estricto; si no pasa, un reintento; si vuelve a fallar
/// o el servidor no responde, la plantilla fija. El booleano es falso si el servidor falló, para
/// que el lote no siga llamándolo.
pub async fn redactar(config: &Ia, modelo: &str, zona: &Zona, inicio: Instant, total: Duration) -> (Redaccion, bool) {
    let desde = Instant::now();
    let mut mensajes = vec![
        json!({ "role": "system", "content": SISTEMA }),
        json!({ "role": "user", "content": zona.pedido().to_string() }),
    ];
    for intento in 0..2 {
        let mut cuerpo = ia::cuerpo(modelo, &mensajes);
        cuerpo["response_format"] = formato(zona);
        let respuesta = match ia::chat(config, cuerpo, inicio, total).await {
            Ok(r) => r,
            Err(fallo) => {
                let motivo = if fallo == Fallo::Tiempo { SIN_TIEMPO } else { SIN_SERVIDOR };
                return (con_plantilla(zona, motivo, desde), false);
            }
        };
        let contenido = respuesta["choices"][0]["message"]["content"].as_str().unwrap_or_default();
        let leido = marcas::leer_json(contenido).ok_or(FORMA).and_then(|v| leer_texto(&v).ok_or(FORMA));
        match leido.map(|t| (verificar(&t, &zona.codigo, &zona.tipo, &zona.hechos), t)) {
            Ok((Ok(()), texto)) => {
                return (Redaccion { texto, modelo: Some(modelo.to_owned()), texto_de: "ia", motivo: None, ms: desde.elapsed().as_millis() as i64 }, true);
            }
            Ok((Err(rechazo), _)) => tracing::info!(motivo = rechazo.motivo, "Boletín: la respuesta de la IA no pasó."),
            Err(motivo) => tracing::info!(motivo, "Boletín: la respuesta de la IA no pasó."),
        }
        if intento == 0 {
            mensajes.push(json!({ "role": "assistant", "content": contenido }));
            mensajes.push(json!({ "role": "user", "content": CORREGIR }));
        }
    }
    (con_plantilla(zona, NO_PASO, desde), true)
}

pub fn con_plantilla(zona: &Zona, motivo: &'static str, desde: Instant) -> Redaccion {
    tracing::info!(motivo, "Boletín con plantilla fija.");
    Redaccion { texto: plantilla(zona), modelo: None, texto_de: "plantilla", motivo: Some(motivo), ms: desde.elapsed().as_millis() as i64 }
}

/// `response_format` de S5; las longitudes se revisan después, con las marcas ya puestas.
pub fn formato(zona: &Zona) -> Value {
    let ids: Vec<&str> = zona.guias().iter().map(|g| g.id.as_str()).collect();
    let guias = if ids.is_empty() {
        json!({ "type": "array", "maxItems": 0, "items": { "type": "string" } })
    } else {
        json!({ "type": "array", "maxItems": GUIAS, "items": { "type": "string", "enum": ids } })
    };
    json!({
        "type": "json_schema",
        "json_schema": {
            "name": "boletin",
            "strict": true,
            "schema": {
                "type": "object",
                "additionalProperties": false,
                "required": ["titulo", "resumen", "que_haremos", "guias", "sms"],
                "properties": {
                    "titulo": { "type": "string" },
                    "resumen": { "type": "string" },
                    "que_haremos": { "type": "array", "maxItems": ITEMS, "items": { "type": "string" } },
                    "guias": guias,
                    "sms": { "type": "string" },
                },
            },
        },
    })
}

fn leer_texto(v: &Value) -> Option<Texto> {
    let lista = |v: &Value| v.as_array().map(|l| l.iter().map(|x| x.as_str().map(str::to_owned)).collect::<Option<Vec<_>>>());
    Some(Texto {
        titulo: v["titulo"].as_str()?.trim().to_owned(),
        resumen: v["resumen"].as_str()?.trim().to_owned(),
        que_haremos: lista(&v["que_haremos"])??.into_iter().map(|t| t.trim().to_owned()).collect(),
        guias: lista(&v["guias"])??,
        sms: v["sms"].as_str()?.trim().to_owned(),
    })
}

/// S6 sobre cada texto: marcas, cifras, código de zona, meses, plazos, ids de guía y longitudes
/// (con las marcas ya puestas); y las guías elegidas.
pub fn verificar(texto: &Texto, zona: &str, tipo: &str, hechos: &[Hecho]) -> Result<(), Rechazo> {
    let campos = [("titulo", &texto.titulo, TITULO, "El título"), ("resumen", &texto.resumen, RESUMEN, "El resumen")];
    for (campo, valor, maximo, nombre) in campos {
        revisar(valor, zona, hechos, maximo, nombre).map_err(|motivo| Rechazo { campo: campo.to_owned(), motivo })?;
    }
    revisar(&texto.sms, zona, hechos, SMS, "El SMS").map_err(|motivo| Rechazo { campo: "sms".to_owned(), motivo })?;
    if texto.que_haremos.len() > ITEMS {
        return Err(Rechazo { campo: "que_haremos".to_owned(), motivo: "«Qué haremos» lleva hasta tres frases.".to_owned() });
    }
    for (k, item) in texto.que_haremos.iter().enumerate() {
        revisar(item, zona, hechos, ITEM, "Cada frase de «Qué haremos»").map_err(|motivo| Rechazo { campo: format!("que_haremos.{k}"), motivo })?;
    }
    let validas = guias_de(tipo);
    let mut vistas: Vec<&str> = Vec::new();
    for id in &texto.guias {
        if vistas.contains(&id.as_str()) || !validas.iter().any(|g| &g.id == id) {
            return Err(Rechazo { campo: "guias".to_owned(), motivo: GUIA.to_owned() });
        }
        vistas.push(id);
    }
    if texto.guias.len() > GUIAS {
        return Err(Rechazo { campo: "guias".to_owned(), motivo: GUIA.to_owned() });
    }
    Ok(())
}

fn revisar(valor: &str, zona: &str, hechos: &[Hecho], maximo: usize, nombre: &str) -> Result<(), String> {
    let puesto = poner(valor, zona, hechos)?;
    if puesto.trim().is_empty() {
        return Err(format!("{nombre} no puede quedar vacío."));
    }
    if marcas_unidas(valor) {
        return Err(MARCA.to_owned());
    }
    // Se mide lo que de verdad sale: el SMS pasa por la misma normalización del aviso manual...
    if gsm(&puesto).chars().count() > maximo {
        return Err(format!("{nombre} puede tener hasta {maximo} caracteres."));
    }
    let minusculas = valor.to_lowercase();
    if guias::ids().iter().any(|id| minusculas.contains(&id.to_lowercase())) {
        return Err(ID_GUIA.to_owned());
    }
    let palabras: Vec<&str> = minusculas.split(|c: char| !c.is_alphabetic()).filter(|p| !p.is_empty()).collect();
    let frase = format!(" {} ", palabras.join(" "));
    if palabras.iter().any(|p| MESES.contains(p)) || PLAZOS.iter().any(|p| frase.contains(&format!(" {p} "))) {
        return Err(PLAZO.to_owned());
    }
    marcas::sin_cifras_en_palabras(valor).map_err(str::to_owned)
}

/// `{H1}/{H1}`, `{H1}:12` o `12:{H1}` se leen como fecha o razón: una marca no se une por `/` o `:`
/// a otra marca ni a un dígito.
fn marcas_unidas(valor: &str) -> bool {
    let c: Vec<char> = valor.chars().collect();
    (1..c.len().saturating_sub(1)).any(|i| {
        let (antes, despues) = (c[i - 1], c[i + 1]);
        matches!(c[i], '/' | ':')
            && (antes == '}' || antes.is_numeric())
            && (despues == '{' || despues.is_numeric())
            && (antes == '}' || despues == '{')
    })
}

/// El texto con el valor de cada `{H1}` puesto, o el motivo fijo si no pasa. El código de la
/// propia zona vale tal cual está escrito, sea cual sea su forma, pero no pegado a otra letra,
/// cifra o marca.
fn poner(valor: &str, zona: &str, hechos: &[Hecho]) -> Result<String, String> {
    let trozos: Vec<&str> = if zona.is_empty() { vec![valor] } else { valor.split(zona).collect() };
    let pega = |c: Option<char>, marca: char| c.is_some_and(|c| c.is_alphanumeric() || c == marca);
    let mut salida = String::with_capacity(valor.len());
    for (k, trozo) in trozos.iter().enumerate() {
        if k > 0 {
            if pega(trozos[k - 1].chars().last(), '}') || pega(trozo.chars().next(), '{') {
                return Err(CIFRA.to_owned());
            }
            salida.push_str(zona);
        }
        let (puesto, _) = marcas::sustituir(trozo, hechos, &[], &mut Vec::new())
            .map_err(|motivo| if motivo == marcas::SUELTA { CIFRA } else { MARCA }.to_owned())?;
        salida.push_str(&puesto);
    }
    Ok(salida)
}

/// Plantilla fija (S7): sin IA, a partir de la medida, la amenaza, `H1` si existe y las tres
/// primeras guías revisadas de la zona.
pub fn plantilla(zona: &Zona) -> Texto {
    let medida = nombre_de_medida(&zona.medida).to_lowercase();
    let amenaza = amenaza(&zona.tipo);
    let mut resumen = format!(
        "En la zona {}, con amenaza de {amenaza}, el Distrito aprobó esta medida: {medida}.",
        zona.codigo
    );
    if !zona.hechos.is_empty() {
        resumen.push_str(" Con el plan, {H1} inmuebles en riesgo crítico bajarían de nivel.");
    }
    let que_haremos: &[&str] = match zona.medida.as_str() {
        "reubicar" => &["Acompañar a las familias en mayor riesgo a una vivienda segura.", "Evitar que se vuelva a construir en el terreno en riesgo."],
        "obra" => &["Construir una obra que reduzca la amenaza en la zona.", "Contar a la comunidad cómo avanza la obra."],
        "mejoramiento" => &["Reforzar las viviendas más frágiles de la zona.", "Contar a las familias cómo avanza el trabajo."],
        "vigilar" => &["Visitar la zona para vigilar el riesgo.", "Controlar que no se construya en el terreno en riesgo."],
        _ => &["Informar a las familias sobre el riesgo de la zona.", "Explicar qué hacer antes y durante una emergencia."],
    };
    Texto {
        titulo: format!("Plan de prevención en la zona {}", zona.codigo),
        resumen,
        que_haremos: que_haremos.iter().map(|t| (*t).to_owned()).collect(),
        guias: zona.guias().iter().take(GUIAS).map(|g| g.id.clone()).collect(),
        sms: format!(
            "Zona {}: hay un plan de prevención ({medida}). Lee el boletín de tu zona y sigue sus recomendaciones.",
            zona.codigo
        ),
    }
}

fn amenaza(tipo: &str) -> &str {
    match guias::clave(tipo) {
        "inundacion" => "inundación",
        "incendio" => "incendio forestal",
        otro => otro,
    }
}

/// Zonas a la vez en un lote.
const A_LA_VEZ: usize = 3;

/// Un lote (S9): las zonas de a tres a la vez, en el orden recibido, dentro de `presupuesto`. Tras
/// un fallo del servidor, con la IA apagada o sin tiempo, las que faltan salen con plantilla.
pub async fn redactar_lote(config: &Ia, modelo: Option<&str>, zonas: Vec<Zona>, presupuesto: Duration) -> Vec<(Zona, Redaccion)> {
    let inicio = Instant::now();
    let vivo = AtomicBool::new(modelo.is_some());
    let mut salida = Vec::with_capacity(zonas.len());
    for grupo in zonas.chunks(A_LA_VEZ) {
        let (a, b, c) = tokio::join!(
            una(config, modelo, grupo.first(), inicio, presupuesto, &vivo),
            una(config, modelo, grupo.get(1), inicio, presupuesto, &vivo),
            una(config, modelo, grupo.get(2), inicio, presupuesto, &vivo),
        );
        salida.extend(grupo.iter().cloned().zip([a, b, c].into_iter().flatten()));
    }
    salida
}

async fn una(config: &Ia, modelo: Option<&str>, zona: Option<&Zona>, inicio: Instant, presupuesto: Duration, vivo: &AtomicBool) -> Option<Redaccion> {
    let zona = zona?;
    let desde = Instant::now();
    let Some(modelo) = modelo.filter(|_| vivo.load(Ordering::Relaxed)) else {
        return Some(con_plantilla(zona, SIN_SERVIDOR, desde));
    };
    if inicio.elapsed() >= presupuesto {
        return Some(con_plantilla(zona, SIN_TIEMPO, desde));
    }
    if !sigue_encendida().await {
        return Some(con_plantilla(zona, APAGADA, desde));
    }
    let (redaccion, sigue) = redactar(config, modelo, zona, inicio, presupuesto).await;
    if !sigue {
        vivo.store(false, Ordering::Relaxed);
    }
    Some(redaccion)
}

/// Si el texto de la redacción pasa la verificación de su zona.
pub fn valido(zona: &Zona, redaccion: &Redaccion) -> Result<(), Rechazo> {
    verificar(&redaccion.texto, &zona.codigo, &zona.tipo, &zona.hechos)
}

/// Guarda un borrador por zona en una transacción, releyendo el estado de cada intervención: una
/// zona que ya no está activa o cuyo texto no pasa no deja borrador y se informa con su motivo.
pub async fn guardar(decision: &Decision, redactadas: Vec<(Zona, Redaccion)>, user_id: Option<u64>) -> laravel::Result<(Vec<Boletin>, Vec<Value>)> {
    let origen = laravel::config().section::<Ia>().origen.clone();
    db::transaction(async |_| {
        // La redacción tarda: si la decisión se borró entretanto (reinicio de la demo), no queda nada que guardar.
        if Decision::find(decision.id).await?.is_none() {
            return Err(laravel::abort(404));
        }
        let (mut guardados, mut sin_boletin) = (Vec::new(), Vec::new());
        for (zona, redaccion) in &redactadas {
            let activa = Intervencion::query()
                .filter(Intervencion::decision_id.eq(decision.id) & Intervencion::zona.eq(zona.codigo.clone()))
                .order_by(Intervencion::id.desc())
                .first()
                .await?
                .is_some_and(|i| i.estado.es_activa());
            let motivo = if !activa {
                Some(NO_ACTIVA)
            } else {
                valido(zona, redaccion).err().map(|_| SIN_PLANTILLA)
            };
            if let Some(motivo) = motivo {
                tracing::info!(motivo, "Boletín: la zona queda sin borrador.");
                sin_boletin.push(json!({ "zona": zona.codigo, "motivo": motivo }));
                continue;
            }
            update!(Boletin::query().filter(
                Boletin::decision_id.eq(decision.id)
                    & Boletin::zona.eq(zona.codigo.clone())
                    & Boletin::estado.eq(EstadoBoletin::Borrador)
            ) {
                estado: EstadoBoletin::Retirado,
            })
            .await?;
            guardados.push(
                create!(Boletin {
                    version: decision.version,
                    decision_id: decision.id,
                    zona: zona.codigo.clone(),
                    estado: EstadoBoletin::Borrador,
                    contenido: JsonColumna(contenido(zona, redaccion)),
                    modelo: redaccion.modelo.clone(),
                    origen: redaccion.modelo.as_ref().map(|_| origen.clone()),
                    ms: redaccion.ms,
                    creado_por: user_id,
                    publicado_por: None::<u64>,
                    publicado_en: None::<laravel::time::Timestamp>,
                })
                .await?,
            );
        }
        Ok((guardados, sin_boletin))
    })
    .await
}

/// Título, resumen o SMS vacíos al poner las marcas: no se publica ni sirve de aviso.
pub fn en_blanco(b: &Boletin) -> bool {
    let vista = vista(b);
    ["titulo", "resumen", "sms"].iter().any(|k| vista[k].as_str().is_none_or(|t| t.trim().is_empty()))
}

// ------------------------------------------------------------------ guardado y contrato (S10, S11)

/// Lo que se guarda en `contenido`.
pub fn contenido(zona: &Zona, redaccion: &Redaccion) -> Value {
    json!({
        "tipo": zona.tipo,
        "medida": zona.medida,
        "texto_de": redaccion.texto_de,
        "motivo_plantilla": redaccion.motivo,
        "plantilla": redaccion.texto,
        "hechos": zona.hechos,
    })
}

pub fn texto_de(b: &Boletin) -> Option<Texto> {
    serde_json::from_value(b.contenido.0["plantilla"].clone()).ok()
}

pub fn hechos_de(b: &Boletin) -> Vec<Hecho> {
    b.contenido.0["hechos"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|h| {
            Some(Hecho {
                id: h["id"].as_str()?.to_owned(),
                texto: h["texto"].as_str()?.to_owned(),
                valor: h["valor"].as_str()?.to_owned(),
                unidad: h["unidad"].as_str()?.to_owned(),
                herramienta: "boletin".to_owned(),
                tipo: "zona".to_owned(),
                sujeto: Some(b.zona.clone()),
                medida: H1_TEXTO.to_owned(),
                numerico: true,
            })
        })
        .collect()
}

pub fn tipo_de(b: &Boletin) -> &str {
    b.contenido.0["tipo"].as_str().unwrap_or_default()
}

/// Lo que verá la comunidad: marcas puestas, acciones con su fuente y «cuándo llamar».
pub fn vista(b: &Boletin) -> Value {
    let Some(texto) = texto_de(b) else {
        return Value::Null;
    };
    let hechos = hechos_de(b);
    let poner = |t: &str| poner(t, &b.zona, &hechos).unwrap_or_default();
    let validas = guias_de(tipo_de(b));
    let acciones: Vec<Value> = texto
        .guias
        .iter()
        .filter_map(|id| validas.iter().find(|g| &g.id == id))
        .map(|g| json!({ "id": g.id, "texto": g.texto, "fuente": g.fuente, "url": g.url }))
        .collect();
    json!({
        "titulo": poner(&texto.titulo),
        "resumen": poner(&texto.resumen),
        "que_haremos": texto.que_haremos.iter().map(|t| poner(t)).collect::<Vec<_>>(),
        "sms": poner(&texto.sms),
        "acciones": acciones,
        "cuando_llamar": CUANDO_LLAMAR,
    })
}

/// El contrato de Planeación (S10).
pub fn json(b: &Boletin) -> Value {
    let c = &b.contenido.0;
    let tipo = tipo_de(b);
    let mut cuerpo = json!({
        "id": b.id,
        "decision_id": b.decision_id,
        "zona": b.zona,
        "amenaza": guias::clave(tipo),
        "medida": nombre_de_medida(c["medida"].as_str().unwrap_or_default()),
        "estado": b.estado,
        "texto_de": c["texto_de"],
        "motivo_plantilla": c["motivo_plantilla"],
        "plantilla": c["plantilla"],
        "vista": vista(b),
        "hechos": hechos_de(b).iter().map(|h| json!({ "id": h.id, "texto": h.texto, "valor": h.valor, "unidad": h.unidad })).collect::<Vec<_>>(),
        "guias_disponibles": guias_de(tipo).iter().map(|g| json!({ "id": g.id, "texto": g.texto, "fuente": g.fuente, "url": g.url, "amenaza": g.amenaza })).collect::<Vec<_>>(),
        "modelo": b.modelo,
        "origen": b.origen,
        "ms": b.ms,
        "creado_en": b.created_at,
        "publicado_en": b.publicado_en,
    });
    if !guias::hay_de(tipo) {
        cuerpo["aviso"] = json!("No hay guías revisadas para la amenaza de esta zona: el boletín sale sin acciones.");
    }
    cuerpo
}

/// Lo público (S11): nada de `sms`, ids, modelo, quién publicó ni montos.
pub fn publico(b: &Boletin) -> Value {
    let vista = vista(b);
    json!({
        "titulo": vista["titulo"],
        "resumen": vista["resumen"],
        "que_haremos": vista["que_haremos"],
        "acciones": vista["acciones"].as_array().into_iter().flatten().map(|a| json!({ "texto": a["texto"], "fuente": a["fuente"], "url": a["url"] })).collect::<Vec<_>>(),
        "cuando_llamar": CUANDO_LLAMAR,
        "publicado_en": b.publicado_en,
        "con_ia": b.contenido.0["texto_de"] == "ia",
    })
}

/// Pone `zonas[id].boletin` con el publicado de la versión `v` en cada zona cuya última
/// intervención no está cancelada. Igual para los tres roles.
pub async fn agregar_publicados(vista: &mut Value, v: i64, ultimas: &BTreeMap<String, EstadoIntervencion>) -> laravel::Result<()> {
    let publicados = Boletin::query()
        .filter(Boletin::version.eq(v) & Boletin::estado.eq(EstadoBoletin::Publicado))
        .order_by(Boletin::id)
        .get()
        .await?;
    let Some(zonas) = vista["zonas"].as_object_mut() else {
        return Ok(());
    };
    for b in &publicados {
        if !ultimas.get(&b.zona).is_some_and(|e| e.es_activa()) {
            continue;
        }
        if let Some(z) = zonas.get_mut(&b.zona).and_then(Value::as_object_mut) {
            z.insert("boletin".to_owned(), publico(b));
        }
    }
    Ok(())
}

/// Si la IA sigue encendida a mitad del lote; un error de la base cuenta como apagada.
pub async fn sigue_encendida() -> bool {
    InterruptorIa::actual().await.unwrap_or(false)
}

