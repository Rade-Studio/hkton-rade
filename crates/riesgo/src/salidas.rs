//! Archivos de salida: entregables oficiales y datos para la web.
//! Ningún dato individual de hogar (teléfono, canal, sexo, edad) sale de aquí.

use crate::datos::{Datos, Error};
use crate::limpieza::Calidad;
use crate::modelo::{Pesos, Resultado};
use crate::plan::Plan;
use serde::Serialize;
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::path::Path;

pub const NIVELES: [&str; 4] = ["critico", "alto", "medio", "bajo"];

#[derive(Debug, Clone, Default, Serialize)]
pub struct Conteo {
    pub inmuebles: usize,
    pub personas: u32,
    pub menores_5: u32,
    pub adultos_mayores: u32,
    pub discapacidad: u32,
}

impl Conteo {
    fn sumar(&mut self, r: &Resultado) {
        self.inmuebles += 1;
        self.personas += r.personas;
        self.menores_5 += r.menores_5;
        self.adultos_mayores += r.adultos_mayores;
        self.discapacidad += r.discapacidad;
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct IndicadorZona {
    pub id_zona: String,
    pub nombre_zona: String,
    pub tipo_amenaza: String,
    pub localidad: String,
    pub total: Conteo,
    pub por_nivel: BTreeMap<String, Conteo>,
    pub puntaje_medio: f64,
    pub puntaje_max: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct Indicadores {
    pub total: Conteo,
    pub por_nivel: BTreeMap<String, Conteo>,
    pub por_zona: Vec<IndicadorZona>,
    pub umbrales: BTreeMap<String, f64>,
}

/// Acumulado de una zona: total, conteo por nivel y puntajes.
type AcumuladoZona = (Conteo, BTreeMap<String, Conteo>, Vec<f64>);

fn por_nivel_vacio() -> BTreeMap<String, Conteo> {
    NIVELES
        .iter()
        .map(|n| (n.to_string(), Conteo::default()))
        .collect()
}

pub fn indicadores(datos: &Datos, resultados: &[Resultado], pesos: &Pesos) -> Indicadores {
    let mut total = Conteo::default();
    let mut por_nivel = por_nivel_vacio();
    let mut zonas: BTreeMap<String, AcumuladoZona> = BTreeMap::new();
    for r in resultados {
        total.sumar(r);
        por_nivel.entry(r.nivel.clone()).or_default().sumar(r);
        let z = zonas
            .entry(r.id_zona.clone())
            .or_insert_with(|| (Conteo::default(), por_nivel_vacio(), vec![]));
        z.0.sumar(r);
        z.1.entry(r.nivel.clone()).or_default().sumar(r);
        z.2.push(r.puntaje);
    }
    let por_zona = zonas
        .into_iter()
        .map(|(id, (total, por_nivel, puntajes))| {
            let zona = datos.zonas.get(&id).cloned().unwrap_or_default();
            IndicadorZona {
                nombre_zona: zona.nombre_zona,
                tipo_amenaza: zona.tipo_amenaza,
                localidad: zona.localidad,
                puntaje_medio: (puntajes.iter().sum::<f64>() / puntajes.len() as f64 * 10.0)
                    .round()
                    / 10.0,
                puntaje_max: puntajes.iter().copied().fold(0.0, f64::max),
                id_zona: id,
                total,
                por_nivel,
            }
        })
        .collect();
    let umbrales = BTreeMap::from([
        ("critico".to_string(), pesos.umbral_critico),
        ("alto".to_string(), pesos.umbral_alto),
        ("medio".to_string(), pesos.umbral_medio),
    ]);
    Indicadores {
        total,
        por_nivel,
        por_zona,
        umbrales,
    }
}

/// GeoJSON público: las zonas originales con agregados por zona. Sin inmuebles ni hogares.
pub fn zonas_publicas(datos: &Datos, ind: &Indicadores) -> Value {
    let mut geo = datos.geojson.clone();
    let por_id: BTreeMap<&str, &IndicadorZona> = ind
        .por_zona
        .iter()
        .map(|z| (z.id_zona.as_str(), z))
        .collect();
    if let Some(features) = geo["features"].as_array_mut() {
        for f in features {
            let id = f["properties"]["id_zona"]
                .as_str()
                .unwrap_or_default()
                .to_string();
            let es_zona = f["properties"]["elemento"].as_str() == Some("zona");
            if let (true, Some(z)) = (es_zona, por_id.get(id.as_str())) {
                let p = &mut f["properties"];
                p["inmuebles"] = json!(z.total.inmuebles);
                p["personas"] = json!(z.total.personas);
                p["puntaje_medio"] = json!(z.puntaje_medio);
                for n in NIVELES {
                    p[format!("inmuebles_{n}")] = json!(z.por_nivel[n].inmuebles);
                    p[format!("personas_{n}")] = json!(z.por_nivel[n].personas);
                }
            }
        }
    }
    geo["name"] = json!("zonas_amenaza_agregadas");
    geo
}

fn escribir_json(ruta: &Path, valor: &impl Serialize) -> Result<(), Error> {
    std::fs::write(ruta, serde_json::to_string_pretty(valor)? + "\n")?;
    Ok(())
}

pub fn escribir_resultados_csv(ruta: &Path, resultados: &[Resultado]) -> Result<(), Error> {
    let mut w = csv::Writer::from_path(ruta)?;
    w.write_record([
        "id_inmueble",
        "puntaje",
        "nivel",
        "prioridad",
        "id_zona",
        "tipo_amenaza",
        "personas",
    ])?;
    for r in resultados {
        w.write_record([
            r.id.clone(),
            format!("{:.1}", r.puntaje),
            r.nivel.clone(),
            r.prioridad.to_string(),
            r.id_zona.clone(),
            r.tipo_amenaza.clone(),
            r.personas.to_string(),
        ])?;
    }
    w.flush()?;
    Ok(())
}

/// Escribe todas las salidas en `dir`. `plan.json` es el entregable 3 (plan por zona y meta).
pub fn escribir_todo(
    dir: &Path,
    datos: &Datos,
    calidad: &Calidad,
    resultados: &[Resultado],
    plan: &Plan,
    pesos: &Pesos,
) -> Result<Indicadores, Error> {
    std::fs::create_dir_all(dir)?;
    let ind = indicadores(datos, resultados, pesos);
    escribir_resultados_csv(&dir.join("resultados.csv"), resultados)?;
    escribir_json(&dir.join("inmuebles.json"), &resultados)?;
    escribir_json(&dir.join("calidad.json"), calidad)?;
    escribir_json(&dir.join("indicadores.json"), &ind)?;
    escribir_json(&dir.join("pesos.json"), pesos)?;
    escribir_json(&dir.join("plan.json"), plan)?;
    escribir_json(&dir.join("zonas.geojson"), &zonas_publicas(datos, &ind))?;
    Ok(ind)
}

/// Escribe `robustez.json` (solo funcionarios). Va aparte de [`escribir_todo`]:
/// la app no lo calcula al arrancar ni al cargar datos.
pub fn escribir_robustez(dir: &Path, robustez: &crate::robustez::Robustez) -> Result<(), Error> {
    std::fs::create_dir_all(dir)?;
    escribir_json(&dir.join("robustez.json"), robustez)
}
