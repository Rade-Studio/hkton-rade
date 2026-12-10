use app::models::{Consentimiento, Finalidad, Inscripcion, Rol, SIN_ACEPTAR, User, normalizar_celular};
use laravel::http::client;
use laravel::testing::prelude::*;

const PRUEBA: &str = "+573001110001";
const CELULAR_ERRADO: &str = "Revisa el número: un celular en Colombia tiene 10 dígitos y empieza por 3.";

fn con_telnyx() -> Application {
    app::testing::configure()
        .with_envs([
            ("TELNYX_API_KEY", "KEY_TEST"),
            ("TELNYX_FROM", "+15555550100"),
            ("TELNYX_DESTINOS_PRUEBA", PRUEBA),
        ])
        .create()
}

#[test]
fn el_celular_se_guarda_en_e164() {
    for texto in [
        "300 123 4567",
        "3001234567",
        "+57 300 123 4567",
        "57-300-123-4567",
        "(300) 123-4567",
    ] {
        assert_eq!(normalizar_celular(texto).as_deref(), Some("+573001234567"), "{texto}");
    }
    for texto in [
        "200 123 4567",
        "300 123 456",
        "300123456789",
        "300a1234567",
        "+1 300 123 4567",
    ] {
        assert_eq!(normalizar_celular(texto), None, "{texto}");
    }
}

#[laravel::test]
async fn la_inscripcion_guarda_el_celular_y_su_consentimiento(app: Application) -> laravel::Result<()> {
    let response = app
        .post("/api/inscripciones")
        .json(json!({ "celular": "300 123 4567", "zona": "ZI-06", "acepta": true }))
        .await;

    response.assert_created();
    assert_eq!(response.json()["celular"], "···4567");
    assert!(!response.text().contains("3001234567"));
    let i = Inscripcion::query().first_or_fail().await?;
    assert_eq!(i.celular, "+573001234567");
    assert_eq!(i.zona.as_deref(), Some("ZI-06"));
    assert!(i.revocado_en.is_none());
    let c = Consentimiento::find_or_fail(i.consentimiento_id).await?;
    assert_eq!(c.finalidad, Finalidad::Sms);

    Ok(())
}

#[laravel::test]
async fn sin_aceptar_o_con_datos_errados_no_se_inscribe(app: Application) -> laravel::Result<()> {
    let casos = [
        (
            json!({ "celular": "3001234567", "zona": "ZI-06" }),
            "acepta",
            SIN_ACEPTAR,
        ),
        (
            json!({ "celular": "3001234567", "zona": "ZI-06", "acepta": false }),
            "acepta",
            SIN_ACEPTAR,
        ),
        (
            json!({ "celular": "2001234567", "zona": "ZI-06", "acepta": true }),
            "celular",
            CELULAR_ERRADO,
        ),
        (
            json!({ "celular": "3001234567", "acepta": true }),
            "zona",
            "Elige tu zona.",
        ),
        (
            json!({ "celular": "3001234567", "zona": "ZZ-99", "acepta": true }),
            "zona",
            "Elige tu zona.",
        ),
        (
            json!({ "celular": "3001234567", "barrio": "Barrio Inventado", "acepta": true }),
            "barrio",
            "Elige tu barrio de la lista.",
        ),
    ];
    for (i, (cuerpo, campo, mensaje)) in casos.into_iter().enumerate() {
        let response = app
            .post("/api/inscripciones")
            .with_ip([203, 0, 113, i as u8])
            .json(cuerpo)
            .await;
        response.assert_status(422);
        assert_eq!(response.json()["errors"][campo][0], mensaje, "{campo}");
    }

    app.assert_database_count("inscripciones", 0).await;
    app.assert_database_count("consentimientos", 0).await;
    Ok(())
}

