//! CLI: consulta Open-Meteo y NASA POWER, guarda las respuestas crudas con su URL y hora,
//! y escribe `salidas/condicion.json`.
//!
//! uso: clima [--datos DIR] [--salida DIR] [--sin-open-meteo] [--sin-nasa]

use clima::{
    Condicion, Encendidas, IdFuente, Parametros, catalogo, centro, evaluar, lectura, puntos,
};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

type Error = Box<dyn std::error::Error + Send + Sync>;

/// Fecha y hora UTC en ISO 8601 sin dependencias externas.
fn ahora_utc() -> String {
    let s = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0) as i64;
    let (dias, resto) = (s.div_euclid(86_400), s.rem_euclid(86_400));
    let (a, m, d) = civil(dias);
    format!(
        "{a:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z",
        resto / 3600,
        resto % 3600 / 60,
        resto % 60
    )
}

/// Días desde 1970-01-01 a fecha civil (algoritmo de Howard Hinnant).
fn civil(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (yoe + era * 400 + i64::from(m <= 2), m, d)
}

fn aaaammdd(dias_atras: i64) -> String {
    let s = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0) as i64;
    let (a, m, d) = civil(s.div_euclid(86_400) - dias_atras);
    format!("{a:04}{m:02}{d:02}")
}

/// Consulta una URL y guarda la respuesta cruda junto con la URL y la hora (procedencia).
fn consultar(url: &str, crudo: &Path) -> Result<Value, Error> {
    let consultado_en = ahora_utc();
    let respuesta: Value = ureq::get(url)
        .set("User-Agent", "territorio-previene/0.1 (hackaton)")
        .timeout(Duration::from_secs(60))
        .call()?
        .into_json()?;
    std::fs::write(
        crudo,
        serde_json::to_string_pretty(
            &json!({ "url": url, "consultado_en": consultado_en, "respuesta": respuesta }),
        )?,
    )?;
    Ok(respuesta)
}

fn main() -> Result<(), Error> {
    let mut dir_datos = PathBuf::from("docs/sample_datos_reto_prevencion");
    let mut salida = PathBuf::from("salidas");
    let mut enc = Encendidas::default();
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        match a.as_str() {
            "--datos" => dir_datos = args.next().ok_or("falta valor para --datos")?.into(),
            "--salida" => salida = args.next().ok_or("falta valor para --salida")?.into(),
            "--sin-open-meteo" => enc.open_meteo = false,
            "--sin-nasa" => enc.nasa_power = false,
            "-h" | "--help" => {
                println!("uso: clima [--datos DIR] [--salida DIR] [--sin-open-meteo] [--sin-nasa]");
                return Ok(());
            }
            otro => return Err(format!("argumento desconocido: {otro}").into()),
        }
    }

    let (datos, _) = riesgo::limpiar(riesgo::cargar(&dir_datos)?);
    let params = Parametros::default().con_eventos(&datos);
    let pts = puntos(&datos);
    let crudos = salida.join("crudo");
    std::fs::create_dir_all(&crudos)?;
    let mut fuentes = catalogo(enc);
    let mut marcar = |id: IdFuente, estado: String| {
        if let Some(f) = fuentes.iter_mut().find(|f| f.id == id) {
            f.ultima_consulta = Some(ahora_utc());
            f.estado = estado;
        }
    };

    let om = if enc.open_meteo {
        match consultar(
            &lectura::url_open_meteo(&pts),
            &crudos.join("open_meteo.json"),
        )
        .and_then(|v| lectura::leer_open_meteo(&v))
        {
            Ok(s) => {
                marcar(IdFuente::OpenMeteo, "ok".into());
                Some(s)
            }
            Err(e) => {
                eprintln!("Open-Meteo: {e}");
                marcar(IdFuente::OpenMeteo, format!("error: {e}"));
                None
            }
        }
    } else {
        None
    };

    let nasa = if enc.nasa_power {
        let (lat, lon) = centro(&pts);
        let diario = consultar(
            &lectura::url_nasa_diario(lat, lon, &aaaammdd(45), &aaaammdd(0)),
            &crudos.join("nasa_power_diario.json"),
        )
        .and_then(|v| lectura::leer_nasa_diario(&v));
        let clima = consultar(
            &lectura::url_nasa_climatologia(lat, lon),
            &crudos.join("nasa_power_climatologia.json"),
        )
        .and_then(|v| lectura::leer_nasa_climatologia(&v));
        match (diario, clima) {
            (Ok(d), Ok(c)) => {
                marcar(IdFuente::NasaPower, "ok".into());
                Some((d, c))
            }
            (d, c) => {
                let e = d
                    .err()
                    .or(c.err())
                    .map(|e| e.to_string())
                    .unwrap_or_default();
                eprintln!("NASA POWER: {e}");
                marcar(IdFuente::NasaPower, format!("error: {e}"));
                None
            }
        }
    } else {
        None
    };

    let zonas = evaluar(
        &pts,
        om.as_deref(),
        nasa.as_ref().map(|(d, c)| (d, c)),
        enc,
        &params,
    );
    let condicion = Condicion {
        generado_en: ahora_utc(),
        fuentes,
        zonas,
        parametros: params,
    };
    std::fs::write(
        salida.join("condicion.json"),
        serde_json::to_string_pretty(&condicion)? + "\n",
    )?;

    for f in &condicion.fuentes {
        println!("{:<40} {}", f.nombre, f.estado);
    }
    for z in &condicion.zonas {
        println!(
            "{} {:<36} {:<9} {}",
            z.id_zona,
            z.nombre_zona,
            z.etiqueta,
            z.aviso.clone().unwrap_or_default()
        );
    }
    println!("Escrito {}", salida.join("condicion.json").display());
    Ok(())
}
