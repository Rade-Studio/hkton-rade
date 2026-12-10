//! Arma los datos del panel con la misma forma que `DATA` del lienzo aprobado
//! (`scripts/design/generar_artboards.py`). Solo ensambla: el puntaje, la explicación,
//! la calidad y el plan salen de `riesgo`; el clima, de la salida del CLI `clima`.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::Path;
use std::sync::OnceLock;

use riesgo::robustez::{self, Robustez};
use riesgo::salidas::{Indicadores, NIVELES, indicadores};
use riesgo::{Calidad, Datos, Pesos, Plan, Resultado};
use serde::Deserialize;
use serde_json::{Map, Value, json};

pub type Error = riesgo::Error;

/// Dónde están los archivos que alimentan el panel.
pub struct Rutas<'a> {
    pub datos: &'a Path,
    pub clima: &'a Path,
    pub osm: &'a Path,
}

const MARGEN: f64 = 30.0;
const HORA_INICIAL: &str = "2026-09-20 13:00";
const COMBINACIONES_CLIMA: [&str; 4] = ["11", "01", "10", "00"];
const MARCAS_PUBLICAS: [&str; 14] = [
    "coordenadas_invertidas_corregidas",
    "barrio_normalizado",
    "dato_imputado",
    "construccion_nueva",
    "construccion_nueva_sin_visita",
    "amenaza_inconsistente_con_poligono",
    "multiamenaza",
    "sin_poblacion",
    "visita_anterior_a_construccion",
    "evento_anterior_a_construccion",
    "direccion_repetida",
    "zona_inexistente",
    "fuera_del_territorio",
    "en_poligono_de_otra_zona",
];
/// Reglas que encontramos en los datos y que el organizador no anunció.
const REGLAS_NO_ANUNCIADAS: [&str; 7] = [
    "amenaza_inconsistente_con_poligono",
    "multiamenaza",
    "evento_posterior_al_corte",
    "visita_anterior_a_construccion",
    "evento_anterior_a_construccion",
    "jefe_mayor_sin_adultos_mayores",
    "direccion_repetida",
];

/// Los datos del panel y, tipados, el plan y los resultados del motor que los produjeron.
pub fn armar(rutas: &Rutas) -> Result<(Value, Motor), Error> {
    let pesos = Pesos::default();
    let (datos, calidad, mut resultados) = riesgo::calcular(rutas.datos, &pesos)?;
    let plan = riesgo::planear(&datos, &mut resultados, &pesos);
    let ind = indicadores(&datos, &resultados, &pesos);
    let estaciones: Vec<Estacion> = leer_csv(&rutas.datos.join("estaciones_lluvia.csv"))?;
    let lluvia: Vec<Lluvia> = leer_csv(&rutas.datos.join("lluvia_horaria_sep2026.csv"))?;

    let zonas = zonas(&datos.geojson)?;
    let mapa = Proyeccion::nueva(&zonas, &resultados);
    let (horas, serie) = serie_lluvia(&lluvia);
    let h0 = horas
        .iter()
        .position(|h| h == HORA_INICIAL)
        .ok_or("la lluvia horaria no trae la hora inicial del lienzo")?;
    let (por_zona, pca) = zonas_json(&zonas, &mapa, &datos, &ind, &resultados, &estaciones);
    let (cond, clima) = condicion(rutas.clima)?;

    let data = json!({
        "vb": mapa.vb(),
        "inm": inmuebles(&resultados, &datos, &plan, &mapa),
        "od": orden_dibujo(&resultados),
        "op": orden_prioridad(&resultados),
        "zonas": por_zona,
        "plan": &plan.zonas,
        "meta": &plan.meta,
        "cal": calidad_json(&calidad)?,
        "barrios": barrios(&resultados),
        "est": estaciones_json(&estaciones, &mapa),
        "ll": { "S": serie, "H": horas },
        "fichas": fichas(),
        "fil": filtros(&resultados, &zonas),
        "umbrales": { "critico": pesos.umbral_critico, "alto": pesos.umbral_alto, "medio": pesos.umbral_medio },
        "h0": h0,
        "pca": pca,
        "base": mapa_base(&leer_json(rutas.osm)?, &mapa),
        "cond": cond,
        "clima": clima,
    });

    Ok((
        data,
        Motor {
            plan,
            resultados,
            pesos,
            calidad,
            robustez: OnceLock::new(),
        },
    ))
}

