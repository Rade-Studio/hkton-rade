//! Las seis herramientas que el modelo puede pedir (S10). Todas leen la versión de datos activa y
//! devuelven hechos agregados por zona (S8, S9): nunca inmuebles, hogares ni personas.

use std::collections::BTreeMap;

use serde::Serialize;
use serde_json::{Value, json};

use crate::models::{Criterio, EstadoIntervencion};
use crate::services::avisos::CONDICION;
use crate::services::decisiones::{self, con_puntos, miles};
use crate::services::panel::Motor;

/// Un hecho del motor: el modelo lo cita como `{H3}` y la app pone `valor`.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Hecho {
    pub id: String,
    pub texto: String,
    /// Ya formateado, sin la unidad.
    pub valor: String,
    pub unidad: String,
    pub herramienta: String,
}

/// Los hechos de una consulta, numerados `H1`, `H2`… en el orden en que salen.
#[derive(Debug, Default)]
pub struct Hechos(Vec<Hecho>);

impl Hechos {
    pub fn lista(&self) -> &[Hecho] {
        &self.0
    }

    fn agregar(&mut self, herramienta: &str, texto: String, valor: String, unidad: &str) -> Value {
        let id = format!("H{}", self.0.len() + 1);
        let salida = json!({ "id": id, "descripcion": texto, "valor": valor, "unidad": unidad });
        self.0.push(Hecho {
            id,
            texto,
            valor,
            unidad: unidad.to_owned(),
            herramienta: herramienta.to_owned(),
        });
        salida
    }
}

/// Lo que las herramientas necesitan de la consulta.
pub struct Contexto<'a> {
    motor: &'a Motor,
    vista: &'a Value,
    /// Estado de la última intervención de cada zona en esta versión.
    ultimas: BTreeMap<String, EstadoIntervencion>,
    monto: i64,
    criterio: Criterio,
}

impl<'a> Contexto<'a> {
    pub fn new(
        motor: &'a Motor,
        vista: &'a Value,
        ultimas: BTreeMap<String, EstadoIntervencion>,
        monto: i64,
        criterio: Criterio,
    ) -> Self {
        Self { motor, vista, ultimas, monto, criterio }
    }

    /// Códigos de zona del plan de la versión activa, sin repetir.
    pub fn zonas_del_plan(&self) -> Vec<String> {
        let mut zonas: Vec<String> = Vec::new();
        for p in &self.motor.plan.zonas {
            if !zonas.contains(&p.zona) {
                zonas.push(p.zona.clone());
            }
        }
        zonas
    }
}

/// Definiciones para `tools` de `/chat/completions`.
pub fn definiciones() -> Value {
    let zonas = json!({
        "type": "object",
        "properties": { "zonas": { "type": "array", "items": { "type": "string" }, "description": "Códigos de zona, por ejemplo ZD-01. Vacío: las zonas que financia la estrategia elegida." } },
    });
    let criterio = json!({ "type": "string", "enum": ["criticos", "vulnerables", "costo_beneficio"] });
    let funcion = |nombre: &str, descripcion: &str, parametros: Value| {
        json!({ "type": "function", "function": { "name": nombre, "description": descripcion, "parameters": parametros } })
    };
    json!([
        funcion(
            "comparar_estrategias",
            "Para las tres estrategias con el monto de la consulta: zonas financiadas, gasto, lo que sobra del monto, críticos que quedan y personas que salen del riesgo crítico.",
            json!({ "type": "object", "properties": {} }),
        ),
        funcion(
            "robustez_de_zonas",
            "Por zona: inmuebles críticos, cuántos son firmes (mantienen su nivel si cambian pesos, umbrales y datos rellenados) y la estabilidad más baja.",
            zonas.clone(),
        ),
        funcion(
            "calidad_de_datos",
            "Por zona: viviendas pendientes de visita, con datos faltantes rellenados por estimación, dentro del polígono de otra amenaza, con amenaza distinta a su polígono y construcciones nuevas sin visita. Cada conteo es una debilidad de los datos, no una fortaleza: cuanto más alto, menos seguro es el puntaje de la zona.",
            zonas,
        ),
        funcion(
            "condicion_de_hoy",
            "Zonas que hoy no están en condición normal por lluvia o clima, con su nivel.",
            json!({ "type": "object", "properties": {} }),
        ),
        funcion(
            "siguiente_zona",
            "Con el monto de la consulta y una estrategia: la primera zona que queda sin financiar, su costo, el dinero adicional al monto que haría falta para incluirla y cuántos críticos bajaría.",
            json!({ "type": "object", "properties": { "criterio": criterio } }),
        ),
        funcion(
            "intervenciones_actuales",
            "Zonas con intervención aprobada, en ejecución o verificada.",
            json!({ "type": "object", "properties": {} }),
        ),
    ])
}

