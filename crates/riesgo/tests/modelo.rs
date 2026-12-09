//! Modelo de la sección 4 del plan de implementación de la Etapa 1, con las cifras de su informe de validación.

use riesgo::{Datos, Pesos, Resultado, calcular};
use std::path::PathBuf;

fn modelo() -> (Datos, Vec<Resultado>) {
    let dir =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../docs/sample_datos_reto_prevencion");
    let (datos, _, resultados) = calcular(&dir, &Pesos::default()).unwrap();
    (datos, resultados)
}

fn contar(resultados: &[Resultado], nivel: &str, tipo: &str) -> usize {
    resultados
        .iter()
        .filter(|r| r.nivel == nivel && (tipo.is_empty() || r.tipo_amenaza == tipo))
        .count()
}

#[test]
fn la_linea_base_es_115_391_319_85() {
    let (_, r) = modelo();
    let por_nivel: Vec<usize> = ["critico", "alto", "medio", "bajo"]
        .iter()
        .map(|n| contar(&r, n, ""))
        .collect();
    assert_eq!(por_nivel, [115, 391, 319, 85]);
}

#[test]
fn la_linea_base_por_tipo_de_amenaza_coincide_con_el_informe() {
    let (_, r) = modelo();
    let esperado = [
        ("critico", [80, 32, 3]),
        ("alto", [236, 130, 25]),
        ("medio", [138, 138, 43]),
        ("bajo", [26, 40, 19]),
    ];
    for (nivel, cifras) in esperado {
        let real = ["inundacion", "deslizamiento", "incendio_forestal"].map(|t| contar(&r, nivel, t));
        assert_eq!(real, cifras, "{nivel}");
    }
}

#[test]
fn las_personas_en_nivel_critico_coinciden_con_el_informe() {
    let (_, r) = modelo();
    let criticos: Vec<&Resultado> = r.iter().filter(|r| r.nivel == "critico").collect();
    let suma = |f: fn(&Resultado) -> u32| criticos.iter().map(|r| f(r)).sum::<u32>();
    assert_eq!(suma(|r| r.personas), 672);
    assert_eq!(suma(|r| r.menores_5), 136);
    assert_eq!(suma(|r| r.adultos_mayores), 75);
    assert_eq!(suma(|r| r.discapacidad), 18);
    assert_eq!(suma(|r| r.hogares), 171);
}

#[test]
fn el_puntaje_se_redondea_a_dos_decimales_antes_de_clasificar() {
    let (_, r) = modelo();
    let i = r.iter().find(|r| r.id == "INM-00612").unwrap();
    assert_eq!((i.puntaje, i.nivel.as_str()), (56.0, "alto"));
    for x in &r {
        assert!((0.0..=100.0).contains(&x.puntaje), "{}", x.id);
        assert_eq!(x.puntaje, (x.puntaje * 100.0).round() / 100.0, "{}", x.id);
    }
}

#[test]
fn los_inmuebles_sin_personas_quedan_en_cero_y_en_bajo() {
    let (_, r) = modelo();
    let sin_personas: Vec<&Resultado> = r.iter().filter(|r| r.personas == 0).collect();
    assert_eq!(sin_personas.len(), 23);
    for x in sin_personas {
        assert_eq!((x.puntaje, x.nivel.as_str()), (0.0, "bajo"), "{}", x.id);
        assert_eq!(x.componentes.vulnerabilidad_social, 0.0);
        assert_eq!(x.componentes.exposicion, 0.0);
    }
}

#[test]
fn los_empates_de_imputacion_se_resuelven_hacia_la_categoria_mas_vulnerable() {
    let (datos, _) = modelo();
    let inmueble = |id: &str| datos.inmuebles.iter().find(|i| i.id_inmueble == id).unwrap();
    assert_eq!(
        inmueble("INM-00117").material_predominante.as_deref(),
        Some("Materiales recuperados")
    );
    assert_eq!(inmueble("INM-00318").estado_estructural.as_deref(), Some("Regular"));
    assert_eq!(inmueble("INM-00830").estado_estructural.as_deref(), Some("Regular"));
}

#[test]
fn el_reporte_de_calidad_registra_los_empates_de_imputacion() {
    let dir =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../docs/sample_datos_reto_prevencion");
    let (_, calidad, _) = calcular(&dir, &Pesos::default()).unwrap();
    let mut ids = calidad.regla("imputacion_con_empate").unwrap().ids.clone();
    ids.sort();
    assert_eq!(ids, ["INM-00117", "INM-00318", "INM-00830"]);
}

#[test]
fn el_ranking_desempata_por_vulnerables_personas_e_id() {
    let (_, mut r) = modelo();
    r.sort_by_key(|x| x.prioridad);
    assert_eq!(r.first().map(|x| x.prioridad), Some(1));
    assert_eq!(r.last().map(|x| x.prioridad), Some(910));
    for par in r.windows(2) {
        let (a, b) = (&par[0], &par[1]);
        let clave = |x: &Resultado| (-x.puntaje, std::cmp::Reverse(x.vulnerables()), std::cmp::Reverse(x.personas));
        let (ka, kb) = (clave(a), clave(b));
        assert!(
            ka.0 < kb.0 || (ka.0 == kb.0 && ((ka.1, ka.2) < (kb.1, kb.2) || ((ka.1, ka.2) == (kb.1, kb.2) && a.id < b.id))),
            "{} antes que {}",
            a.id,
            b.id
        );
    }
}

#[test]
fn subir_la_amenaza_o_la_vulnerabilidad_no_baja_el_puntaje() {
    let (_, r) = modelo();
    let pesos = Pesos::default();
    for x in r.iter().filter(|x| x.personas > 0) {
        let base = pesos.puntaje(&x.variables);
        let mut peor = x.variables.clone();
        peor.nivel_amenaza = "alta".into();
        peor.estado = "Malo".into();
        peor.material = "Materiales recuperados".into();
        assert!(pesos.puntaje(&peor) >= base - 1e-9, "{}", x.id);
    }
}

#[test]
fn todos_los_inmuebles_con_puntaje_tienen_explicacion() {
    let (_, r) = modelo();
    for x in r.iter().filter(|x| x.puntaje > 0.0) {
        assert!(!x.aportes.is_empty(), "{}", x.id);
    }
}