#[laravel::test]
async fn la_baja_responde_igual_exista_o_no(app: Application) -> laravel::Result<()> {
    app.post("/api/inscripciones")
        .json(json!({ "celular": "3001234567", "zona": "ZI-06", "acepta": true }))
        .await
        .assert_created();

    let inscrito = app
        .post("/api/inscripciones/baja")
        .json(json!({ "celular": "+57 300 123 4567" }))
        .await;
    let desconocido = app
        .post("/api/inscripciones/baja")
        .json(json!({ "celular": "3109998877" }))
        .await;

    inscrito.assert_ok();
    desconocido.assert_ok();
    assert_eq!(inscrito.text(), desconocido.text());
    assert!(Inscripcion::query().first_or_fail().await?.revocado_en.is_some());

    Ok(())
}

#[laravel::test(app = con_telnyx)]
async fn los_inscritos_no_reciben_sms_reales(app: Application) -> laravel::Result<()> {
    let http = client::fake()
        .with("api.telnyx.com/*", json!({ "data": { "id": "msg-1" } }))
        .prevent_stray_requests();
    app.post("/api/inscripciones")
        .json(json!({ "celular": "3001234567", "zona": "ZI-06", "acepta": true }))
        .await
        .assert_created();
    let planeacion = User::factory().con_rol(Rol::Planeacion).create().await?;

    app.post("/api/avisos")
        .acting_as(&planeacion)
        .json(json!({ "zona": "ZI-06", "nivel": "alerta" }))
        .await
        .assert_created();

    http.assert_sent_count(1);
    for request in http.sent() {
        assert_eq!(request.data()["to"], PRUEBA);
    }
    Ok(())
}

#[laravel::test]
async fn la_inscripcion_y_la_baja_tienen_limite(app: Application) -> laravel::Result<()> {
    for ruta in ["/api/inscripciones", "/api/inscripciones/baja"] {
        let cuerpo = json!({ "celular": "3001234567", "zona": "ZI-06", "acepta": true });
        for _ in 0..5 {
            let status = app.post(ruta).json(cuerpo.clone()).await.status();
            if ruta == "/api/inscripciones" {
                assert_eq!(status, 201);
            } else {
                assert_ne!(status, 429);
            }
        }
        app.post(ruta).json(cuerpo).await.assert_status(429);
    }
    Ok(())
}

async fn un_barrio_publico(app: &Application) -> String {
    let panel = app.get("/api/panel").await.json();
    panel["barrios"][0]["b"].as_str().unwrap().to_owned()
}

#[laravel::test]
async fn se_puede_inscribir_solo_con_el_barrio(app: Application) -> laravel::Result<()> {
    let barrio = un_barrio_publico(&app).await;

    app.post("/api/inscripciones")
        .json(json!({ "celular": "3001234567", "barrio": format!("  {barrio} "), "zona": "  ", "acepta": true }))
        .await
        .assert_created();

    let i = Inscripcion::query().first_or_fail().await?;
    assert_eq!(i.barrio.as_deref(), Some(barrio.as_str()));
    assert!(i.zona.is_none());
    Ok(())
}

#[laravel::test]
async fn la_zona_se_recorta(app: Application) -> laravel::Result<()> {
    app.post("/api/inscripciones")
        .json(json!({ "celular": "3001234567", "zona": " ZI-06 ", "acepta": true }))
        .await
        .assert_created();

    assert_eq!(
        Inscripcion::query().first_or_fail().await?.zona.as_deref(),
        Some("ZI-06")
    );
    Ok(())
}

#[laravel::test]
async fn inscribirse_dos_veces_no_duplica(app: Application) -> laravel::Result<()> {
    let cuerpo = json!({ "celular": "300 123 4567", "zona": "ZI-06", "acepta": true });
    let primera = app.post("/api/inscripciones").json(cuerpo.clone()).await;
    let segunda = app.post("/api/inscripciones").json(cuerpo).await;

    primera.assert_created();
    segunda.assert_created();
    assert_eq!(primera.text(), segunda.text());
    app.assert_database_count("inscripciones", 1).await;
    app.assert_database_count("consentimientos", 1).await;
    Ok(())
}
