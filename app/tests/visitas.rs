use std::sync::atomic::{AtomicU32, Ordering};

use app::config::panel::PanelConfig;
use app::models::{Rol, User};
use laravel::testing::TestRequest;
use laravel::testing::prelude::*;
use serde_json::Value;

/// Cada prueba con cargas usa una carpeta temporal propia, que borra al terminar.
fn app_con_cargas() -> Application {
    static SIGUIENTE: AtomicU32 = AtomicU32::new(0);
    let dir = std::env::temp_dir().join(format!(
        "tp-visitas-{}-{}",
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

fn visita() -> Value {
    json!({
        "id_inmueble": "INM-00001",
        "hay_personas": true,
        "personas": 4,
        "material": "Bahareque",
        "estado": "Malo",
        "senales": ["Grietas nuevas en muros o piso", "Humedad o agua estancada"],
        "hogares": 2,
        "observaciones": "Grieta en el muro del patio.",
    })
}

async fn visitados(app: &Application, user: &User) -> Value {
    let response = app.get("/api/visitas").acting_as(user).await;
    response.assert_ok();
    response.json()["inmuebles"].clone()
}

#[laravel::test]
async fn campo_guarda_una_visita_y_sigue_visitada_al_recargar(app: Application) -> laravel::Result<()> {
    let campo = User::factory().con_rol(Rol::Campo).create().await?;
    assert_eq!(visitados(&app, &campo).await, json!([]));

    let response = app.post("/api/visitas").acting_as(&campo).json(visita()).await;

    response.assert_created();
    let cuerpo = response.json();
    assert_eq!(cuerpo["id_inmueble"], "INM-00001");
    assert_eq!(cuerpo["material"], "Bahareque");
    assert_eq!(cuerpo["estado"], "Malo");
    assert_eq!(cuerpo["hay_personas"], true);
    assert_eq!(cuerpo["hogares"], 2);
    assert_eq!(cuerpo["senales"], visita()["senales"]);
    assert_eq!(cuerpo["observaciones"], "Grieta en el muro del patio.");
    assert_eq!(cuerpo["user_id"], campo.id);
    assert_eq!(cuerpo["version"], 1);
    assert!(cuerpo["created_at"].is_string());
    app.assert_database_has(
        "visitas",
        json!({ "id_inmueble": "INM-00001", "user_id": campo.id, "version": 1, "material": "Bahareque" }),
    )
    .await;

    app.post("/api/visitas")
        .acting_as(&campo)
        .json(visita())
        .await
        .assert_created();
    app.assert_database_count("visitas", 2).await;
    assert_eq!(visitados(&app, &campo).await, json!(["INM-00001"]));

    let cuerpo = app.get("/api/visitas").acting_as(&campo).await.json();
    let ultimas = cuerpo["ultimas"].as_object().expect("ultimas");
    assert_eq!(ultimas.keys().collect::<Vec<_>>(), ["INM-00001"]);
    let cuando = ultimas["INM-00001"].as_str().unwrap();
    assert!(
        cuando.parse::<laravel::time::Timestamp>().is_ok(),
        "fecha ISO 8601: {cuando}"
    );

    let planeacion = User::factory().con_rol(Rol::Planeacion).create().await?;
    assert_eq!(visitados(&app, &planeacion).await, json!(["INM-00001"]));

    Ok(())
}

#[laravel::test(app = app_con_cargas)]
async fn al_activar_otra_version_la_visita_no_se_arrastra(app: Application) -> laravel::Result<()> {
    let planeacion = User::factory().con_rol(Rol::Planeacion).create().await?;
    app.post("/api/visitas")
        .acting_as(&planeacion)
        .json(visita())
        .await
        .assert_created();

    let response = app
        .post("/api/cargas")
        .acting_as(&planeacion)
        .form([("muestra", "true")])
        .await;
    response.assert_ok();
    let n = response.json()["n"].as_u64().unwrap();
    let response = app
        .post(format!("/api/cargas/{n}/publicar"))
        .acting_as(&planeacion)
        .await;
    response.assert_created();
    assert_eq!(response.json()["v"], 2);

    assert_eq!(visitados(&app, &planeacion).await, json!([]));

    app.post("/api/versiones/1/activar")
        .acting_as(&planeacion)
        .await
        .assert_ok();
    assert_eq!(visitados(&app, &planeacion).await, json!(["INM-00001"]));

    borrar_cargas(&app);
    Ok(())
}

#[laravel::test]
async fn publico_y_sin_sesion_no_guardan_ni_ven_visitas(app: Application) -> laravel::Result<()> {
    let publico = User::factory().con_rol(Rol::Publico).create().await?;

    for user in [None, Some(&publico)] {
        let pedir = |r: TestRequest| match user {
            Some(u) => r.acting_as(u),
            None => r,
        };
        pedir(app.post("/api/visitas").json(visita())).await.assert_forbidden();
        pedir(app.get("/api/visitas")).await.assert_forbidden();
    }

    app.assert_database_count("visitas", 0).await;
    Ok(())
}

#[laravel::test]
async fn rechaza_inmueble_desconocido_categorias_invalidas_y_hogares_negativos(
    app: Application,
) -> laravel::Result<()> {
    let campo = User::factory().con_rol(Rol::Campo).create().await?;
    app.post("/api/visitas")
        .acting_as(&campo)
        .json(visita())
        .await
        .assert_created();

    let casos = [
        (
            "id_inmueble",
            json!("INM-99999"),
            "La vivienda INM-99999 no está en los datos en uso.",
        ),
        ("id_inmueble", json!(""), "Elige la vivienda que visitaste."),
        ("material", json!("Cartón"), "Elige el material de la lista."),
        (
            "estado",
            json!("Pésimo"),
            "Elige el estado estructural: Bueno, Regular o Malo.",
        ),
        ("hogares", json!(-1), "El número de hogares no puede ser negativo."),
        ("hogares", json!(1000), "El número de hogares no puede pasar de 500."),
        ("senales", json!(["Otra cosa"]), "Marca solo señales de la lista."),
        (
            "observaciones",
            json!("x".repeat(1001)),
            "Las observaciones pueden tener hasta 1000 caracteres.",
        ),
    ];
    for (campo_invalido, valor, mensaje) in casos {
        let mut cuerpo = visita();
        cuerpo[campo_invalido] = valor;
        let response = app.post("/api/visitas").acting_as(&campo).json(cuerpo).await;
        response.assert_unprocessable();
        let errores = response.json()["errors"].as_object().cloned().unwrap_or_default();
        assert!(
            errores.keys().any(|k| k.split('.').next() == Some(campo_invalido)),
            "{campo_invalido}: {}",
            response.json()
        );
        let recibidos: Vec<&Value> = errores
            .iter()
            .filter(|(k, _)| k.split('.').next() == Some(campo_invalido))
            .flat_map(|(_, v)| v.as_array().unwrap())
            .collect();
        assert_eq!(recibidos, [&json!(mensaje)], "{campo_invalido}");
        assert_eq!(response.json()["message"], mensaje);
    }

    app.assert_database_count("visitas", 1).await;
    assert_eq!(visitados(&app, &campo).await, json!(["INM-00001"]));
    Ok(())
}

#[laravel::test]
async fn acepta_lo_que_la_pantalla_envia_por_defecto(app: Application) -> laravel::Result<()> {
    let campo = User::factory().con_rol(Rol::Campo).create().await?;
    let por_defecto = json!({
        "id_inmueble": "INM-00001",
        "hay_personas": true,
        "personas": 1,
        "material": "Bloque/concreto",
        "estado": "Regular",
        "senales": [],
        "hogares": 1,
        "observaciones": null,
    });

    let response = app.post("/api/visitas").acting_as(&campo).json(por_defecto).await;

    response.assert_created();
    assert_eq!(response.json()["senales"], json!([]));
    assert_eq!(response.json()["observaciones"], Value::Null);
    assert_eq!(visitados(&app, &campo).await, json!(["INM-00001"]));
    Ok(())
}

#[laravel::test]
async fn acepta_0_y_500_hogares(app: Application) -> laravel::Result<()> {
    let campo = User::factory().con_rol(Rol::Campo).create().await?;

    for hogares in [0, 500] {
        let mut cuerpo = visita();
        cuerpo["hogares"] = json!(hogares);
        let response = app.post("/api/visitas").acting_as(&campo).json(cuerpo).await;
        response.assert_created();
        assert_eq!(response.json()["hogares"], hogares);
    }

    app.assert_database_count("visitas", 2).await;
    Ok(())
}

#[laravel::test]
async fn el_tope_de_observaciones_cuenta_caracteres_no_bytes(app: Application) -> laravel::Result<()> {
    let campo = User::factory().con_rol(Rol::Campo).create().await?;

    let mut cuerpo = visita();
    cuerpo["observaciones"] = json!("ñ".repeat(1000));
    app.post("/api/visitas")
        .acting_as(&campo)
        .json(cuerpo)
        .await
        .assert_created();

    let mut cuerpo = visita();
    cuerpo["observaciones"] = json!("á".repeat(1001));
    let response = app.post("/api/visitas").acting_as(&campo).json(cuerpo).await;
    response.assert_unprocessable();
    assert_eq!(
        response.json()["errors"]["observaciones"],
        json!(["Las observaciones pueden tener hasta 1000 caracteres."])
    );

    app.assert_database_count("visitas", 1).await;
    Ok(())
}

async fn guardar(app: &Application, user: &User, n: u32) -> u16 {
    let mut cuerpo = visita();
    cuerpo["id_inmueble"] = json!(format!("INM-{n:05}"));
    app.post("/api/visitas")
        .acting_as(user)
        .json(cuerpo)
        .await
        .status()
        .as_u16()
}

#[laravel::test]
async fn mas_de_20_visitas_por_minuto_responden_429_y_no_se_guardan(app: Application) -> laravel::Result<()> {
    let campo = User::factory().con_rol(Rol::Campo).create().await?;
    app.freeze_time();
    for n in 1..=20 {
        assert_eq!(guardar(&app, &campo, n).await, 201, "visita {n}");
    }

    assert_eq!(guardar(&app, &campo, 21).await, 429);

    app.assert_database_count("visitas", 20).await;
    let esperados: Vec<String> = (1..=20).map(|n| format!("INM-{n:05}")).collect();
    let mut recibidos: Vec<String> = serde_json::from_value(visitados(&app, &campo).await).unwrap();
    recibidos.sort();
    assert_eq!(recibidos, esperados);
    Ok(())
}

#[laravel::test]
async fn el_limite_de_visitas_es_por_usuario(app: Application) -> laravel::Result<()> {
    let campo = User::factory().con_rol(Rol::Campo).create().await?;
    let otro = User::factory().con_rol(Rol::Campo).create().await?;
    app.freeze_time();
    for n in 1..=20 {
        assert_eq!(guardar(&app, &campo, n).await, 201, "visita {n}");
    }
    assert_eq!(guardar(&app, &campo, 21).await, 429);

    assert_eq!(guardar(&app, &otro, 21).await, 201);
    app.assert_database_count("visitas", 21).await;
    Ok(())
}

async fn guardar_con(app: &Application, user: &User, cambios: Value) -> laravel::testing::TestResponse {
    let mut cuerpo = visita();
    for (k, v) in cambios.as_object().unwrap() {
        cuerpo[k] = v.clone();
    }
    app.post("/api/visitas").acting_as(user).json(cuerpo).await
}

#[laravel::test]
async fn con_personas_pide_cuantas_entre_1_y_30(app: Application) -> laravel::Result<()> {
    let campo = User::factory().con_rol(Rol::Campo).create().await?;

    let casos = [
        (json!(null), "Escribe cuántas personas hay en la vivienda."),
        (json!(0), "El número de personas va de 1 a 30."),
        (json!(31), "El número de personas va de 1 a 30."),
    ];
    for (personas, mensaje) in casos {
        let response = guardar_con(&app, &campo, json!({ "personas": personas })).await;
        response.assert_unprocessable();
        assert_eq!(response.json()["errors"]["personas"], json!([mensaje]), "{personas}");
    }
    let mut sin_campo = visita();
    sin_campo.as_object_mut().unwrap().remove("personas");
    let response = app.post("/api/visitas").acting_as(&campo).json(sin_campo).await;
    response.assert_unprocessable();
    assert_eq!(
        response.json()["errors"]["personas"],
        json!(["Escribe cuántas personas hay en la vivienda."])
    );
    app.assert_database_count("visitas", 0).await;

    for personas in [1, 30] {
        let response = guardar_con(&app, &campo, json!({ "personas": personas })).await;
        response.assert_created();
        assert_eq!(response.json()["personas"], personas);
    }
    app.assert_database_count("visitas", 2).await;
    Ok(())
}

#[laravel::test]
async fn sin_personas_el_conteo_queda_vacio(app: Application) -> laravel::Result<()> {
    let campo = User::factory().con_rol(Rol::Campo).create().await?;

    let response = guardar_con(&app, &campo, json!({ "hay_personas": false, "personas": 3 })).await;
    response.assert_unprocessable();
    assert_eq!(
        response.json()["errors"]["personas"],
        json!(["Si no hay personas, deja vacío cuántas hay."])
    );
    app.assert_database_count("visitas", 0).await;

    let response = guardar_con(&app, &campo, json!({ "hay_personas": false, "personas": null })).await;
    response.assert_created();
    assert_eq!(response.json()["personas"], Value::Null);
    app.assert_database_has("visitas", json!({ "id_inmueble": "INM-00001", "personas": null }))
        .await;
    Ok(())
}

#[laravel::test]
async fn la_lista_devuelve_las_personas_de_la_ultima_visita(app: Application) -> laravel::Result<()> {
    let campo = User::factory().con_rol(Rol::Campo).create().await?;
    app.freeze_time();
    guardar_con(&app, &campo, json!({ "personas": 4 }))
        .await
        .assert_created();
    app.travel(1.minutes());
    guardar_con(&app, &campo, json!({ "personas": 6 }))
        .await
        .assert_created();
    guardar_con(
        &app,
        &campo,
        json!({ "id_inmueble": "INM-00002", "hay_personas": false, "personas": null }),
    )
    .await
    .assert_created();

    let cuerpo = app.get("/api/visitas").acting_as(&campo).await.json();
    assert_eq!(cuerpo["personas"], json!({ "INM-00001": 6, "INM-00002": null }));
    Ok(())
}
