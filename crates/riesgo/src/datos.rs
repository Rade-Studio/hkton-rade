//! Carga de los archivos del sample tal como vienen (sin limpiar).

use serde::{Deserialize, Deserializer};
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::Path;

pub type Error = Box<dyn std::error::Error + Send + Sync>;

/// Un inmueble tal como viene en `inmuebles.csv`.
#[derive(Debug, Clone, Deserialize)]
pub struct Inmueble {
    pub id_inmueble: String,
    pub codigo_predial: Option<String>,
    pub direccion_aprox: String,
    pub barrio: String,
    pub localidad: String,
    pub latitud: f64,
    pub longitud: f64,
    pub id_zona: String,
    pub tipo_amenaza: String,
    pub fuente_amenaza: String,
    pub nivel_amenaza: String,
    pub distancia_cauce_m: Option<f64>,
    pub distancia_vegetacion_m: Option<f64>,
    pub pendiente_terreno_pct: Option<f64>,
    pub uso: String,
    pub estrato: u8,
    pub tipo_ocupacion: String,
    pub material_predominante: Option<String>,
    pub num_pisos: u32,
    pub anio_construccion_aprox: u32,
    pub estado_estructural: Option<String>,
    pub area_construida_m2: f64,
    #[serde(deserialize_with = "bool_python")]
    pub tiene_alcantarillado: bool,
    #[serde(deserialize_with = "bool_python_opcional")]
    pub tiene_muro_contencion: Option<bool>,
    pub eventos_previos: u32,
    pub fecha_ultimo_evento: Option<String>,
    pub num_hogares: u32,
    pub num_personas: u32,
    pub menores_5: u32,
    pub adultos_mayores: u32,
    pub personas_discapacidad: u32,
    pub avaluo_catastral_cop: Option<f64>,
    pub fecha_ultima_visita: Option<String>,

    /// Fila completa original, para detectar duplicados exactos.
    #[serde(skip)]
    pub fila_cruda: String,
    /// Marcas de calidad que deja la limpieza (por ejemplo `dato_imputado`).
    #[serde(skip)]
    pub calidad: Vec<String>,
    /// Nivel de amenaza según el polígono donde cae el punto (lo llena la limpieza).
    #[serde(skip)]
    pub nivel_amenaza_geometrico: Option<String>,
}

impl Inmueble {
    pub fn marcar(&mut self, marca: &str) {
        if !self.calidad.iter().any(|m| m == marca) {
            self.calidad.push(marca.to_string());
        }
    }
}

