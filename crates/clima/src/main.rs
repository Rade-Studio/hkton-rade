//! CLI: consulta Open-Meteo y NASA POWER, guarda las respuestas crudas con su URL y hora,
//! y escribe `salidas/condicion.json`.
//!
//! uso: clima [--datos DIR] [--salida DIR] [--sin-open-meteo] [--sin-nasa]
//!      clima escenario archivo --hora "2026-09-20 13:00"
//!      clima escenario manual --zona ZD-01 --lluvia-24h 60 [--lluvia-1h N] [--lluvia-72h N] [--suelo 0.42]
//!                             [--tmax N] [--hr-min N] [--viento N] [--dias-secos N] [--mes-seco]
//!      clima escenario api          (usa salidas/condicion.json de la última consulta)
//!      Cada entrada acepta solo sus opciones (--hora: archivo; --zona y clima: manual).

use clima::escenario::{self, Clima};
use clima::{
    Condicion, Encendidas, IdFuente, Parametros, catalogo, centro, evaluar, lectura, puntos,
};
use serde_json::{Value, json};
use std::collections::BTreeMap;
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
/// Si falla, el crudo anterior se reemplaza por una marca de error: así no queda una respuesta
/// vieja que no corresponde a `condicion.json`.
fn consultar(url: &str, crudo: &Path) -> Result<Value, Error> {
    let consultado_en = ahora_utc();
    let r = ureq::get(url)
        .set("User-Agent", "territorio-previene/0.1 (hackaton)")
        .timeout(Duration::from_secs(60))
        .call()
        .map_err(Error::from)
        .and_then(|r| r.into_json::<Value>().map_err(Error::from));
    let respuesta = match r {
        Ok(v) => v,
        Err(e) => {
            marcar_crudo(crudo, &format!("error: {e}"), Some(url))?;
            return Err(e);
        }
    };
    std::fs::write(
        crudo,
        serde_json::to_string_pretty(
            &json!({ "url": url, "consultado_en": consultado_en, "respuesta": respuesta }),
        )?,
    )?;
    Ok(respuesta)
}

/// Crudo sin respuesta de esta corrida (fuente apagada o con error).
fn marcar_crudo(crudo: &Path, estado: &str, url: Option<&str>) -> Result<(), Error> {
    std::fs::write(
        crudo,
        serde_json::to_string_pretty(
            &json!({ "estado": estado, "url": url, "consultado_en": ahora_utc() }),
        )?,
    )?;
    Ok(())
}

fn valor<T: std::str::FromStr>(
    args: &mut impl Iterator<Item = String>,
    nombre: &str,
) -> Result<T, Error> {
    let v = args
        .next()
        .ok_or_else(|| format!("falta valor para {nombre}"))?;
    v.parse()
        .map_err(|_| format!("valor inválido para {nombre}: {v}").into())
}