/// Lo que el motor calculó para una versión, para llamar a `riesgo::presupuesto` sin recalcular.
pub struct Motor {
    pub plan: Plan,
    pub resultados: Vec<Resultado>,
    pub pesos: Pesos,
    pub calidad: Calidad,
    robustez: OnceLock<Robustez>,
}

impl Motor {
    /// El análisis de `riesgo::robustez` con su semilla, corridas y rangos por defecto. Se calcula
    /// la primera vez que una segunda opinión lo pide y queda con la versión...
    pub fn robustez(&self) -> &Robustez {
        self.robustez.get_or_init(|| {
            robustez::analizar(
                &self.resultados,
                &self.calidad,
                &self.pesos,
                robustez::SEMILLA,
                robustez::CORRIDAS,
                &robustez::Rangos::default(),
            )
        })
    }
}

// ------------------------------------------------------------------ zonas y proyección

struct ZonaGeo {
    id: String,
    nombre: Value,
    tipo: Value,
    localidad: Value,
    barrios: Value,
    umbral: Value,
    alta: Vec<(f64, f64)>,
    media: Vec<(f64, f64)>,
    cauce: Option<Vec<(f64, f64)>>,
}

fn zonas(geojson: &Value) -> Result<Vec<ZonaGeo>, Error> {
    let mut zonas: Vec<ZonaGeo> = Vec::new();
    for f in geojson["features"].as_array().ok_or("GeoJSON sin features")? {
        let p = &f["properties"];
        let id = p["id_zona"].as_str().ok_or("zona sin id_zona")?;
        let k = match zonas.iter().position(|z| z.id == id) {
            Some(k) => k,
            None => {
                zonas.push(ZonaGeo {
                    id: id.to_owned(),
                    nombre: p["nombre_zona"].clone(),
                    tipo: p["tipo_amenaza"].clone(),
                    localidad: p["localidad"].clone(),
                    barrios: p["barrios"].clone(),
                    umbral: p["umbral_lluvia_mm_h"].clone(),
                    alta: vec![],
                    media: vec![],
                    cauce: None,
                });
                zonas.len() - 1
            }
        };
        let z = &mut zonas[k];
        if p["elemento"].as_str() == Some("zona") {
            let anillo = coordenadas(&f["geometry"]["coordinates"][0]);
            match p["nivel_amenaza"].as_str() {
                Some("alta") => z.alta = anillo,
                Some("media") => z.media = anillo,
                _ => {}
            }
        } else {
            z.cauce = Some(coordenadas(&f["geometry"]["coordinates"]));
        }
    }
    Ok(zonas)
}

fn coordenadas(v: &Value) -> Vec<(f64, f64)> {
    v.as_array()
        .map(|cs| {
            cs.iter()
                .filter_map(|c| Some((c[0].as_f64()?, c[1].as_f64()?)))
                .collect()
        })
        .unwrap_or_default()
}

struct Proyeccion {
    min_lon: f64,
    max_lat: f64,
    min_lat: f64,
    k: f64,
    escala: f64,
}

impl Proyeccion {
    fn nueva(zonas: &[ZonaGeo], resultados: &[Resultado]) -> Self {
        let puntos = zonas
            .iter()
            .flat_map(|z| z.alta.iter().chain(&z.media).copied())
            .chain(resultados.iter().map(|r| (r.lon, r.lat)));
        let (mut min_lon, mut max_lon, mut min_lat, mut max_lat) = (f64::MAX, f64::MIN, f64::MAX, f64::MIN);
        for (lon, lat) in puntos {
            min_lon = min_lon.min(lon);
            max_lon = max_lon.max(lon);
            min_lat = min_lat.min(lat);
            max_lat = max_lat.max(lat);
        }
        let k = ((min_lat + max_lat) / 2.0).to_radians().cos();

        Self {
            min_lon,
            max_lat,
            min_lat,
            k,
            escala: 1000.0 / ((max_lon - min_lon) * k),
        }
    }

