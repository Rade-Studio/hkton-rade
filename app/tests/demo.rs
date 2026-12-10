//! Reinicio de la demostración (planes S7): `POST /api/demo/reinicio` borra decisiones,
//! intervenciones, eventos, boletines y actas; solo Planeación y solo con `DEMO_REINICIO=true`.

use app::models::{Acta, Boletin, Criterio, EstadoBoletin, Rol, SegundaOpinion, User};
use laravel::db::Json as JsonColumna;
use laravel::model::create;
use laravel::testing::TestRequest;
use laravel::testing::prelude::*;

const BORRA: [&str; 5] = ["actas", "boletines", "intervencion_eventos", "intervenciones", "decisiones"];
const NO_TOCA: [&str; 7] = ["visitas", "reportes", "segundas_opiniones", "explicaciones", "versiones_datos", "inscripciones", "users"];

fn con_reinicio() -> Application {
    app::testing::configure().with_env("DEMO_REINICIO", "true").create()
}

fn sin_reinicio() -> Application {
    app::testing::configure().with_env("DEMO_REINICIO", "false").create()
}

async fn usuario(rol: Rol) -> laravel::Result<User> {
    User::factory().con_rol(rol).create().await
}

/// Dos planes con boletín publicado y acta, una visita, un reporte y una segunda opinión.
async fn sembrar(app: &Application, planeacion: &User) -> laravel::Result<()> {
    let campo = usuario(Rol::Campo).await?;
    let mut decisiones = Vec::new();
    for _ in 0..2 {
        let response = app
            .post("/api/decisiones")
            .acting_as(planeacion)
            .json(json!({ "monto": 5_000_000, "criterio": "costo_beneficio" }))
            .await;
        response.assert_created();
        decisiones.push(response.json());
    }
    let primera = &decisiones[0];
    let id = &primera["intervenciones"][0]["id"];
    app.post(format!("/api/intervenciones/{id}/avanzar"))
        .acting_as(planeacion)
        .json(json!({ "a": "en_ejecucion" }))
        .await
        .assert_ok();
    let decision_id = primera["decision"]["id"].as_u64().unwrap();
    let zona = primera["intervenciones"][0]["zona"].as_str().unwrap().to_owned();
    create!(Boletin {
        version: 1,
        decision_id,
        zona,
        estado: EstadoBoletin::Publicado,
        contenido: JsonColumna(json!({ "vista": { "titulo": "Prevención", "resumen": "Texto." } })),
        modelo: None::<String>,
        origen: None::<String>,
        ms: 0,
        creado_por: Some(planeacion.id),
        publicado_por: Some(planeacion.id),
        publicado_en: Some(laravel::now()),
    })
    .await?;
    create!(Acta { decision_id, contenido: JsonColumna(json!({})), modelo: None::<String>, origen: None::<String>, ms: 0, creado_por: Some(planeacion.id) })
        .await?;
    create!(SegundaOpinion {
        version: 1,
        criterio: Criterio::Criticos,
        monto: 5_000_000,
        contenido: JsonColumna(json!({ "veredicto": "aprobar", "objeciones": [], "mejora": null })),
        modelo: "modelo-de-prueba".to_owned(),
        origen: "Servidor QVAC".to_owned(),
        ms: 10,
        user_id: None,
        created_at: laravel::now(),
    })
    .await?;
    app.post("/api/visitas")
        .acting_as(&campo)
        .json(json!({
            "id_inmueble": "INM-00001", "hay_personas": true, "personas": 4, "material": "Bahareque",
            "estado": "Malo", "senales": [], "hogares": 2, "observaciones": "Prueba.",
        }))
        .await
        .assert_created();
    app.post("/api/reportes")
        .json(json!({ "tipo": "agua", "barrio": "El Porvenir", "zona": "ZI-06", "referencia": "x", "descripcion": "El caño se desbordó.", "contacto": "300 123 4567", "acepta": true }))
        .await
        .assert_created();
    Ok(())
}

