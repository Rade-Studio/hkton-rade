//! Casos sintéticos de calidad: el sample cargado y modificado en memoria antes de limpiar.

use riesgo::{Datos, cargar, limpiar};
use std::path::PathBuf;

fn sample() -> Datos {
    cargar(
        &PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../docs/sample_datos_reto_prevencion"),
    )
    .unwrap()
}

fn ids(calidad: &riesgo::Calidad, regla: &str) -> Vec<String> {
    calidad.regla(regla).unwrap().ids.clone()
}

#[test]
fn fechas_ilegibles_van_a_fecha_invalida_y_no_se_comparan_con_el_corte() {
    let mut datos = sample();
    let mut a = datos.eventos[0].clone();
    a.id_evento = "EVT-X1".into();
    a.fecha = "09/12/2026".into();
    let mut b = a.clone();
    b.id_evento = "EVT-X2".into();
    b.fecha = "2026-13-40".into();
    let mut c = a.clone();
    c.id_evento = "EVT-X3".into();
    c.fecha = "2027-02-29".into();
    let mut d = a.clone();
    d.id_evento = "EVT-X4".into();
    d.fecha = "2028-02-29".into(); // bisiesto, válida y posterior al corte
    datos.eventos.extend([a, b, c, d]);
    let inm = datos
        .inmuebles
        .iter_mut()
        .find(|i| i.id_inmueble == "INM-00002")
        .unwrap();
    inm.fecha_ultima_visita = Some("1990-02-30".into());
    inm.anio_construccion_aprox = 2000;

    let (datos, calidad) = limpiar(datos);
    assert_eq!(
        ids(&calidad, "fecha_invalida"),
        ["EVT-X1", "EVT-X2", "EVT-X3", "INM-00002"]
    );
    assert_eq!(
        ids(&calidad, "evento_posterior_al_corte"),
        ["EVT-0133", "EVT-X4"]
    );
    let posteriores: Vec<&str> = datos
        .eventos
        .iter()
        .filter(|e| e.posterior_al_corte)
        .map(|e| e.id_evento.as_str())
        .collect();
    assert_eq!(posteriores, ["EVT-0133", "EVT-X4"]);
    assert_eq!(datos.eventos.len(), 144);
    assert!(!ids(&calidad, "visita_anterior_a_construccion").contains(&"INM-00002".to_string()));
}

#[test]
fn vacio_sin_grupo_no_se_marca_como_imputado() {
    let mut datos = sample();
    let inm = datos
        .inmuebles
        .iter_mut()
        .find(|i| i.id_inmueble == "INM-00002")
        .unwrap();
    inm.tipo_ocupacion = "Ocupación sin grupo".into();
    inm.material_predominante = None;
    inm.estado_estructural = None;

    let (datos, calidad) = limpiar(datos);
    assert_eq!(calidad.regla("material_vacio").unwrap().conteo, 16);
    assert_eq!(ids(&calidad, "vacio_sin_imputar"), ["INM-00002"]);
    let inm = datos
        .inmuebles
        .iter()
        .find(|i| i.id_inmueble == "INM-00002")
        .unwrap();
    assert!(inm.material_predominante.is_none() && inm.estado_estructural.is_none());
    assert!(!inm.calidad.iter().any(|m| m == "dato_imputado"));
    assert!(inm.calidad.iter().any(|m| m == "requiere_visita"));
}

#[test]
fn empate_en_la_moda_elige_la_categoria_mas_vulnerable() {
    let mut datos = sample();
    let base = datos.inmuebles[0].clone();
    let nuevo = |id: &str, material: Option<&str>, estado: Option<&str>| {
        let mut i = base.clone();
        i.id_inmueble = id.into();
        i.fila_cruda = id.into();
        i.direccion_aprox = id.into();
        i.tipo_ocupacion = "Grupo sintético".into();
        i.material_predominante = material.map(Into::into);
        i.estado_estructural = estado.map(Into::into);
        i
    };
    datos.inmuebles.extend([
        nuevo("SIN-1", Some("Bloque/concreto"), Some("Bueno")),
        nuevo("SIN-2", Some("Bloque/concreto"), Some("Malo")),
        nuevo("SIN-3", Some("Madera"), Some("Bueno")),
        nuevo("SIN-4", Some("Madera"), Some("Regular")),
        nuevo("SIN-5", None, Some("Regular")),
        nuevo("SIN-6", Some("Bloque/concreto"), None),
        nuevo("SIN-7", Some("Madera"), Some("Bueno")),
    ]);

    let (datos, calidad) = limpiar(datos);
    let buscar = |id: &str| {
        datos
            .inmuebles
            .iter()
            .find(|i| i.id_inmueble == id)
            .unwrap()
    };
    // Material: Bloque/concreto 3, Madera 3 → Madera (0.8 > 0.2).
    assert_eq!(
        buscar("SIN-5").material_predominante.as_deref(),
        Some("Madera")
    );
    // Estado de Bloque/concreto: Bueno 1, Malo 1 → Malo.
    assert_eq!(buscar("SIN-6").estado_estructural.as_deref(), Some("Malo"));
    let empates = ids(&calidad, "imputacion_con_empate");
    assert!(empates.contains(&"SIN-5".to_string()) && empates.contains(&"SIN-6".to_string()));
    assert!(buscar("SIN-5").calidad.iter().any(|m| m == "dato_imputado"));
}

/// Dos inmuebles sintéticos con la dirección y el barrio dados; devuelve la regla y los marcados.
fn direccion_repetida(a: (&str, &str), b: (&str, &str)) -> (Vec<String>, Vec<String>) {
    let mut datos = sample();
    let base = datos.inmuebles[0].clone();
    for (id, (dir, barrio)) in [("SIN-D1", a), ("SIN-D2", b)] {
        let mut i = base.clone();
        i.id_inmueble = id.into();
        i.fila_cruda = id.into();
        i.direccion_aprox = dir.into();
        i.barrio = barrio.into();
        datos.inmuebles.push(i);
    }
    let (datos, calidad) = limpiar(datos);
    let mut regla = ids(&calidad, "direccion_repetida");
    regla.sort();
    let mut marcados: Vec<String> = datos
        .inmuebles
        .iter()
        .filter(|i| i.calidad.iter().any(|m| m == "direccion_repetida"))
        .map(|i| i.id_inmueble.clone())
        .collect();
    marcados.sort();
    (regla, marcados)
}

#[test]
fn misma_direccion_con_espacios_en_otro_barrio_se_repite() {
    let (regla, marcados) = direccion_repetida(
        ("Calle sintética 1 # 2-3", "Barrio Sintético A"),
        ("Calle sintética 1 # 2-3   ", "Barrio Sintético B"),
    );
    assert_eq!(regla, ["INM-00001", "INM-00469", "SIN-D1", "SIN-D2"]);
    assert_eq!(marcados, regla);
}

#[test]
fn misma_direccion_en_el_mismo_barrio_no_se_repite() {
    let (regla, marcados) = direccion_repetida(
        ("Calle sintética 1 # 2-3", "Barrio Sintético A"),
        ("Calle sintética 1 # 2-3", "Barrio Sintético A"),
    );
    assert_eq!(regla, ["INM-00001", "INM-00469"]);
    assert_eq!(marcados, regla);
}

#[test]
fn direccion_vacia_nunca_cuenta_como_repetida() {
    let (regla, marcados) =
        direccion_repetida(("", "Barrio Sintético A"), ("   ", "Barrio Sintético B"));
    assert_eq!(regla, ["INM-00001", "INM-00469"]);
    assert_eq!(marcados, regla);
}
