//! `clima escenario`: cada entrada acepta solo las opciones que usa (corre el binario real).

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn datos() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/sample_datos_reto_prevencion")
}

/// Corre `clima escenario <args> --datos ... --salida <temporal>` y devuelve la salida y la carpeta.
fn correr(args: &[&str]) -> (Output, tempdir::Temporal) {
    let t = tempdir::Temporal::nueva();
    let out = Command::new(env!("CARGO_BIN_EXE_clima"))
        .arg("escenario")
        .args(args)
        .arg("--datos")
        .arg(datos())
        .arg("--salida")
        .arg(&t.0)
        .output()
        .unwrap();
    (out, t)
}

/// Carpeta temporal que se borra al terminar la prueba.
mod tempdir {
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU32, Ordering};

    pub struct Temporal(pub PathBuf);

    impl Temporal {
        pub fn nueva() -> Self {
            static N: AtomicU32 = AtomicU32::new(0);
            let dir = std::env::temp_dir().join(format!(
                "clima-cli-{}-{}",
                std::process::id(),
                N.fetch_add(1, Ordering::SeqCst)
            ));
            std::fs::create_dir_all(&dir).unwrap();
            Temporal(dir)
        }
    }

    impl Drop for Temporal {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
}

fn rechaza(args: &[&str], mensaje: &str) {
    let (out, t) = correr(args);
    assert_eq!(out.status.code(), Some(1), "{args:?}");
    assert_eq!(
        String::from_utf8_lossy(&out.stderr),
        format!("Error: \"{mensaje}\"\n"),
        "{args:?}"
    );
    assert!(
        !t.0.join("escenario.json").exists(),
        "{args:?} no escribe escenario.json"
    );
}

const CLIMA: [(&str, &str); 9] = [
    ("--lluvia-1h", "5"),
    ("--lluvia-24h", "60"),
    ("--lluvia-72h", "10"),
    ("--suelo", "0.4"),
    ("--tmax", "35"),
    ("--hr-min", "30"),
    ("--viento", "20"),
    ("--dias-secos", "10"),
    ("--mes-seco", ""),
];

fn opcion<'a>(nombre: &'a str, valor: &'a str) -> Vec<&'a str> {
    if valor.is_empty() {
        vec![nombre]
    } else {
        vec![nombre, valor]
    }
}

#[test]
fn archivo_rechaza_zona_y_opciones_de_clima() {
    rechaza(
        &["archivo", "--zona", "ZD-01"],
        "--zona no aplica a la entrada archivo",
    );
    for (n, v) in CLIMA {
        let mut args = vec!["archivo"];
        args.extend(opcion(n, v));
        rechaza(&args, &format!("{n} no aplica a la entrada archivo"));
    }
}

#[test]
fn api_rechaza_hora_zona_y_opciones_de_clima() {
    rechaza(
        &["api", "--hora", "2026-09-20 13:00"],
        "--hora no aplica a la entrada api",
    );
    rechaza(
        &["api", "--zona", "ZD-01"],
        "--zona no aplica a la entrada api",
    );
    for (n, v) in CLIMA {
        let mut args = vec!["api"];
        args.extend(opcion(n, v));
        rechaza(&args, &format!("{n} no aplica a la entrada api"));
    }
}

#[test]
fn manual_rechaza_hora() {
    rechaza(
        &["manual", "--hora", "2026-09-20 13:00", "--lluvia-24h", "60"],
        "--hora no aplica a la entrada manual",
    );
}

#[test]
fn manual_rechaza_zona_desconocida() {
    rechaza(
        &["manual", "--zona", "ZX-99", "--lluvia-24h", "60"],
        "zona desconocida: ZX-99",
    );
}

#[test]
fn archivo_y_manual_validos_siguen_funcionando() {
    let leer = |t: &tempdir::Temporal| -> serde_json::Value {
        serde_json::from_str(&std::fs::read_to_string(t.0.join("escenario.json")).unwrap()).unwrap()
    };
    let (out, t) = correr(&["archivo", "--hora", "2026-09-20 13:00"]);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    let v = leer(&t);
    assert_eq!(v["entrada"], "archivo");
    assert_eq!(v["hora"], "2026-09-20 13:00");

    let (out, t) = correr(&["manual", "--zona", "ZD-01", "--lluvia-24h", "60"]);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    let v = leer(&t);
    assert_eq!(v["entrada"], "manual");
    assert!(v["hora"].is_null(), "la hora solo aplica a archivo");
    let zonas = v["zonas"].as_array().unwrap();
    assert_eq!(zonas.len(), 1);
    assert_eq!(zonas[0]["id_zona"], "ZD-01");
}

#[test]
fn api_sin_datos_avisa_y_termina_en_error() {
    let t = tempdir::Temporal::nueva();
    std::fs::write(t.0.join("condicion.json"), r#"{"entrada_api": {}}"#).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_clima"))
        .args(["escenario", "api", "--datos"])
        .arg(datos())
        .arg("--salida")
        .arg(&t.0)
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    assert_eq!(
        String::from_utf8_lossy(&out.stderr),
        "Error: \"la última consulta no trajo datos de Open-Meteo (apagada o falló): vuelve a correr `clima` con Open-Meteo encendida\"\n"
    );
    assert!(!t.0.join("escenario.json").exists());
}

#[test]
fn fuentes_apagadas_marcan_los_crudos_viejos() {
    let t = tempdir::Temporal::nueva();
    let crudo = t.0.join("crudo");
    std::fs::create_dir_all(&crudo).unwrap();
    for f in ["open_meteo", "nasa_power_diario", "nasa_power_climatologia"] {
        std::fs::write(crudo.join(format!("{f}.json")), r#"{"respuesta":"vieja"}"#).unwrap();
    }
    let out = Command::new(env!("CARGO_BIN_EXE_clima"))
        .args(["--sin-open-meteo", "--sin-nasa", "--datos"])
        .arg(datos())
        .arg("--salida")
        .arg(&t.0)
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    for f in ["open_meteo", "nasa_power_diario", "nasa_power_climatologia"] {
        let v: serde_json::Value = serde_json::from_str(
            &std::fs::read_to_string(crudo.join(format!("{f}.json"))).unwrap(),
        )
        .unwrap();
        assert_eq!(v["estado"], "apagada", "{f}");
        assert!(
            v.get("respuesta").is_none(),
            "{f} no conserva la respuesta vieja"
        );
    }
}
