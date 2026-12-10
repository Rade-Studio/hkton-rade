//! Pruebas baratas del modelo por la interfaz pública: puntaje máximo, amenaza nula y explicación.

use riesgo::modelo::{Tipo, Variables};
use riesgo::{Pesos, calcular};
use std::path::PathBuf;

/// Cada variable en su valor de mayor riesgo (inundación, para que cuente el alcantarillado).
fn peor() -> Variables {
    Variables {
        tipo: Tipo::Inundacion,
        nivel_amenaza: "alta".into(),
        medida_sitio: Some(0.0),
        tiene_muro: false,
        historial_zona: 1.0,
        material: "Materiales recuperados".into(),
        estado: "Malo".into(),
        informal: true,
        sin_alcantarillado: true,
        eventos_previos: 10,
        menores_5: 1,
        adultos_mayores: 1,
        discapacidad: 1,
        prop_sisben_ab: 1.0,
        prop_tenencia_precaria: 1.0,
        personas: 20,
        expuesto: true,
    }
}

#[test]
fn todas_las_variables_en_su_peor_valor_dan_100() {
    let pesos = Pesos::default();
    assert!((pesos.puntaje(&peor()) - 100.0).abs() < 1e-9);
}

/// Con los pesos por defecto la amenaza no llega a 0 (nivel, intensidad mínima > 0); el 0 se
/// alcanza anulando los tres pesos públicos de la amenaza (`a_nivel`, `a_intensidad`, `a_historial`).
#[test]
fn con_amenaza_0_el_puntaje_es_0() {
    let pesos = Pesos {
        a_nivel: 0.0,
        a_intensidad: 0.0,
        a_historial: 0.0,
        ..Pesos::default()
    };
    let v = peor();
    assert_eq!(pesos.componentes(&v).amenaza, 0.0);
    assert_eq!(pesos.puntaje(&v), 0.0);

    let mut minima = peor();
    minima.nivel_amenaza = "baja".into();
    minima.medida_sitio = Some(1.0e6);
    minima.historial_zona = 0.0;
    assert!(Pesos::default().componentes(&minima).amenaza > 0.0);
}

#[test]
fn los_910_inmuebles_del_sample_tienen_explicacion() {
    let dir =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../docs/sample_datos_reto_prevencion");
    let (_, _, resultados) = calcular(&dir, &Pesos::default()).unwrap();
    assert_eq!(resultados.len(), 910);
    let sin: Vec<&str> = resultados
        .iter()
        .filter(|r| r.aportes.is_empty())
        .map(|r| r.id.as_str())
        .collect();
    assert!(sin.is_empty(), "{} sin explicación: {sin:?}", sin.len());
}