    fn vb(&self) -> String {
        let alto = ((self.max_lat - self.min_lat) * self.escala + 2.0 * MARGEN).round_ties_even();
        format!("0 0 {} {}", 1000.0 + 2.0 * MARGEN, alto)
    }

    fn xy(&self, (lon, lat): (f64, f64)) -> (f64, f64) {
        (
            redondear((lon - self.min_lon) * self.k * self.escala + MARGEN, 1),
            redondear((self.max_lat - lat) * self.escala + MARGEN, 1),
        )
    }

    fn puntos(&self, coords: &[(f64, f64)]) -> String {
        coords
            .iter()
            .map(|&c| {
                let (x, y) = self.xy(c);
                format!("{},{}", texto_py(x), texto_py(y))
            })
            .collect::<Vec<_>>()
            .join(" ")
    }

    fn trazo(&self, lineas: &Value, cerrar: bool) -> String {
        lineas
            .as_array()
            .into_iter()
            .flatten()
            .map(coordenadas)
            .filter(|ln| ln.len() > 1)
            .map(|ln| {
                let partes: Vec<String> = ln
                    .iter()
                    .map(|&c| {
                        let (x, y) = self.xy(c);
                        format!("{} {}", texto_py(x), texto_py(y))
                    })
                    .collect();
                format!("M{}{}", partes.join(" L"), if cerrar { " Z" } else { "" })
            })
            .collect::<Vec<_>>()
            .join(" ")
    }
}

fn zonas_json(
    zonas: &[ZonaGeo],
    mapa: &Proyeccion,
    datos: &Datos,
    ind: &Indicadores,
    resultados: &[Resultado],
    estaciones: &[Estacion],
) -> (Map<String, Value>, Value) {
    let zona_de: HashMap<&str, &str> = resultados.iter().map(|r| (r.id.as_str(), r.id_zona.as_str())).collect();
    let mut hogares: HashMap<&str, (u32, u32)> = HashMap::new();
    for h in &datos.hogares {
        if let Some(z) = zona_de.get(h.id_inmueble.as_str()) {
            let e = hogares.entry(z).or_default();
            e.0 += 1;
            e.1 += u32::from(h.acepta_notificaciones);
        }
    }
    let mut eventos: HashMap<&str, u32> = HashMap::new();
    for e in &datos.eventos {
        *eventos.entry(e.id_zona.as_str()).or_default() += 1;
    }
    let mut estacion_de: HashMap<String, &str> = HashMap::new();
    for e in estaciones {
        for z in e.zonas_cubiertas.split(',') {
            estacion_de.insert(z.trim().to_owned(), &e.id_estacion);
        }
    }
    let mut puntajes: HashMap<&str, (f64, u32)> = HashMap::new();
    for r in resultados {
        let e = puntajes.entry(r.id_zona.as_str()).or_default();
        e.0 += r.puntaje;
        e.1 += 1;
    }
    let indicador: HashMap<&str, _> = ind.por_zona.iter().map(|z| (z.id_zona.as_str(), z)).collect();

    let pct_ca: HashMap<&str, f64> = zonas
        .iter()
        .filter_map(|z| {
            let i = indicador.get(z.id.as_str())?;
            let ca = i.por_nivel["critico"].inmuebles + i.por_nivel["alto"].inmuebles;
            Some((z.id.as_str(), ca as f64 / i.total.inmuebles as f64))
        })
        .collect();
    let lo = pct_ca.values().copied().fold(f64::MAX, f64::min);
    let hi = pct_ca.values().copied().fold(f64::MIN, f64::max);

    let mut salida = Map::new();
    for z in zonas {
        let (Some(i), Some(&pct)) = (indicador.get(z.id.as_str()), pct_ca.get(z.id.as_str())) else {
            continue;
        };
        let (xs, ys): (Vec<f64>, Vec<f64>) = z.media.iter().map(|&c| mapa.xy(c)).unzip();
        let t = if hi > lo { (pct - lo) / (hi - lo) } else { 0.0 };
        let (hog, acep) = hogares.get(z.id.as_str()).copied().unwrap_or_default();
        salida.insert(
            z.id.clone(),
            json!({
                "nom": z.nombre, "tipo": z.tipo, "loc": z.localidad, "bar": z.barrios, "umbral": z.umbral,
                "est": estacion_de.get(&z.id),
                "hog": hog, "acep": acep, "ev": eventos.get(z.id.as_str()).copied().unwrap_or(0),
                "alta": mapa.puntos(&z.alta), "media": mapa.puntos(&z.media),
                "cauce": z.cauce.as_deref().map(|c| mapa.puntos(c)).unwrap_or_default(),
                "cx": redondear(suma(&xs) / xs.len() as f64, 1),
                "cy": redondear(suma(&ys) / ys.len() as f64, 1),
                "pca": (pct * 100.0).round_ties_even() as i64,
                "coro": format!("rgba(153,27,27,{:.2})", 0.12 + 0.5 * t),
                "inm": i.total.inmuebles,
                "geo": geo_zona(&datos.geojson, &z.id),
                "crit": i.por_nivel["critico"].inmuebles,
                "per": i.total.personas,
                "mp": puntajes.get(z.id.as_str()).map(|&(suma, n)| redondear(suma / f64::from(n), 1)),
            }),
        );
    }

    (salida, json!([lo * 100.0, hi * 100.0]))
}

