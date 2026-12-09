//! El plan del motor reproduce las cifras del lienzo aprobado
//! (`design/panel-funcionario/01-mapa-al-centro.html`, generado por `scripts/design/generar_artboards.py`).
//! `esperado_lienzo.json` es `DATA.plan`, `DATA.meta` y la medida de cada inmueble extraídos del lienzo.

use riesgo::{Pesos, Plan, Resultado, calcular, planear, presupuesto};
use serde_json::Value;
use std::path::PathBuf;

fn plan_del_sample() -> (Plan, Vec<Resultado>) {
    let dir =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../docs/sample_datos_reto_prevencion");
    let pesos = Pesos::default();
    let (datos, _, mut resultados) = calcular(&dir, &pesos).unwrap();
    let plan = planear(&datos, &mut resultados, &pesos);
    (plan, resultados)
}

fn esperado() -> Value {
    serde_json::from_str(include_str!("esperado_lienzo.json")).unwrap()
}

/// Igualdad de JSON con tolerancia en los números (mismas claves, mismos textos).
fn igual(a: &Value, b: &Value, ruta: &str) {
    match (a, b) {
        (Value::Number(x), Value::Number(y)) => {
            let (x, y) = (x.as_f64().unwrap(), y.as_f64().unwrap());
            assert!(
                (x - y).abs() < 1e-6 * y.abs().max(1.0),
                "{ruta}: {x} != {y}"
            );
        }
        (Value::Object(x), Value::Object(y)) => {
            let mut kx: Vec<_> = x.keys().collect();
            let mut ky: Vec<_> = y.keys().collect();
            kx.sort();
            ky.sort();
            assert_eq!(kx, ky, "{ruta}: claves distintas");
            for (k, v) in x {
                igual(v, &y[k], &format!("{ruta}.{k}"));
            }
        }
        (Value::Array(x), Value::Array(y)) => {
            assert_eq!(x.len(), y.len(), "{ruta}: largo distinto");
            for (k, (v, w)) in x.iter().zip(y).enumerate() {
                igual(v, w, &format!("{ruta}[{k}]"));
            }
        }
        _ => assert_eq!(a, b, "{ruta}"),
    }
}

#[test]
fn la_meta_baja_de_115_a_0_criticos_con_banda_de_13() {
    let (plan, _) = plan_del_sample();
    assert_eq!(plan.meta.antes.crit, 115);
    assert_eq!(plan.meta.despues.crit, 0);
    assert_eq!((plan.meta.banda.delta_minimo, plan.meta.banda.crit), (0.15, 13));
    let json = serde_json::to_value(&plan).unwrap();
    igual(&json["meta"], &esperado()["meta"], "meta");
}

#[test]
fn el_plan_por_zona_es_igual_al_del_lienzo() {
    let (plan, _) = plan_del_sample();
    let orden: Vec<&str> = plan.zonas.iter().map(|z| z.zona.as_str()).collect();
    assert_eq!(&orden[..3], ["ZI-04", "ZI-07", "ZI-01"]);
    let json = serde_json::to_value(&plan).unwrap();
    igual(&json["plan"], &esperado()["plan"], "plan");
}

#[test]
fn cada_inmueble_tiene_la_medida_del_lienzo() {
    let (_, resultados) = plan_del_sample();
    let esperado = esperado();
    let esperado = esperado["inmuebles"].as_object().unwrap();
    assert_eq!(resultados.len(), 910);
    assert_eq!(esperado.len(), 910);
    for r in &resultados {
        let e = &esperado[&r.id];
        assert_eq!(r.medida.as_deref(), e[0].as_str(), "{} medida", r.id);
        assert_eq!(
            r.puntaje_con_plan,
            e[1].as_f64(),
            "{} puntaje con plan",
            r.id
        );
        assert_eq!(r.nivel_con_plan.as_deref(), e[2].as_str(), "{} nivel", r.id);
    }
}

#[test]
fn con_5000_millones_los_criticos_bajan_de_115_a_92() {
    let (plan, resultados) = plan_del_sample();
    let e = presupuesto(&plan, &resultados, 5000.0);
    assert_eq!(e.zonas, ["ZD-01", "ZD-04", "ZF-01", "ZF-02"]);
    assert!((e.gasto - 4912.8).abs() < 1e-6);
    assert_eq!(e.meta.crit, 92);
    assert_eq!(
        (e.bajan, e.crit, e.per, e.m5, e.ma, e.di),
        (93, 23, 142, 25, 14, 3)
    );
}

#[test]
fn sin_dinero_no_se_interviene_ninguna_zona_y_con_todo_quedan_0() {
    let (plan, resultados) = plan_del_sample();
    let nada = presupuesto(&plan, &resultados, 0.0);
    assert!(nada.zonas.is_empty());
    assert_eq!((nada.meta.crit, nada.crit, nada.bajan), (115, 0, 0));
    let todo = presupuesto(&plan, &resultados, plan.meta.costo);
    assert_eq!(todo.zonas.len(), plan.zonas.len());
    assert_eq!(todo.meta.crit, 0);
}
