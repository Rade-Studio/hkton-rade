use app::models::{Consentimiento, Finalidad, Reporte, Rol, SIN_ACEPTAR, User};
use laravel::testing::TestRequest;
use laravel::testing::prelude::*;
use serde_json::Value;

fn reporte() -> Value {
    json!({
        "tipo": "agua",
        "barrio": "El Porvenir",
        "zona": "ZI-06",
        "referencia": "junto al caño",
        "descripcion": "El caño se desbordó anoche.",
        "contacto": "300 123 4567",
        "acepta": true,
    })
}

#[laravel::test]
async fn el_reporte_devuelve_su_numero(app: Application) -> laravel::Result<()> {
    let response = app.post("/api/reportes").json(reporte()).await;

    response.assert_created();
    let r = Reporte::query().first_or_fail().await?;
    let numero = format!("R-{}-{:06}", laravel::now().year(), r.id);
    assert_eq!(response.json()["numero"], numero.as_str());
    assert_eq!(r.numero, numero);
    assert_eq!(r.contacto.as_deref(), Some("+573001234567"));
    assert_eq!(
        Consentimiento::find_or_fail(r.consentimiento_id).await?.finalidad,
        Finalidad::Reporte
    );
    assert!(!response.text().contains("4567"));

    Ok(())
}

#[laravel::test]
async fn el_contacto_es_opcional(app: Application) -> laravel::Result<()> {
    let mut cuerpo = reporte();
    cuerpo["contacto"] = json!(null);

    app.post("/api/reportes").json(cuerpo).await.assert_created();

    assert!(Reporte::query().first_or_fail().await?.contacto.is_none());
    Ok(())
}

#[laravel::test]
async fn sin_aceptar_o_con_datos_errados_no_se_guarda(app: Application) -> laravel::Result<()> {
    let mut sin_acepta = reporte();
    sin_acepta["acepta"] = json!(false);
    let mut larga = reporte();
    larga["descripcion"] = json!("a".repeat(1001));
    let mut cel = reporte();
    cel["contacto"] = json!("12345");
    let casos = [
        (sin_acepta, "acepta", SIN_ACEPTAR),
        (
            larga,
            "descripcion",
            "La descripción puede tener hasta 1000 caracteres.",
        ),
        (
            cel,
            "contacto",
            "Revisa el número: un celular en Colombia tiene 10 dígitos y empieza por 3.",
        ),
    ];
    for (i, (cuerpo, campo, mensaje)) in casos.into_iter().enumerate() {
        let response = app
            .post("/api/reportes")
            .with_ip([203, 0, 113, i as u8])
            .json(cuerpo)
            .await;
        response.assert_status(422);
        assert_eq!(response.json()["errors"][campo][0], mensaje, "{campo}");
    }

    app.assert_database_count("reportes", 0).await;
    app.assert_database_count("consentimientos", 0).await;
    Ok(())
}

#[laravel::test]
async fn publico_y_sin_sesion_no_ven_los_reportes(app: Application) -> laravel::Result<()> {
    let publico = User::factory().con_rol(Rol::Publico).create().await?;

    for user in [None, Some(&publico)] {
        let pedir = |r: TestRequest| match user {
            Some(u) => r.acting_as(u),
            None => r,
        };
        pedir(app.get("/api/reportes")).await.assert_forbidden();
    }
    Ok(())
}

#[laravel::test]
async fn planeacion_y_campo_ven_el_contacto_enmascarado(app: Application) -> laravel::Result<()> {
    app.post("/api/reportes").json(reporte()).await.assert_created();

    for rol in [Rol::Planeacion, Rol::Campo] {
        let user = User::factory().con_rol(rol).create().await?;
        let response = app.get("/api/reportes").acting_as(&user).await;

        response.assert_ok();
        let r = &response.json()["reportes"][0];
        assert_eq!(r["contacto"], "···4567");
        assert_eq!(r["zona"], "ZI-06");
        assert_eq!(r["estado"], "nuevo");
        assert!(!response.text().contains("3001234567"));
    }
    Ok(())
}

#[laravel::test]
async fn los_reportes_tienen_limite(app: Application) -> laravel::Result<()> {
    for _ in 0..5 {
        app.post("/api/reportes").json(reporte()).await.assert_created();
    }
    app.post("/api/reportes").json(reporte()).await.assert_status(429);

    Ok(())
}

#[laravel::test]
async fn la_zona_se_recorta_y_una_desconocida_se_rechaza(app: Application) -> laravel::Result<()> {
    let mut recortada = reporte();
    recortada["zona"] = json!(" ZI-06 ");
    app.post("/api/reportes").json(recortada).await.assert_created();
    assert_eq!(Reporte::query().first_or_fail().await?.zona.as_deref(), Some("ZI-06"));

    let mut desconocida = reporte();
    desconocida["zona"] = json!("ZZ-99");
    let mut barrio_vacio = reporte();
    barrio_vacio["barrio"] = json!("   ");
    for (cuerpo, campo) in [(desconocida, "zona"), (barrio_vacio, "barrio")] {
        let response = app.post("/api/reportes").json(cuerpo).await;
        response.assert_status(422);
        response.assert_invalid(&[campo]);
        if campo == "zona" {
            assert_eq!(response.json()["errors"]["zona"][0], "Elige tu zona.");
        }
    }

    app.assert_database_count("reportes", 1).await;
    app.assert_database_count("consentimientos", 1).await;
    Ok(())
}

#[laravel::test]
async fn la_lista_no_muestra_reportes_sin_numero(app: Application) -> laravel::Result<()> {
    app.post("/api/reportes").json(reporte()).await.assert_created();
    laravel::db::query!("UPDATE reportes SET numero = ''").update().await?;
    let planeacion = User::factory().con_rol(Rol::Planeacion).create().await?;

    let lista = app.get("/api/reportes").acting_as(&planeacion).await;

    lista.assert_ok();
    assert_eq!(lista.json()["reportes"].as_array().unwrap().len(), 0);
    Ok(())
}
