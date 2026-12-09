use app::models::{Rol, User};
use app::services::panel::Panel;
use laravel::testing::prelude::*;
use serde_json::Value;

const CLAVES_PUBLICO: [&str; 8] = ["barrios", "base", "fichas", "fil", "pca", "umbrales", "vb", "zonas"];

fn claves(datos: &Value) -> Vec<&str> {
    let mut claves: Vec<&str> = datos.as_object().unwrap().keys().map(String::as_str).collect();
    claves.sort();
    claves
}

fn assert_solo_agregados(datos: &Value) {
    assert_eq!(claves(datos), CLAVES_PUBLICO);

    let texto = datos.to_string();
    for prohibido in [
        "INM-",
        "HOG-",
        "telefono",
        "canal_contacto",
        "jefe_hogar",
        "\"hog\"",
        "\"acep\"",
    ] {
        assert!(!texto.contains(prohibido), "la vista pública contiene {prohibido}");
    }

    for zona in datos["zonas"].as_object().unwrap().values() {
        assert!(zona.get("hog").is_none() && zona.get("per").is_none());
    }
    for barrio in datos["barrios"].as_array().unwrap() {
        if let Some(n) = barrio["n"].as_u64() {
            assert!(n >= 5, "barrio con menos de 5 viviendas expuesto: {barrio}");
        } else {
            assert!(barrio["pca"].is_null());
        }
    }
}

#[laravel::test]
async fn sin_sesion_solo_llegan_agregados(app: Application) {
    let response = app.get("/api/panel").await;

    response.assert_ok();
    assert_solo_agregados(&response.json());
}

#[test]
fn los_barrios_con_menos_de_5_viviendas_se_ocultan_al_publico() {
    let panel = Panel::desde(json!({
        "barrios": [
            { "b": "Grande", "n": 40, "pca": 30, "z": ["ZI-01"], "loc": null },
            { "b": "Pequeño", "n": 3, "pca": 67, "z": ["ZI-01"], "loc": null },
        ],
    }));

    assert_eq!(
        panel.vista(Rol::Publico)["barrios"],
        json!([
            { "b": "Grande", "n": 40, "pca": 30, "z": ["ZI-01"], "loc": null },
            { "b": "Pequeño", "n": null, "pca": null, "z": ["ZI-01"], "loc": null },
        ])
    );
    assert_eq!(panel.vista(Rol::Planeacion)["barrios"][1]["n"], 3);
}

#[laravel::test]
async fn el_rol_publico_con_sesion_tampoco_recibe_inmuebles(app: Application) -> laravel::Result<()> {
    let user = User::factory().con_rol(Rol::Publico).create().await?;

    let response = app.get("/api/panel").acting_as(&user).await;

    response.assert_ok();
    assert_solo_agregados(&response.json());

    Ok(())
}

#[laravel::test]
async fn sin_sesion_no_se_puede_ver_como_planeacion_ni_campo(app: Application) {
    app.get("/api/panel?ver=planeacion").await.assert_forbidden();
    app.get("/api/panel?ver=campo").await.assert_forbidden();
}

#[laravel::test]
async fn campo_recibe_lo_de_las_visitas_sin_datos_de_las_personas(app: Application) -> laravel::Result<()> {
    let user = User::factory().con_rol(Rol::Campo).create().await?;

    let response = app.get("/api/panel").acting_as(&user).await;
    response.assert_ok();
    let datos = response.json();

    assert_eq!(
        claves(&datos),
        ["base", "fichas", "fil", "inm", "od", "op", "umbrales", "vb", "zonas"]
    );
    let inmueble = &datos["inm"][0];
    for campo in ["id", "x", "y", "n", "p", "pr", "z", "v", "q", "dir"] {
        assert!(inmueble.get(campo).is_some(), "falta {campo}");
    }
    for campo in ["pe", "m5", "ma", "di", "ap", "c"] {
        assert!(inmueble.get(campo).is_none(), "sobra {campo}");
    }

    app.get("/api/panel?ver=planeacion")
        .acting_as(&user)
        .await
        .assert_forbidden();

    let publico = app.get("/api/panel?ver=publico").acting_as(&user).await;
    publico.assert_ok();
    assert_solo_agregados(&publico.json());

    Ok(())
}

#[laravel::test]
async fn planeacion_puede_ver_como_campo_y_ciudadania(app: Application) -> laravel::Result<()> {
    let user = User::factory().con_rol(Rol::Planeacion).create().await?;

    let completo = app.get("/api/panel").acting_as(&user).await;
    completo.assert_ok();
    assert!(completo.json().get("plan").is_some());
    assert!(completo.json().get("cal").is_some());

    let campo = app.get("/api/panel?ver=campo").acting_as(&user).await;
    campo.assert_ok();
    assert!(campo.json().get("plan").is_none());
    assert!(campo.json()["inm"][0].get("pe").is_none());

    let publico = app.get("/api/panel?ver=publico").acting_as(&user).await;
    publico.assert_ok();
    assert_solo_agregados(&publico.json());

    Ok(())
}
