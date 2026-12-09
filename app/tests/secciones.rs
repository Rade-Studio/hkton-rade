use app::models::{Rol, User};
use laravel::testing::prelude::*;

#[laravel::test]
async fn cada_seccion_abre_la_pagina_panel(app: Application) {
    for seccion in [
        "mapa",
        "plan",
        "condicion",
        "escenarios",
        "cargar",
        "calidad",
        "fuentes",
        "visitas",
        "publico",
        "familia",
    ] {
        app.get(format!("/{seccion}"))
            .await
            .assert_ok()
            .assert_inertia()
            .equals("seccion", seccion);
    }
}

#[laravel::test]
async fn una_seccion_desconocida_es_404(app: Application) {
    app.get("/inexistente").await.assert_not_found();
}

#[laravel::test]
async fn la_portada_abre_la_seccion_del_rol(app: Application) -> laravel::Result<()> {
    app.get("/")
        .await
        .assert_inertia()
        .equals("seccion", "publico")
        .equals("auth.usuario", json!(null));

    let user = User::factory().con_rol(Rol::Planeacion).create().await?;
    app.get("/")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("seccion", "mapa")
        .equals(
            "auth.usuario",
            json!({ "nombre": user.name, "email": user.email, "rol": "planeacion" }),
        );

    let campo = User::factory().con_rol(Rol::Campo).create().await?;
    app.get("/")
        .acting_as(&campo)
        .await
        .assert_inertia()
        .equals("seccion", "visitas");

    Ok(())
}

#[laravel::test]
async fn el_login_es_una_pagina_inertia(app: Application) {
    app.get("/login").await.assert_ok().assert_inertia();
}

#[laravel::test]
async fn el_chequeo_de_salud_responde(app: Application) {
    app.get("/up").await.assert_ok();
}