/// Amenaza alta, media y cauce de la zona en lon/lat, para MapLibre.
fn geo_zona(geojson: &Value, id: &str) -> Value {
    let features: Vec<Value> = geojson["features"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|f| f["properties"]["id_zona"].as_str() == Some(id))
        // Solo polígonos de amenaza y líneas de cauce: cualquier otro elemento no se publica.
        .filter_map(|f| {
            let p = &f["properties"];
            let tipo = f["geometry"]["type"].as_str();
            let propiedades = match (p["elemento"].as_str(), tipo) {
                (Some("zona"), Some("Polygon" | "MultiPolygon")) => {
                    json!({ "elemento": "zona", "nivel": p["nivel_amenaza"] })
                }
                (Some("cauce"), Some("LineString" | "MultiLineString")) => json!({ "elemento": "cauce" }),
                _ => return None,
            };
            Some(json!({ "type": "Feature", "properties": propiedades, "geometry": f["geometry"] }))
        })
        .collect();

    json!({ "type": "FeatureCollection", "features": features })
}

// ------------------------------------------------------------------ inmuebles

fn inmuebles(resultados: &[Resultado], datos: &Datos, plan: &Plan, mapa: &Proyeccion) -> Vec<Value> {
    let obra_de: HashMap<&str, &str> = plan
        .zonas
        .iter()
        .filter_map(|z| Some((z.zona.as_str(), z.obra.as_ref()?.nombre.as_str())))
        .collect();
    let direccion: HashMap<&str, &str> = datos
        .inmuebles
        .iter()
        .map(|i| (i.id_inmueble.as_str(), i.direccion_aprox.as_str()))
        .collect();

    resultados
        .iter()
        .map(|r| {
            let (x, y) = mapa.xy((r.lon, r.lat));
            let c = &r.componentes;
            let componentes = [
                c.amenaza,
                c.vulnerabilidad_fisica,
                c.vulnerabilidad_social,
                c.exposicion,
            ]
            .map(|v| redondear(v, 2));
            json!({
                "id": r.id, "x": x, "y": y, "lon": redondear(r.lon, 6), "lat": redondear(r.lat, 6), "n": r.nivel, "p": r.puntaje, "pr": r.prioridad,
                "z": r.id_zona, "t": r.tipo_amenaza, "b": r.barrio, "l": r.localidad,
                "pe": r.personas, "m5": r.menores_5, "ma": r.adultos_mayores, "di": r.discapacidad,
                "ap": r.aportes.iter().take(6).map(|a| json!([a.texto, a.puntos, a.componente])).collect::<Vec<_>>(),
                "c": componentes,
                "v": r.requiere_visita,
                "q": r.calidad.iter().filter(|m| MARCAS_PUBLICAS.contains(&m.as_str())).collect::<Vec<_>>(),
                "me": r.medida,
                "mo": match r.medida.as_deref() {
                    Some("obra") => obra_de.get(r.id_zona.as_str()).copied().unwrap_or_default(),
                    _ => "",
                },
                "pp": r.puntaje_con_plan,
                "np": r.nivel_con_plan,
                "dir": direccion.get(r.id.as_str()).copied().unwrap_or_default(),
            })
        })
        .collect()
}

