//! Decisión del plan: estrategias, aprobar un presupuesto e intervenciones por zona (S8 y S10).

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};

use app::config::panel::PanelConfig;
use app::models::{Rol, User};
use app::services::panel::{Panel, agregar_estados};
use laravel::testing::{TestRequest, TestResponse};
use laravel::testing::prelude::*;
use riesgo::{Criterio, Pesos, Plan, Resultado};
use serde_json::Value;

/// Dos primeras zonas del plan (ZI-05 y ZI-01) en miles de pesos: no alcanza para ninguna otra,
/// así que las financiadas son exactamente las dos primeras.
const MONTO_DOS_PRIMERAS: i64 = 78_767_000;
/// Con este monto el motor salta la tercera zona (ZD-01) y financia otras más baratas después.
const MONTO_CON_SALTO: i64 = 80_000_000;

fn motor() -> (Plan, Vec<Resultado>) {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../docs/sample_datos_reto_prevencion");
    let pesos = Pesos::default();
    let (datos, _, mut resultados) = riesgo::calcular(&dir, &pesos).unwrap();
    let plan = riesgo::planear(&datos, &mut resultados, &pesos);
    (plan, resultados)
}

async fn usuario(rol: Rol) -> laravel::Result<User> {
    User::factory().con_rol(rol).create().await
}

async fn aprobar(app: &Application, user: &User, monto: i64, criterio: &str) -> Value {
    let response = app
        .post("/api/decisiones")
        .acting_as(user)
        .json(json!({ "monto": monto, "criterio": criterio, "nota": "Prueba" }))
        .await;
    response.assert_created();
    response.json()
}

async fn avanzar(app: &Application, user: &User, id: &Value, a: &str, nota: Option<&str>) -> TestResponse {
    app.post(format!("/api/intervenciones/{id}/avanzar"))
        .acting_as(user)
        .json(json!({ "a": a, "nota": nota }))
        .await
}

async fn intervenciones(app: &Application, user: &User) -> Value {
    let response = app.get("/api/intervenciones").acting_as(user).await;
    response.assert_ok();
    response.json()
}

async fn panel(app: &Application, user: Option<&User>) -> Value {
    let request = app.get("/api/panel");
    let response = match user {
        Some(u) => request.acting_as(u).await,
        None => request.await,
    };
    response.assert_ok();
    response.json()
}

fn zonas_de(cuerpo: &Value) -> Vec<String> {
    cuerpo["intervenciones"]
        .as_array()
        .unwrap()
        .iter()
        .map(|i| i["zona"].as_str().unwrap().to_owned())
        .collect()
}

fn sin_estados(mut datos: Value) -> Value {
    for z in datos["zonas"].as_object_mut().unwrap().values_mut() {
        z.as_object_mut().unwrap().remove("estado");
    }
    datos
}

// ------------------------------------------------------------------ aceptación (S8)

