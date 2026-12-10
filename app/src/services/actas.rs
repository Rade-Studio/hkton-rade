//! Acta de la decisión (bloque D del reto 2; ia-acta S2 a S6). Las cifras son hechos numerados de
//! la decisión guardada y sus intervenciones; el modelo solo redacta tres párrafos con marcas
//! `{Hn}`, con salida estructurada y sin herramientas. Las tablas, el aviso fijo y la línea de quién
//! aprobó los arma el código. Si el modelo falla, la plantilla fija.

use std::time::{Duration, Instant};

use serde_json::{Value, json};

use crate::config::ia::Ia;
use crate::models::{Acta, Criterio, Decision, Intervencion, SegundaOpinion};
use crate::services::decisiones::con_puntos;
use crate::services::ia::marcas::{self, Hecho};
use crate::services::ia::{self, Fallo};
use crate::services::panel::nombre_de_medida;

/// La frase fija de riesgo esperado (S6): la pone el código, nunca el modelo.
pub const AVISO: &str = "Las cifras de riesgo de esta acta son esperadas. Se confirman cuando Campo verifique cada intervención.";
/// Límite total de la redacción, como la segunda opinión.
pub const TOTAL: Duration = Duration::from_secs(120);
const PARRAFO: usize = 900;

/// Expresiones que afirman un resultado ya logrado (S6): un párrafo que las use se descarta. Se
/// comparan sin tildes ni mayúsculas, como palabras enteras; las que terminan en «protegid» valen
/// para cualquier terminación.
const LOGROS: [&str; 23] = [
    "se logró", "se lograron", "logramos", "se redujo", "se redujeron", "redujimos", "se eliminó", "se eliminaron",
    "quedó protegid", "quedaron protegid", "se protegió", "se protegieron", "ya bajó", "ya bajaron", "se evitó", "ya no hay riesgo",
    "redujo", "redujeron", "bajaron", "disminuyó", "disminuyeron", "ya está protegid", "ya están protegid",
];

/// «bajó» se compara con su tilde: sin ella es «bajo» («riesgo bajo», «bajo la estrategia»), que no afirma nada.
const BAJO_CON_TILDE: &str = "bajó";

/// Motivos fijos por los que un párrafo no pasa.
pub const MARKDOWN: &str = "formato Markdown";
pub const LOGRADO: &str = "resultado logrado";

/// Motivos fijos de la plantilla: nunca el texto del modelo.
pub const APAGADA: &str = "La IA está apagada.";
pub const SIN_CONFIGURAR: &str = "La IA no está configurada.";
pub const SIN_SERVIDOR: &str = "El servidor de IA no respondió.";
pub const NO_PASO: &str = "La respuesta de la IA no pasó la verificación dos veces.";
const CORREGIR: &str = "Tu respuesta no pasó la verificación. Responde de nuevo siguiendo todas las reglas.";

pub const SISTEMA: &str = r#"Redactas tres párrafos del acta interna de una decisión de prevención del riesgo, en español claro de Colombia. Recibes en JSON la estrategia, las zonas con su medida y estado, los hechos numerados y las objeciones de una segunda opinión, si las hay.

Reglas:
- No escribas cifras. Para una cifra escribe la marca del hecho, por ejemplo {H1}; la app pone el número. Tampoco escribas cantidades con palabras (dos, tres, veinte, cien…): si no hay un hecho para esa cantidad, dilo sin número («varias», «las zonas financiadas»).
- Solo puedes nombrar los códigos de zona recibidos.
- Todo resultado es esperado: habla de lo que se espera si el plan se ejecuta. Nunca digas que el riesgo ya bajó, que se logró o que ya se protegió a alguien.
- "contexto": qué se decidió, con el monto, el gasto y los críticos antes y después esperados.
- "estrategia": la estrategia elegida, por qué ordena así las zonas y, si hay objeciones, cómo se tienen en cuenta.
- "verificacion": qué se verifica en cada zona y quién lo verifica (Campo verifica en terreno; Planeación hace seguimiento).
- Cada párrafo hasta 900 caracteres, sin títulos ni listas.
Responde solo con el objeto JSON pedido."#;

/// Lo que se sabe de la decisión para su acta: todo sale de la base (S3).
pub struct Datos {
    pub decision: Decision,
    pub intervenciones: Vec<Intervencion>,
    /// Críticos que bajan por zona según el plan de la versión de la decisión; `None` si esa
    /// versión ya no está en uso (no se recalcula con otra).
    pub bajan: Vec<Option<i64>>,
    pub objeciones: Vec<(String, String)>,
    /// Nombre de quien aprobó; nunca sale al modelo.
    pub aprobo: Option<String>,
    pub aprobada_en: String,
}

