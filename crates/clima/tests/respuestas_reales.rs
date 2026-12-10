//! Respuestas reales de Open-Meteo y NASA POWER guardadas el 2026-12-09 (tests/datos).

use clima::{
    Encendidas, IdFuente, Nivel, Parametros, evaluar, leer_nasa_climatologia, leer_nasa_diario,
    leer_open_meteo, puntos,
};
use serde_json::Value;
use std::path::Path;

fn respuesta(nombre: &str) -> Value {
    let ruta = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/datos")
        .join(nombre);
    let v: Value = serde_json::from_str(&std::fs::read_to_string(ruta).unwrap()).unwrap();
    assert!(
        v["url"].as_str().unwrap().starts_with("https://"),
        "cada respuesta guarda su URL"
    );
    assert!(
        v["consultado_en"].as_str().unwrap().ends_with('Z'),
        "y la hora de consulta"
    );
    v["respuesta"].clone()
}

#[test]
fn las_respuestas_reales_dan_condicion_y_entrada_api_para_las_zonas() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/sample_datos_reto_prevencion");
    let (datos, _) = riesgo::limpiar(riesgo::cargar(&dir).unwrap());
    let pts = puntos(&datos);
    let om = leer_open_meteo(&respuesta("open_meteo.json")).unwrap();
    assert_eq!(
        om.len(),
        pts.len(),
        "un pronóstico por zona, en el mismo orden"
    );
    let diario = leer_nasa_diario(&respuesta("nasa_power_diario.json")).unwrap();
    let clima = leer_nasa_climatologia(&respuesta("nasa_power_climatologia.json")).unwrap();
    assert!(clima[9] > clima[0], "octubre llueve más que enero");

    let zonas = evaluar(
        &pts,
        Some(&om),
        Some(&diario),
        Some(&clima),
        Encendidas::default(),
        &Parametros::default().con_eventos(&datos),
    );
    assert_eq!(zonas.len(), 14, "inundación, ladera e incendio");

    // Si falla la climatología, la ladera sigue usando la serie diaria de NASA POWER.
    let sin_clima = evaluar(
        &pts,
        None,
        Some(&diario),
        None,
        Encendidas::default(),
        &Parametros::default().con_eventos(&datos),
    );
    assert!(
        sin_clima
            .iter()
            .filter(|z| z.amenaza == "ladera")
            .all(|z| z.fuentes_usadas.contains(&IdFuente::NasaPower)),
        "la serie diaria no se descarta"
    );
    let seco = clima::escenario::mes_seco(&diario, &clima, &Parametros::default());
    assert_eq!(
        seco,
        Some(false),
        "noviembre de 2026 llovió más que lo normal"
    );
    let api: Vec<_> = om
        .iter()
        .filter_map(|s| clima::escenario::clima_api(s, seco, &Parametros::default()))
        .collect();
    assert_eq!(api.len(), 14, "entrada API para las 14 zonas");
    assert!(api.iter().all(|c| c.tmax.is_some() && c.suelo.is_some()));
    for z in &zonas {
        assert_ne!(z.nivel, Nivel::SinDatos, "{}", z.id_zona);
        assert!(!z.dias.is_empty(), "{} trae los próximos días", z.id_zona);
        assert!(
            z.fuentes_usadas.contains(&IdFuente::OpenMeteo),
            "{}",
            z.id_zona
        );
        // NASA da lluvia por día: la inundación (lluvia por hora) solo usa Open-Meteo.
        assert_eq!(
            z.fuentes_usadas.contains(&IdFuente::NasaPower),
            z.amenaza != "inundacion",
            "{}",
            z.id_zona
        );
        assert!(z.motivos.iter().all(|m| !m.texto.is_empty()));
    }
}