/// `clima escenario <archivo|api|manual> ...`: corre la misma regla con la entrada elegida.
fn escenario_cli(mut args: impl Iterator<Item = String>) -> Result<(), Error> {
    let entrada = args
        .next()
        .ok_or("falta la entrada: archivo, api o manual")?;
    let mut dir_datos = PathBuf::from("docs/sample_datos_reto_prevencion");
    let mut salida = PathBuf::from("salidas");
    let mut hora = String::from("2026-09-20 13:00");
    let mut zona: Option<String> = None;
    let mut c = Clima::default();
    // Opciones que solo aplican a algunas entradas: se rechazan en las demás para no ignorarlas en silencio.
    const DE_MANUAL: [&str; 10] = [
        "--zona",
        "--lluvia-1h",
        "--lluvia-24h",
        "--lluvia-72h",
        "--suelo",
        "--tmax",
        "--hr-min",
        "--viento",
        "--dias-secos",
        "--mes-seco",
    ];
    while let Some(a) = args.next() {
        let aplica = match entrada.as_str() {
            "archivo" => !DE_MANUAL.contains(&a.as_str()),
            "api" => a != "--hora" && !DE_MANUAL.contains(&a.as_str()),
            "manual" => a != "--hora",
            _ => true,
        };
        if !aplica {
            return Err(format!("{a} no aplica a la entrada {entrada}").into());
        }
        match a.as_str() {
            "--datos" => dir_datos = valor::<String>(&mut args, &a)?.into(),
            "--salida" => salida = valor::<String>(&mut args, &a)?.into(),
            "--hora" => hora = valor(&mut args, &a)?,
            "--zona" => zona = Some(valor(&mut args, &a)?),
            "--lluvia-1h" => c.lluvia_1h = valor(&mut args, &a)?,
            "--lluvia-24h" => c.lluvia_24h = valor(&mut args, &a)?,
            "--lluvia-72h" => c.lluvia_72h_pasada = valor(&mut args, &a)?,
            "--suelo" => c.suelo = Some(valor(&mut args, &a)?),
            "--tmax" => c.tmax = Some(valor(&mut args, &a)?),
            "--hr-min" => c.hr_min = Some(valor(&mut args, &a)?),
            "--viento" => c.viento = Some(valor(&mut args, &a)?),
            "--dias-secos" => c.dias_secos = valor(&mut args, &a)?,
            "--mes-seco" => c.mes_seco = Some(true),
            otro => return Err(format!("argumento desconocido: {otro}").into()),
        }
    }
    let (datos, _) = riesgo::limpiar(riesgo::cargar(&dir_datos)?);
    let params = Parametros::default().con_eventos(&datos);
    let pts = puntos(&datos);
    let clima: BTreeMap<String, Clima> = match entrada.as_str() {
        "archivo" => escenario::clima_archivo(&dir_datos, &hora)?,
        "api" => {
            let texto = std::fs::read_to_string(salida.join("condicion.json"))
                .map_err(|e| format!("primero corre `clima` para consultar las APIs ({e})"))?;
            let v: Value = serde_json::from_str(&texto)?;
            let c: BTreeMap<String, Clima> = serde_json::from_value(v["entrada_api"].clone())?;
            if c.is_empty() {
                return Err("la última consulta no trajo datos de Open-Meteo (apagada o falló): vuelve a correr `clima` con Open-Meteo encendida".into());
            }
            c
        }
        "manual" => match &zona {
            Some(z) if !pts.iter().any(|p| p.id_zona == *z) => {
                return Err(format!("zona desconocida: {z}").into());
            }
            Some(z) => BTreeMap::from([(z.clone(), c)]),
            None => pts.iter().map(|p| (p.id_zona.clone(), c.clone())).collect(),
        },
        otra => {
            return Err(format!("entrada desconocida: {otra} (usa archivo, api o manual)").into());
        }
    };
    let resultados = riesgo::puntuar(&datos, &riesgo::Pesos::default());
    let r = escenario::simular(
        &pts,
        &escenario::umbrales(&datos),
        &clima,
        &escenario::expuestos(&datos, &resultados),
        &params,
    );
    std::fs::create_dir_all(&salida)?;
    std::fs::write(
        salida.join("escenario.json"),
        serde_json::to_string_pretty(&json!({
            "entrada": entrada,
            "hora": (entrada == "archivo").then_some(&hora),
            "zonas": r
        }))? + "\n",
    )?;
    for z in &r {
        println!(
            "{} {:<9} {:>3} inmuebles {:>4} personas {:>3} hogares con mensaje · {}",
            z.id_zona,
            z.etiqueta,
            z.expuestos.inmuebles,
            z.expuestos.personas,
            z.hogares_con_mensaje,
            z.motivo
        );
    }
    Ok(())
}

fn main() -> Result<(), Error> {
    let mut entrada_args = std::env::args().skip(1).peekable();
    if entrada_args.peek().map(String::as_str) == Some("escenario") {
        entrada_args.next();
        return escenario_cli(entrada_args);
    }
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
        marcar_crudo(&crudos.join("open_meteo.json"), "apagada", None)?;
        None
    };

    let (nasa, clima_nasa) = if enc.nasa_power {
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
        // Cada consulta vale por sí sola: si falla una, se usa la otra y se informan los errores.
        let errores: Vec<String> = [
            ("diario", diario.as_ref().err()),
            ("climatología", clima.as_ref().err()),
        ]
        .into_iter()
        .filter_map(|(q, e)| e.map(|e| format!("{q}: {e}")))
        .collect();
        if errores.is_empty() {
            marcar(IdFuente::NasaPower, "ok".into());
        } else {
            let e = errores.join("; ");
            eprintln!("NASA POWER: {e}");
            marcar(IdFuente::NasaPower, format!("error: {e}"));
        }
        (diario.ok(), clima.ok())
    } else {
        for f in ["nasa_power_diario.json", "nasa_power_climatologia.json"] {
            marcar_crudo(&crudos.join(f), "apagada", None)?;
        }
        (None, None)
    };

    let zonas = evaluar(
        &pts,
        om.as_deref(),
        nasa.as_ref(),
        clima_nasa.as_ref(),
        enc,
        &params,
    );
    let seco = nasa
        .as_ref()
        .zip(clima_nasa.as_ref())
        .and_then(|(d, c)| escenario::mes_seco(d, c, &params));
    let entrada_api: BTreeMap<String, Clima> = om
        .iter()
        .flatten()
        .zip(&pts)
        .filter_map(|(s, p)| Some((p.id_zona.clone(), escenario::clima_api(s, seco, &params)?)))
        .collect();
    let serie_api = om
        .as_deref()
        .and_then(|s| escenario::SerieApi::desde(s, &pts, seco));
    let temporada = clima_nasa
        .as_ref()
        .map(clima::temporada)
        .unwrap_or_default();
    let condicion = Condicion {
        generado_en: ahora_utc(),
        fuentes,
        zonas,
        entrada_api,
        serie_api,
        temporada,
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
