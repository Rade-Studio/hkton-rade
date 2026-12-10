//! Estrategias de la decisión del plan: el mismo plan con las zonas en otro orden.

use riesgo::{Criterio, Pesos, Plan, Resultado, calcular, planear, presupuesto, reordenar};
use std::path::PathBuf;

fn plan_del_sample() -> (Plan, Vec<Resultado>) {
    let dir =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../docs/sample_datos_reto_prevencion");
    let pesos = Pesos::default();
    let (datos, _, mut resultados) = calcular(&dir, &pesos).unwrap();
    let plan = planear(&datos, &mut resultados, &pesos);
    (plan, resultados)
}

fn zonas(plan: &Plan) -> Vec<String> {
    plan.zonas.iter().map(|z| z.zona.clone()).collect()
}

/// Posición de cada zona en el plan, para comprobar que los empates conservan ese orden.
fn orden_del_plan(plan: &Plan, zona: &str) -> usize {
    plan.zonas.iter().position(|z| z.zona == zona).unwrap()
}

#[test]
fn criticos_deja_el_plan_identico() {
    let (plan, _) = plan_del_sample();
    let copia = reordenar(&plan, Criterio::Criticos);
    assert_eq!(
        serde_json::to_value(&copia).unwrap(),
        serde_json::to_value(&plan).unwrap()
    );
}

#[test]
fn vulnerables_ordena_por_va_descendente_y_en_empate_conserva_el_plan() {
    let (plan, _) = plan_del_sample();
    let copia = reordenar(&plan, Criterio::Vulnerables);
    let mut esperadas = zonas(&plan);
    esperadas.sort();
    let mut recibidas = zonas(&copia);
    recibidas.sort();
    assert_eq!(recibidas, esperadas, "mismas zonas");
    for par in copia.zonas.windows(2) {
        assert!(par[0].vulnerables_antes >= par[1].vulnerables_antes);
        if par[0].vulnerables_antes == par[1].vulnerables_antes {
            assert!(orden_del_plan(&plan, &par[0].zona) < orden_del_plan(&plan, &par[1].zona));
        }
    }
    assert_ne!(zonas(&copia), zonas(&plan), "en el sample el orden cambia");
}

#[test]
fn costo_beneficio_ordena_por_ratio_descendente_y_en_empate_conserva_el_plan() {
    let (plan, _) = plan_del_sample();
    let copia = reordenar(&plan, Criterio::CostoBeneficio);
    assert_eq!(copia.zonas.len(), plan.zonas.len());
    for par in copia.zonas.windows(2) {
        assert!(par[0].ratio >= par[1].ratio);
        if par[0].ratio == par[1].ratio {
            assert!(orden_del_plan(&plan, &par[0].zona) < orden_del_plan(&plan, &par[1].zona));
        }
    }
    assert_ne!(zonas(&copia), zonas(&plan), "en el sample el orden cambia");
}

#[test]
fn reordenar_no_cambia_la_meta_ni_el_orden_de_cada_zona() {
    let (plan, _) = plan_del_sample();
    let copia = reordenar(&plan, Criterio::CostoBeneficio);
    assert_eq!(
        serde_json::to_value(&copia.meta).unwrap(),
        serde_json::to_value(&plan.meta).unwrap()
    );
    for z in &copia.zonas {
        assert_eq!(z.orden, plan.zonas[orden_del_plan(&plan, &z.zona)].orden);
    }
}

#[test]
fn presupuesto_sobre_la_copia_financia_en_el_orden_de_la_estrategia() {
    let (plan, resultados) = plan_del_sample();
    for criterio in [Criterio::Criticos, Criterio::Vulnerables, Criterio::CostoBeneficio] {
        let copia = reordenar(&plan, criterio);
        let monto = copia.zonas[0].costo + copia.zonas[1].costo;
        let e = presupuesto(&copia, &resultados, monto);
        assert_eq!(
            e.zonas[..2],
            [copia.zonas[0].zona.clone(), copia.zonas[1].zona.clone()],
            "{criterio:?}"
        );
        let posiciones: Vec<usize> = e
            .zonas
            .iter()
            .map(|z| copia.zonas.iter().position(|c| &c.zona == z).unwrap())
            .collect();
        assert!(posiciones.windows(2).all(|p| p[0] < p[1]), "{criterio:?}");
        assert!(e.gasto <= monto + 1e-6);
    }
}
