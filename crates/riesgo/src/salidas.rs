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
/// Los conteos de personas por nivel pasan por la misma supresión que `resumen_publico_zonas.json`.
pub fn zonas_publicas(datos: &Datos, ind: &Indicadores) -> Value {
    let resumen = resumen_publico(ind);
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
                    p[format!("personas_{n}")] =
                        json!(resumen.celda(&z.id_zona, "personas", n));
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

/// Entregable 2: `id_inmueble,puntaje,nivel,posicion`, en orden de prioridad y con el puntaje a 2 decimales.
pub fn escribir_resultados_csv(ruta: &Path, resultados: &[Resultado]) -> Result<(), Error> {
    let mut orden: Vec<&Resultado> = resultados.iter().collect();
    orden.sort_by_key(|r| r.prioridad);
    let mut w = csv::Writer::from_path(ruta)?;
    w.write_record(["id_inmueble", "puntaje", "nivel", "posicion"])?;
    for r in orden {
        w.write_record([
            r.id.clone(),
            format!("{:.2}", r.puntaje),
            r.nivel.clone(),
            r.prioridad.to_string(),
        ])?;
    }
    w.flush()?;
    Ok(())
}

/// Explicación por inmueble (sección 4.3 del plan): componentes, los 4 factores que más subieron
/// el puntaje y banderas de transparencia.
pub fn explicabilidad(calidad: &Calidad, resultados: &[Resultado]) -> Value {
    let ids = |regla: &str| -> std::collections::BTreeSet<&str> {
        calidad
            .regla(regla)
            .map(|r| r.ids.iter().map(String::as_str).collect())
            .unwrap_or_default()
    };
    let (material, estado, empate) = (
        ids("material_vacio"),
        ids("estado_estructural_vacio"),
        ids("imputacion_con_empate"),
    );
    let mut orden: Vec<&Resultado> = resultados.iter().collect();
    orden.sort_by_key(|r| r.prioridad);
    let marca = |r: &Resultado, m: &str| r.calidad.iter().any(|x| x == m);
    Value::Array(
        orden
            .into_iter()
            .map(|r| {
                json!({
                    "id_inmueble": r.id,
                    "puntaje": r.puntaje,
                    "nivel": r.nivel,
                    "componentes": r.componentes,
                    "factores": r.aportes.iter().take(4).collect::<Vec<_>>(),
                    "banderas": {
                        "material_imputado": material.contains(r.id.as_str()),
                        "estado_imputado": estado.contains(r.id.as_str()),
                        "imputado_por_empate": empate.contains(r.id.as_str()),
                        "construccion_2026_sin_visita": marca(r, "construccion_nueva_sin_visita"),
                        "amenaza_inconsistente": marca(r, "amenaza_inconsistente_con_poligono"),
                        "multiamenaza": marca(r, "multiamenaza"),
                    },
                })
            })
            .collect(),
    )
}

/// Métricas de personas que se publican por zona y nivel.
const METRICAS: [&str; 4] = ["personas", "menores_5", "adultos_mayores", "discapacidad"];
const SUPRIMIDA: &str = "<5";

fn metrica(c: &Conteo, m: &str) -> u32 {
    match m {
        "personas" => c.personas,
        "menores_5" => c.menores_5,
        "adultos_mayores" => c.adultos_mayores,
        _ => c.discapacidad,
    }
}

/// Supresión de una tabla zona × nivel (sección 3.1.1 del plan): primaria para celdas de 1 a 4 y
/// complementaria hasta que ninguna fila ni columna quede con una sola celda suprimida (que se
/// recuperaría restando del total publicado).
pub fn suprimir(tabla: &[Vec<u32>]) -> Vec<Vec<bool>> {
    let mut s: Vec<Vec<bool>> = tabla
        .iter()
        .map(|fila| fila.iter().map(|v| (1..=4).contains(v)).collect())
        .collect();
    let columnas = tabla.first().map_or(0, Vec::len);
    // La siguiente celda más pequeña aún publicada (positiva si la hay) dentro de `celdas`.
    let complemento = |s: &Vec<Vec<bool>>, celdas: &[(usize, usize)]| {
        let libres = celdas.iter().copied().filter(|&(f, c)| !s[f][c]);
        libres
            .clone()
            .filter(|&(f, c)| tabla[f][c] > 0)
            .min_by_key(|&(f, c)| tabla[f][c])
            .or_else(|| libres.min_by_key(|&(f, c)| tabla[f][c]))
    };
    loop {
        let mut cambio = false;
        let mut grupos: Vec<Vec<(usize, usize)>> = (0..tabla.len())
            .map(|f| (0..columnas).map(|c| (f, c)).collect())
            .collect();
        grupos.extend((0..columnas).map(|c| (0..tabla.len()).map(|f| (f, c)).collect()));
        for celdas in &grupos {
            if celdas.iter().filter(|&&(f, c)| s[f][c]).count() == 1
                && let Some((f, c)) = complemento(&s, celdas)
            {
                s[f][c] = true;
                cambio = true;
            }
        }
        if !cambio {
            return s;
        }
    }
}

/// Resumen público por zona: inmuebles por nivel completos y personas con supresión.
#[derive(Debug, Clone, Serialize)]
pub struct ResumenPublico {
    pub regla: &'static str,
    pub zonas: Vec<Value>,
}

impl ResumenPublico {
    /// Valor publicado de una celda: número o «<5».
    pub fn celda(&self, id_zona: &str, metrica: &str, nivel: &str) -> Value {
        self.zonas
            .iter()
            .find(|z| z["id_zona"] == id_zona)
            .map_or(Value::Null, |z| z[metrica][nivel].clone())
    }
}

pub fn resumen_publico(ind: &Indicadores) -> ResumenPublico {
    let mut zonas: Vec<Value> = ind
        .por_zona
        .iter()
        .map(|z| {
            let inmuebles: BTreeMap<&str, usize> =
                NIVELES.iter().map(|n| (*n, z.por_nivel[*n].inmuebles)).collect();
            json!({
                "id_zona": z.id_zona,
                "nombre_zona": z.nombre_zona,
                "tipo_amenaza": z.tipo_amenaza,
                "localidad": z.localidad,
                "inmuebles": inmuebles,
                "total_inmuebles": z.total.inmuebles,
                "total_personas": z.total.personas,
            })
        })
        .collect();
    for m in METRICAS {
        let tabla: Vec<Vec<u32>> = ind
            .por_zona
            .iter()
            .map(|z| NIVELES.iter().map(|n| metrica(&z.por_nivel[*n], m)).collect())
            .collect();
        let suprimidas = suprimir(&tabla);
        for (k, z) in zonas.iter_mut().enumerate() {
            let celdas: serde_json::Map<String, Value> = NIVELES
                .iter()
                .enumerate()
                .map(|(c, n)| {
                    let v = if suprimidas[k][c] {
                        json!(SUPRIMIDA)
                    } else {
                        json!(tabla[k][c])
                    };
                    (n.to_string(), v)
                })
                .collect();
            z[m] = Value::Object(celdas);
        }
    }
    ResumenPublico {
        regla: "Conteos de personas entre 1 y 4 se publican como «<5»; supresión complementaria para que ninguna celda se recupere restando de los totales (Ley 1581).",
        zonas,
    }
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
    escribir_resultados_csv(&dir.join("resultados_riesgo.csv"), resultados)?;
    escribir_json(&dir.join("explicabilidad_inmuebles.json"), &explicabilidad(calidad, resultados))?;
    escribir_json(&dir.join("reporte_calidad.json"), calidad)?;
    escribir_json(&dir.join("resumen_publico_zonas.json"), &resumen_publico(&ind))?;
    escribir_json(&dir.join("inmuebles.json"), &resultados)?;
    escribir_json(&dir.join("indicadores.json"), &ind)?;
    escribir_json(&dir.join("pesos.json"), pesos)?;
    escribir_json(&dir.join("plan.json"), plan)?;
    escribir_json(&dir.join("zonas.geojson"), &zonas_publicas(datos, &ind))?;
    Ok(ind)
}
