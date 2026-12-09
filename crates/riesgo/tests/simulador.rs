//! Simulador por atributos (sección 4.4 del plan): verificación del informe sobre los 115 críticos.

use riesgo::{Intervencion, Pesos, Resultado, calcular};
use std::path::PathBuf;

fn criticos() -> (Pesos, Vec<Resultado>) {
    let dir =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../docs/sample_datos_reto_prevencion");
    let pesos = Pesos::default();
    let (_, _, resultados) = calcular(&dir, &pesos).unwrap();
    let criticos: Vec<Resultado> = resultados
        .into_iter()
        .filter(|r| r.nivel == "critico")
        .collect();
    assert_eq!(criticos.len(), 115);
    (pesos, criticos)
}

fn siguen_criticos(intervencion: Intervencion) -> usize {
    let (pesos, criticos) = criticos();
    criticos
        .iter()
        .filter(|r| {
            let v = pesos.intervenir(&r.variables, intervencion);
            pesos.nivel(riesgo::modelo::redondear(pesos.puntaje(&v))) == "critico"
        })
        .count()
}

#[test]
fn solo_la_obra_de_mitigacion_saca_a_todos_los_criticos() {
    assert_eq!(siguen_criticos(Intervencion::Obra), 0);
}

#[test]
fn solo_el_mejoramiento_deja_21_criticos() {
    assert_eq!(siguen_criticos(Intervencion::Mejoramiento), 21);
}

#[test]
fn obra_y_mejoramiento_sacan_a_todos_los_criticos() {
    assert_eq!(siguen_criticos(Intervencion::ObraYMejoramiento), 0);
}

#[test]
fn la_sensibilidad_al_delta_de_amenaza_coincide_con_el_informe() {
    let quedan: Vec<usize> = [0.15, 0.25, 0.30]
        .into_iter()
        .map(|d| siguen_criticos(Intervencion::ReduccionAmenaza(d)))
        .collect();
    assert_eq!(quedan, [43, 10, 1]);
}

#[test]
fn la_reubicacion_deja_el_puntaje_en_cero() {
    let (pesos, criticos) = criticos();
    for r in &criticos {
        let v = pesos.intervenir(&r.variables, Intervencion::Reubicacion);
        assert_eq!(pesos.puntaje(&v), 0.0, "{}", r.id);
    }
}

#[test]
fn la_visita_tecnica_no_cambia_el_puntaje() {
    // La visita no es una intervención del simulador: el puntaje de cada inmueble queda igual.
    let (pesos, criticos) = criticos();
    for r in &criticos {
        assert_eq!(
            riesgo::modelo::redondear(pesos.puntaje(&r.variables)),
            r.puntaje,
            "{}",
            r.id
        );
    }
}
