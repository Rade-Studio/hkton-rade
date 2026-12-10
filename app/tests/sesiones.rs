use app::models::{Rol, User};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn un_usuario_inicia_sesion_y_recibe_los_datos_de_su_rol(app: Application) -> laravel::Result<()> {
    let user =
        create!(User::factory().con_rol(Rol::Planeacion) { email: "plan@previene.test", password: "secreta-123" })
            .await?;

    let response = app
        .post("/login")
        .form([("email", "plan@previene.test"), ("password", "secreta-123")])
        .await;

    response.assert_redirect_to("/").assert_authenticated_as(&user);

    let panel = app.get("/api/panel").with_cookies_from(&response).await;
    panel.assert_ok();
    assert!(panel.json().get("inm").is_some());

    Ok(())
}

#[laravel::test]
async fn una_clave_equivocada_no_inicia_sesion(app: Application) -> laravel::Result<()> {
    create!(User::factory() { email: "campo@previene.test", password: "secreta-123" }).await?;

    app.post("/login")
        .from("/login")
        .form([("email", "campo@previene.test"), ("password", "otra")])
        .await
        .assert_redirect_back_with_errors(&["email"])
        .assert_guest();

    // El mensaje sale en español, como el resto de la interfaz.
    app.post("/login")
        .json(serde_json::json!({ "email": "campo@previene.test", "password": "otra" }))
        .await
        .assert_invalid_messages(&[("email", "El correo o la contraseña no coinciden.")]);

    Ok(())
}

#[laravel::test]
async fn cerrar_sesion_vuelve_a_la_vista_publica(app: Application) -> laravel::Result<()> {
    let user = User::factory().con_rol(Rol::Planeacion).create().await?;

    app.post("/logout")
        .acting_as(&user)
        .await
        .assert_redirect_to("/")
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn el_seeder_crea_un_usuario_por_rol(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;

    for (email, rol) in [
        ("planeacion@previene.test", "planeacion"),
        ("campo@previene.test", "campo"),
        ("publico@previene.test", "publico"),
    ] {
        app.assert_database_has("users", json!({ "email": email, "rol": rol }))
            .await;
    }

    Ok(())
}

#[laravel::test]
async fn el_seeder_se_puede_correr_dos_veces(app: Application) -> laravel::Result<()> {
    app::seeders::database().await?;
    app::seeders::database().await?;

    app.assert_database_count("users", 3).await;
    for email in [
        "planeacion@previene.test",
        "campo@previene.test",
        "publico@previene.test",
    ] {
        app.assert_database_has("users", json!({ "email": email })).await;
    }

    Ok(())
}

// Sin `refresh_database`, que no corre en producción; el seeder falla antes de tocar la base...
fn app_en_produccion() -> Application {
    app::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([("APP_ENV", "production"), ("DEMO_CLAVE_CAMPO", "clave-de-campo")])
        .create()
}

#[laravel::test(app = app_en_produccion)]
async fn en_produccion_el_seeder_exige_claves_propias() {
    let error = app::seeders::database().await.unwrap_err();

    assert!(
        error.to_string().contains("DEMO_CLAVE_PLANEACION"),
        "mensaje inesperado: {error}"
    );
    assert!(error.to_string().contains("producción"), "mensaje inesperado: {error}");
}

fn app_en_produccion_con_claves() -> Application {
    app::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
            ("APP_ENV", "production"),
            ("DEMO_CLAVE_PLANEACION", "clave-de-planeacion"),
            ("DEMO_CLAVE_CAMPO", "password"),
            ("DEMO_CLAVE_PUBLICO", "clave-publica"),
        ])
        .create()
}

#[laravel::test(app = app_en_produccion_con_claves)]
async fn en_produccion_password_tampoco_vale() {
    let error = app::seeders::database().await.unwrap_err();

    assert!(
        error.to_string().contains("DEMO_CLAVE_CAMPO"),
        "mensaje inesperado: {error}"
    );
}
