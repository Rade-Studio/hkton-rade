use riesgo::robustez::{Generador, Imputados, Rangos, analizar, perturbar, puntajes};
use riesgo::{Pesos, calcular};
use std::path::PathBuf;

fn dir_datos() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../docs/sample_datos_reto_prevencion")
}

#[test]
fn perturbacion_cero_da_estabilidad_uno_y_rango_igual_al_nivel_base() {
    let pesos = Pesos::default();
    let (_, calidad, resultados) = calcular(&dir_datos(), &pesos).unwrap();
    let r = analizar(&resultados, &calidad, &pesos, 7, 20, &Rangos::sin_perturbacion());
    assert_eq!(r.inmuebles.len(), resultados.len());
    for i in &r.inmuebles {
        assert_eq!(i.estabilidad, 1.0, "{}", i.id);
        assert_eq!(i.rango_nivel.minimo, i.nivel_base, "{}", i.id);
        assert_eq!(i.rango_nivel.maximo, i.nivel_base, "{}", i.id);
    }
}

#[test]
fn la_misma_semilla_da_el_mismo_resultado() {
    let pesos = Pesos::default();
    let (_, calidad, resultados) = calcular(&dir_datos(), &pesos).unwrap();
    let a = analizar(&resultados, &calidad, &pesos, 42, 50, &Rangos::default());
    let b = analizar(&resultados, &calidad, &pesos, 42, 50, &Rangos::default());
    assert_eq!(
        serde_json::to_string(&a).unwrap(),
        serde_json::to_string(&b).unwrap()
    );
}

#[test]
fn los_puntajes_de_cada_corrida_quedan_entre_0_y_100() {
    let pesos = Pesos::default();
    let (_, calidad, resultados) = calcular(&dir_datos(), &pesos).unwrap();
    let imputados = Imputados::desde(&calidad, &resultados);
    let rangos = Rangos::default();
    let mut g = Generador::new(42);
    for _ in 0..200 {
        let p = perturbar(&pesos, &rangos, &mut g);
        let ps = puntajes(&resultados, &imputados, &p, &rangos, &mut g);
        assert_eq!(ps.len(), resultados.len());
        assert!(ps.iter().all(|x| (0.0..=100.0).contains(x)));
    }
}

#[test]
fn pesos_perturbados_respetan_los_rangos_y_las_sumas() {
    let base = Pesos::default();
    let rangos = Rangos::default();
    let mut g = Generador::new(1);
    let suma = base.a_nivel + base.a_intensidad + base.a_historial;
    for _ in 0..500 {
        let p = perturbar(&base, &rangos, &mut g);
        assert!((0.45..=0.65).contains(&p.w_fisica));
        assert!((p.w_social - (1.0 - p.w_fisica)).abs() < 1e-12);
        assert!((p.a_nivel + p.a_intensidad + p.a_historial - suma).abs() < 1e-12);
        assert!(p.umbral_critico >= 45.0 * 0.9 && p.umbral_critico <= 45.0 * 1.1);
        assert!(p.umbral_medio >= 18.0 * 0.9 && p.umbral_medio <= 18.0 * 1.1);
    }
}

#[test]
fn firme_es_estabilidad_de_al_menos_0_9_y_nivel_base_es_el_de_resultados() {
    let pesos = Pesos::default();
    let (_, calidad, resultados) = calcular(&dir_datos(), &pesos).unwrap();
    let r = analizar(&resultados, &calidad, &pesos, 2026, 200, &Rangos::default());
    for res in &resultados {
        let i = r.inmuebles.iter().find(|i| i.id == res.id).unwrap();
        assert_eq!(i.nivel_base, res.nivel);
    }
    for (nivel, resumen) in &r.resumen {
        let del_nivel: Vec<_> = r.inmuebles.iter().filter(|i| &i.nivel_base == nivel).collect();
        assert_eq!(resumen.total, del_nivel.len());
        assert_eq!(
            resumen.firmes,
            del_nivel.iter().filter(|i| i.estabilidad >= 0.9).count()
        );
    }
    let criticos: Vec<_> = r.inmuebles.iter().filter(|i| i.nivel_base == "critico").collect();
    assert_eq!(
        r.criticos_nunca_bajan_de_alto,
        criticos
            .iter()
            .filter(|i| matches!(i.rango_nivel.minimo.as_str(), "alto" | "critico"))
            .count()
    );
}
