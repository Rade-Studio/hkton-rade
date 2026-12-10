//! Reglas del auditor (zona inexistente, fuera del territorio, polígono de otra zona del mismo
//! tipo, geometría inválida) con casos sintéticos sobre el sample cargado en memoria.

use riesgo::{Calidad, Datos, cargar, limpiar};
use serde_json::{Value, json};
use std::path::PathBuf;

fn dir_sample() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../docs/sample_datos_reto_prevencion")
}

fn sample() -> Datos {
    cargar(&dir_sample()).unwrap()
}

/// Inmuebles, eventos y zonas que deja la limpieza del sample sin tocar.
fn base() -> (usize, usize, usize) {
    let (d, _) = limpiar(sample());
    (d.inmuebles.len(), d.eventos.len(), d.zonas.len())
}

fn ids(calidad: &Calidad, regla: &str) -> Vec<String> {
    calidad
        .regla(regla)
        .unwrap_or_else(|| panic!("falta la regla {regla}"))
        .ids
        .clone()
}

/// Inmuebles que llevan la marca `marca`, ordenados.
fn marcados(datos: &Datos, marca: &str) -> Vec<String> {
    let mut v: Vec<String> = datos
        .inmuebles
        .iter()
        .filter(|i| i.calidad.iter().any(|m| m == marca))
        .map(|i| i.id_inmueble.clone())
        .collect();
    v.sort();
    v
}

fn ordenados(mut v: Vec<String>) -> Vec<String> {
    v.sort();
    v
}

/// Copia sintética del primer inmueble con id propio (no es duplicado de nada).
fn sintetico(datos: &Datos, id: &str) -> riesgo::datos::Inmueble {
    let mut i = datos.inmuebles[0].clone();
    i.id_inmueble = id.into();
    i.fila_cruda = id.into();
    i.direccion_aprox = id.into();
    i
}

fn sin_cambios_de_filas(datos: &Datos, agregados: usize) {
    let (inm, ev, zon) = base();
    assert_eq!(datos.inmuebles.len(), inm + agregados);
    assert_eq!(datos.eventos.len(), ev);
    assert_eq!(datos.zonas.len(), zon);
}

#[test]
fn zona_inexistente_lista_y_marca_sin_borrar() {
    let mut datos = sample();
    let mut x = sintetico(&datos, "SIN-Z1");
    x.id_zona = "ZX-99".into();
    let (lat, lon) = (x.latitud, x.longitud);
    datos.inmuebles.push(x);

    let (datos, calidad) = limpiar(datos);
    assert_eq!(ids(&calidad, "zona_inexistente"), ["SIN-Z1"]);
    assert_eq!(marcados(&datos, "zona_inexistente"), ["SIN-Z1"]);
    let x = datos
        .inmuebles
        .iter()
        .find(|i| i.id_inmueble == "SIN-Z1")
        .unwrap();
    assert_eq!(
        (x.id_zona.as_str(), x.latitud, x.longitud),
        ("ZX-99", lat, lon)
    );
    sin_cambios_de_filas(&datos, 1);
}

#[test]
fn fuera_del_territorio_despues_de_corregir_invertidas() {
    let mut datos = sample();
    let mut x = sintetico(&datos, "SIN-F1");
    x.latitud = 0.0;
    x.longitud = 0.0;
    datos.inmuebles.push(x);

    let (datos, calidad) = limpiar(datos);
    assert_eq!(ids(&calidad, "fuera_del_territorio"), ["SIN-F1"]);
    assert_eq!(marcados(&datos, "fuera_del_territorio"), ["SIN-F1"]);
    let x = datos
        .inmuebles
        .iter()
        .find(|i| i.id_inmueble == "SIN-F1")
        .unwrap();
    assert_eq!((x.latitud, x.longitud), (0.0, 0.0));
    // Las tres invertidas se corrigen y quedan dentro: no se reportan como fuera.
    for id in ids(&calidad, "coordenadas_invertidas") {
        assert!(!ids(&calidad, "fuera_del_territorio").contains(&id));
    }
    sin_cambios_de_filas(&datos, 1);
}

