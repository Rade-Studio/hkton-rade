use app::models::{Rol, User};
use app::services::panel::normalizar_direccion;
use laravel::testing::prelude::*;
use serde_json::Value;

const ALFABETO: &str = "23456789ABCDEFGHJKLMNPQRSTUVWXYZ";
const PERSONALES: [&str; 12] = [
    "\"pe\"",
    "\"m5\"",
    "\"ma\"",
    "\"di\"",
    "\"hog\"",
    "\"per\"",
    "\"acep\"",
    "HOG-",
    "telefono",
    "\"sexo",
    "edad_",
    "canal_contacto",
];

async fn inmuebles(app: &Application, rol: Rol) -> laravel::Result<Vec<Value>> {
    let user = User::factory().con_rol(rol).create().await?;
    let response = app.get("/api/panel").acting_as(&user).await;
    response.assert_ok();
    Ok(response.json()["inm"].as_array().unwrap().clone())
}

/// Una vivienda cuya dirección no comparte con otra.
fn unica(inm: &[Value]) -> &Value {
    inm.iter()
        .find(|i| inm.iter().filter(|j| j["dir"] == i["dir"]).count() == 1)
        .unwrap()
}

fn sin_datos_personales(respuesta: &Value) {
    let texto = respuesta.to_string();
    for prohibido in PERSONALES {
        assert!(!texto.contains(prohibido), "la respuesta contiene {prohibido}: {texto}");
    }
}

#[laravel::test]
async fn la_clave_es_estable_de_8_caracteres_y_unica(app: Application) -> laravel::Result<()> {
    let campo = inmuebles(&app, Rol::Campo).await?;
    let planeacion = inmuebles(&app, Rol::Planeacion).await?;

    let mut claves: Vec<&str> = campo.iter().map(|i| i["cl"].as_str().unwrap()).collect();
    for clave in &claves {
        assert_eq!(clave.len(), 8, "{clave}");
        assert!(clave.chars().all(|c| ALFABETO.contains(c)), "{clave}");
    }
    for (c, p) in campo.iter().zip(&planeacion) {
        assert_eq!(c["cl"], p["cl"]);
    }
    claves.sort_unstable();
    claves.dedup();
    assert_eq!(claves.len(), campo.len());

    let otra_vez = inmuebles(&app, Rol::Campo).await?;
    assert_eq!(campo[0]["cl"], otra_vez[0]["cl"]);

    Ok(())
}

#[laravel::test]
async fn el_publico_no_recibe_claves(app: Application) -> laravel::Result<()> {
    let sin_sesion = app.get("/api/panel").await.json().to_string();
    assert!(!sin_sesion.contains("\"cl\""));

    let user = User::factory().con_rol(Rol::Publico).create().await?;
    let con_sesion = app.get("/api/panel").acting_as(&user).await.json().to_string();
    assert!(!con_sesion.contains("\"cl\""));

    Ok(())
}

#[test]
fn la_direccion_se_normaliza() {
    let base = normalizar_direccion("Calle 52 # 28-26");
    for variante in [
        "CALLE 52 # 28-26",
        "  calle   52 #28 - 26 ",
        "Cl 52 No. 28-26",
        "Cll. 52 N° 28-26",
        "Cálle 52 nº 28 26",
    ] {
        assert_eq!(normalizar_direccion(variante), base, "{variante}");
    }
    assert_eq!(
        normalizar_direccion("Cra. 5 No. 3-2"),
        normalizar_direccion("Carrera 5 # 3-2")
    );
    assert_eq!(
        normalizar_direccion("KR 5 # 3-2"),
        normalizar_direccion("Carrera 5 # 3-2")
    );
    assert_ne!(
        normalizar_direccion("Calle 5 # 3-2"),
        normalizar_direccion("Carrera 5 # 3-2")
    );
}

#[laravel::test]
async fn las_variantes_de_la_direccion_encuentran_la_zona(app: Application) -> laravel::Result<()> {
    let inm = inmuebles(&app, Rol::Campo).await?;
    let i = unica(&inm);
    let dir = i["dir"].as_str().unwrap();
    let variantes = [
        dir.to_uppercase(),
        dir.replace("Calle", "Cl").replace('#', "No."),
        dir.replace("Calle", "cll").replace(" # ", "#"),
    ];

    for (k, variante) in variantes.iter().enumerate() {
        let response = app
            .post("/api/vivienda")
            .with_ip([203, 0, 113, k as u8])
            .json(json!({ "direccion": variante }))
            .await;
        response.assert_ok();
        let r = response.json();
        assert_eq!(r["estado"], "zona", "{variante}: {r}");
        assert_eq!(r["zona"]["id"], i["z"]);
    }

    Ok(())
}

