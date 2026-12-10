mod armado;
pub mod carga;
mod estados;
mod vivienda;

use std::collections::{BTreeMap, HashMap};

use std::path::{Path, PathBuf};
use std::sync::{Arc, RwLock};

use laravel::time::Timestamp;
use serde::Serialize;
use serde_json::{Map, Value, json};

use riesgo::salidas::NIVELES;

use crate::config::panel::PanelConfig;
use crate::models::{Rol, VersionDatos};
use crate::services::escenarios::Escenarios;

pub use armado::{Motor, Rutas, armar};
pub use estados::agregar_estados;
pub use vivienda::{CLAVE_ERRADA, llave_claves, medida as nombre_de_medida, normalizar_direccion};

/// Datos del panel en uso. Publicar o volver a una versión reemplaza la versión entera
/// (vistas y escenarios) de una vez, sin reiniciar el servidor.
pub struct Panel {
    actual: RwLock<Arc<Version>>,
    config: PanelConfig,
    secreto: Vec<u8>,
    /// Publicar y activar en orden: la base de datos y la memoria cambian juntas...
    pub cambio: tokio::sync::Mutex<()>,
}

/// Una versión de los datos ya calculada, con la vista de cada rol recortada.
pub struct Version {
    pub v: i64,
    pub carpeta: PathBuf,
    pub resumen: Resumen,
    pub desde: Timestamp,
    planeacion: Value,
    campo: Value,
    publico: Value,
    escenarios: Result<Arc<Escenarios>, String>,
    motor: Option<Motor>,
}

/// Cifras que compara Cargar datos entre la versión en uso y la nueva.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Resumen {
    pub viviendas: u64,
    pub criticas: u64,
    pub personas: u64,
    pub zonas: u64,
}

impl Resumen {
    fn de(completo: &Value) -> Self {
        let largo = |v: &Value| v.as_array().map_or(0, |a| a.len() as u64);
        Self {
            viviendas: largo(&completo["inm"]),
            criticas: completo["meta"]["antes"]["crit"].as_u64().unwrap_or(0),
            personas: completo["cal"]["tot"]["personas"].as_u64().unwrap_or(0),
            zonas: largo(&completo["plan"]),
        }
    }
}

const CLAVES_CAMPO: [&str; 10] = [
    "vb", "base", "inm", "od", "op", "zonas", "fil", "umbrales", "fichas", "clima",
];
/// Campo ve cuántas personas hay (solo conteos, sin datos de cada persona) para preparar la visita,
/// y la ficha del inmueble: aportes, componentes y nivel con plan, que son salidas del modelo.
const CAMPOS_INMUEBLE_CAMPO: [&str; 26] = [
    "id", "x", "y", "lon", "lat", "n", "p", "pr", "z", "t", "b", "l", "v", "q", "dir", "me", "mo", "cl", "pe", "m5",
    "ma", "di", "ap", "c", "np", "pp",
];
const CLAVES_PUBLICO: [&str; 9] = [
    "vb", "base", "zonas", "barrios", "fichas", "pca", "fil", "umbrales", "clima",
];
const CAMPOS_ZONA_PUBLICO: [&str; 16] = [
    "nom", "tipo", "loc", "bar", "umbral", "est", "alta", "media", "cauce", "cx", "cy", "pca", "coro", "inm", "geo",
    "mp",
];
/// Grupos con menos viviendas que esto se ocultan en la vista pública (Ley 1581)...
pub const MINIMO_PUBLICO: u64 = 5;