/// Los tres párrafos de prosa (S5), con marcas.
#[derive(Debug, Clone, PartialEq)]
pub struct Prosa {
    pub contexto: String,
    pub estrategia: String,
    pub verificacion: String,
}

pub struct Redaccion {
    pub prosa: Prosa,
    pub texto_de: &'static str,
    pub motivo: Option<&'static str>,
    pub ms: i64,
}

impl Datos {
    /// Hechos numerados (S3): los de la decisión y, por zona, costo y críticos que bajan.
    pub fn hechos(&self) -> Vec<Hecho> {
        let d = &self.decision;
        let generales = [
            ("Monto aprobado", d.monto, "miles de pesos"),
            ("Gasto", d.gasto, "miles de pesos"),
            ("Críticos antes", d.criticos_antes, "inmuebles"),
            ("Críticos después (esperado)", d.criticos_despues, "inmuebles"),
            ("Personas protegidas", d.personas, "personas"),
            ("Menores de 5 años protegidos", d.menores_5, "personas"),
            ("Adultos mayores protegidos", d.adultos_mayores, "personas"),
            ("Personas con discapacidad protegidas", d.discapacidad, "personas"),
        ];
        let mut hechos: Vec<Hecho> = generales.iter().map(|(texto, valor, unidad)| hecho(texto, *valor, unidad, None)).collect();
        for (i, bajan) in self.intervenciones.iter().zip(&self.bajan) {
            hechos.push(hecho(&format!("Costo de la intervención en {}", i.zona), i.costo, "miles de pesos", Some(&i.zona)));
            if let Some(b) = bajan {
                hechos.push(hecho(&format!("Críticos que bajarían en {}", i.zona), *b, "inmuebles", Some(&i.zona)));
            }
        }
        for (k, h) in hechos.iter_mut().enumerate() {
            h.id = format!("H{}", k + 1);
        }
        hechos
    }

    pub fn zonas(&self) -> Vec<String> {
        self.intervenciones.iter().map(|i| i.zona.clone()).collect()
    }

    /// El mensaje del usuario: solo lo que permite S4.
    pub fn pedido(&self) -> Value {
        json!({
            "estrategia": self.decision.criterio.nombre(),
            "zonas": self.intervenciones.iter().map(|i| json!({ "zona": i.zona, "medida": nombre_de_medida(&i.medida), "estado": i.estado.etiqueta() })).collect::<Vec<_>>(),
            "hechos": self.hechos().iter().map(|h| json!({ "id": h.id, "descripcion": h.texto, "valor": h.valor, "unidad": h.unidad })).collect::<Vec<_>>(),
            "objeciones": self.objeciones.iter().map(|(titulo, gravedad)| json!({ "titulo": titulo, "gravedad": gravedad })).collect::<Vec<_>>(),
        })
    }
}

fn hecho(texto: &str, valor: i64, unidad: &str, zona: Option<&str>) -> Hecho {
    Hecho {
        id: String::new(),
        texto: texto.to_owned(),
        valor: con_puntos(valor),
        unidad: unidad.to_owned(),
        herramienta: "acta".to_owned(),
        tipo: if zona.is_some() { "zona" } else { "general" }.to_owned(),
        sujeto: zona.map(str::to_owned),
        medida: texto.to_owned(),
        numerico: true,
    }
}

/// Objeciones (título y gravedad) de la última segunda opinión guardada con la estrategia, el
/// monto y la versión de datos de la decisión; vacía si no hay.
pub async fn objeciones(decision: &Decision) -> laravel::Result<Vec<(String, String)>> {
    let opinion = SegundaOpinion::query()
        .filter(
            SegundaOpinion::version.eq(decision.version)
                & SegundaOpinion::criterio.eq(decision.criterio)
                & SegundaOpinion::monto.eq(decision.monto),
        )
        .order_by(SegundaOpinion::id.desc())
        .first()
        .await?;
    Ok(opinion
        .map(|o| {
            o.contenido.0["objeciones"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|x| Some((x["titulo"].as_str()?.to_owned(), x["gravedad"].as_str()?.to_owned())))
                .collect()
        })
        .unwrap_or_default())
}

// ------------------------------------------------------------------ redacción (S5, S6)

