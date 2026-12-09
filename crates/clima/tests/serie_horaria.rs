//! Serie por hora de Open-Meteo para «Historial guardado» y «Pronóstico 72 h» (respuesta real de tests/datos).

use clima::escenario::{Clima, SerieApi};
use clima::{Parametros, leer_open_meteo, puntos};
use serde_json::Value;
use std::path::Path;

fn base() -> (Vec<clima::Punto>, Vec<clima::SerieOpenMeteo>) {
    let raiz = Path::new(env!("CARGO_MANIFEST_DIR"));
    let (datos, _) = riesgo::limpiar(
        riesgo::cargar(&raiz.join("../../docs/sample_datos_reto_prevencion")).unwrap(),
    );
    let v: Value = serde_json::from_str(
        &std::fs::read_to_string(raiz.join("tests/datos/open_meteo.json")).unwrap(),
    )
    .unwrap();
    (puntos(&datos), leer_open_meteo(&v["respuesta"]).unwrap())
}

#[test]
fn la_serie_exporta_todas_las_horas_de_las_14_zonas_y_marca_ahora() {
    let (pts, om) = base();
    let s = SerieApi::desde(&om, &pts, Some(false)).unwrap();
    assert_eq!(s.horas.len(), om[0].horas.len());
    assert_eq!(s.horas[s.ahora], "2026-12-09T11:00");
    assert_eq!(s.dias, om[0].dias);
    assert_eq!(s.mes_seco, Some(false));
    assert_eq!(s.zonas.len(), 14);
    for z in s.zonas.values() {
        assert_eq!(z.lluvia.len(), s.horas.len());
        assert_eq!(z.suelo.len(), s.horas.len());
        assert_eq!(z.tmax.len(), s.dias.len());
    }
    assert!(s.horas.len() - s.ahora > 72, "trae las próximas 72 h");
    // JSON compacto: la app y el lienzo lo leen tal cual.
    let j = serde_json::to_value(&s).unwrap();
    assert!(j["zonas"]["ZD-01"]["lluvia"].is_array());
    assert!(j["ahora"].is_u64());
}

#[test]
fn el_clima_de_cada_hora_usa_las_mismas_ventanas_que_el_motor() {
    let (pts, om) = base();
    let p = Parametros::default();
    let s = SerieApi::desde(&om, &pts, Some(true)).unwrap();
    let i = pts.iter().position(|x| x.id_zona == "ZD-01").unwrap();
    let o = &om[i];
    let t = s.ahora + 30;
    let suma = |a: usize, b: usize| o.lluvia_h[a..=b].iter().flatten().sum::<f64>();
    let d = o
        .dias
        .iter()
        .position(|d| o.horas[t].starts_with(d.as_str()))
        .unwrap();
    let secos = o.lluvia_d[..=d]
        .iter()
        .rev()
        .take_while(|v| v.is_some_and(|x| x < p.incendio_lluvia_dia_seco))
        .count() as u32;
    let esperado = Clima {
        lluvia_1h: o.lluvia_h[t].unwrap_or(0.0),
        lluvia_24h: suma(t - 23, t),
        lluvia_72h_pasada: suma(t - 95, t - 24),
        suelo: o.suelo_h[t],
        tmax: o.tmax_d[d],
        hr_min: o.hrmin_d[d],
        viento: o.viento_max_d[d],
        dias_secos: secos,
        mes_seco: Some(true),
    };
    assert_eq!(s.clima("ZD-01", t, &p), Some(esperado));
    // Al inicio de la serie las ventanas se recortan a lo que hay.
    let c0 = s.clima("ZD-01", 0, &p).unwrap();
    assert_eq!(c0.lluvia_24h, o.lluvia_h[0].unwrap_or(0.0));
    assert_eq!(c0.lluvia_72h_pasada, 0.0);
    assert_eq!(
        s.clima("ZD-01", s.horas.len(), &p),
        None,
        "fuera de la serie"
    );
    assert_eq!(s.clima("ZX-99", t, &p), None, "zona desconocida");
}
