//! Las rutas que esperan al servidor de IA declaran su propio tiempo: el corte de 30 s del
//! framework no puede terminar el trabajo antes que sus presupuestos (ia-boletin L5).

use laravel::testing::prelude::*;
use serde_json::Value;

#[laravel::test]
async fn las_rutas_que_esperan_a_la_ia_declaran_su_tiempo(app: Application) {
    let salida = app.command("route:list -v --json --path=/api").await;
    let rutas: Value = serde_json::from_str(salida.output().trim()).unwrap();
    for (metodo, uri) in [("POST", "/api/decisiones/{id}/boletines"), ("POST", "/api/segunda-opinion")] {
        let ruta = rutas
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["uri"] == uri && r["methods"].as_array().unwrap().iter().any(|m| m == metodo))
            .unwrap_or_else(|| panic!("no está {uri}"));
        assert!(
            ruta["middleware"].as_array().unwrap().iter().any(|m| m.as_str().unwrap().ends_with("::Timeout")),
            "{uri} sin Timeout propio: {ruta}"
        );
    }
}