/// Una petición con `json_schema` estricto; si no pasa, un reintento; si vuelve a fallar o el
/// servidor no responde, la plantilla fija.
pub async fn redactar(config: &Ia, modelo: &str, datos: &Datos) -> Redaccion {
    let desde = Instant::now();
    let mut mensajes = vec![
        json!({ "role": "system", "content": SISTEMA }),
        json!({ "role": "user", "content": datos.pedido().to_string() }),
    ];
    for intento in 0..2 {
        let mut cuerpo = ia::cuerpo(modelo, &mensajes);
        cuerpo["response_format"] = formato();
        let respuesta = match ia::chat(config, cuerpo, desde, TOTAL).await {
            Ok(r) => r,
            Err(Fallo::Ocupado | Fallo::Ilegible | Fallo::Tiempo) => return con_plantilla(datos, SIN_SERVIDOR, desde),
        };
        let contenido = respuesta["choices"][0]["message"]["content"].as_str().unwrap_or_default();
        match marcas::leer_json(contenido).as_ref().and_then(leer_prosa) {
            Some(prosa) => match verificar(&prosa, datos) {
                Ok(()) => return Redaccion { prosa, texto_de: "ia", motivo: None, ms: desde.elapsed().as_millis() as i64 },
                Err(motivo) => tracing::info!(motivo, "Acta: la respuesta de la IA no pasó."),
            },
            None => tracing::info!(motivo = marcas::FORMA, "Acta: la respuesta de la IA no pasó."),
        }
        if intento == 0 {
            mensajes.push(json!({ "role": "assistant", "content": contenido }));
            mensajes.push(json!({ "role": "user", "content": CORREGIR }));
        }
    }
    con_plantilla(datos, NO_PASO, desde)
}

pub fn con_plantilla(datos: &Datos, motivo: &'static str, desde: Instant) -> Redaccion {
    tracing::info!(motivo, "Acta con plantilla fija.");
    Redaccion { prosa: plantilla(datos), texto_de: "plantilla", motivo: Some(motivo), ms: desde.elapsed().as_millis() as i64 }
}

pub fn formato() -> Value {
    json!({
        "type": "json_schema",
        "json_schema": {
            "name": "acta",
            "strict": true,
            "schema": {
                "type": "object",
                "additionalProperties": false,
                "required": ["contexto", "estrategia", "verificacion"],
                "properties": {
                    "contexto": { "type": "string" },
                    "estrategia": { "type": "string" },
                    "verificacion": { "type": "string" },
                },
            },
        },
    })
}

fn leer_prosa(v: &Value) -> Option<Prosa> {
    let campo = |k: &str| v[k].as_str().map(|t| t.trim().to_owned());
    Some(Prosa { contexto: campo("contexto")?, estrategia: campo("estrategia")?, verificacion: campo("verificacion")? })
}

/// Un solo párrafo de texto llano (S5): sin saltos de línea, sin `#`, `<`, `>`, `[`, `]`, `|` ni
/// acento grave, y sin empezar como un bloque de Markdown (lista, cita, regla o título).
fn texto_llano(parrafo: &str) -> bool {
    let especial = |c: char| matches!(c, '\n' | '\r' | '#' | '<' | '>' | '[' | ']' | '|' | '`');
    !parrafo.contains(especial) && !parrafo.trim_start().starts_with(['-', '*', '+', '=', '_', '~'])
}

/// S6 sobre cada párrafo: texto llano, la verificación común de marcas (solo hechos numéricos, sin cifras
/// sueltas, códigos de zona de la decisión), no vacío, longitud, sin cifras en palabras y sin
/// resultados ya logrados.
pub fn verificar(prosa: &Prosa, datos: &Datos) -> Result<(), &'static str> {
    let (hechos, zonas) = (datos.hechos(), datos.zonas());
    for parrafo in [&prosa.contexto, &prosa.estrategia, &prosa.verificacion] {
        if !texto_llano(parrafo) {
            return Err(MARKDOWN);
        }
        let (puesto, _) = marcas::sustituir(parrafo, &hechos, &zonas, &mut Vec::new())?;
        if puesto.trim().is_empty() || puesto.chars().count() > PARRAFO {
            return Err("párrafo vacío o largo");
        }
        marcas::sin_cifras_en_palabras(&puesto)?;
        let frase = format!(" {} ", marcas::palabras(&puesto).join(" "));
        let logrado = LOGROS.iter().any(|l| {
            let l = marcas::palabras(l).join(" ");
            if l.ends_with("protegid") { frase.contains(&format!(" {l}")) } else { frase.contains(&format!(" {l} ")) }
        });
        let logrado = logrado || puesto.to_lowercase().split(|c: char| !c.is_alphanumeric()).any(|p| p == BAJO_CON_TILDE);
        if logrado {
            return Err(LOGRADO);
        }
    }
    Ok(())
}