/// Corre la herramienta `nombre` y devuelve lo que se le manda al modelo: `{ "hechos": [...] }`.
pub fn ejecutar(ctx: &Contexto, nombre: &str, args: &Value, hechos: &mut Hechos) -> Value {
    let lista = match nombre {
        "comparar_estrategias" => comparar_estrategias(ctx, hechos),
        "robustez_de_zonas" => robustez_de_zonas(ctx, &zonas(ctx, args), hechos),
        "calidad_de_datos" => calidad_de_datos(ctx, &zonas(ctx, args), hechos),
        "condicion_de_hoy" => condicion_de_hoy(ctx, hechos),
        "siguiente_zona" => {
            let criterio = args["criterio"].as_str().and_then(Criterio::de).unwrap_or(ctx.criterio);
            siguiente_zona(ctx, criterio, hechos)
        }
        "intervenciones_actuales" => intervenciones_actuales(ctx, hechos),
        _ => return json!({ "error": "Herramienta desconocida." }),
    };
    json!({ "hechos": lista })
}

fn comparar_estrategias(ctx: &Contexto, hechos: &mut Hechos) -> Vec<Value> {
    const H: &str = "comparar_estrategias";
    let monto = ctx.monto;
    let mut lista = Vec::new();
    for c in Criterio::TODOS {
        let e = decisiones::calcular(ctx.motor, c, monto, &ctx.ultimas);
        let nombre = c.nombre();
        let zonas = if e.zonas.is_empty() {
            "ninguna".to_owned()
        } else {
            e.zonas.iter().map(|z| z.zona.as_str()).collect::<Vec<_>>().join(", ")
        };
        lista.push(hechos.agregar(H, format!("Zonas que financia «{nombre}»"), zonas, "zonas"));
        lista.push(hechos.agregar(
            H,
            format!("Número de zonas que financia «{nombre}»"),
            e.zonas.len().to_string(),
            "zonas",
        ));
        lista.push(hechos.agregar(
            H,
            format!("¿Se puede aprobar «{nombre}»?"),
            if e.aprobable { "sí" } else { "no" }.to_owned(),
            "",
        ));
        lista.push(hechos.agregar(H, format!("Gasto con «{nombre}»"), con_puntos(e.gasto), "miles de pesos"));
        lista.push(hechos.agregar(
            H,
            format!("Lo que sobra del monto con «{nombre}»"),
            con_puntos(monto - e.gasto),
            "miles de pesos",
        ));
        lista.push(hechos.agregar(
            H,
            format!("Críticos que quedan con «{nombre}»"),
            con_puntos(e.criticos_despues),
            "inmuebles",
        ));
        lista.push(hechos.agregar(
            H,
            format!("Personas que salen del riesgo crítico con «{nombre}»"),
            con_puntos(e.personas),
            "personas",
        ));
    }
    lista
}

fn robustez_de_zonas(ctx: &Contexto, zonas: &[String], hechos: &mut Hechos) -> Vec<Value> {
    const H: &str = "robustez_de_zonas";
    let robustez = ctx.motor.robustez();
    let estabilidad: BTreeMap<&str, f64> = robustez
        .inmuebles
        .iter()
        .map(|i| (i.id.as_str(), i.estabilidad))
        .collect();

    let mut lista = Vec::new();
    for zona in zonas {
        let criticos: Vec<f64> = ctx
            .motor
            .resultados
            .iter()
            .filter(|r| &r.id_zona == zona && r.nivel == "critico")
            .map(|r| estabilidad.get(r.id.as_str()).copied().unwrap_or(1.0))
            .collect();
        let firmes = criticos.iter().filter(|e| **e >= robustez.umbral_firme).count();
        lista.push(hechos.agregar(H, format!("Críticos de {zona}"), criticos.len().to_string(), "inmuebles"));
        if criticos.is_empty() {
            continue;
        }
        lista.push(hechos.agregar(H, format!("Críticos firmes de {zona}"), firmes.to_string(), "inmuebles"));
        let minima = criticos.iter().copied().fold(1.0_f64, f64::min);
        lista.push(hechos.agregar(
            H,
            format!("Estabilidad más baja entre los críticos de {zona}"),
            format!("{}", (minima * 100.0).round() as i64),
            "%",
        ));
    }
    lista
}