#[laravel::test]
async fn aprobar_financia_un_prefijo_del_orden_y_coincide_con_presupuesto(app: Application) -> laravel::Result<()> {
    let planeacion = usuario(Rol::Planeacion).await?;
    let (plan, resultados) = motor();

    let cuerpo = aprobar(&app, &planeacion, MONTO_DOS_PRIMERAS, "criticos").await;
    let esperado = riesgo::presupuesto(&plan, &resultados, MONTO_DOS_PRIMERAS as f64 / 1000.0);
    assert_eq!(zonas_de(&cuerpo), esperado.zonas);
    assert_eq!(zonas_de(&cuerpo), ["ZI-05", "ZI-01"], "prefijo estricto del orden del plan");
    let d = &cuerpo["decision"];
    assert_eq!(d["version"], 1);
    assert_eq!(d["criterio"], "criticos");
    assert_eq!(d["monto"], MONTO_DOS_PRIMERAS);
    assert_eq!(d["gasto"], (esperado.gasto * 1000.0).round() as i64);
    assert!(d["gasto"].as_i64().unwrap() <= MONTO_DOS_PRIMERAS);
    assert_eq!(d["criticos_antes"], plan.meta.antes.crit);
    assert_eq!(d["criticos_despues"], esperado.meta.crit);
    assert_eq!(d["personas"], esperado.per);
    assert_eq!(d["menores_5"], esperado.m5);
    assert_eq!(d["adultos_mayores"], esperado.ma);
    assert_eq!(d["discapacidad"], esperado.di);
    assert_eq!(d["nota"], "Prueba");
    assert_eq!(d["user_id"], planeacion.id);
    assert!(d["created_at"].is_string());
    assert!(d.get("updated_at").is_none());
    let primera = &cuerpo["intervenciones"][0];
    assert_eq!(primera["estado"], "aprobada");
    assert_eq!(primera["medida"], plan.zonas[0].medida.as_str());
    assert_eq!(primera["costo"], (plan.zonas[0].costo * 1000.0).round() as i64);

    app.assert_database_count("decisiones", 1).await;
    app.assert_database_count("intervenciones", 2).await;
    app.assert_database_has(
        "intervenciones",
        json!({ "zona": "ZI-05", "estado": "aprobada", "decision_id": d["id"] }),
    )
    .await;
    // S10.12: un evento de creación por intervención.
    app.assert_database_count("intervencion_eventos", 2).await;
    app.assert_database_has(
        "intervencion_eventos",
        json!({ "intervencion_id": primera["id"], "de": null, "a": "aprobada", "user_id": planeacion.id }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn cada_estrategia_aprobada_coincide_con_presupuesto_sobre_su_orden(app: Application) -> laravel::Result<()> {
    let planeacion = usuario(Rol::Planeacion).await?;
    let (plan, resultados) = motor();

    let cuerpo = aprobar(&app, &planeacion, MONTO_CON_SALTO, "costo_beneficio").await;
    let copia = riesgo::reordenar(&plan, Criterio::CostoBeneficio);
    let esperado = riesgo::presupuesto(&copia, &resultados, MONTO_CON_SALTO as f64 / 1000.0);
    assert_eq!(zonas_de(&cuerpo), esperado.zonas);
    assert_eq!(cuerpo["decision"]["gasto"], (esperado.gasto * 1000.0).round() as i64);
    assert_eq!(cuerpo["decision"]["criticos_despues"], esperado.meta.crit);

    Ok(())
}

#[laravel::test]
async fn monto_cero_insuficiente_o_criterio_desconocido_dan_422(app: Application) -> laravel::Result<()> {
    let planeacion = usuario(Rol::Planeacion).await?;
    let casos = [
        (json!({ "monto": 0, "criterio": "criticos" }), "monto", "Escribe un monto entre 1 y 2.000.000.000 miles de pesos."),
        (json!({ "criterio": "criticos" }), "monto", "Escribe un monto entre 1 y 2.000.000.000 miles de pesos."),
        (json!({ "monto": 2_000_000_001_i64, "criterio": "criticos" }), "monto", "Escribe un monto entre 1 y 2.000.000.000 miles de pesos."),
        (
            json!({ "monto": 1_000_000, "criterio": "criticos" }),
            "monto",
            "El monto no alcanza para la primera zona de esta estrategia (ZI-05 cuesta 39.299.500 miles de pesos).",
        ),
        (json!({ "monto": MONTO_DOS_PRIMERAS, "criterio": "barato" }), "criterio", "Elige una estrategia: criticos, vulnerables o costo_beneficio."),
        (
            json!({ "monto": MONTO_DOS_PRIMERAS, "criterio": "criticos", "nota": "x".repeat(501) }),
            "nota",
            "La nota puede tener hasta 500 caracteres.",
        ),
    ];
    for (cuerpo, campo, mensaje) in casos {
        let response = app.post("/api/decisiones").acting_as(&planeacion).json(cuerpo.clone()).await;
        response.assert_status(422);
        assert_eq!(response.json()["errors"][campo][0], mensaje, "{cuerpo}");
    }

    app.assert_database_count("decisiones", 0).await;
    app.assert_database_count("intervenciones", 0).await;
    app.assert_database_count("intervencion_eventos", 0).await;
    Ok(())
}

#[laravel::test]
async fn campo_publico_y_sin_sesion_no_aprueban(app: Application) -> laravel::Result<()> {
    let campo = usuario(Rol::Campo).await?;
    let publico = usuario(Rol::Publico).await?;
    let cuerpo = json!({ "monto": MONTO_DOS_PRIMERAS, "criterio": "criticos" });

    for user in [Some(&campo), Some(&publico), None] {
        let pedir = |r: TestRequest| match user {
            Some(u) => r.acting_as(u),
            None => r,
        };
        pedir(app.post("/api/decisiones").json(cuerpo.clone())).await.assert_forbidden();
        pedir(app.get(format!("/api/estrategias?monto={MONTO_DOS_PRIMERAS}"))).await.assert_forbidden();
    }

    app.assert_database_count("decisiones", 0).await;
    Ok(())
}

/// planes S2: antes este segundo plan daba 422 («La zona ZI-05 ya tiene una intervención aprobada»).
#[laravel::test]
async fn un_segundo_plan_no_repite_las_zonas_del_primero(app: Application) -> laravel::Result<()> {
    let planeacion = usuario(Rol::Planeacion).await?;
    let primero = aprobar(&app, &planeacion, MONTO_DOS_PRIMERAS, "criticos").await;

    let segundo = aprobar(&app, &planeacion, MONTO_DOS_PRIMERAS, "vulnerables").await;

    let zonas = zonas_de(&segundo);
    assert!(!zonas.is_empty());
    assert!(zonas.iter().all(|z| !zonas_de(&primero).contains(z)), "{zonas:?}");
    app.assert_database_count("decisiones", 2).await;
    app.assert_database_count("intervenciones", 2 + zonas.len() as u64).await;
    app.assert_database_count("intervencion_eventos", 2 + zonas.len() as u64).await;
    Ok(())
}

#[laravel::test]
async fn transiciones_validas_funcionan_y_los_saltos_dan_422(app: Application) -> laravel::Result<()> {
    let planeacion = usuario(Rol::Planeacion).await?;
    let campo = usuario(Rol::Campo).await?;
    let cuerpo = aprobar(&app, &planeacion, MONTO_DOS_PRIMERAS, "criticos").await;
    let (primera, segunda) = (&cuerpo["intervenciones"][0]["id"], &cuerpo["intervenciones"][1]["id"]);

    let salto = avanzar(&app, &campo, primera, "verificada", Some("Obra lista")).await;
    salto.assert_status(422);
    assert_eq!(salto.json()["errors"]["a"][0], "No se puede pasar de aprobada a verificada.");

    let response = avanzar(&app, &planeacion, primera, "en_ejecucion", None).await;
    response.assert_ok();
    assert_eq!(
        response.json(),
        json!({ "id": primera, "zona": "ZI-05", "medida": "obra", "estado": "en_ejecucion" })
    );
    let response = avanzar(&app, &campo, primera, "verificada", Some("Canal terminado")).await;
    response.assert_ok();
    assert_eq!(response.json()["estado"], "verificada");
    avanzar(&app, &planeacion, segunda, "cancelada", Some("Sin contratista")).await.assert_ok();

    avanzar(&app, &planeacion, primera, "en_ejecucion", None).await.assert_status(422);
    avanzar(&app, &planeacion, segunda, "en_ejecucion", None).await.assert_status(422);

    app.assert_database_has(
        "intervencion_eventos",
        json!({ "intervencion_id": primera, "de": "en_ejecucion", "a": "verificada", "nota": "Canal terminado", "user_id": campo.id }),
    )
    .await;
    app.assert_database_has(
        "intervencion_eventos",
        json!({ "intervencion_id": segunda, "de": "aprobada", "a": "cancelada", "nota": "Sin contratista" }),
    )
    .await;
    app.assert_database_count("intervencion_eventos", 5).await;
    Ok(())
}

#[laravel::test]
async fn panel_publico_solo_recibe_estado_por_zona(app: Application) -> laravel::Result<()> {
    let planeacion = usuario(Rol::Planeacion).await?;
    let antes = panel(&app, None).await;

    let cuerpo = aprobar(&app, &planeacion, MONTO_DOS_PRIMERAS, "criticos").await;
    avanzar(&app, &planeacion, &cuerpo["intervenciones"][0]["id"], "en_ejecucion", None).await.assert_ok();
    let despues = panel(&app, None).await;

    assert_eq!(despues["zonas"]["ZI-05"]["estado"], "en_ejecucion");
    assert_eq!(despues["zonas"]["ZI-01"]["estado"], "aprobada");
    assert!(despues["zonas"]["ZD-01"].get("estado").is_none());
    assert_eq!(sin_estados(despues.clone()), antes, "lo único nuevo es `estado`");
    let texto = despues.to_string();
    for prohibido in ["Prueba", "monto", "gasto", "decision", "costo", "nota", "INM-", "HOG-", "user_id"] {
        assert!(!texto.contains(prohibido), "la vista pública contiene {prohibido}");
    }
    Ok(())
}

#[laravel::test]
async fn aprobar_no_cambia_puntajes_ni_niveles(app: Application) -> laravel::Result<()> {
    let planeacion = usuario(Rol::Planeacion).await?;
    let antes = panel(&app, Some(&planeacion)).await;

    aprobar(&app, &planeacion, MONTO_DOS_PRIMERAS, "criticos").await;
    let despues = panel(&app, Some(&planeacion)).await;

    assert_eq!(despues["inm"], antes["inm"]);
    assert_eq!(despues["plan"], antes["plan"]);
    assert_eq!(despues["meta"], antes["meta"]);
    assert_eq!(despues["zonas"]["ZI-05"]["estado"], "aprobada");
    assert_eq!(sin_estados(despues), antes);
    Ok(())
}

/// Cada prueba con cargas usa una carpeta temporal propia, que borra al terminar.
fn app_con_cargas() -> Application {
    static SIGUIENTE: AtomicU32 = AtomicU32::new(0);
    let dir = std::env::temp_dir().join(format!(
        "tp-decisiones-{}-{}",
        std::process::id(),
        SIGUIENTE.fetch_add(1, Ordering::Relaxed)
    ));
    app::testing::configure()
        .with_env("PANEL_CARGAS", dir.to_string_lossy().as_ref())
        .create()
}

#[laravel::test(app = app_con_cargas)]
async fn la_decision_conserva_su_version_aunque_se_active_otra(app: Application) -> laravel::Result<()> {
    let planeacion = usuario(Rol::Planeacion).await?;
    let cuerpo = aprobar(&app, &planeacion, MONTO_DOS_PRIMERAS, "criticos").await;
    let id = cuerpo["intervenciones"][0]["id"].clone();

    let response = app.post("/api/cargas").acting_as(&planeacion).form([("muestra", "true")]).await;
    response.assert_ok();
    let n = response.json()["n"].as_u64().unwrap();
    let response = app.post(format!("/api/cargas/{n}/publicar")).acting_as(&planeacion).await;
    response.assert_created();
    assert_eq!(response.json()["v"], 2);

    let en_v2 = intervenciones(&app, &planeacion).await;
    assert_eq!(en_v2["version"], 2);
    assert_eq!(en_v2["decisiones"], json!([]));
    assert!(panel(&app, None).await["zonas"]["ZI-05"].get("estado").is_none());
    avanzar(&app, &planeacion, &id, "en_ejecucion", None).await.assert_not_found();
    app.assert_database_has("decisiones", json!({ "id": cuerpo["decision"]["id"], "version": 1 })).await;

    app.post("/api/versiones/1/activar").acting_as(&planeacion).await.assert_ok();
    let en_v1 = intervenciones(&app, &planeacion).await;
    assert_eq!(en_v1["version"], 1);
    assert_eq!(en_v1["decisiones"][0]["id"], cuerpo["decision"]["id"]);
    assert_eq!(panel(&app, None).await["zonas"]["ZI-05"]["estado"], "aprobada");

    let _ = std::fs::remove_dir_all(app.config().section::<PanelConfig>().ruta_cargas());
    Ok(())
}

// ------------------------------------------------------------------ roles y transiciones (S10.6)

#[laravel::test]
async fn primero_se_valida_la_transicion_y_despues_el_rol(app: Application) -> laravel::Result<()> {
    let planeacion = usuario(Rol::Planeacion).await?;
    let campo = usuario(Rol::Campo).await?;
    let publico = usuario(Rol::Publico).await?;
    let cuerpo = aprobar(&app, &planeacion, MONTO_DOS_PRIMERAS, "criticos").await;
    let id = &cuerpo["intervenciones"][0]["id"];

    // Salto inválido: 422 para cualquiera de los dos roles.
    avanzar(&app, &planeacion, id, "verificada", Some("Listo")).await.assert_status(422);
    // Transición válida, rol equivocado: 403.
    avanzar(&app, &campo, id, "en_ejecucion", None).await.assert_forbidden();
    avanzar(&app, &campo, id, "cancelada", None).await.assert_forbidden();
    // Público y sin sesión: 403 siempre, también con una transición inválida.
    avanzar(&app, &publico, id, "en_ejecucion", None).await.assert_forbidden();
    avanzar(&app, &publico, id, "verificada", None).await.assert_forbidden();
    app.post(format!("/api/intervenciones/{id}/avanzar"))
        .json(json!({ "a": "en_ejecucion" }))
        .await
        .assert_forbidden();
    // Intervención inexistente: 404.
    avanzar(&app, &planeacion, &json!(999_999), "en_ejecucion", None).await.assert_not_found();

    avanzar(&app, &planeacion, id, "en_ejecucion", None).await.assert_ok();
    avanzar(&app, &planeacion, id, "verificada", Some("Listo")).await.assert_forbidden();
    let sin_nota = avanzar(&app, &campo, id, "verificada", None).await;
    sin_nota.assert_status(422);
    assert_eq!(sin_nota.json()["errors"]["nota"][0], "Escribe qué se verificó en campo.");

    app.assert_database_has("intervenciones", json!({ "id": id, "estado": "en_ejecucion" })).await;
    app.assert_database_count("intervencion_eventos", 3).await;
    Ok(())
}

// ------------------------------------------------------------------ una intervención por zona (S10.7)

#[laravel::test]
async fn una_zona_cancelada_se_puede_volver_a_aprobar(app: Application) -> laravel::Result<()> {
    let planeacion = usuario(Rol::Planeacion).await?;
    let cuerpo = aprobar(&app, &planeacion, MONTO_DOS_PRIMERAS, "criticos").await;
    for i in cuerpo["intervenciones"].as_array().unwrap() {
        avanzar(&app, &planeacion, &i["id"], "cancelada", None).await.assert_ok();
    }

    let otra = aprobar(&app, &planeacion, MONTO_DOS_PRIMERAS, "criticos").await;

    assert_eq!(zonas_de(&otra), ["ZI-05", "ZI-01"]);
    assert_eq!(panel(&app, None).await["zonas"]["ZI-05"]["estado"], "aprobada");
    app.assert_database_count("decisiones", 2).await;
    Ok(())
}

// ------------------------------------------------------------------ estrategias

#[laravel::test]
async fn estrategias_trae_las_tres_con_el_mismo_monto(app: Application) -> laravel::Result<()> {
    let planeacion = usuario(Rol::Planeacion).await?;
    let (plan, resultados) = motor();

    let response = app.get(format!("/api/estrategias?monto={MONTO_DOS_PRIMERAS}")).acting_as(&planeacion).await;
    response.assert_ok();
    let cuerpo = response.json();
    assert_eq!(cuerpo["version"], 1);
    assert_eq!(cuerpo["monto"], MONTO_DOS_PRIMERAS);
    assert_eq!(cuerpo["criticos_antes"], 88);
    let estrategias = cuerpo["estrategias"].as_array().unwrap();
    let criterios: Vec<&str> = estrategias.iter().map(|e| e["criterio"].as_str().unwrap()).collect();
    assert_eq!(criterios, ["criticos", "vulnerables", "costo_beneficio"]);
    for (e, criterio) in estrategias.iter().zip([Criterio::Criticos, Criterio::Vulnerables, Criterio::CostoBeneficio]) {
        let esperado = riesgo::presupuesto(
            &riesgo::reordenar(&plan, criterio),
            &resultados,
            MONTO_DOS_PRIMERAS as f64 / 1000.0,
        );
        let zonas: Vec<&str> = e["zonas"].as_array().unwrap().iter().map(|z| z["zona"].as_str().unwrap()).collect();
        assert_eq!(zonas, esperado.zonas, "{criterio:?}");
        assert_eq!(e["gasto"], (esperado.gasto * 1000.0).round() as i64);
        assert_eq!(e["criticos_despues"], esperado.meta.crit);
        assert_eq!(e["aprobable"], true);
        assert_eq!(e["motivo"], Value::Null);
    }
    assert_eq!(estrategias[0]["nombre"], "Más críticos primero");
    assert_eq!(estrategias[0]["zonas"][0], json!({ "zona": "ZI-05", "medida": "obra", "costo": 39_299_500, "bajan": 13 }));

    let poco = app.get("/api/estrategias?monto=1000000").acting_as(&planeacion).await.json();
    assert_eq!(poco["estrategias"][0]["aprobable"], false);
    assert!(poco["estrategias"][0]["motivo"].as_str().unwrap().starts_with("El monto no alcanza"));

    aprobar(&app, &planeacion, MONTO_DOS_PRIMERAS, "criticos").await;
    let despues = app.get(format!("/api/estrategias?monto={MONTO_DOS_PRIMERAS}")).acting_as(&planeacion).await.json();
    // planes S2: la estrategia nueva ya no cuenta las zonas en un plan; antes no era aprobable.
    let siguientes: Vec<&str> = despues["estrategias"][0]["zonas"].as_array().unwrap().iter().map(|z| z["zona"].as_str().unwrap()).collect();
    assert!(!siguientes.contains(&"ZI-05") && !siguientes.contains(&"ZI-01"), "{siguientes:?}");

    for malo in ["0", "abc", "2000000001"] {
        let response = app
            .get(format!("/api/estrategias?monto={malo}"))
            .acting_as(&planeacion)
            .header("Accept", "application/json")
            .await;
        response.assert_status(422);
        assert_eq!(response.json()["errors"]["monto"][0], "Escribe un monto entre 1 y 2.000.000.000 miles de pesos.");
    }
    app.get("/api/estrategias")
        .acting_as(&planeacion)
        .header("Accept", "application/json")
        .await
        .assert_status(422);
    Ok(())
}

// ------------------------------------------------------------------ lista e indicadores (S10.8)

#[laravel::test]
async fn campo_ve_solo_zona_medida_y_estado_de_las_activas(app: Application) -> laravel::Result<()> {
    let planeacion = usuario(Rol::Planeacion).await?;
    let campo = usuario(Rol::Campo).await?;
    let publico = usuario(Rol::Publico).await?;
    let cuerpo = aprobar(&app, &planeacion, MONTO_DOS_PRIMERAS, "criticos").await;
    let (primera, segunda) = (&cuerpo["intervenciones"][0]["id"], &cuerpo["intervenciones"][1]["id"]);
    avanzar(&app, &planeacion, segunda, "cancelada", None).await.assert_ok();
    avanzar(&app, &planeacion, primera, "en_ejecucion", None).await.assert_ok();

    assert_eq!(
        intervenciones(&app, &campo).await,
        json!({ "version": 1, "intervenciones": [{ "id": primera, "zona": "ZI-05", "medida": "obra", "estado": "en_ejecucion" }] })
    );
    avanzar(&app, &campo, primera, "verificada", Some("Listo")).await.assert_ok();
    assert_eq!(intervenciones(&app, &campo).await["intervenciones"], json!([]));

    app.get("/api/intervenciones").acting_as(&publico).await.assert_forbidden();
    app.get("/api/intervenciones").await.assert_forbidden();
    Ok(())
}

#[laravel::test]
async fn las_tres_cifras_siguen_a_la_intervencion(app: Application) -> laravel::Result<()> {
    let planeacion = usuario(Rol::Planeacion).await?;
    let campo = usuario(Rol::Campo).await?;
    let cuerpo = aprobar(&app, &planeacion, MONTO_DOS_PRIMERAS, "criticos").await;
    let (primera, segunda) = (&cuerpo["intervenciones"][0]["id"], &cuerpo["intervenciones"][1]["id"]);
    let resumen = |e: i64, x: i64, v: i64| {
        json!({ "criticos_hoy": 88, "criticos_esperados": 88 - e, "bajan_esperados": e, "bajan_en_ejecucion": x, "bajan_verificados": v })
    };

    // ZI-05 y ZI-01 bajan 13 críticos cada una (ca − cd).
    assert_eq!(intervenciones(&app, &planeacion).await["resumen"], resumen(26, 0, 0));
    avanzar(&app, &planeacion, primera, "en_ejecucion", None).await.assert_ok();
    assert_eq!(intervenciones(&app, &planeacion).await["resumen"], resumen(26, 13, 0));
    avanzar(&app, &campo, primera, "verificada", Some("Listo")).await.assert_ok();
    assert_eq!(intervenciones(&app, &planeacion).await["resumen"], resumen(26, 0, 13));
    avanzar(&app, &planeacion, segunda, "cancelada", None).await.assert_ok();

    let lista = intervenciones(&app, &planeacion).await;
    assert_eq!(lista["resumen"], resumen(13, 0, 13));
    let decision = &lista["decisiones"][0];
    assert_eq!(decision["id"], cuerpo["decision"]["id"]);
    assert_eq!(decision["monto"], MONTO_DOS_PRIMERAS);
    assert_eq!(decision["nota"], "Prueba");
    let i = &decision["intervenciones"][0];
    assert_eq!(i["estado"], "verificada");
    assert_eq!(i["bajan"], 13);
    assert_eq!(i["costo"], 39_299_500);
    let eventos: Vec<(Value, Value)> = i["eventos"].as_array().unwrap().iter().map(|e| (e["de"].clone(), e["a"].clone())).collect();
    assert_eq!(
        eventos,
        [
            (Value::Null, json!("aprobada")),
            (json!("aprobada"), json!("en_ejecucion")),
            (json!("en_ejecucion"), json!("verificada"))
        ]
    );
    assert_eq!(i["eventos"][2]["nota"], "Listo");
    assert_eq!(i["eventos"][2]["user_id"], campo.id);
    Ok(())
}

/// Con 5.000.000 (miles de pesos) solo «Mejor costo-beneficio» se puede aprobar: las otras dos
/// empiezan por zonas de inundación de más de 39.000.000.
#[laravel::test]
async fn con_cinco_mil_millones_solo_costo_beneficio_es_aprobable(app: Application) -> laravel::Result<()> {
    let planeacion = usuario(Rol::Planeacion).await?;
    let cuerpo = app.get("/api/estrategias?monto=5000000").acting_as(&planeacion).await.json();
    let aprobables: Vec<&Value> = cuerpo["estrategias"].as_array().unwrap().iter().map(|e| &e["aprobable"]).collect();
    assert_eq!(aprobables, [false, false, true]);

    let d = aprobar(&app, &planeacion, 5_000_000, "costo_beneficio").await;
    assert_eq!(zonas_de(&d), ["ZD-01", "ZF-01", "ZF-02"]);
    assert_eq!(d["decision"]["gasto"], 3_647_500);
    assert_eq!(d["decision"]["criticos_antes"], 88);
    assert_eq!(d["decision"]["criticos_despues"], 74);
    assert_eq!(d["decision"]["personas"], 113);
    Ok(())
}

// ------------------------------------------------------------------ revisión

#[laravel::test]
async fn una_nota_de_solo_espacios_no_verifica(app: Application) -> laravel::Result<()> {
    let planeacion = usuario(Rol::Planeacion).await?;
    let campo = usuario(Rol::Campo).await?;
    let cuerpo = aprobar(&app, &planeacion, MONTO_DOS_PRIMERAS, "criticos").await;
    let id = &cuerpo["intervenciones"][0]["id"];
    avanzar(&app, &planeacion, id, "en_ejecucion", None).await.assert_ok();

    let response = avanzar(&app, &campo, id, "verificada", Some("   ")).await;

    response.assert_status(422);
    assert_eq!(response.json()["errors"]["nota"][0], "Escribe qué se verificó en campo.");
    app.assert_database_has("intervenciones", json!({ "id": id, "estado": "en_ejecucion" })).await;
    app.assert_database_count("intervencion_eventos", 3).await;
    Ok(())
}

#[laravel::test]
async fn un_estado_destino_desconocido_da_422(app: Application) -> laravel::Result<()> {
    let planeacion = usuario(Rol::Planeacion).await?;
    let cuerpo = aprobar(&app, &planeacion, MONTO_DOS_PRIMERAS, "criticos").await;
    let id = &cuerpo["intervenciones"][0]["id"];

    let response = avanzar(&app, &planeacion, id, "terminada", None).await;

    response.assert_status(422);
    assert_eq!(response.json()["errors"]["a"][0], "No se puede pasar de aprobada a terminada.");
    app.assert_database_has("intervenciones", json!({ "id": id, "estado": "aprobada" })).await;
    app.assert_database_count("intervencion_eventos", 2).await;
    Ok(())
}

const SIN_PLAN: &str = "Los datos en uso todavía no tienen el plan calculado.";

/// Una versión sin el plan tipado del motor, como la que arma `Panel::desde`.
fn panel_sin_plan() -> Panel {
    Panel::desde(json!({ "zonas": { "ZI-05": { "nom": "Cinco", "inm": 10 } } }))
}

#[laravel::test]
async fn estrategias_sin_plan_calculado_da_422(app: Application) -> laravel::Result<()> {
    let planeacion = usuario(Rol::Planeacion).await?;
    app.swap(panel_sin_plan());

    let response = app.get("/api/estrategias?monto=5000000").acting_as(&planeacion).header("Accept", "application/json").await;

    response.assert_status(422);
    assert_eq!(response.json()["errors"]["monto"][0], SIN_PLAN);
    Ok(())
}

#[laravel::test]
async fn aprobar_sin_plan_calculado_da_422_y_no_guarda_nada(app: Application) -> laravel::Result<()> {
    let planeacion = usuario(Rol::Planeacion).await?;
    app.swap(panel_sin_plan());

    let response = app
        .post("/api/decisiones")
        .acting_as(&planeacion)
        .json(json!({ "monto": MONTO_DOS_PRIMERAS, "criterio": "criticos" }))
        .await;

    response.assert_status(422);
    assert_eq!(response.json()["errors"]["monto"][0], SIN_PLAN);
    app.assert_database_count("decisiones", 0).await;
    Ok(())
}

#[laravel::test]
async fn la_lista_sin_plan_calculado_trae_lo_guardado_sin_cifras_de_criticos(app: Application) -> laravel::Result<()> {
    let planeacion = usuario(Rol::Planeacion).await?;
    let cuerpo = aprobar(&app, &planeacion, MONTO_DOS_PRIMERAS, "criticos").await;
    app.swap(panel_sin_plan());

    let lista = intervenciones(&app, &planeacion).await;

    assert_eq!(lista["version"], 1);
    assert_eq!(lista["mensaje"], SIN_PLAN);
    assert_eq!(
        lista["resumen"],
        json!({ "criticos_hoy": null, "criticos_esperados": null, "bajan_esperados": null, "bajan_en_ejecucion": null, "bajan_verificados": null })
    );
    let decision = &lista["decisiones"][0];
    assert_eq!(decision["id"], cuerpo["decision"]["id"]);
    assert_eq!(decision["intervenciones"][0]["zona"], "ZI-05");
    assert_eq!(decision["intervenciones"][0]["bajan"], Value::Null);
    assert_eq!(decision["intervenciones"][0]["eventos"][0]["a"], "aprobada");
    Ok(())
}

#[test]
fn sin_estados_el_panel_queda_igual() {
    let mut vista = json!({ "zonas": { "ZI-05": { "nom": "Cinco" } } });
    let antes = vista.clone();

    agregar_estados(&mut vista, &BTreeMap::new());

    assert_eq!(vista, antes);
}