/// Un hogar de `hogares.csv`. Contiene datos personales protegidos (Ley 1581):
/// nunca se exportan a las salidas públicas.
#[derive(Debug, Clone, Deserialize)]
pub struct Hogar {
    pub id_hogar: String,
    pub id_inmueble: String,
    pub num_personas: u32,
    pub menores_5: u32,
    pub adultos_mayores: u32,
    pub personas_discapacidad: u32,
    pub jefe_hogar_sexo: String,
    pub jefe_hogar_rango_edad: String,
    pub grupo_sisben: String,
    pub tenencia: String,
    pub canal_contacto_preferido: String,
    pub telefono_enmascarado: String,
    #[serde(deserialize_with = "bool_python")]
    pub acepta_notificaciones: bool,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Evento {
    pub id_evento: String,
    pub fecha: String,
    pub tipo_evento: String,
    pub id_zona: String,
    pub barrio: String,
    pub latitud: f64,
    pub longitud: f64,
    pub lluvia_mm_24h: f64,
    pub viviendas_afectadas: u32,
    pub viviendas_destruidas: u32,
    pub personas_afectadas: u32,
    pub personas_heridas: u32,
    pub atendido_por: String,

    /// La fecha es posterior al corte del sample (lo llena la limpieza); el evento se conserva.
    #[serde(skip)]
    pub posterior_al_corte: bool,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Costo {
    pub intervencion: String,
    pub unidad: String,
    pub costo_referencia_cop: f64,
}

/// Anillo exterior de un polígono como pares (longitud, latitud).
pub type Anillo = Vec<(f64, f64)>;

#[derive(Debug, Clone, Default)]
pub struct Zona {
    pub id_zona: String,
    pub nombre_zona: String,
    pub tipo_amenaza: String,
    pub localidad: String,
    pub barrios: String,
    pub umbral_lluvia_mm_h: Option<f64>,
    pub poligono_alta: Option<Anillo>,
    pub poligono_media: Option<Anillo>,
}

#[derive(Debug, Clone)]
pub struct Datos {
    pub inmuebles: Vec<Inmueble>,
    pub hogares: Vec<Hogar>,
    pub eventos: Vec<Evento>,
    pub costos: Vec<Costo>,
    pub zonas: BTreeMap<String, Zona>,
    /// GeoJSON original de zonas y cauces.
    pub geojson: Value,
}

/// Lee todos los archivos del sample desde `dir`.
pub fn cargar(dir: &Path) -> Result<Datos, Error> {
    let inmuebles = leer_inmuebles(&dir.join("inmuebles.csv"))?;
    let hogares = leer_csv(&dir.join("hogares.csv"))?;
    let eventos = leer_csv(&dir.join("eventos_historicos.csv"))?;
    let costos = leer_csv(&dir.join("costos_referencia.csv"))?;
    let texto = std::fs::read_to_string(dir.join("zonas_amenaza.geojson"))?;
    let geojson: Value = serde_json::from_str(&texto)?;
    let zonas = leer_zonas(&geojson)?;
    Ok(Datos {
        inmuebles,
        hogares,
        eventos,
        costos,
        zonas,
        geojson,
    })
}

fn leer_csv<T: for<'de> Deserialize<'de>>(ruta: &Path) -> Result<Vec<T>, Error> {
    let mut lector = csv::Reader::from_path(ruta)?;
    let mut filas = Vec::new();
    for fila in lector.deserialize() {
        filas.push(fila?);
    }
    Ok(filas)
}

fn leer_inmuebles(ruta: &Path) -> Result<Vec<Inmueble>, Error> {
    let mut lector = csv::Reader::from_path(ruta)?;
    let encabezados = lector.headers()?.clone();
    let mut filas = Vec::new();
    for registro in lector.records() {
        let registro = registro?;
        let mut inmueble: Inmueble = registro.deserialize(Some(&encabezados))?;
        inmueble.fila_cruda = registro.iter().collect::<Vec<_>>().join("\u{1f}");
        filas.push(inmueble);
    }
    Ok(filas)
}

fn leer_zonas(geojson: &Value) -> Result<BTreeMap<String, Zona>, Error> {
    let mut zonas: BTreeMap<String, Zona> = BTreeMap::new();
    let features = geojson["features"]
        .as_array()
        .ok_or("GeoJSON sin features")?;
    for feature in features {
        let p = &feature["properties"];
        let id = p["id_zona"]
            .as_str()
            .ok_or("feature sin id_zona")?
            .to_string();
        let zona = zonas.entry(id.clone()).or_insert_with(|| Zona {
            id_zona: id,
            nombre_zona: texto(&p["nombre_zona"]),
            tipo_amenaza: texto(&p["tipo_amenaza"]),
            localidad: texto(&p["localidad"]),
            barrios: texto(&p["barrios"]),
            umbral_lluvia_mm_h: p["umbral_lluvia_mm_h"].as_f64(),
            ..Zona::default()
        });
        if p["elemento"].as_str() != Some("zona") {
            continue;
        }
        // Sin coordenadas la zona queda sin ese polígono; la limpieza lo reporta (`geometria_invalida`).
        let Some(posiciones) = feature["geometry"]["coordinates"][0].as_array() else {
            continue;
        };
        let anillo: Anillo = posiciones
            .iter()
            .filter_map(|c| Some((c[0].as_f64()?, c[1].as_f64()?)))
            .collect();
        match p["nivel_amenaza"].as_str() {
            Some("alta") => zona.poligono_alta = Some(anillo),
            Some("media") => zona.poligono_media = Some(anillo),
            _ => {}
        }
    }
    Ok(zonas)
}

fn texto(v: &Value) -> String {
    v.as_str().unwrap_or_default().to_string()
}

fn bool_python<'de, D: Deserializer<'de>>(d: D) -> Result<bool, D::Error> {
    let s = String::deserialize(d)?;
    match s.trim().to_ascii_lowercase().as_str() {
        "true" | "1" => Ok(true),
        "false" | "0" => Ok(false),
        otro => Err(serde::de::Error::custom(format!(
            "booleano inválido: {otro}"
        ))),
    }
}

fn bool_python_opcional<'de, D: Deserializer<'de>>(d: D) -> Result<Option<bool>, D::Error> {
    let s = Option::<String>::deserialize(d)?;
    match s.as_deref().map(|v| v.trim().to_ascii_lowercase()) {
        None => Ok(None),
        Some(v) if v.is_empty() => Ok(None),
        Some(v) if v == "true" || v == "1" => Ok(Some(true)),
        Some(v) if v == "false" || v == "0" => Ok(Some(false)),
        Some(v) => Err(serde::de::Error::custom(format!("booleano inválido: {v}"))),
    }
}

/// Punto dentro de polígono (ray casting). `x` = longitud, `y` = latitud.
pub fn punto_en_poligono(x: f64, y: f64, anillo: &[(f64, f64)]) -> bool {
    let mut dentro = false;
    let n = anillo.len();
    if n < 3 {
        return false;
    }
    let mut j = n - 1;
    for i in 0..n {
        let (xi, yi) = anillo[i];
        let (xj, yj) = anillo[j];
        if (yi > y) != (yj > y) && x < (xj - xi) * (y - yi) / (yj - yi) + xi {
            dentro = !dentro;
        }
        j = i;
    }
    dentro
}