fn orden_dibujo(resultados: &[Resultado]) -> Vec<usize> {
    let mut orden: Vec<usize> = (0..resultados.len()).collect();
    orden.sort_by_key(|&k| Reverse(indice_nivel(&resultados[k].nivel)));
    orden
}

fn orden_prioridad(resultados: &[Resultado]) -> Vec<usize> {
    let mut orden: Vec<usize> = (0..resultados.len()).collect();
    orden.sort_by_key(|&k| resultados[k].prioridad);
    orden
}

fn indice_nivel(nivel: &str) -> usize {
    NIVELES.iter().position(|n| *n == nivel).unwrap_or(NIVELES.len())
}

// ------------------------------------------------------------------ calidad, barrios, filtros

fn calidad_json(calidad: &Calidad) -> Result<Value, Error> {
    let reglas = calidad
        .reglas
        .iter()
        .map(|r| {
            let mut v = serde_json::to_value(r)?;
            v["titulo"] = json!(titulo_regla(&r.regla));
            v["nueva"] = json!(REGLAS_NO_ANUNCIADAS.contains(&r.regla.as_str()));
            Ok(v)
        })
        .collect::<Result<Vec<_>, serde_json::Error>>()?;

    Ok(json!({ "leidas": calidad.filas_leidas, "tot": calidad.totales, "reglas": reglas }))
}

fn titulo_regla(regla: &str) -> &str {
    match regla {
        "filas_duplicadas" => "Filas duplicadas",
        "coordenadas_invertidas" => "Latitud y longitud invertidas",
        "barrios_inconsistentes" => "Barrios mal escritos",
        "material_vacio" => "Material sin dato",
        "estado_estructural_vacio" => "Estado estructural sin dato",
        "imputacion_con_empate" => "Relleno con empate",
        "vacio_sin_imputar" => "Vacío sin rellenar",
        "construccion_nueva" => "Construcciones de 2026",
        "construccion_nueva_sin_visita" => "Construcciones de 2026 sin visita",
        "amenaza_inconsistente_con_poligono" => "Amenaza distinta a su polígono",
        "multiamenaza" => "Dentro del polígono de otra amenaza",
        "fecha_invalida" => "Fecha ilegible",
        "evento_posterior_al_corte" => "Evento con fecha posterior al corte",
        "sin_poblacion" => "Inmuebles sin población",
        "hogares_huerfanos" => "Hogares sin inmueble",
        "descuadre_inmueble_hogares" => "Conteos que no cuadran con hogares",
        "visita_anterior_a_construccion" => "Visita antes de la construcción",
        "evento_anterior_a_construccion" => "Evento antes de la construcción",
        "jefe_mayor_sin_adultos_mayores" => "Jefe de 60 años o más sin adultos mayores",
        "direccion_repetida" => "Dirección repetida en dos barrios",
        "zona_inexistente" => "Zona que no está en el mapa",
        "fuera_del_territorio" => "Fuera del territorio",
        "en_poligono_de_otra_zona" => "Dentro del polígono de otra zona",
        "geometria_invalida" => "Geometría de zona inválida",
        otra => otra,
    }
}