async fn cuenta(tabla: &str) -> laravel::Result<u64> {
    laravel::db::table(tabla).count().await
}

async fn cuentas(tablas: &[&str]) -> laravel::Result<Vec<u64>> {
    let mut lista = Vec::new();
    for t in tablas {
        lista.push(cuenta(t).await?);
    }
    Ok(lista)
}

#[laravel::test(app = con_reinicio)]
async fn planeacion_borra_los_planes_y_nada_mas(app: Application) -> laravel::Result<()> {
    let planeacion = usuario(Rol::Planeacion).await?;
    sembrar(&app, &planeacion).await?;
    let antes = cuentas(&BORRA).await?;
    assert!(antes.iter().all(|&n| n > 0), "{antes:?}");
    let otras = cuentas(&NO_TOCA).await?;
    assert!(otras[..3].iter().all(|&n| n > 0), "{otras:?}");

    let response = app.post("/api/demo/reinicio").acting_as(&planeacion).await;

    response.assert_ok();
    let borradas = response.json();
    for (tabla, n) in BORRA.iter().zip(&antes) {
        assert_eq!(borradas["borradas"][tabla], *n, "{tabla}");
    }
    assert_eq!(cuentas(&BORRA).await?, [0, 0, 0, 0, 0]);
    assert_eq!(cuentas(&NO_TOCA).await?, otras);

    let publico = app.get("/api/panel").await.json();
    for z in publico["zonas"].as_object().unwrap().values() {
        assert!(z.get("estado").is_none() && z.get("boletin").is_none(), "{z}");
    }
    let estrategias = app.get("/api/estrategias?monto=5000000").acting_as(&planeacion).await.json();
    assert_eq!(estrategias["en_plan"], json!([]));
    Ok(())
}

#[laravel::test(app = con_reinicio)]
async fn campo_publico_y_sin_sesion_reciben_403(app: Application) -> laravel::Result<()> {
    let planeacion = usuario(Rol::Planeacion).await?;
    sembrar(&app, &planeacion).await?;
    let antes = cuentas(&BORRA).await?;
    let campo = usuario(Rol::Campo).await?;
    let publico = usuario(Rol::Publico).await?;

    for user in [Some(&campo), Some(&publico), None] {
        let pedir = |r: TestRequest| match user {
            Some(u) => r.acting_as(u),
            None => r,
        };
        pedir(app.post("/api/demo/reinicio")).await.assert_forbidden();
    }
    assert_eq!(cuentas(&BORRA).await?, antes);
    Ok(())
}

#[laravel::test(app = sin_reinicio)]
async fn sin_la_variable_la_ruta_no_existe(app: Application) -> laravel::Result<()> {
    let planeacion = usuario(Rol::Planeacion).await?;
    sembrar(&app, &planeacion).await?;
    let antes = cuentas(&BORRA).await?;

    app.post("/api/demo/reinicio").acting_as(&planeacion).await.assert_not_found();

    assert_eq!(cuentas(&BORRA).await?, antes);
    Ok(())
}

#[laravel::test]
async fn sin_configurar_tambien_es_404(app: Application) -> laravel::Result<()> {
    let planeacion = usuario(Rol::Planeacion).await?;
    let response = app.post("/api/demo/reinicio").acting_as(&planeacion).await;
    response.assert_not_found();
    Ok(())
}

#[laravel::test(app = con_reinicio)]
async fn el_septimo_reinicio_en_un_minuto_recibe_429(app: Application) -> laravel::Result<()> {
    let planeacion = usuario(Rol::Planeacion).await?;
    for _ in 0..6 {
        app.post("/api/demo/reinicio").acting_as(&planeacion).await.assert_ok();
    }
    app.post("/api/demo/reinicio").acting_as(&planeacion).await.assert_status(429);
    Ok(())
}
