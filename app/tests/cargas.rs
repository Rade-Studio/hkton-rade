use std::sync::atomic::{AtomicU32, Ordering};

use app::config::panel::PanelConfig;
use app::models::{Rol, User};
use laravel::http::client::Attachment;
use laravel::testing::TestRequest;
use laravel::testing::prelude::*;
use serde_json::Value;

const RETO: &str = "../docs/sample_datos_reto_prevencion";

/// Cada prueba guarda sus cargas en una carpeta temporal propia, que borra al terminar.
fn app_con_cargas() -> Application {
    static SIGUIENTE: AtomicU32 = AtomicU32::new(0);
    let dir = std::env::temp_dir().join(format!(
        "tp-cargas-{}-{}",
        std::process::id(),
        SIGUIENTE.fetch_add(1, Ordering::Relaxed)
    ));
    app::testing::configure()
        .with_env("PANEL_CARGAS", dir.to_string_lossy().as_ref())
        .create()
}

fn borrar_cargas(app: &Application) {
    let _ = std::fs::remove_dir_all(app.config().section::<PanelConfig>().ruta_cargas());
}

fn reto(nombre: &str) -> Attachment {
    Attachment::from_path(format!("{RETO}/{nombre}"))
}

/// inmuebles.csv del reto sin INM-00001 (no está duplicada): una vivienda menos.
fn inmuebles_sin_la_primera() -> Attachment {
    let csv = std::fs::read_to_string(format!("{}/{RETO}/inmuebles.csv", env!("CARGO_MANIFEST_DIR"))).unwrap();
    let filas: Vec<&str> = csv.lines().filter(|f| !f.starts_with("INM-00001,")).collect();
    Attachment::from_data(format!("{}\n", filas.join("\n")).into_bytes(), "inmuebles.csv")
}

async fn viviendas_en_el_panel(app: &Application, user: &User) -> usize {
    let response = app.get("/api/panel").acting_as(user).await;
    response.assert_ok();
    response.json()["inm"].as_array().unwrap().len()
}

#[laravel::test(app = app_con_cargas)]
async fn subir_revisar_publicar_y_volver_sin_reiniciar(app: Application) -> laravel::Result<()> {
    let user = User::factory().con_rol(Rol::Planeacion).create().await?;
    assert_eq!(viviendas_en_el_panel(&app, &user).await, 910);

    let response = app
        .post("/api/cargas")
        .acting_as(&user)
        .attach("archivos[]", inmuebles_sin_la_primera())
        .attach("archivos[]", reto("hogares.csv"))
        .attach("archivos[]", reto("zonas_amenaza.geojson"))
        .await;
    response.assert_ok();
    let revision = response.json();
    assert_eq!(revision["errores"], json!([]));
    assert_eq!(revision["cal"]["leidas"], 914);
    assert_eq!(revision["cal"]["tot"]["inmuebles"], 909);
    assert!(revision["cal"]["reglas"].as_array().is_some_and(|r| !r.is_empty()));
    assert_eq!(revision["en_uso"]["v"], 1);
    assert_eq!(revision["en_uso"]["viviendas"], 910);
    assert_eq!(revision["en_uso"]["criticas"], 88);
    assert_eq!(revision["nueva"]["viviendas"], 909);
    assert_eq!(revision["nueva"]["zonas"], revision["en_uso"]["zonas"]);
    assert!(!revision.to_string().contains("telefono"));
    assert_eq!(
        viviendas_en_el_panel(&app, &user).await,
        910,
        "revisar no cambia la versión en uso"
    );

    let n = revision["n"].as_u64().unwrap();
    let response = app.post(format!("/api/cargas/{n}/publicar")).acting_as(&user).await;
    response.assert_created();
    assert_eq!(response.json()["v"], 2);
    assert!(response.json().get("carpeta").is_none());
    assert_eq!(viviendas_en_el_panel(&app, &user).await, 909);
    app.assert_database_has("versiones_datos", json!({ "v": 1, "activa": false, "viviendas": 910 }))
        .await;
    app.assert_database_has("versiones_datos", json!({ "v": 2, "activa": true, "viviendas": 909 }))
        .await;

    let versiones: Value = app.get("/api/versiones").acting_as(&user).await.json();
    let activas: Vec<(i64, bool)> = versiones
        .as_array()
        .unwrap()
        .iter()
        .map(|v| (v["v"].as_i64().unwrap(), v["activa"].as_bool().unwrap()))
        .collect();
    assert_eq!(activas, [(1, false), (2, true)]);

    app.post("/api/versiones/1/activar").acting_as(&user).await.assert_ok();
    assert_eq!(viviendas_en_el_panel(&app, &user).await, 910);
    app.assert_database_has("versiones_datos", json!({ "v": 1, "activa": true }))
        .await;
    app.assert_database_has("versiones_datos", json!({ "v": 2, "activa": false }))
        .await;

    app.post("/api/versiones/9/activar")
        .acting_as(&user)
        .await
        .assert_not_found();
    app.post("/api/cargas/999/publicar")
        .acting_as(&user)
        .await
        .assert_not_found();

    borrar_cargas(&app);
    Ok(())
}

