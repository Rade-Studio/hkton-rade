use app::models::{Consentimiento, Finalidad, POLITICA_VERSION, SIN_ACEPTAR};
use laravel::testing::prelude::*;

#[laravel::test]
async fn mi_vivienda_sin_aceptar_la_politica_se_rechaza(app: Application) -> laravel::Result<()> {
    for cuerpo in [
        json!({ "barrio": "El Porvenir" }),
        json!({ "barrio": "El Porvenir", "acepta": false }),
    ] {
        let response = app.post("/api/vivienda").json(cuerpo).await;

        response.assert_status(422);
        assert_eq!(response.json()["errors"]["acepta"][0], SIN_ACEPTAR);
    }
    app.assert_database_count("consentimientos", 0).await;

    Ok(())
}

#[laravel::test]
async fn mi_vivienda_anota_la_aceptacion_sin_guardar_la_ip(app: Application) -> laravel::Result<()> {
    app.post("/api/vivienda")
        .with_ip([203, 0, 113, 77])
        .json(json!({ "zona": "ZI-06", "acepta": true }))
        .await
        .assert_ok();

    let c = Consentimiento::query().first_or_fail().await?;
    assert_eq!(c.finalidad, Finalidad::Vivienda);
    assert_eq!(c.version_politica, POLITICA_VERSION);
    let marcador = c.marcador.unwrap();
    assert_eq!(marcador.len(), 12);
    assert!(!marcador.contains("203") && !marcador.contains("113"), "{marcador}");

    Ok(())
}

#[laravel::test]
async fn la_politica_de_datos_es_publica(app: Application) -> laravel::Result<()> {
    app.get("/politica-de-datos")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Politica")
        .equals("version", POLITICA_VERSION);

    Ok(())
}