fn barrios(resultados: &[Resultado]) -> Vec<Value> {
    let mut orden: Vec<&str> = Vec::new();
    let mut acumulado: HashMap<&str, (u32, u32, BTreeSet<&str>, f64, f64)> = HashMap::new();
    for r in resultados {
        let b = acumulado.entry(r.barrio.as_str()).or_insert_with(|| {
            orden.push(r.barrio.as_str());
            (0, 0, BTreeSet::new(), 0.0, 0.0)
        });
        b.0 += 1;
        b.1 += u32::from(r.nivel == "critico" || r.nivel == "alto");
        b.2.insert(r.id_zona.as_str());
        b.3 += r.lon;
        b.4 += r.lat;
    }

    let mut filas: Vec<(i64, Value)> = orden
        .into_iter()
        .map(|nombre| {
            let (n, ca, zonas, lon, lat) = &acumulado[nombre];
            let pca = (*ca as f64 / *n as f64 * 100.0).round_ties_even() as i64;
            // Unos 100 m de precisión: basta para el calor por barrio y no señala una cuadra.
            let (lon, lat) = (redondear(lon / *n as f64, 3), redondear(lat / *n as f64, 3));
            (
                pca,
                json!({ "b": nombre, "n": n, "pca": pca, "z": zonas, "loc": null, "lon": lon, "lat": lat }),
            )
        })
        .collect();
    filas.sort_by_key(|(pca, _)| Reverse(*pca));
    filas.into_iter().map(|(_, v)| v).collect()
}

fn filtros(resultados: &[Resultado], zonas: &[ZonaGeo]) -> Value {
    let localidades: BTreeSet<&str> = resultados.iter().map(|r| r.localidad.as_str()).collect();
    let barrios: BTreeSet<&str> = resultados.iter().map(|r| r.barrio.as_str()).collect();
    let ids: BTreeSet<&str> = zonas.iter().map(|z| z.id.as_str()).collect();

    json!({ "l": localidades, "b": barrios, "z": ids })
}

// ------------------------------------------------------------------ estaciones y lluvia

#[derive(Deserialize)]
struct Estacion {
    id_estacion: String,
    nombre: String,
    latitud: f64,
    longitud: f64,
    zonas_cubiertas: String,
}

#[derive(Deserialize)]
struct Lluvia {
    id_estacion: String,
    fecha_hora: String,
    lluvia_mm: f64,
}

fn estaciones_json(estaciones: &[Estacion], mapa: &Proyeccion) -> Vec<Value> {
    estaciones
        .iter()
        .map(|e| {
            let (x, y) = mapa.xy((e.longitud, e.latitud));
            json!({ "id": e.id_estacion, "nom": e.nombre.replace("Estación ", ""), "x": x, "y": y, "lon": redondear(e.longitud, 6), "lat": redondear(e.latitud, 6) })
        })
        .collect()
}

fn serie_lluvia(lluvia: &[Lluvia]) -> (Vec<String>, BTreeMap<String, Vec<f64>>) {
    let mut serie: BTreeMap<String, Vec<f64>> = BTreeMap::new();
    let mut horas = Vec::new();
    for r in lluvia {
        serie.entry(r.id_estacion.clone()).or_default().push(r.lluvia_mm);
        if r.id_estacion == "EST-01" {
            horas.push(r.fecha_hora.clone());
        }
    }
    (horas, serie)
}

// ------------------------------------------------------------------ mapa base y clima