#[laravel::test(app = app_con_cargas)]
async fn probar_con_los_archivos_del_reto_no_cambia_las_cifras(app: Application) -> laravel::Result<()> {
    let user = User::factory().con_rol(Rol::Planeacion).create().await?;

    let response = app
        .post("/api/cargas")
        .acting_as(&user)
        .form([("muestra", "true")])
        .await;
    response.assert_ok();
    let revision = response.json();
    assert_eq!(revision["errores"], json!([]));
    assert_eq!(
        revision["nueva"],
        json!({ "viviendas": 910, "criticas": 88, "personas": revision["en_uso"]["personas"], "zonas": revision["en_uso"]["zonas"] })
    );

    borrar_cargas(&app);
    Ok(())
}

#[laravel::test(app = app_con_cargas)]
async fn sin_un_obligatorio_no_se_puede_publicar(app: Application) -> laravel::Result<()> {
    let user = User::factory().con_rol(Rol::Planeacion).create().await?;

    let response = app
        .post("/api/cargas")
        .acting_as(&user)
        .attach("archivos[]", reto("inmuebles.csv"))
        .attach("archivos[]", reto("zonas_amenaza.geojson"))
        .await;
    response.assert_ok();
    let revision = response.json();
    assert_eq!(revision["errores"], json!(["Falta hogares.csv, que es obligatorio."]));
    assert!(revision["nueva"].is_null());

    let n = revision["n"].as_u64().unwrap();
    app.post(format!("/api/cargas/{n}/publicar"))
        .acting_as(&user)
        .await
        .assert_unprocessable();
    app.assert_database_count("versiones_datos", 0).await;
    assert_eq!(viviendas_en_el_panel(&app, &user).await, 910);

    borrar_cargas(&app);
    Ok(())
}

#[laravel::test(app = app_con_cargas)]
async fn rechaza_nombres_que_no_son_de_la_carga(app: Application) -> laravel::Result<()> {
    let user = User::factory().con_rol(Rol::Planeacion).create().await?;

    for nombre in ["otro.csv", "inmuebles.exe", "hogares.csv.exe"] {
        app.post("/api/cargas")
            .acting_as(&user)
            .attach("archivos[]", Attachment::from_data(b"id\n1\n".to_vec(), nombre))
            .await
            .assert_invalid(&["archivos"]);
    }
    app.post("/api/cargas")
        .acting_as(&user)
        .form([("x", "1")])
        .await
        .assert_invalid(&["archivos"]);

    let cargas = app.config().section::<PanelConfig>().ruta_cargas();
    assert!(!cargas.exists());

    Ok(())
}

#[laravel::test(app = app_con_cargas)]
async fn una_ruta_en_el_nombre_no_sale_de_la_carpeta_de_la_carga(app: Application) -> laravel::Result<()> {
    let user = User::factory().con_rol(Rol::Planeacion).create().await?;
    let cargas = app.config().section::<PanelConfig>().ruta_cargas();

    let response = app
        .post("/api/cargas")
        .acting_as(&user)
        .attach(
            "archivos[]",
            Attachment::from_data(b"id\n".to_vec(), "../../inmuebles.csv"),
        )
        .await;

    if response.status() == StatusCode::OK {
        let n = response.json()["n"].as_u64().unwrap();
        assert!(cargas.join(n.to_string()).join("inmuebles.csv").is_file());
    } else {
        response.assert_invalid(&["archivos"]);
    }
    assert!(!cargas.join("inmuebles.csv").exists());
    assert!(!cargas.parent().unwrap().join("inmuebles.csv").exists());

    borrar_cargas(&app);
    Ok(())
}

#[laravel::test(app = app_con_cargas)]
async fn solo_planeacion_carga_publica_y_activa(app: Application) -> laravel::Result<()> {
    let campo = User::factory().con_rol(Rol::Campo).create().await?;
    let publico = User::factory().con_rol(Rol::Publico).create().await?;

    for user in [None, Some(&campo), Some(&publico)] {
        let pedir = |r: TestRequest| match user {
            Some(u) => r.acting_as(u),
            None => r,
        };
        pedir(app.post("/api/cargas").attach("archivos[]", reto("inmuebles.csv")))
            .await
            .assert_forbidden();
        pedir(app.post("/api/cargas/1/publicar")).await.assert_forbidden();
        pedir(app.post("/api/versiones/1/activar")).await.assert_forbidden();
        pedir(app.get("/api/versiones")).await.assert_forbidden();
    }

    let cargas = app.config().section::<PanelConfig>().ruta_cargas();
    assert!(!cargas.exists());
    Ok(())
}
