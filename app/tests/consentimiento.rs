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

    for ip in [[203, 0, 113, 77], [198, 51, 100, 9]] {
        app.post("/api/vivienda")
            .with_ip(ip)
            .json(json!({ "zona": "ZI-06", "acepta": true }))
            .await
            .assert_ok();
    }
    let marcadores: Vec<String> = Consentimiento::query()
        .order_by(Consentimiento::id.asc())
        .get()
        .await?
        .into_iter()
        .map(|c| c.marcador.unwrap())
        .collect();
    assert_eq!(marcadores.len(), 3);
    assert_eq!(marcadores[0], marcadores[1], "misma IP, mismo código");
    assert_ne!(marcadores[0], marcadores[2], "otra IP, otro código");
    for m in &marcadores {
        assert!(
            !m.contains('.') && !m.contains("203.0.113.77") && !m.contains("198.51.100.9"),
            "{m}"
        );
    }

    Ok(())
}

#[laravel::test]
async fn el_codigo_no_es_el_hmac_con_la_llave_de_la_app_sin_mas(app: Application) -> laravel::Result<()> {
    use hmac::{Hmac, KeyInit, Mac};
    let llave = laravel::config().section::<app::config::panel::LlaveApp>().key.clone();
    let mut mac = Hmac::<sha2::Sha256>::new_from_slice(llave.as_bytes()).unwrap();
    mac.update(b"territorio-previene/consentimiento/v1\0");
    mac.update(b"203.0.113.77");
    let viejo: String = mac.finalize().into_bytes()[..6]
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();

    app.post("/api/vivienda")
        .with_ip([203, 0, 113, 77])
        .json(json!({ "zona": "ZI-06", "acepta": true }))
        .await
        .assert_ok();

    assert_ne!(Consentimiento::query().first_or_fail().await?.marcador.unwrap(), viejo);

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