/// Plantilla fija (S6): sin IA, con las mismas marcas y la misma verificación.
pub fn plantilla(datos: &Datos) -> Prosa {
    let criterio = match datos.decision.criterio {
        Criterio::Criticos => "financia primero las zonas con más inmuebles en riesgo crítico",
        Criterio::Vulnerables => "financia primero las zonas con más personas vulnerables",
        Criterio::CostoBeneficio => "financia primero las zonas donde cada peso baja más riesgo crítico",
    };
    let zonas = datos.zonas();
    let financiadas = match zonas.as_slice() {
        [] => "No quedó ninguna zona financiada.".to_owned(),
        [una] => format!("Con ella se financia la zona {una}, con la medida de la tabla."),
        [resto @ .., ultima] => format!("Con ella se financian las zonas {} y {ultima}, con las medidas de la tabla.", resto.join(", ")),
    };
    Prosa {
        contexto: "Esta acta registra el presupuesto de {H1} miles de pesos que Planeación aprobó para prevenir el riesgo en las zonas del plan, con un gasto de {H2} miles de pesos. Antes del plan hay {H3} inmuebles en riesgo crítico; si se ejecuta, se espera que queden {H4}.".to_owned(),
        estrategia: format!("La estrategia elegida es «{}»: {criterio}. {financiadas}", datos.decision.criterio.nombre()),
        verificacion: "Campo visita cada zona en terreno y marca su intervención como verificada cuando la medida está hecha. Planeación sigue el avance de cada intervención y puede cancelarla antes de que empiece. Mientras tanto, las cifras de riesgo de esta acta son esperadas.".to_owned(),
    }
}

// ------------------------------------------------------------------ documento (S2)

/// Las secciones en el orden de S2, con las marcas ya puestas; las tablas y la línea de quién
/// aprobó las arma el código.
pub fn secciones(datos: &Datos, prosa: &Prosa) -> Vec<Value> {
    let (hechos, zonas) = (datos.hechos(), datos.zonas());
    let poner = |t: &str| marcas::sustituir(t, &hechos, &zonas, &mut Vec::new()).map(|(t, _)| t).unwrap_or_default();
    let prosa_de = |titulo: &str, texto: String| json!({ "titulo": titulo, "tipo": "prosa", "texto": texto });
    let tabla = |titulo: &str, columnas: &[&str], filas: Vec<Vec<String>>| json!({ "titulo": titulo, "tipo": "tabla", "columnas": columnas, "filas": filas });
    let d = &datos.decision;

    let mut secciones = vec![
        prosa_de("Contexto", poner(&prosa.contexto)),
        prosa_de("Estrategia y criterio", poner(&prosa.estrategia)),
        tabla(
            "Zonas y medidas",
            &["Zona", "Medida", "Costo (miles de pesos)", "Críticos que bajan", "Estado"],
            datos
                .intervenciones
                .iter()
                .zip(&datos.bajan)
                .map(|(i, b)| {
                    vec![
                        i.zona.clone(),
                        nombre_de_medida(&i.medida).to_owned(),
                        con_puntos(i.costo),
                        b.map_or_else(|| "Sin dato".to_owned(), con_puntos),
                        mayuscula(i.estado.etiqueta()),
                    ]
                })
                .collect(),
        ),
        tabla("Monto y gasto", &["Concepto", "Miles de pesos"], vec![fila("Monto aprobado", d.monto), fila("Gasto", d.gasto)]),
        tabla(
            "Críticos antes y después (esperados)",
            &["Concepto", "Inmuebles"],
            vec![fila("Críticos antes", d.criticos_antes), fila("Críticos después (esperado)", d.criticos_despues)],
        ),
        tabla(
            "Población protegida",
            &["Grupo", "Personas"],
            vec![
                fila("Personas", d.personas),
                fila("Menores de 5 años", d.menores_5),
                fila("Adultos mayores", d.adultos_mayores),
                fila("Personas con discapacidad", d.discapacidad),
            ],
        ),
    ];
    if !datos.objeciones.is_empty() {
        secciones.push(tabla(
            "Objeciones de la segunda opinión",
            &["Objeción", "Gravedad"],
            datos.objeciones.iter().map(|(t, g)| vec![t.clone(), mayuscula(g)]).collect(),
        ));
    }
    secciones.push(prosa_de("Qué se verifica y quién lo verifica", poner(&prosa.verificacion)));
    let quien = datos.aprobo.as_deref().unwrap_or("Planeación (usuario ya no registrado)");
    secciones.push(prosa_de("Quién aprobó", format!("Aprobó {quien} el {} (hora de Colombia).", datos.aprobada_en)));
    secciones
}

