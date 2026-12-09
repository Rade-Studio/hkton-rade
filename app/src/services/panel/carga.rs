//! Cargar datos (docs/carga-de-datos.md): subir a `{cargas}/{n}/`, revisar con el motor,
//! publicar como versión y volver a una versión anterior, sin reiniciar el servidor.
//! Los archivos se quedan en el servidor: hogares.csv tiene datos personales (Ley 1581).

use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use laravel::db;
use laravel::http::UploadedFile;
use laravel::model::{create, update};
use serde::Serialize;
use serde_json::{Value, json};

use super::{Panel, Resumen, Version};
use crate::models::{Rol, VersionDatos};

/// Archivos que acepta la carga y si son obligatorios. Ningún otro nombre llega al disco.
pub const ESPERADOS: [(&str, bool); 7] = [
    ("inmuebles.csv", true),
    ("hogares.csv", true),
    ("zonas_amenaza.geojson", true),
    ("eventos_historicos.csv", false),
    ("costos_referencia.csv", false),
    ("estaciones_lluvia.csv", false),
    ("lluvia_horaria_sep2026.csv", false),
];

const ORIGEN: &str = "origen.txt";
const ORIGEN_RETO: &str = "Datos del reto (organizador)";
const ORIGEN_PRUEBA: &str = "Datos del reto (prueba de carga)";
const ORIGEN_SUBIDOS: &str = "Archivos subidos por Planeación";

/// Lo que ve Planeación antes de publicar: la limpieza (forma de Calidad de datos)
/// y qué cambia frente a la versión en uso, o los errores que impiden publicar.
#[derive(Debug, Serialize)]
pub struct Revision {
    pub n: u64,
    pub errores: Vec<String>,
    pub cal: Option<Value>,
    pub en_uso: EnUso,
    pub nueva: Option<Resumen>,
}

#[derive(Debug, Serialize)]
pub struct EnUso {
    pub v: i64,
    #[serde(flatten)]
    pub resumen: Resumen,
}

/// Guarda la carga `n` (los opcionales que faltan, de la versión en uso; con `muestra`, todo
/// de los datos del reto) y la revisa con el motor sin ponerla en uso.
pub async fn guardar(panel: &Panel, archivos: &[UploadedFile], muestra: bool) -> laravel::Result<Revision> {
    let (n, dir) = nueva_carpeta(&panel.config().ruta_cargas()).await?;
    for archivo in archivos {
        tokio::fs::copy(archivo.path(), dir.join(archivo.client_name())).await?;
    }

    let actual = panel.actual();
    let fuente = if muestra {
        panel.config().ruta_datos()
    } else {
        actual.carpeta.clone()
    };
    let mut errores = Vec::new();
    for (nombre, obligatorio) in ESPERADOS {
        if dir.join(nombre).exists() {
            continue;
        }
        if (muestra || !obligatorio) && fuente.join(nombre).is_file() {
            tokio::fs::copy(fuente.join(nombre), dir.join(nombre)).await?;
        } else {
            errores.push(format!("Falta {nombre}, que es obligatorio."));
        }
    }
    let origen = if muestra { ORIGEN_PRUEBA } else { ORIGEN_SUBIDOS };
    tokio::fs::write(dir.join(ORIGEN), origen).await?;

    let mut revision = Revision {
        n,
        errores,
        cal: None,
        en_uso: EnUso {
            v: actual.v,
            resumen: actual.resumen,
        },
        nueva: None,
    };
    if revision.errores.is_empty() {
        match panel.calcular(0, &dir) {
            Ok(nueva) => {
                revision.cal = Some(nueva.vista(Rol::Planeacion)["cal"].clone());
                revision.nueva = Some(nueva.resumen);
            }
            Err(e) => revision.errores.push(e),
        }
    }

    Ok(revision)
}

/// Carpeta de la carga `n`, si existe.
pub fn carpeta(panel: &Panel, n: u64) -> Option<PathBuf> {
    Some(panel.config().ruta_cargas().join(n.to_string())).filter(|d| d.is_dir())
}