/// Centro aproximado (promedio de vértices sin el de cierre) del polígono alto de `zona`.
fn centro_alta(datos: &Datos, zona: &str) -> (f64, f64) {
    let anillo = datos.zonas[zona].poligono_alta.as_ref().unwrap();
    let n = (anillo.len() - 1) as f64;
    let (sx, sy) = anillo[..anillo.len() - 1]
        .iter()
        .fold((0.0, 0.0), |(a, b), (x, y)| (a + x, b + y));
    (sx / n, sy / n)
}

#[test]
fn en_poligono_de_otra_zona_solo_con_el_mismo_tipo() {
    let mut datos = sample();
    let (lon, lat) = centro_alta(&datos, "ZD-01");
    let mut misma = sintetico(&datos, "SIN-P1");
    misma.id_zona = "ZD-02".into();
    misma.tipo_amenaza = datos.zonas["ZD-02"].tipo_amenaza.clone();
    misma.latitud = lat;
    misma.longitud = lon;
    // Otra amenaza dentro del mismo polígono: sigue siendo multiamenaza, no esta regla.
    let mut otra = misma.clone();
    otra.id_inmueble = "SIN-P2".into();
    otra.fila_cruda = "SIN-P2".into();
    otra.direccion_aprox = "SIN-P2".into();
    otra.id_zona = "ZI-01".into();
    otra.tipo_amenaza = datos.zonas["ZI-01"].tipo_amenaza.clone();
    assert_ne!(otra.tipo_amenaza, misma.tipo_amenaza);
    datos.inmuebles.extend([misma, otra]);

    let (datos, calidad) = limpiar(datos);
    let regla = ids(&calidad, "en_poligono_de_otra_zona");
    assert!(regla.contains(&"SIN-P1".to_string()));
    assert!(!regla.contains(&"SIN-P2".to_string()));
    assert!(ids(&calidad, "multiamenaza").contains(&"SIN-P2".to_string()));
    assert_eq!(
        marcados(&datos, "en_poligono_de_otra_zona"),
        ordenados(regla)
    );
    let x = datos
        .inmuebles
        .iter()
        .find(|i| i.id_inmueble == "SIN-P1")
        .unwrap();
    assert_eq!(
        (x.id_zona.as_str(), x.latitud, x.longitud),
        ("ZD-02", lat, lon)
    );
    sin_cambios_de_filas(&datos, 2);
}

fn zona_feature(id: &str, nivel: &str, coordenadas: Value) -> Value {
    json!({
        "type": "Feature",
        "properties": {"id_zona": id, "elemento": "zona", "nivel_amenaza": nivel,
                        "tipo_amenaza": "inundacion"},
        "geometry": {"type": "Polygon", "coordinates": coordenadas}
    })
}

