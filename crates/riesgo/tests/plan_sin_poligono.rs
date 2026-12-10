//! Zona de incendio sin polígono de amenaza media: la franja cortafuego cuesta 0 (nunca negativo),
//! las cifras del plan siguen finitas y la zona sale en `geometria_invalida`.

use riesgo::{Pesos, Plan, cargar, limpiar, planear, puntuar};
use std::path::PathBuf;

const ZONA: &str = "ZF-02";

fn plan(sin_media: bool) -> (Plan, Vec<String>) {
    let dir =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../docs/sample_datos_reto_prevencion");
    let mut crudo = cargar(&dir).unwrap();
    if sin_media {
        crudo.zonas.get_mut(ZONA).unwrap().poligono_media = None;
        crudo.geojson["features"].as_array_mut().unwrap().retain(|f| {
            let p = &f["properties"];
            !(p["id_zona"] == ZONA && p["elemento"] == "zona" && p["nivel_amenaza"] == "media")
        });
    }
    let (datos, calidad) = limpiar(crudo);
    let pesos = Pesos::default();
    let mut resultados = puntuar(&datos, &pesos);
    let invalidas = calidad.regla("geometria_invalida").unwrap().ids.clone();
    (planear(&datos, &mut resultados, &pesos), invalidas)
}

#[test]
fn franja_sin_poligono_media_cuesta_cero() {
    let (base, inv_base) = plan(false);
    let (p, invalidas) = plan(true);
    assert!(!inv_base.contains(&ZONA.to_string()));
    assert!(invalidas.contains(&ZONA.to_string()), "{invalidas:?}");

    let z0 = base.zonas.iter().find(|z| z.zona == ZONA).unwrap();
    let z = p.zonas.iter().find(|z| z.zona == ZONA).unwrap();
    let obra = z.obra.as_ref().expect("la zona conserva su obra");
    assert_eq!(obra.costo, 0.0, "costo de la franja: {}", obra.costo);
    assert_eq!(obra.cant, 0.0);
    // La zona aporta su costo normal menos la franja; nada negativo.
    let franja0 = z0.obra.as_ref().unwrap().costo;
    let esperado = ((z0.costo - franja0) * 10.0).round() / 10.0;
    assert!((z.costo - esperado).abs() < 0.11, "{} != {esperado}", z.costo);
    assert!(p.zonas.iter().all(|z| z.costo >= 0.0));
    for x in [z.costo, z.ratio, z.beneficio, z.costo_reubicar_todos, p.meta.costo] {
        assert!(x.is_finite(), "{x}");
    }
    // El total baja exactamente lo que costaba la franja de la zona.
    assert!(
        (p.meta.costo - (base.meta.costo - franja0)).abs() < 0.11,
        "{} vs {}",
        p.meta.costo,
        base.meta.costo - franja0
    );
}