/// Publica la carga como la siguiente versión y la pone en uso. `Ok(Err(_))`: el motor no la acepta.
pub async fn publicar(panel: &Panel, carpeta: &Path) -> laravel::Result<Result<VersionDatos, String>> {
    let _cambio = panel.cambio.lock().await;
    let maxima: Option<i64> = db::table("versiones_datos").max("v").await?;
    let v = maxima.unwrap_or(1) + 1;
    let version = match panel.calcular(v, carpeta) {
        Ok(version) => version,
        Err(e) => return Ok(Err(e)),
    };
    let origen = tokio::fs::read_to_string(carpeta.join(ORIGEN))
        .await
        .unwrap_or_else(|_| ORIGEN_SUBIDOS.to_owned());

    let actual = panel.actual();
    let fila = db::transaction(async |_| {
        if maxima.is_none() {
            registrar(&actual, ORIGEN_RETO, &panel.config().ruta_datos(), false).await?;
        }
        update!(VersionDatos::query().filter(VersionDatos::activa.eq(true)) { activa: false }).await?;
        registrar(&version, &origen, carpeta, true).await
    })
    .await?;

    panel.poner(version);
    Ok(Ok(fila))
}

/// Vuelve a calcular la versión `v` desde su carpeta y la pone en uso.
pub async fn activar(panel: &Panel, v: i64) -> laravel::Result<Result<VersionDatos, String>> {
    let _cambio = panel.cambio.lock().await;
    let mut fila = VersionDatos::query()
        .filter(VersionDatos::v.eq(v))
        .first_or_fail()
        .await?;
    let version = match panel.calcular(fila.v, Path::new(&fila.carpeta)) {
        Ok(version) => version,
        Err(e) => return Ok(Err(e)),
    };

    db::transaction(async |_| {
        update!(VersionDatos::query().filter(VersionDatos::activa.eq(true)) { activa: false }).await?;
        update!(fila { activa: true }).await
    })
    .await?;

    panel.poner(version);
    Ok(Ok(fila))
}

/// Versiones publicadas; sin ninguna, solo la de los datos del reto con que arrancó.
pub async fn versiones(panel: &Panel) -> laravel::Result<Vec<Value>> {
    let filas = VersionDatos::query().order_by(VersionDatos::v).get().await?;
    if filas.is_empty() {
        let actual = panel.actual();
        return Ok(vec![json!({
            "v": actual.v, "origen": ORIGEN_RETO, "viviendas": actual.resumen.viviendas,
            "criticas": actual.resumen.criticas, "activa": true, "created_at": actual.desde,
        })]);
    }

    filas.iter().map(|f| Ok(serde_json::to_value(f)?)).collect()
}

async fn registrar(version: &Version, origen: &str, carpeta: &Path, activa: bool) -> laravel::Result<VersionDatos> {
    let fila = create!(VersionDatos {
        v: version.v,
        origen: origen.to_owned(),
        viviendas: version.resumen.viviendas as i64,
        criticas: version.resumen.criticas as i64,
        activa: activa,
        carpeta: carpeta.to_string_lossy().into_owned(),
    })
    .await?;
    Ok(fila)
}

/// Siguiente número libre en `base`; `create_dir` falla si otra carga lo tomó primero.
async fn nueva_carpeta(base: &Path) -> laravel::Result<(u64, PathBuf)> {
    tokio::fs::create_dir_all(base).await?;
    let mut n = 0;
    let mut entradas = tokio::fs::read_dir(base).await?;
    while let Some(e) = entradas.next_entry().await? {
        if let Some(k) = e.file_name().to_str().and_then(|s| s.parse::<u64>().ok()) {
            n = n.max(k);
        }
    }
    loop {
        n += 1;
        let dir = base.join(n.to_string());
        match tokio::fs::create_dir(&dir).await {
            Ok(()) => return Ok((n, dir)),
            Err(e) if e.kind() == ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e.into()),
        }
    }
}