fn mapa_base(osm: &Value, mapa: &Proyeccion) -> String {
    let alto = (mapa.max_lat - mapa.min_lat) * mapa.escala + 2.0 * MARGEN;
    let (ancho, alto) = (1000.0 + 2.0 * MARGEN, alto.round_ties_even());
    let vias: String = ["terciaria", "secundaria", "principal"]
        .iter()
        .map(|k| format!(r#"<path class="b-{k}" d="{}"/>"#, mapa.trazo(&osm["vias"][k], false)))
        .collect();

    format!(
        r#"<g class="base" aria-hidden="true"><path class="b-agua" d="{}"/><path class="b-rio" d="{}"/><path class="b-costa" d="{}"/>{vias}</g><text class="atr" x="{:.0}" y="{:.0}">© OpenStreetMap</text>"#,
        mapa.trazo(&osm["agua_areas"], true),
        mapa.trazo(&osm["agua_lineas"], false),
        mapa.trazo(&osm["costa"], false),
        ancho - 8.0,
        alto - 8.0,
    )
}

/// `cond` del lienzo y `clima`: la condición de hoy por zona y variante de fuentes, sin conteos de hogares.
fn condicion(dir: &Path) -> Result<(Value, Value), Error> {
    let mut variantes = Map::new();
    for k in COMBINACIONES_CLIMA {
        variantes.insert(k.to_owned(), leer_json(&dir.join(format!("condicion-{k}.json")))?);
    }
    let todas = &variantes["11"];
    let clima: Map<String, Value> = variantes.iter().map(|(k, v)| (k.clone(), clima_publico(v))).collect();

    let cond = json!({
        "var": variantes.iter().map(|(k, v)| (k.clone(), v["zonas"].clone())).collect::<Map<_, _>>(),
        "fuentes": todas["fuentes"],
        "gen": todas["generado_en"],
        "P": todas["parametros"],
        "temp": todas["temporada"],
        "serie": todas["serie_api"],
    });
    Ok((cond, Value::Object(clima)))
}

fn clima_publico(variante: &Value) -> Value {
    let por_zona: Map<String, Value> = variante["zonas"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|z| {
            let id = z["id_zona"].as_str()?;
            Some((
                id.to_owned(),
                json!({ "nivel": z["nivel"], "etiqueta": z["etiqueta"], "motivo": z["resumen"], "hora": variante["generado_en"] }),
            ))
        })
        .collect();
    Value::Object(por_zona)
}

fn fichas() -> Value {
    json!({
        "inundacion": {
            "antes": ["Ten listo un morral con documentos, medicamentos, linterna y agua.",
                      "Sube enseres y papeles importantes a un lugar alto.",
                      "No arrojes basuras al cauce ni a los canales."],
            "durante": ["Si el agua empieza a subir, sal hacia el punto alto más cercano.",
                        "No cruces calles ni arroyos con corriente, ni a pie ni en vehículo.",
                        "Corta la energía si el agua entra a la vivienda."]},
        "deslizamiento": {
            "antes": ["Revisa grietas nuevas en muros, pisos y en el terreno.",
                      "Conduce las aguas lluvias y servidas lejos de la ladera.",
                      "No hagas cortes ni rellenos en el terreno sin asesoría."],
            "durante": ["Si oyes crujidos o ves árboles y postes inclinarse, sal de inmediato.",
                        "Aléjate de la ladera hacia una zona plana y firme.",
                        "No regreses hasta que un técnico revise la vivienda."]},
        "incendio_forestal": {
            "antes": ["Mantén limpia de maleza y basuras una franja alrededor de la vivienda.",
                      "No hagas quemas ni dejes fogatas encendidas.",
                      "Ten a mano baldes con agua y una manguera."],
            "durante": ["Sal en dirección contraria al viento y al humo.",
                        "Cubre nariz y boca con un paño húmedo.",
                        "Avisa a la línea 123 apenas veas humo cerca."]},
    })
}

// ------------------------------------------------------------------ lectura y números al estilo de Python

fn leer_csv<T: for<'de> Deserialize<'de>>(ruta: &Path) -> Result<Vec<T>, Error> {
    let mut lector = csv::Reader::from_path(ruta)?;
    let filas = lector.deserialize().collect::<Result<Vec<T>, _>>()?;
    Ok(filas)
}

fn leer_json(ruta: &Path) -> Result<Value, Error> {
    let texto = std::fs::read_to_string(ruta).map_err(|e| format!("no se pudo leer {}: {e}", ruta.display()))?;
    Ok(serde_json::from_str(&texto)?)
}

/// `round(x, n)` de Python: redondeo decimal exacto del valor binario.
fn redondear(x: f64, decimales: usize) -> f64 {
    format!("{x:.decimales$}").parse().unwrap_or(x)
}

/// `str(x)` de Python para un float: siempre con parte decimal.
fn texto_py(x: f64) -> String {
    if x.fract() == 0.0 && x.abs() < 1e16 {
        format!("{x:.1}")
    } else {
        format!("{x}")
    }
}

/// `sum()` de Python 3.12+: suma compensada de Neumaier.
fn suma(xs: &[f64]) -> f64 {
    let (mut s, mut c) = (0.0_f64, 0.0_f64);
    for &x in xs {
        let t = s + x;
        c += if s.abs() >= x.abs() { (s - t) + x } else { (x - t) + s };
        s = t;
    }
    s + c
}
