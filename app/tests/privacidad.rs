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
            { "b": "Grande", "n": null, "pca": null, "z": ["ZI-01"], "loc": null },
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
async fn campo_recibe_lo_de_las_visitas_con_conteos_de_personas(app: Application) -> laravel::Result<()> {
    let user = User::factory().con_rol(Rol::Campo).create().await?;

    let response = app.get("/api/panel").acting_as(&user).await;
    response.assert_ok();
    let datos = response.json();

    assert_eq!(
        claves(&datos),
        ["base", "fichas", "fil", "inm", "od", "op", "umbrales", "vb", "zonas"]
    );
    let inmueble = &datos["inm"][0];
    // Campo ve cuántas personas hay (solo conteos) para preparar la visita.
    for campo in [
        "id", "x", "y", "n", "p", "pr", "z", "v", "q", "dir", "pe", "m5", "ma", "di",
    ] {
        assert!(inmueble.get(campo).is_some(), "falta {campo}");
    }
    for campo in ["ap", "c"] {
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
    assert!(campo.json()["inm"][0].get("pe").is_some());
    assert!(campo.json()["inm"][0].get("ap").is_none());

    let publico = app.get("/api/panel?ver=publico").acting_as(&user).await;
    publico.assert_ok();
    assert_solo_agregados(&publico.json());

    Ok(())
}

fn ocultos_recuperables(vista: &Value, completo: &Value) -> Vec<String> {
    let mut recuperables = Vec::new();
    for (id, zona) in vista["zonas"].as_object().unwrap() {
        let en_zona = |b: &&Value| b["z"].as_array().unwrap().iter().any(|z| z == id);
        let publicados: u64 = vista["barrios"]
            .as_array()
            .unwrap()
            .iter()
            .filter(en_zona)
            .filter_map(|b| b["n"].as_u64())
            .sum();
        let Some(resto) = zona["inm"].as_u64().unwrap().checked_sub(publicados) else {
            continue;
        };
        for (b, original) in vista["barrios"]
            .as_array()
            .unwrap()
            .iter()
            .zip(completo["barrios"].as_array().unwrap())
        {
            if en_zona(&b) && b["n"].is_null() && original["n"].as_u64() == Some(resto) {
                recuperables.push(format!("{id}: {}", b["b"]));
            }
        }
    }
    recuperables
}

#[test]
fn ningun_barrio_oculto_se_recupera_restando_del_total_de_la_zona() {
    let completo = json!({
        "zonas": {
            "ZI-01": { "nom": "Uno", "inm": 50 },
            "ZI-02": { "nom": "Dos", "inm": 43 },
            "ZI-03": { "nom": "Tres", "inm": 62 },
        },
        "barrios": [
            { "b": "Grande", "n": 40, "pca": 30, "z": ["ZI-01"], "loc": null },
            { "b": "Mediano", "n": 7, "pca": 20, "z": ["ZI-01"], "loc": null },
            { "b": "Pequeño", "n": 3, "pca": 67, "z": ["ZI-01"], "loc": null },
            { "b": "Compartido", "n": 4, "pca": 50, "z": ["ZI-02", "ZI-03"], "loc": null },
            { "b": "Ancho", "n": 30, "pca": 10, "z": ["ZI-02"], "loc": null },
            { "b": "Angosto", "n": 9, "pca": 10, "z": ["ZI-02"], "loc": null },
            { "b": "Lejano", "n": 50, "pca": 10, "z": ["ZI-03"], "loc": null },
            { "b": "Vecino", "n": 8, "pca": 10, "z": ["ZI-03"], "loc": null },
        ],
    });
    let panel = Panel::desde(completo.clone());
    let vista = panel.vista(Rol::Publico);

    assert_eq!(ocultos_recuperables(&vista, &completo), Vec::<String>::new());
    let ocultos: Vec<&str> = vista["barrios"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|b| b["n"].is_null())
        .map(|b| b["b"].as_str().unwrap())
        .collect();
    assert_eq!(ocultos, ["Mediano", "Pequeño", "Compartido", "Angosto", "Vecino"]);
    assert_eq!(vista["barrios"][0]["n"], 40);
}

#[laravel::test]
async fn en_los_datos_reales_tampoco_se_recupera_un_barrio_oculto(app: Application) -> laravel::Result<()> {
    let user = User::factory().con_rol(Rol::Planeacion).create().await?;
    let completo = app.get("/api/panel").acting_as(&user).await.json();
    let publico = app.get("/api/panel").await.json();

    assert_eq!(ocultos_recuperables(&publico, &completo), Vec::<String>::new());

    Ok(())
}