fn calidad_de_datos(ctx: &Contexto, zonas: &[String], hechos: &mut Hechos) -> Vec<Value> {
    const H: &str = "calidad_de_datos";
    let marcas = [
        ("dato_imputado", "Viviendas con datos faltantes rellenados por estimación en"),
        ("multiamenaza", "Viviendas dentro del polígono de otra amenaza en"),
        ("amenaza_inconsistente_con_poligono", "Viviendas con amenaza distinta a su polígono en"),
        ("construccion_nueva_sin_visita", "Construcciones nuevas sin visita en"),
    ];
    let mut lista = Vec::new();
    for zona in zonas {
        let de_la_zona: Vec<_> = ctx.motor.resultados.iter().filter(|r| &r.id_zona == zona).collect();
        let pendientes = de_la_zona.iter().filter(|r| r.requiere_visita).count();
        lista.push(hechos.agregar(H, format!("Viviendas pendientes de visita en {zona}"), pendientes.to_string(), "viviendas"));
        for (marca, texto) in marcas {
            let n = de_la_zona.iter().filter(|r| r.calidad.iter().any(|m| m == marca)).count();
            lista.push(hechos.agregar(H, format!("{texto} {zona}"), n.to_string(), "viviendas"));
        }
    }
    lista
}

fn condicion_de_hoy(ctx: &Contexto, hechos: &mut Hechos) -> Vec<Value> {
    const H: &str = "condicion_de_hoy";
    let fuera: Vec<(&str, &str)> = ctx.vista["cond"]["var"][CONDICION]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|c| Some((c["id_zona"].as_str()?, c["nivel"].as_str()?)))
        .filter(|(_, nivel)| *nivel != "normal")
        .collect();
    if fuera.is_empty() {
        return vec![hechos.agregar(H, "Zonas fuera de condición normal hoy".to_owned(), "0".to_owned(), "zonas")];
    }
    fuera
        .into_iter()
        .map(|(zona, nivel)| hechos.agregar(H, format!("Condición de hoy en {zona}"), etiqueta_nivel(nivel).to_owned(), "nivel"))
        .collect()
}

fn siguiente_zona(ctx: &Contexto, criterio: Criterio, hechos: &mut Hechos) -> Vec<Value> {
    const H: &str = "siguiente_zona";
    let nombre = criterio.nombre();
    let monto = ctx.monto;
    let orden = riesgo::reordenar(&ctx.motor.plan, criterio.del_motor());
    let efecto = riesgo::presupuesto(&orden, &ctx.motor.resultados, monto as f64 / 1000.0);
    let Some(siguiente) = orden.zonas.iter().find(|z| !efecto.zonas.contains(&z.zona)) else {
        return vec![hechos.agregar(H, format!("Zonas sin financiar con «{nombre}»"), "0".to_owned(), "zonas")];
    };
    let falta = (miles(siguiente.costo) - (monto - miles(efecto.gasto))).max(0);
    let zona = &siguiente.zona;
    vec![
        hechos.agregar(H, format!("Primera zona sin financiar con «{nombre}»"), zona.clone(), "zona"),
        hechos.agregar(H, format!("Costo de {zona}"), con_puntos(miles(siguiente.costo)), "miles de pesos"),
        hechos.agregar(H, format!("Dinero adicional al monto para incluir {zona}"), con_puntos(falta), "miles de pesos"),
        hechos.agregar(
            H,
            format!("Críticos que bajarían en {zona}"),
            con_puntos(decisiones::bajan(ctx.motor, zona)),
            "inmuebles",
        ),
    ]
}

fn intervenciones_actuales(ctx: &Contexto, hechos: &mut Hechos) -> Vec<Value> {
    const H: &str = "intervenciones_actuales";
    let activas: Vec<_> = ctx.ultimas.iter().filter(|(_, e)| e.es_activa()).collect();
    if activas.is_empty() {
        return vec![hechos.agregar(H, "Zonas con intervención activa".to_owned(), "0".to_owned(), "zonas")];
    }
    activas
        .into_iter()
        .map(|(zona, estado)| hechos.agregar(H, format!("Intervención en {zona}"), estado.etiqueta().to_owned(), "estado"))
        .collect()
}

/// El nivel de Condición de hoy con tildes, como lo muestra el panel («atención»).
fn etiqueta_nivel(nivel: &str) -> &str {
    match nivel {
        "atencion" => "atención",
        otro => otro,
    }
}

/// Solo zonas del plan; sin zonas válidas, las que financia la estrategia elegida (a lo sumo 10)...
fn zonas(ctx: &Contexto, args: &Value) -> Vec<String> {
    let del_plan = |z: &str| ctx.motor.plan.zonas.iter().any(|p| p.zona == z);
    let mut pedidas: Vec<String> = args["zonas"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .filter(|z| del_plan(z))
        .fold(Vec::new(), |mut vistas: Vec<String>, z| {
            if !vistas.iter().any(|v| v == z) {
                vistas.push(z.to_owned());
            }
            vistas
        });
    if pedidas.is_empty() {
        pedidas = decisiones::calcular(ctx.motor, ctx.criterio, ctx.monto, &ctx.ultimas)
            .zonas
            .into_iter()
            .map(|z| z.zona)
            .collect();
    }
    pedidas.truncate(10);
    pedidas
}
