//! Salidas obligatorias y pruebas de la sección 5 del plan de implementación de la Etapa 1.

use riesgo::{Pesos, calcular, planear, salidas};
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

fn dir_datos() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../docs/sample_datos_reto_prevencion")
}

/// Corre el pipeline completo y escribe las salidas en un directorio temporal nuevo.
fn escribir_en(nombre: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("riesgo-salidas-{}-{nombre}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let pesos = Pesos::default();
    let (datos, calidad, mut resultados) = calcular(&dir_datos(), &pesos).unwrap();
    let plan = planear(&datos, &mut resultados, &pesos);
    salidas::escribir_todo(&dir, &datos, &calidad, &resultados, &plan, &pesos).unwrap();
    dir
}

fn leer_json(dir: &Path, archivo: &str) -> Value {
    serde_json::from_str(&std::fs::read_to_string(dir.join(archivo)).unwrap()).unwrap()
}

#[test]
fn resultados_riesgo_tiene_las_columnas_exactas_y_910_filas_coherentes() {
    let dir = escribir_en("resultados");
    let mut lector = csv::Reader::from_path(dir.join("resultados_riesgo.csv")).unwrap();
    assert_eq!(
        lector.headers().unwrap(),
        vec!["id_inmueble", "puntaje", "nivel", "posicion"]
    );
    let pesos = Pesos::default();
    let filas: Vec<csv::StringRecord> = lector.records().map(Result::unwrap).collect();
    assert_eq!(filas.len(), 910);
    let mut ids = std::collections::BTreeSet::new();
    for (k, f) in filas.iter().enumerate() {
        assert!(ids.insert(f[0].to_string()), "id repetido {}", &f[0]);
        let decimales = f[1].split('.').nth(1).unwrap_or_default();
        assert_eq!(decimales.len(), 2, "{} puntaje {}", &f[0], &f[1]);
        let puntaje: f64 = f[1].parse().unwrap();
        assert_eq!(pesos.nivel(puntaje), &f[2], "{}", &f[0]);
        assert_eq!(f[3].parse::<usize>().unwrap(), k + 1);
    }
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn explicabilidad_cubre_los_910_inmuebles_con_componentes_factores_y_banderas() {
    let dir = escribir_en("explicabilidad");
    let e = leer_json(&dir, "explicabilidad_inmuebles.json");
    let filas = e.as_array().unwrap();
    assert_eq!(filas.len(), 910);
    let por_id: BTreeMap<&str, &Value> = filas
        .iter()
        .map(|f| (f["id_inmueble"].as_str().unwrap(), f))
        .collect();
    for f in filas {
        for k in ["amenaza", "vulnerabilidad_fisica", "vulnerabilidad_social", "exposicion"] {
            assert!(f["componentes"][k].is_number(), "{} {k}", f["id_inmueble"]);
        }
        assert!(f["factores"].as_array().unwrap().len() <= 4);
    }
    assert_eq!(por_id["INM-00117"]["banderas"]["material_imputado"], true);
    assert_eq!(por_id["INM-00117"]["banderas"]["imputado_por_empate"], true);
    assert_eq!(por_id["INM-00318"]["banderas"]["estado_imputado"], true);
    assert_eq!(por_id["INM-00714"]["banderas"]["multiamenaza"], true);
    assert_eq!(por_id["INM-00056"]["banderas"]["amenaza_inconsistente"], true);
    let nuevas = filas
        .iter()
        .filter(|f| f["banderas"]["construccion_2026_sin_visita"] == true)
        .count();
    assert_eq!(nuevas, 30);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn reporte_calidad_registra_errores_empates_y_observaciones() {
    let dir = escribir_en("calidad");
    let c = leer_json(&dir, "reporte_calidad.json");
    let conteo = |regla: &str| {
        c["reglas"]
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["regla"] == regla)
            .map(|r| r["conteo"].as_u64().unwrap())
    };
    assert_eq!(conteo("filas_duplicadas"), Some(5));
    assert_eq!(conteo("coordenadas_invertidas"), Some(3));
    assert_eq!(conteo("barrios_inconsistentes"), Some(6));
    assert_eq!(conteo("material_vacio"), Some(15));
    assert_eq!(conteo("estado_estructural_vacio"), Some(22));
    assert_eq!(conteo("imputacion_con_empate"), Some(3));
    assert_eq!(conteo("construccion_nueva"), Some(41));
    assert_eq!(conteo("amenaza_inconsistente_con_poligono"), Some(7));
    assert_eq!(conteo("multiamenaza"), Some(19));
    assert_eq!(conteo("evento_posterior_al_corte"), Some(1));
    std::fs::remove_dir_all(dir).unwrap();
}

/// Celdas de personas de una métrica: zona × nivel. `None` = suprimida («<5»).
fn celdas(resumen: &Value, metrica: &str) -> Vec<Vec<Option<u64>>> {
    resumen["zonas"]
        .as_array()
        .unwrap()
        .iter()
        .map(|z| {
            ["critico", "alto", "medio", "bajo"]
                .iter()
                .map(|n| {
                    let v = &z[metrica][n];
                    match v.as_str() {
                        Some("<5") => None,
                        Some(otro) => panic!("valor inesperado {otro}"),
                        None => Some(v.as_u64().unwrap()),
                    }
                })
                .collect()
        })
        .collect()
}

#[test]
fn el_resumen_publico_suprime_los_conteos_de_personas_entre_1_y_4() {
    let dir = escribir_en("publico");
    let r = leer_json(&dir, "resumen_publico_zonas.json");
    assert_eq!(r["zonas"].as_array().unwrap().len(), 14);
    for metrica in ["personas", "menores_5", "adultos_mayores", "discapacidad"] {
        let m = celdas(&r, metrica);
        for fila in &m {
            for c in fila.iter().flatten() {
                assert!(!(1..=4).contains(c), "{metrica}: celda publicada {c}");
            }
        }
        // Ninguna celda suprimida se recupera restando: 0 o al menos 2 suprimidas por fila y por columna.
        for (k, fila) in m.iter().enumerate() {
            let s = fila.iter().filter(|c| c.is_none()).count();
            assert!(s != 1, "{metrica}: fila {k} con una sola suprimida");
        }
        for col in 0..4 {
            let s = m.iter().filter(|f| f[col].is_none()).count();
            assert!(s != 1, "{metrica}: columna {col} con una sola suprimida");
        }
    }
    // Los inmuebles por nivel se publican completos.
    let criticos: u64 = r["zonas"]
        .as_array()
        .unwrap()
        .iter()
        .map(|z| z["inmuebles"]["critico"].as_u64().unwrap())
        .sum();
    assert_eq!(criticos, 115);
    let texto = r.to_string();
    for prohibido in ["INM-", "HOG-", "telefono", "grupo_sisben", "id_hogar"] {
        assert!(!texto.contains(prohibido), "aparece {prohibido}");
    }
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn la_capa_publica_de_zonas_usa_los_conteos_suprimidos() {
    let dir = escribir_en("geojson");
    let geo = leer_json(&dir, "zonas.geojson");
    for f in geo["features"].as_array().unwrap() {
        if f["properties"]["elemento"] != "zona" {
            continue;
        }
        for n in ["critico", "alto", "medio", "bajo"] {
            let v = &f["properties"][format!("personas_{n}")];
            if let Some(x) = v.as_u64() {
                assert!(!(1..=4).contains(&x), "{} personas_{n} = {x}", f["properties"]["id_zona"]);
            } else {
                assert_eq!(v, "<5");
            }
        }
    }
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn dos_ejecuciones_producen_salidas_identicas_byte_a_byte() {
    let (a, b) = (escribir_en("det-a"), escribir_en("det-b"));
    let mut archivos: Vec<_> = std::fs::read_dir(&a)
        .unwrap()
        .map(|e| e.unwrap().file_name())
        .collect();
    archivos.sort();
    assert!(archivos.len() >= 9, "{archivos:?}");
    for f in archivos {
        assert_eq!(
            std::fs::read(a.join(&f)).unwrap(),
            std::fs::read(b.join(&f)).unwrap(),
            "{f:?} distinto entre ejecuciones"
        );
    }
    std::fs::remove_dir_all(a).unwrap();
    std::fs::remove_dir_all(b).unwrap();
}