impl Panel {
    /// Arranca con la versión activa de `versiones_datos` o, si no hay, con los datos del reto.
    /// `secreto` firma la clave de la visita de cada vivienda (la llave de la app).
    /// Si la versión activa no se puede leer, arranca con los datos del reto en vez de no arrancar.
    pub async fn cargar(config: &PanelConfig, secreto: &[u8]) -> laravel::Result<Self> {
        match VersionDatos::first_where(VersionDatos::activa.eq(true)).await {
            Ok(Some(a)) => match Self::de_carpeta(config, secreto, a.v, Path::new(&a.carpeta)) {
                Ok(panel) => return Ok(panel),
                Err(e) => tracing::warn!(
                    "no se pudo cargar la versión activa {}, se usan los datos del reto: {e}",
                    a.v
                ),
            },
            Ok(None) => {}
            Err(e) => tracing::warn!("no se pudo leer versiones_datos, se usan los datos del reto: {e}"),
        }
        Self::de_carpeta(config, secreto, 1, &config.ruta_datos())
    }

    /// Arma el panel desde una carpeta de datos, sin consultar la base de datos.
    pub fn de_carpeta(config: &PanelConfig, secreto: &[u8], v: i64, carpeta: &Path) -> laravel::Result<Self> {
        let version = calcular(config, secreto, v, carpeta).map_err(laravel::Error::msg)?;

        Ok(Self {
            actual: RwLock::new(Arc::new(version)),
            config: config.clone(),
            secreto: secreto.to_vec(),
            cambio: tokio::sync::Mutex::new(()),
        })
    }

    pub fn desde(completo: Value) -> Self {
        Self {
            actual: RwLock::new(Arc::new(Version::nueva(
                1,
                PathBuf::new(),
                Timestamp::UNIX_EPOCH,
                completo,
                Err("sin escenarios".into()),
                None,
            ))),
            config: PanelConfig {
                datos: None,
                clima: None,
                osm: None,
                cargas: None,
            },
            secreto: Vec::new(),
            cambio: tokio::sync::Mutex::new(()),
        }
    }

    pub fn actual(&self) -> Arc<Version> {
        self.actual.read().unwrap_or_else(|e| e.into_inner()).clone()
    }

    pub fn vista(&self, rol: Rol) -> Value {
        self.actual().vista(rol).clone()
    }

    /// Mi vivienda: la zona elegida o, con la clave de la visita, la ficha de esa casa.
    pub fn vivienda(&self, direccion: &str, clave: Option<&str>, zona: Option<&str>) -> Value {
        let a = self.actual();
        vivienda::buscar(&a.planeacion, &a.publico, direccion, clave, zona)
    }

    pub fn escenarios(&self) -> laravel::Result<Arc<Escenarios>> {
        self.actual().escenarios.clone().map_err(laravel::Error::msg)
    }

    pub fn config(&self) -> &PanelConfig {
        &self.config
    }

    /// Corre el motor sobre `carpeta` sin ponerla en uso, fuera de los hilos que atienden peticiones.
    pub async fn calcular(&self, v: i64, carpeta: &Path) -> Result<Version, String> {
        let (config, secreto, carpeta) = (self.config.clone(), self.secreto.clone(), carpeta.to_path_buf());
        laravel::task::spawn_blocking(move || calcular(&config, &secreto, v, &carpeta))
            .await
            .map_err(|e| format!("el motor se detuvo: {e}"))?
    }

    /// Pone la versión en uso: las siguientes peticiones ya la ven.
    pub fn poner(&self, version: Version) {
        *self.actual.write().unwrap_or_else(|e| e.into_inner()) = Arc::new(version);
    }
}

impl Version {
    fn nueva(
        v: i64,
        carpeta: PathBuf,
        desde: Timestamp,
        completo: Value,
        escenarios: Result<Arc<Escenarios>, String>,
        motor: Option<Motor>,
    ) -> Self {
        Self {
            v,
            carpeta,
            resumen: Resumen::de(&completo),
            desde,
            campo: vista_campo(&completo),
            publico: vista_publico(&completo),
            planeacion: completo,
            escenarios,
            motor,
        }
    }

    /// El plan y los resultados tipados del motor para esta versión.
    /// `None` si la versión no viene del motor (por ejemplo, la armada con `Panel::desde`).
    pub fn motor(&self) -> Option<&Motor> {
        self.motor.as_ref()
    }