/// El documento entero en Markdown, con las mismas secciones y en el mismo orden.
pub fn markdown(titulo: &str, secciones: &[Value]) -> String {
    let mut md = format!("# {titulo}\n\n> {AVISO}\n");
    for s in secciones {
        md.push_str(&format!("\n## {}\n\n", s["titulo"].as_str().unwrap_or_default()));
        if s["tipo"] == "tabla" {
            let celdas = |v: &Value| v.as_array().into_iter().flatten().map(|c| escapar(c.as_str().unwrap_or_default())).collect::<Vec<_>>();
            let columnas = celdas(&s["columnas"]);
            md.push_str(&format!("| {} |\n|{}\n", columnas.join(" | "), " --- |".repeat(columnas.len())));
            for f in s["filas"].as_array().into_iter().flatten() {
                md.push_str(&format!("| {} |\n", celdas(f).join(" | ")));
            }
        } else {
            md.push_str(&format!("{}\n", escapar(s["texto"].as_str().unwrap_or_default())));
        }
    }
    md
}

/// Todo texto que va al Markdown (S2): nombres, zonas, medidas, objeciones, celdas y prosa. Los
/// saltos de línea quedan en un espacio, `<` y `>` como entidades y los signos de Markdown escapados:
/// nada arma secciones, enlaces, tablas ni HTML. El JSON de la pantalla queda en texto llano.
fn escapar(texto: &str) -> String {
    let mut salida = String::with_capacity(texto.len());
    for c in texto.chars() {
        match c {
            '\n' | '\r' => salida.push(' '),
            '<' => salida.push_str("&lt;"),
            '>' => salida.push_str("&gt;"),
            '\\' | '`' | '*' | '_' | '[' | ']' | '#' | '|' | '~' | '!' => {
                salida.push('\\');
                salida.push(c);
            }
            c => salida.push(c),
        }
    }
    salida
}

fn fila(concepto: &str, valor: i64) -> Vec<String> {
    vec![concepto.to_owned(), con_puntos(valor)]
}

fn mayuscula(texto: &str) -> String {
    let mut c = texto.chars();
    c.next().map(|p| p.to_uppercase().chain(c).collect()).unwrap_or_default()
}

/// Lo que se guarda en `contenido` y, con la fila, el contrato.
pub fn contenido(decision_id: u64, datos: &Datos, redaccion: &Redaccion) -> Value {
    let titulo = format!("Acta de la decisión {decision_id}");
    let secciones = secciones(datos, &redaccion.prosa);
    json!({
        "texto_de": redaccion.texto_de,
        "motivo_plantilla": redaccion.motivo,
        "markdown": markdown(&titulo, &secciones),
        "titulo": titulo,
        "secciones": secciones,
        "aviso": AVISO,
        "hechos": datos.hechos(),
    })
}

pub fn json(acta: &crate::models::Acta) -> Value {
    let c = &acta.contenido.0;
    json!({
        "id": acta.id,
        "decision_id": acta.decision_id,
        "texto_de": c["texto_de"],
        "motivo_plantilla": c["motivo_plantilla"],
        "titulo": c["titulo"],
        "secciones": c["secciones"],
        "aviso": c["aviso"],
        "markdown": c["markdown"],
        "modelo": acta.modelo,
        "origen": acta.origen,
        "ms": acta.ms,
        "creada_en": acta.created_at,
    })
}

/// Guarda el acta en una transacción que antes comprueba que la decisión sigue existiendo: la
/// redacción tarda hasta 130 s y el reinicio de la demo pudo borrarla entretanto (404, sin fila huérfana).
pub async fn guardar(
    id: u64,
    datos: &Datos,
    redaccion: &Redaccion,
    modelo: Option<String>,
    origen: Option<String>,
    user_id: Option<u64>,
) -> laravel::Result<Acta> {
    laravel::db::transaction(async |_| {
        if Decision::find(id).await?.is_none() {
            return Err(laravel::abort(404));
        }
        laravel::model::create!(Acta {
            decision_id: id,
            contenido: laravel::db::Json(contenido(id, datos, redaccion)),
            modelo: modelo.clone(),
            origen: origen.clone(),
            ms: redaccion.ms,
            creado_por: user_id,
        })
        .await
    })
    .await
}