#[test]
fn geometria_invalida_lista_zonas_y_no_marca_inmuebles() {
    let mut datos = sample();
    let cuadrado = json!([[
        [-74.0, 4.0],
        [-74.0, 4.1],
        [-73.9, 4.1],
        [-73.9, 4.0],
        [-74.0, 4.0]
    ]]);
    let features = datos.geojson["features"].as_array_mut().unwrap();
    // Sin polígono de media.
    features.push(zona_feature("ZX-SOLO-ALTA", "alta", cuadrado.clone()));
    // Anillo de 3 posiciones.
    features.push(zona_feature(
        "ZX-CORTO",
        "alta",
        json!([[[-74.0, 4.0], [-74.0, 4.1], [-74.0, 4.0]]]),
    ));
    features.push(zona_feature("ZX-CORTO", "media", cuadrado.clone()));
    // Anillo que no cierra.
    features.push(zona_feature("ZX-ABIERTO", "alta", cuadrado.clone()));
    features.push(zona_feature(
        "ZX-ABIERTO",
        "media",
        json!([[
            [-74.0, 4.0],
            [-74.0, 4.1],
            [-73.9, 4.1],
            [-73.9, 4.0],
            [-73.95, 4.0]
        ]]),
    ));
    // Latitud fuera de rango.
    features.push(zona_feature("ZX-RANGO", "alta", cuadrado.clone()));
    features.push(zona_feature(
        "ZX-RANGO",
        "media",
        json!([[[-74.0, 4.0], [-74.0, 95.0], [-73.9, 4.1], [-74.0, 4.0]]]),
    ));
    // Válida: no se reporta.
    features.push(zona_feature("ZX-BIEN", "alta", cuadrado.clone()));
    features.push(zona_feature("ZX-BIEN", "media", cuadrado));
    // Las zonas nuevas también entran al mapa de zonas, como lo haría la carga.
    for id in [
        "ZX-SOLO-ALTA",
        "ZX-CORTO",
        "ZX-ABIERTO",
        "ZX-RANGO",
        "ZX-BIEN",
    ] {
        datos.zonas.insert(
            id.into(),
            riesgo::datos::Zona {
                id_zona: id.into(),
                ..Default::default()
            },
        );
    }

    let (datos, calidad) = limpiar(datos);
    assert_eq!(
        ordenados(ids(&calidad, "geometria_invalida")),
        ["ZX-ABIERTO", "ZX-CORTO", "ZX-RANGO", "ZX-SOLO-ALTA"]
    );
    assert!(marcados(&datos, "geometria_invalida").is_empty());
    let (inm, ev, _) = base();
    assert_eq!((datos.inmuebles.len(), datos.eventos.len()), (inm, ev));
}

/// La carga no aborta con un polígono sin coordenadas: la zona queda y la limpieza la reporta.
#[test]
fn la_carga_tolera_un_poligono_sin_coordenadas() {
    let tmp = std::env::temp_dir().join(format!("riesgo-geom-{}", std::process::id()));
    std::fs::create_dir_all(&tmp).unwrap();
    let origen = dir_sample();
    for f in [
        "inmuebles.csv",
        "hogares.csv",
        "eventos_historicos.csv",
        "costos_referencia.csv",
    ] {
        std::fs::copy(origen.join(f), tmp.join(f)).unwrap();
    }
    let mut geo: Value = serde_json::from_str(
        &std::fs::read_to_string(origen.join("zonas_amenaza.geojson")).unwrap(),
    )
    .unwrap();
    let f = geo["features"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|f| {
            f["properties"]["id_zona"] == "ZF-02" && f["properties"]["nivel_amenaza"] == "media"
        })
        .unwrap();
    f["geometry"] = json!({"type": "Polygon"});
    std::fs::write(tmp.join("zonas_amenaza.geojson"), geo.to_string()).unwrap();

    let cargado = cargar(&tmp);
    let _ = std::fs::remove_dir_all(&tmp);
    let datos = cargado.unwrap();
    assert!(datos.zonas["ZF-02"].poligono_media.is_none());
    assert!(datos.zonas["ZF-02"].poligono_alta.is_some());
    let (_, calidad) = limpiar(datos);
    assert_eq!(ids(&calidad, "geometria_invalida"), ["ZF-02"]);
}

/// Conteos medidos en el sample (2026-12-09): ninguna de las cuatro reglas encuentra casos.
#[test]
fn conteos_del_sample() {
    let (datos, calidad) = limpiar(sample());
    for regla in [
        "zona_inexistente",
        "fuera_del_territorio",
        "en_poligono_de_otra_zona",
        "geometria_invalida",
    ] {
        assert_eq!(calidad.regla(regla).unwrap().conteo, 0, "{regla}");
        assert!(marcados(&datos, regla).is_empty(), "{regla}");
    }
}
