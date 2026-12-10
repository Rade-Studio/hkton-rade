use riesgo::{Pesos, calcular, salidas};
use std::path::PathBuf;

fn dir_datos() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../docs/sample_datos_reto_prevencion")
}

#[test]
fn limpieza_detecta_todos_los_errores_del_sample() {
    let (_, calidad, _) = calcular(&dir_datos(), &Pesos::default()).unwrap();
    let conteo = |r: &str| calidad.regla(r).unwrap().conteo;
    assert_eq!(calidad.filas_leidas, 915);
    assert_eq!(conteo("filas_duplicadas"), 5);
    assert_eq!(conteo("coordenadas_invertidas"), 3);
    assert_eq!(conteo("barrios_inconsistentes"), 6);
    assert_eq!(conteo("material_vacio"), 15);
    assert_eq!(conteo("estado_estructural_vacio"), 22);
    assert_eq!(conteo("construccion_nueva"), 41);
    assert_eq!(conteo("construccion_nueva_sin_visita"), 30);
    assert_eq!(conteo("amenaza_inconsistente_con_poligono"), 7);
    assert_eq!(conteo("sin_poblacion"), 23);
    assert_eq!(conteo("hogares_huerfanos"), 0);
    assert_eq!(conteo("descuadre_inmueble_hogares"), 0);

    let mut invertidas = calidad.regla("coordenadas_invertidas").unwrap().ids.clone();
    invertidas.sort();
    assert_eq!(invertidas, ["INM-00067", "INM-00142", "INM-00259"]);
}

#[test]
fn marca_el_evento_con_fecha_posterior_al_corte_sin_descartarlo() {
    let (datos, calidad, _) = calcular(&dir_datos(), &Pesos::default()).unwrap();
    let regla = calidad.regla("evento_posterior_al_corte").unwrap();
    assert_eq!(regla.conteo, 1);
    assert_eq!(regla.ids, ["EVT-0133"]);
    assert_eq!(datos.eventos.len(), 140);
    let marcados: Vec<&str> = datos
        .eventos
        .iter()
        .filter(|e| e.posterior_al_corte)
        .map(|e| e.id_evento.as_str())
        .collect();
    assert_eq!(marcados, ["EVT-0133"]);
}

#[test]
fn detecta_inmuebles_dentro_del_poligono_de_otra_amenaza() {
    let (datos, calidad, _) = calcular(&dir_datos(), &Pesos::default()).unwrap();
    // Los polígonos de ZD-04 (deslizamiento) y ZI-05 (inundación) se superponen en ambos sentidos.
    let deslizamiento_en_inundacion = [
        "INM-00714",
        "INM-00715",
        "INM-00727",
        "INM-00736",
        "INM-00738",
        "INM-00747",
        "INM-00748",
        "INM-00750",
        "INM-00755",
        "INM-00761",
        "INM-00771",
    ];
    let inundacion_en_deslizamiento = [
        "INM-00297",
        "INM-00300",
        "INM-00314",
        "INM-00315",
        "INM-00339",
        "INM-00340",
        "INM-00346",
        "INM-00375",
    ];
    let mut ids = calidad.regla("multiamenaza").unwrap().ids.clone();
    ids.sort();
    let mut esperados: Vec<&str> = inundacion_en_deslizamiento
        .iter()
        .chain(&deslizamiento_en_inundacion)
        .copied()
        .collect();
    esperados.sort();
    assert_eq!(ids, esperados);

    for i in &datos.inmuebles {
        let marcado = i.calidad.iter().any(|m| m == "multiamenaza");
        let zona_esperada = if deslizamiento_en_inundacion.contains(&i.id_inmueble.as_str()) {
            Some("ZD-04")
        } else if inundacion_en_deslizamiento.contains(&i.id_inmueble.as_str()) {
            Some("ZI-05")
        } else {
            None
        };
        assert_eq!(marcado, zona_esperada.is_some(), "{}", i.id_inmueble);
        if let Some(z) = zona_esperada {
            assert_eq!(i.id_zona, z);
        }
    }
    assert_eq!(
        calidad
            .regla("amenaza_inconsistente_con_poligono")
            .unwrap()
            .conteo,
        7
    );
}

#[test]
fn totales_tras_limpiar_coinciden_con_el_enunciado() {
    let (datos, calidad, _) = calcular(&dir_datos(), &Pesos::default()).unwrap();
    let t = &calidad.totales;
    assert_eq!((t.inmuebles, t.hogares, t.personas), (910, 1220, 4560));
    assert_eq!(
        (t.menores_5, t.adultos_mayores, t.personas_discapacidad),
        (865, 431, 85)
    );
    assert!(
        datos
            .inmuebles
            .iter()
            .all(|i| i.material_predominante.is_some() && i.estado_estructural.is_some())
    );
    assert!(
        datos
            .inmuebles
            .iter()
            .all(|i| i.barrio.chars().any(char::is_lowercase))
    );
}