#[laravel::test]
async fn con_la_clave_correcta_se_ve_la_vivienda(app: Application) -> laravel::Result<()> {
    let inm = inmuebles(&app, Rol::Planeacion).await?;
    let i = unica(&inm);

    let response = app
        .post("/api/vivienda")
        .json(json!({ "direccion": i["dir"], "clave": i["cl"].as_str().unwrap().to_lowercase() }))
        .await;

    response.assert_ok();
    let r = response.json();
    assert_eq!(r["estado"], "vivienda");
    assert_eq!(r["vivienda"]["id"], i["id"]);
    assert_eq!(r["vivienda"]["n"], i["n"]);
    assert_eq!(r["vivienda"]["p"], i["p"]);
    assert_eq!(r["vivienda"]["me"], i["me"]);
    assert!(r["vivienda"]["medida"].as_str().is_some_and(|m| !m.is_empty()));
    assert_eq!(r["zona"]["id"], i["z"]);
    assert!(r["que_hacer"]["antes"].as_array().is_some_and(|a| !a.is_empty()));
    assert!(r.get("message").is_none());
    assert!(r["vivienda"].get("cl").is_none());
    sin_datos_personales(&r);

    Ok(())
}

#[laravel::test]
async fn sin_clave_o_con_clave_errada_solo_se_ve_la_zona(app: Application) -> laravel::Result<()> {
    let inm = inmuebles(&app, Rol::Campo).await?;
    let i = unica(&inm);

    let sin_clave = app.post("/api/vivienda").json(json!({ "direccion": i["dir"] })).await;
    sin_clave.assert_ok();
    let r = sin_clave.json();
    assert_eq!(r["estado"], "zona");
    assert!(r.get("vivienda").is_none() && r.get("message").is_none());
    for campo in ["nom", "tipo", "pca", "umbral"] {
        assert!(r["zona"].get(campo).is_some(), "falta {campo}");
    }
    assert!(!r.to_string().contains("INM-"));
    sin_datos_personales(&r);

    let errada = app
        .post("/api/vivienda")
        .json(json!({ "direccion": i["dir"], "clave": "ZZZZZZZZ" }))
        .await;
    errada.assert_ok();
    let e = errada.json();
    assert_eq!(e["estado"], "zona");
    assert_eq!(e["message"], "La clave no coincide.");
    assert_eq!(e["zona"], r["zona"]);
    assert!(e.get("vivienda").is_none() && !e.to_string().contains("INM-"));
    sin_datos_personales(&e);

    Ok(())
}

#[laravel::test]
async fn una_direccion_incompleta_pide_mas_detalle(app: Application) {
    let response = app.post("/api/vivienda").json(json!({ "direccion": "Calle 60" })).await;

    response.assert_ok();
    let r = response.json();
    assert_eq!(r["estado"], "ambigua");
    assert!(r["message"].as_str().is_some());
    assert!(!r.to_string().contains("INM-") && r.get("zona").is_none());
}

#[laravel::test]
async fn una_direccion_que_no_existe_no_se_encuentra(app: Application) {
    let response = app
        .post("/api/vivienda")
        .json(json!({ "direccion": "Carrera 999 # 1-1" }))
        .await;

    response.assert_ok();
    assert_eq!(response.json()["estado"], "no_encontrada");
}

#[laravel::test]
async fn la_direccion_es_obligatoria(app: Application) {
    app.post("/api/vivienda")
        .json(json!({ "clave": "ABCDEFGH" }))
        .await
        .assert_unprocessable();
}

#[laravel::test]
async fn mas_de_5_intentos_por_minuto_responden_429(app: Application) {
    for _ in 0..5 {
        app.post("/api/vivienda")
            .json(json!({ "direccion": "Calle 60 # 28-12", "clave": "ZZZZZZZZ" }))
            .await
            .assert_ok();
    }

    let response = app
        .post("/api/vivienda")
        .json(json!({ "direccion": "Calle 60 # 28-12", "clave": "ZZZZZZZZ" }))
        .await;
    response.assert_status(429);
    assert_eq!(
        response.json()["message"],
        "Demasiados intentos. Espera un minuto y vuelve a intentarlo."
    );

    app.travel(2.minutes());
    app.post("/api/vivienda")
        .json(json!({ "direccion": "Calle 60 # 28-12" }))
        .await
        .assert_ok();
}