    pub fn vista(&self, rol: Rol) -> &Value {
        match rol {
            Rol::Planeacion => &self.planeacion,
            Rol::Campo => &self.campo,
            Rol::Publico => &self.publico,
        }
    }
}

fn calcular(config: &PanelConfig, secreto: &[u8], v: i64, carpeta: &Path) -> Result<Version, String> {
    let (clima, osm) = (config.ruta_clima(), config.ruta_osm());
    let rutas = Rutas {
        datos: carpeta,
        clima: &clima,
        osm: &osm,
    };
    let (mut completo, motor) = armar(&rutas).map_err(|e| format!("no se pudieron armar los datos del panel: {e}"))?;
    vivienda::agregar_claves(&mut completo, secreto);

    let escenarios = Escenarios::cargar(carpeta, &completo)
        .map(Arc::new)
        .map_err(|e| format!("no se pudieron preparar los escenarios: {e}"));

    Ok(Version::nueva(
        v,
        carpeta.to_path_buf(),
        laravel::now().into(),
        completo,
        escenarios,
        Some(motor),
    ))
}

fn vista_campo(completo: &Value) -> Value {
    let mut vista = solo(completo, &CLAVES_CAMPO);
    if let Some(inm) = vista["inm"].as_array_mut() {
        for i in inm {
            *i = solo(i, &CAMPOS_INMUEBLE_CAMPO);
        }
    }
    vista
}

fn vista_publico(completo: &Value) -> Value {
    let mut vista = solo(completo, &CLAVES_PUBLICO);
    let cuentas = cuentas_por_zona(completo);
    let planes = planes_por_zona(completo);
    let mut zonas_sin_pca: Vec<String> = Vec::new();
    if let Some(zonas) = vista["zonas"].as_object_mut() {
        for (id, z) in zonas.iter_mut() {
            *z = solo(z, &CAMPOS_ZONA_PUBLICO);
            let inm = z["inm"].as_u64().filter(|&n| publicable(n));
            // Se oculta salvo que se sepa que la zona tiene al menos MINIMO_PUBLICO viviendas.
            if !inm.is_some_and(|n| n >= MINIMO_PUBLICO) {
                z["mp"] = json!(null);
            }
            if let Some(cuentas) = &cuentas {
                let cuenta = cuentas.get(id.as_str());
                // Si el `inm` público no cuadra con las viviendas contadas, la supresión complementaria
                // no protegería el total que ve el público: no se publica ningún conteo de la zona.
                let contadas = cuenta.map_or(0, |c| c.viviendas.iter().sum::<u64>());
                let inm_conteos = inm.filter(|&n| n == contadas);
                let pca_segura = agregar_conteos(z, cuenta, inm_conteos);
                if !pca_segura {
                    z["pca"] = json!(null);
                    zonas_sin_pca.push(id.clone());
                }
                z["plan"] = plan_publico(planes.get(id.as_str()).copied(), cuenta, inm);
            } else {
                // Sin cuentas completas no se sabe qué % deja deducir un conteo: falla cerrado.
                z["pca"] = json!(null);
                zonas_sin_pca.push(id.clone());
            }
        }
        vista["pca"] = recolorear(zonas);
    }
    if let Some(barrios) = vista["barrios"].as_array_mut() {
        // El % de un barrio dentro de una zona sin % publicado dejaría deducirlo.
        for b in barrios.iter_mut() {
            if zonas_sin_pca.iter().any(|z| esta_en(b, z)) {
                b["pca"] = json!(null);
            }
        }
        for b in barrios.iter_mut() {
            if b["n"].as_u64().is_some_and(|n| n < MINIMO_PUBLICO) {
                ocultar(b);
            }
        }
        ocultar_complementarios(barrios);
    }
    vista
}

