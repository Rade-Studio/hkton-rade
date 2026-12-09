use app::models::{Rol, User};
use laravel::testing::prelude::*;
use serde_json::Value;

fn manual_zd01_60mm() -> Value {
    json!({
        "zona": "ZD-01",
        "clima": { "lluvia_1h": 0, "lluvia_24h": 60, "lluvia_72h_pasada": 0, "suelo": null,
                   "tmax": null, "hr_min": null, "viento": null, "dias_secos": 0, "mes_seco": null },
    })
}

fn en_alerta(zonas: &Value) -> Vec<&str> {
    zonas
        .as_array()
        .unwrap()
        .iter()
        .filter(|z| z["nivel"] == "alerta")
        .map(|z| z["id_zona"].as_str().unwrap())
        .collect()
}

fn mensajes(zonas: &Value) -> u64 {
    zonas
        .as_array()
        .unwrap()
        .iter()
        .map(|z| z["hogares_con_mensaje"].as_u64().unwrap())
        .sum()
}

#[laravel::test]
async fn solo_planeacion_simula_escenarios(app: Application) -> laravel::Result<()> {
    app.get("/api/escenarios?entrada=estaciones").await.assert_forbidden();
    app.post("/api/escenarios")
        .json(manual_zd01_60mm())
        .await
        .assert_forbidden();

    for rol in [Rol::Publico, Rol::Campo] {
        let user = User::factory().con_rol(rol).create().await?;
        app.get("/api/escenarios?entrada=estaciones")
            .acting_as(&user)
            .await
            .assert_forbidden();
        app.post("/api/escenarios")
            .acting_as(&user)
            .json(manual_zd01_60mm())
            .await
            .assert_forbidden();
    }

    Ok(())
}

#[laravel::test]
async fn estaciones_propias_20_sep_13h_alertan_zi06_y_zi07_como_el_lienzo(app: Application) -> laravel::Result<()> {
    let user = User::factory().con_rol(Rol::Planeacion).create().await?;

    let response = app.get("/api/escenarios?entrada=estaciones").acting_as(&user).await;
    response.assert_ok();
    let datos = response.json();

    let horas = datos["horas"].as_array().unwrap();
    let t = horas
        .iter()
        .position(|h| h == "2026-09-20 13:00")
        .expect("falta la hora");
    let zonas = &datos["por_hora"][t];
    assert_eq!(datos["por_hora"].as_array().unwrap().len(), horas.len());
    assert_eq!(en_alerta(zonas), ["ZI-06", "ZI-07"]);
    assert_eq!(mensajes(zonas), 118);

    Ok(())
}

#[laravel::test]
async fn historial_y_pronostico_reproducen_la_serie_de_open_meteo(app: Application) -> laravel::Result<()> {
    let user = User::factory().con_rol(Rol::Planeacion).create().await?;

    let historial = app.get("/api/escenarios?entrada=historial").acting_as(&user).await;
    historial.assert_ok();
    let h = historial.json();
    assert_eq!(h["horas"][0], "2026-11-09T00:00");
    assert_eq!(h["horas"].as_array().unwrap().last().unwrap(), "2026-12-09T13:00");
    assert_eq!(h["por_hora"][0].as_array().unwrap().len(), 14);

    let pronostico = app.get("/api/escenarios?entrada=pronostico").acting_as(&user).await;
    pronostico.assert_ok();
    let p = pronostico.json();
    assert_eq!(p["horas"][0], "2026-12-09T13:00");
    assert_eq!(p["horas"].as_array().unwrap().len(), 73);

    Ok(())
}

#[laravel::test]
async fn sin_open_meteo_no_hay_pronostico_pero_si_historial(app: Application) -> laravel::Result<()> {
    let user = User::factory().con_rol(Rol::Planeacion).create().await?;

    app.get("/api/escenarios?entrada=pronostico&open_meteo=false")
        .acting_as(&user)
        .await
        .assert_status(409);
    app.get("/api/escenarios?entrada=historial&open_meteo=false")
        .acting_as(&user)
        .await
        .assert_ok();

    Ok(())
}

#[laravel::test]
async fn lo_escribo_yo_60_mm_en_zd01_da_alerta_360_personas_74_hogares(app: Application) -> laravel::Result<()> {
    let user = User::factory().con_rol(Rol::Planeacion).create().await?;

    let response = app
        .post("/api/escenarios")
        .acting_as(&user)
        .json(manual_zd01_60mm())
        .await;
    response.assert_ok();
    let zonas = &response.json()["zonas"];

    assert_eq!(zonas.as_array().unwrap().len(), 1);
    assert_eq!(zonas[0]["id_zona"], "ZD-01");
    assert_eq!(zonas[0]["nivel"], "alerta");
    assert_eq!(zonas[0]["personas"], 360);
    assert_eq!(zonas[0]["hogares_con_mensaje"], 74);

    let mut todas = manual_zd01_60mm();
    todas["zona"] = Value::Null;
    let response = app.post("/api/escenarios").acting_as(&user).json(todas).await;
    response.assert_ok();
    assert_eq!(response.json()["zonas"].as_array().unwrap().len(), 14);

    Ok(())
}

#[laravel::test]
async fn lo_escribo_yo_rechaza_negativos_suelo_mayor_que_1_y_zonas_desconocidas(
    app: Application,
) -> laravel::Result<()> {
    let user = User::factory().con_rol(Rol::Planeacion).create().await?;

    let mut negativo = manual_zd01_60mm();
    negativo["clima"]["lluvia_24h"] = json!(-1);
    app.post("/api/escenarios")
        .acting_as(&user)
        .json(negativo)
        .await
        .assert_unprocessable();

    let mut suelo = manual_zd01_60mm();
    suelo["clima"]["suelo"] = json!(1.5);
    app.post("/api/escenarios")
        .acting_as(&user)
        .json(suelo)
        .await
        .assert_unprocessable();

    let mut zona = manual_zd01_60mm();
    zona["zona"] = json!("ZZ-99");
    app.post("/api/escenarios")
        .acting_as(&user)
        .json(zona)
        .await
        .assert_unprocessable();

    Ok(())
}
