mod armado;
mod vivienda;

use serde_json::{Map, Value, json};

use crate::config::panel::PanelConfig;
use crate::models::Rol;

pub use armado::{Rutas, armar};
pub use vivienda::{CLAVE_ERRADA, llave_claves, normalizar_direccion};

/// Datos del panel calculados una vez al arrancar, con la vista de cada rol ya recortada.
pub struct Panel {
    planeacion: Value,
    campo: Value,
    publico: Value,
}

const CLAVES_CAMPO: [&str; 9] = ["vb", "base", "inm", "od", "op", "zonas", "fil", "umbrales", "fichas"];
const CAMPOS_INMUEBLE_CAMPO: [&str; 16] = [
    "id", "x", "y", "n", "p", "pr", "z", "t", "b", "l", "v", "q", "dir", "me", "mo", "cl",
];
const CLAVES_PUBLICO: [&str; 8] = ["vb", "base", "zonas", "barrios", "fichas", "pca", "fil", "umbrales"];
const CAMPOS_ZONA_PUBLICO: [&str; 14] = [
    "nom", "tipo", "loc", "bar", "umbral", "est", "alta", "media", "cauce", "cx", "cy", "pca", "coro", "inm",
];
/// Grupos con menos viviendas que esto se ocultan en la vista pública (Ley 1581)...
const MINIMO_PUBLICO: u64 = 5;

impl Panel {
    /// `llave` firma la clave de la visita de cada vivienda (ver `llave_claves`).
    pub fn cargar(config: &PanelConfig, llave: &[u8]) -> laravel::Result<Self> {
        let (datos, clima, osm) = (config.ruta_datos(), config.ruta_clima(), config.ruta_osm());
        let rutas = Rutas {
            datos: &datos,
            clima: &clima,
            osm: &osm,
        };
        let mut completo =
            armar(&rutas).map_err(|e| laravel::Error::msg(format!("no se pudieron armar los datos del panel: {e}")))?;

        vivienda::agregar_claves(&mut completo, llave);

        Ok(Self::desde(completo))
    }

    pub fn desde(completo: Value) -> Self {
        Self {
            campo: vista_campo(&completo),
            publico: vista_publico(&completo),
            planeacion: completo,
        }
    }

    pub fn vista(&self, rol: Rol) -> &Value {
        match rol {
            Rol::Planeacion => &self.planeacion,
            Rol::Campo => &self.campo,
            Rol::Publico => &self.publico,
        }
    }

    /// Mi vivienda: la zona elegida o, con la clave de la visita, la ficha de esa casa.
    pub fn vivienda(&self, direccion: &str, clave: Option<&str>, zona: Option<&str>) -> Value {
        vivienda::buscar(&self.planeacion, &self.publico, direccion, clave, zona)
    }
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
    if let Some(zonas) = vista["zonas"].as_object_mut() {
        for z in zonas.values_mut() {
            *z = solo(z, &CAMPOS_ZONA_PUBLICO);
        }
    }
    if let Some(barrios) = vista["barrios"].as_array_mut() {
        for b in barrios.iter_mut() {
            if b["n"].as_u64().is_some_and(|n| n < MINIMO_PUBLICO) {
                ocultar(b);
            }
        }
        ocultar_complementarios(barrios);
    }
    vista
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