/// Conteos públicos de una zona, sacados de los niveles del motor en `inm`.
#[derive(Default)]
struct Cuenta {
    viviendas: [u64; 4],
    personas: [u64; 4],
    menores_5: u64,
    mayores: u64,
    discapacidad: u64,
    puntaje_con_plan: f64,
    con_puntaje: u64,
}

/// Nulo si alguna vivienda no trae zona o nivel: sin cuentas completas no se publica ningún conteo.
fn cuentas_por_zona(completo: &Value) -> Option<HashMap<String, Cuenta>> {
    let mut cuentas: HashMap<String, Cuenta> = HashMap::new();
    for i in completo["inm"].as_array()? {
        let zona = i["z"].as_str()?;
        let nivel = NIVELES.iter().position(|n| Some(*n) == i["n"].as_str())?;
        let c = cuentas.entry(zona.to_owned()).or_default();
        let personas = i["pe"].as_u64().unwrap_or(0);
        c.viviendas[nivel] += 1;
        c.personas[nivel] += personas;
        if nivel == 0 {
            c.menores_5 += i["m5"].as_u64().unwrap_or(0);
            c.mayores += i["ma"].as_u64().unwrap_or(0);
            c.discapacidad += i["di"].as_u64().unwrap_or(0);
        }
        if let Some(p) = i["pp"].as_f64().or_else(|| i["p"].as_f64()) {
            c.puntaje_con_plan += p;
            c.con_puntaje += 1;
        }
    }
    Some(cuentas)
}

fn planes_por_zona(completo: &Value) -> HashMap<&str, &Value> {
    completo["plan"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|p| Some((p["z"].as_str()?, p)))
        .collect()
}

/// Agrega viviendas y personas por nivel y, en crítico, menores de 5, mayores y discapacidad.
/// Devuelve si el % alto o crítico de la zona se puede publicar sin dejar deducir un conteo oculto.
fn agregar_conteos(z: &mut Value, cuenta: Option<&Cuenta>, inm: Option<u64>) -> bool {
    let vacia = Cuenta::default();
    let c = cuenta.unwrap_or(&vacia);
    let por_nivel = |valores: &[Option<u64>]| -> Value {
        Value::Object(
            NIVELES
                .iter()
                .zip(valores)
                .map(|(n, v)| ((*n).to_owned(), json!(v)))
                .collect(),
        )
    };

    let ca = c.viviendas[0] + c.viviendas[1];
    let mb = c.viviendas[2] + c.viviendas[3];
    let viviendas = if inm.is_some() && publicable(ca) && publicable(mb) {
        suprimir(&c.viviendas, true)
    } else {
        vec![None; NIVELES.len()]
    };
    let personas_total: u64 = c.personas.iter().sum();
    let pt = Some(personas_total).filter(|&n| inm.is_some() && publicable(n));
    // Las personas de un nivel cuyas viviendas no se publican tampoco se publican.
    let ocultos: Vec<bool> = viviendas.iter().map(Option::is_none).collect();
    let personas = if pt.is_some() {
        suprimir_con(&c.personas, true, &ocultos)
    } else {
        vec![None; NIVELES.len()]
    };
    let critico_publicado = viviendas[0].is_some();
    let en_critico = |n: u64| Some(n).filter(|&n| critico_publicado && publicable(n));

    z["niv"] = por_nivel(&viviendas);
    z["pniv"] = por_nivel(&personas);
    z["pt"] = json!(pt);
    z["vc"] = json!({ "m5": en_critico(c.menores_5), "ma": en_critico(c.mayores), "di": en_critico(c.discapacidad) });

    let par = |a: usize, b: usize| viviendas[a].is_some() && viviendas[b].is_some();
    inm.is_some() && publicable(ca) && publicable(mb) && (par(0, 1) || par(2, 3))
}