#[test]
fn puntajes_niveles_y_prioridad_son_validos() {
    let pesos = Pesos::default();
    let (_, _, resultados) = calcular(&dir_datos(), &pesos).unwrap();
    assert_eq!(resultados.len(), 910);
    for (pos, r) in resultados.iter().enumerate() {
        assert!(
            (0.0..=100.0).contains(&r.puntaje),
            "{} fuera de rango",
            r.id
        );
        assert_eq!(r.prioridad, pos + 1);
        assert_eq!(r.nivel, pesos.nivel(r.puntaje));
        assert!(
            r.aportes.windows(2).all(|w| w[0].puntos >= w[1].puntos),
            "{} aportes sin ordenar",
            r.id
        );
        assert!(
            r.aportes
                .iter()
                .all(|a| a.puntos > 0.0 && a.puntos <= r.puntaje + 0.1)
        );
    }
    assert!(resultados.windows(2).all(|w| w[0].puntaje >= w[1].puntaje));
    for nivel in salidas::NIVELES {
        assert!(
            resultados.iter().any(|r| r.nivel == nivel),
            "ningún inmueble en nivel {nivel}"
        );
    }
}

#[test]
fn reubicar_lleva_el_puntaje_a_cero() {
    let pesos = Pesos::default();
    let (_, _, resultados) = calcular(&dir_datos(), &pesos).unwrap();
    let mut v = resultados[0].variables.clone();
    assert!(pesos.puntaje(&v) > 0.0);
    v.expuesto = false;
    assert_eq!(pesos.puntaje(&v), 0.0);
}

#[test]
fn la_capa_publica_no_expone_inmuebles_ni_hogares() {
    let pesos = Pesos::default();
    let (datos, _, resultados) = calcular(&dir_datos(), &pesos).unwrap();
    let ind = salidas::indicadores(&datos, &resultados, &pesos);
    let texto = serde_json::to_string(&salidas::zonas_publicas(&datos, &ind)).unwrap();
    assert!(!texto.contains("INM-"));
    assert!(!texto.contains("HOG-"));
    assert!(!texto.contains("***"));
    assert!(texto.contains("inmuebles_critico"));
}

#[test]
fn las_salidas_no_contienen_datos_personales_de_hogares() {
    let pesos = Pesos::default();
    let (_, _, resultados) = calcular(&dir_datos(), &pesos).unwrap();
    let texto = serde_json::to_string(&resultados).unwrap();
    for prohibido in ["telefono", "***", "canal_contacto", "jefe_hogar", "HOG-"] {
        assert!(!texto.contains(prohibido), "aparece {prohibido}");
    }
}

#[test]
fn reglas_no_anunciadas_del_sample() {
    let (datos, calidad, _) = calcular(&dir_datos(), &Pesos::default()).unwrap();
    let conteo = |r: &str| calidad.regla(r).unwrap().conteo;
    assert_eq!(conteo("visita_anterior_a_construccion"), 27);
    assert_eq!(conteo("evento_anterior_a_construccion"), 85);
    assert_eq!(conteo("fecha_invalida"), 0);
    assert_eq!(conteo("vacio_sin_imputar"), 0);
    let mut repetidas = calidad.regla("direccion_repetida").unwrap().ids.clone();
    repetidas.sort();
    assert_eq!(repetidas, ["INM-00001", "INM-00469"]);
    assert_eq!(
        calidad.regla("imputacion_con_empate").unwrap().ids,
        ["INM-00117"]
    );
    for nombre in [
        "visita_anterior_a_construccion",
        "evento_anterior_a_construccion",
        "direccion_repetida",
    ] {
        let regla = calidad.regla(nombre).unwrap();
        let marcados = datos
            .inmuebles
            .iter()
            .filter(|i| i.calidad.iter().any(|m| m == nombre))
            .count();
        assert_eq!(marcados, regla.conteo, "{nombre}");
    }
}

#[test]
fn la_regla_del_jefe_solo_publica_el_total() {
    let (datos, calidad, resultados) = calcular(&dir_datos(), &Pesos::default()).unwrap();
    let regla = calidad.regla("jefe_mayor_sin_adultos_mayores").unwrap();
    assert_eq!(regla.conteo, 148);
    assert!(regla.ids.is_empty());
    assert!(
        datos
            .inmuebles
            .iter()
            .all(|i| !i.calidad.iter().any(|m| m.contains("jefe")))
    );
    for texto in [
        serde_json::to_string(&calidad).unwrap(),
        serde_json::to_string(&resultados).unwrap(),
    ] {
        assert!(!texto.contains("jefe_hogar"));
        assert!(!texto.contains("60+"));
        assert!(!texto.contains("HOG-"));
    }
}