/// Plan público de la zona: orden, medida, obra, viviendas por medida y nivel después del plan.
/// Sin costos: el diseño no los muestra al público.
fn plan_publico(plan: Option<&Value>, cuenta: Option<&Cuenta>, inm: Option<u64>) -> Value {
    let Some(plan) = plan else {
        return Value::Null;
    };
    let (claves, valores): (Vec<&String>, Vec<u64>) = plan["mez"]
        .as_object()
        .into_iter()
        .flatten()
        .map(|(k, v)| (k, v.as_u64().unwrap_or(0)))
        .unzip();
    let medidas = if inm.is_some() {
        suprimir(&valores, true)
    } else {
        vec![None; valores.len()]
    };
    let nivel = cuenta
        .filter(|_| inm.is_some_and(|n| n >= MINIMO_PUBLICO))
        .and_then(|c| {
            (c.con_puntaje >= MINIMO_PUBLICO)
                .then(|| riesgo::Pesos::default().nivel(c.puntaje_con_plan / c.con_puntaje as f64))
        });

    json!({
        "ord": plan["orden"],
        "med": plan["med"],
        "obra": plan["obra"]["nombre"],
        "mez": claves.into_iter().zip(medidas).collect::<BTreeMap<_, _>>(),
        "np": nivel,
    })
}

fn publicable(n: u64) -> bool {
    n == 0 || n >= MINIMO_PUBLICO
}

/// Oculta los conteos de 1 a 4. Si el total del grupo es público, oculta además los menores
/// hasta que la suma de los ocultos no deje deducir ninguno (al menos dos y que no sean todos 1).
fn suprimir(valores: &[u64], total_publico: bool) -> Vec<Option<u64>> {
    suprimir_con(valores, total_publico, &vec![false; valores.len()])
}

/// Como `suprimir`, pero empezando con las celdas de `ocultos` ya ocultas.
fn suprimir_con(valores: &[u64], total_publico: bool, ocultos: &[bool]) -> Vec<Option<u64>> {
    let mut salida: Vec<Option<u64>> = valores
        .iter()
        .zip(ocultos)
        .map(|(&n, &oculto)| Some(n).filter(|&n| !oculto && publicable(n)))
        .collect();
    if !total_publico {
        return salida;
    }
    loop {
        let ocultos: Vec<u64> = valores
            .iter()
            .zip(&salida)
            .filter(|(_, s)| s.is_none())
            .map(|(n, _)| *n)
            .collect();
        let (k, suma) = (ocultos.len() as u64, ocultos.iter().sum::<u64>());
        if k == 0 || (k >= 2 && suma >= MINIMO_PUBLICO && suma > k) {
            return salida;
        }
        let menor = (0..valores.len())
            .filter(|&i| salida[i].is_some() && valores[i] > 0)
            .min_by_key(|&i| valores[i]);
        match menor {
            Some(i) => salida[i] = None,
            None => return vec![None; valores.len()],
        }
    }
}

/// Recalcula el color y el rango del % alto o crítico solo con las zonas que lo publican,
/// para que ni el color ni los extremos dejen deducir un % oculto.
fn recolorear(zonas: &mut Map<String, Value>) -> Value {
    let publicados: Vec<f64> = zonas.values().filter_map(|z| z["pca"].as_f64()).collect();
    let lo = publicados.iter().copied().fold(f64::MAX, f64::min);
    let hi = publicados.iter().copied().fold(f64::MIN, f64::max);
    for z in zonas.values_mut() {
        z["coro"] = match z["pca"].as_f64() {
            Some(p) => {
                let t = if hi > lo { (p - lo) / (hi - lo) } else { 0.0 };
                json!(format!("rgba(153,27,27,{:.2})", 0.12 + 0.5 * t))
            }
            None => json!("rgba(89,97,108,0.12)"),
        };
    }
    if publicados.is_empty() {
        json!([0, 0])
    } else {
        json!([lo, hi])
    }
}

/// Supresión complementaria: oculta más barrios hasta que ninguno oculto se deduzca
/// restando los publicados del total de sus zonas...
fn ocultar_complementarios(barrios: &mut [Value]) {
    while let Some(zona) = zona_que_revela(barrios) {
        let menor = barrios
            .iter()
            .enumerate()
            .filter(|(_, b)| esta_en(b, &zona))
            .filter_map(|(i, b)| Some((b["n"].as_u64()?, i)))
            .min();
        let Some((_, i)) = menor else {
            return;
        };
        ocultar(&mut barrios[i]);
    }
}

/// Primera zona (con barrios publicados) desde la que se deduce un barrio oculto. Cada zona da
/// una ecuación «suma de sus ocultos = total − publicados»; un oculto se deduce si su vector
/// unitario cabe en el espacio de esas ecuaciones. Un barrio en varias zonas cuenta en todas.
fn zona_que_revela(barrios: &[Value]) -> Option<String> {
    let ocultos: Vec<&Value> = barrios.iter().filter(|b| b["n"].is_null()).collect();
    let mut zonas: Vec<&str> = ocultos.iter().flat_map(|b| zonas_de(b)).collect();
    zonas.sort_unstable();
    zonas.dedup();

    let ecuacion = |zona: &str| -> Vec<f64> { ocultos.iter().map(|b| f64::from(u8::from(esta_en(b, zona)))).collect() };
    let ecuaciones: Vec<Vec<f64>> = zonas.iter().map(|z| ecuacion(z)).collect();
    let rango_base = rango(ecuaciones.clone());

    let deducible = (0..ocultos.len()).find(|&i| {
        let mut con_unitario = ecuaciones.clone();
        con_unitario.push((0..ocultos.len()).map(|j| f64::from(u8::from(i == j))).collect());
        rango(con_unitario) == rango_base
    })?;

    let con_publicados = |z: &&str| barrios.iter().any(|b| esta_en(b, z) && !b["n"].is_null());
    let candidatas = zonas_de(ocultos[deducible]);
    candidatas
        .iter()
        .copied()
        .find(|z| ecuacion(z).iter().sum::<f64>() == 1.0 && con_publicados(z))
        .or_else(|| candidatas.iter().copied().find(con_publicados))
        .map(str::to_owned)
}

fn rango(mut filas: Vec<Vec<f64>>) -> usize {
    let columnas = filas.first().map_or(0, Vec::len);
    let mut rango = 0;
    for c in 0..columnas {
        let Some(p) = (rango..filas.len()).find(|&f| filas[f][c].abs() > 1e-9) else {
            continue;
        };
        filas.swap(rango, p);
        let pivote = filas[rango].clone();
        for (f, fila) in filas.iter_mut().enumerate() {
            if f != rango && fila[c].abs() > 1e-9 {
                let factor = fila[c] / pivote[c];
                for (x, y) in fila.iter_mut().zip(&pivote) {
                    *x -= factor * y;
                }
            }
        }
        rango += 1;
    }
    rango
}

fn ocultar(barrio: &mut Value) {
    barrio["n"] = json!(null);
    barrio["pca"] = json!(null);
    if let Some(b) = barrio.as_object_mut() {
        b.remove("lon");
        b.remove("lat");
    }
}

fn zonas_de(barrio: &Value) -> Vec<&str> {
    barrio["z"]
        .as_array()
        .map_or_else(Vec::new, |z| z.iter().filter_map(Value::as_str).collect())
}

fn esta_en(barrio: &Value, zona: &str) -> bool {
    zonas_de(barrio).contains(&zona)
}

fn solo(objeto: &Value, claves: &[&str]) -> Value {
    let Some(objeto) = objeto.as_object() else {
        return Value::Null;
    };
    Value::Object(
        claves
            .iter()
            .filter_map(|&k| Some((k.to_owned(), objeto.get(k)?.clone())))
            .collect::<Map<_, _>>(),
    )
}
