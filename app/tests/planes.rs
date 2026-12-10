//! Varios planes (planes S2): las estrategias de un presupuesto nuevo cuentan solo las zonas sin
//! plan vigente; cancelar devuelve la zona; una zona tiene a lo sumo una intervención vigente.

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use app::models::{Criterio, EstadoIntervencion, Rol, User};
use app::services::panel::Panel;
use app::services::segunda_opinion::herramientas::{self, Contexto, Hechos};
use laravel::testing::prelude::*;
use riesgo::{Pesos, Plan, Resultado};
use serde_json::Value;

const CINCO_MIL: i64 = 5_000_000;
const SIN_ZONAS: &str = "Todas las zonas del plan ya están en un plan aprobado. Cancela una intervención para volver a planear esa zona.";

fn motor() -> (Plan, Vec<Resultado>) {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../docs/sample_datos_reto_prevencion");
    let pesos = Pesos::default();
    let (datos, _, mut resultados) = riesgo::calcular(&dir, &pesos).unwrap();
    let plan = riesgo::planear(&datos, &mut resultados, &pesos);
    (plan, resultados)
}

async fn planeacion() -> laravel::Result<User> {
    User::factory().con_rol(Rol::Planeacion).create().await
}

async fn aprobar(app: &Application, user: &User, monto: i64, criterio: &str) -> Value {
    let response = app
        .post("/api/decisiones")
        .acting_as(user)
        .json(json!({ "monto": monto, "criterio": criterio }))
        .await;
    response.assert_created();
    response.json()
}

async fn estrategias(app: &Application, user: &User, monto: i64) -> Value {
    let response = app.get(format!("/api/estrategias?monto={monto}")).acting_as(user).await;
    response.assert_ok();
    response.json()
}

async fn avanzar(app: &Application, user: &User, id: &Value, a: &str) {
    app.post(format!("/api/intervenciones/{id}/avanzar"))
        .acting_as(user)
        .json(json!({ "a": a }))
        .await
        .assert_ok();
}

fn zonas_de(cuerpo: &Value) -> Vec<String> {
    cuerpo["intervenciones"].as_array().unwrap().iter().map(|i| i["zona"].as_str().unwrap().to_owned()).collect()
}

/// Zonas con intervención no cancelada según `/api/intervenciones`, con repeticiones.
async fn vigentes(app: &Application, user: &User) -> Vec<String> {
    let lista = app.get("/api/intervenciones").acting_as(user).await.json();
    lista["decisiones"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|d| d["intervenciones"].as_array().unwrap().clone())
        .filter(|i| i["estado"] != "cancelada")
        .map(|i| i["zona"].as_str().unwrap().to_owned())
        .collect()
}

/// Copia del plan sin las zonas `fuera`, para calcular con el motor lo esperado.
fn sin(plan: &Plan, fuera: &[String]) -> Plan {
    let mut copia = plan.clone();
    copia.zonas.retain(|z| !fuera.contains(&z.zona));
    copia
}

#[laravel::test]
async fn un_segundo_plan_con_el_mismo_monto_financia_las_zonas_siguientes(app: Application) -> laravel::Result<()> {
    let user = planeacion().await?;
    let (plan, resultados) = motor();

    let primero = aprobar(&app, &user, CINCO_MIL, "costo_beneficio").await;
    assert_eq!(zonas_de(&primero), ["ZD-01", "ZF-01", "ZF-02"]);

    let cuerpo = estrategias(&app, &user, CINCO_MIL).await;
    let cb = &cuerpo["estrategias"][2];
    assert_eq!(cb["aprobable"], true, "{cb}");
    assert_eq!(cb["motivo"], Value::Null);
    let esperado = riesgo::presupuesto(
        &riesgo::reordenar(&sin(&plan, &zonas_de(&primero)), riesgo::Criterio::CostoBeneficio),
        &resultados,
        CINCO_MIL as f64 / 1000.0,
    );
    let zonas: Vec<&str> = cb["zonas"].as_array().unwrap().iter().map(|z| z["zona"].as_str().unwrap()).collect();
    assert_eq!(zonas, esperado.zonas);
    assert!(!zonas.is_empty());
    assert!(zonas.iter().all(|z| !zonas_de(&primero).contains(&(*z).to_owned())), "{zonas:?}");
    assert_eq!(cb["criticos_antes"], primero["decision"]["criticos_despues"]);

    let segundo = aprobar(&app, &user, CINCO_MIL, "costo_beneficio").await;
    assert_eq!(zonas_de(&segundo), esperado.zonas);
    assert_eq!(segundo["decision"]["criticos_antes"], 74, "«después» del primero");
    assert_eq!(segundo["decision"]["gasto"], cb["gasto"]);
    assert_eq!(segundo["decision"]["criticos_despues"], cb["criticos_despues"]);
    let todas: Vec<String> = [zonas_de(&primero), zonas_de(&segundo)].concat();
    let mut solo_esas = plan.clone();
    solo_esas.zonas.retain(|z| todas.contains(&z.zona));
    assert_eq!(segundo["decision"]["criticos_despues"], riesgo::presupuesto(&solo_esas, &resultados, f64::MAX).meta.crit);
    app.assert_database_count("decisiones", 2).await;
    Ok(())
}

#[laravel::test]
async fn criticos_antes_del_segundo_son_los_despues_del_primero_ya_activo(app: Application) -> laravel::Result<()> {
    let user = planeacion().await?;
    let campo = User::factory().con_rol(Rol::Campo).create().await?;
    let primero = aprobar(&app, &user, CINCO_MIL, "costo_beneficio").await;
    for i in primero["intervenciones"].as_array().unwrap() {
        avanzar(&app, &user, &i["id"], "en_ejecucion").await;
    }
    app.post(format!("/api/intervenciones/{}/avanzar", primero["intervenciones"][0]["id"]))
        .acting_as(&campo)
        .json(json!({ "a": "verificada", "nota": "Listo" }))
        .await
        .assert_ok();

    let segundo = aprobar(&app, &user, CINCO_MIL, "costo_beneficio").await;

    assert_eq!(segundo["decision"]["criticos_antes"], primero["decision"]["criticos_despues"]);
    let resumen = &app.get("/api/intervenciones").acting_as(&user).await.json()["resumen"];
    assert_eq!(resumen["criticos_hoy"], 88);
    assert_eq!(resumen["criticos_esperados"], segundo["decision"]["criticos_despues"], "las tres cifras con dos planes");
    assert_eq!(resumen["bajan_esperados"].as_i64().unwrap(), 88 - segundo["decision"]["criticos_despues"].as_i64().unwrap());
    Ok(())
}

#[laravel::test]
async fn una_zona_cancelada_vuelve_y_la_financia_un_plan_posterior(app: Application) -> laravel::Result<()> {
    let user = planeacion().await?;
    let primero = aprobar(&app, &user, CINCO_MIL, "costo_beneficio").await;
    avanzar(&app, &user, &primero["intervenciones"][0]["id"], "cancelada").await;

    let cuerpo = estrategias(&app, &user, CINCO_MIL).await;
    assert!(cuerpo["en_plan"].as_array().unwrap().iter().all(|z| z["zona"] != "ZD-01"));
    let segundo = aprobar(&app, &user, CINCO_MIL, "costo_beneficio").await;

    assert_eq!(zonas_de(&segundo)[0], "ZD-01");
    assert!(!zonas_de(&segundo).contains(&"ZF-01".to_owned()));
    let panel = app.get("/api/panel").await.json();
    assert_eq!(panel["zonas"]["ZD-01"]["estado"], "aprobada");
    Ok(())
}

#[laravel::test]
async fn dos_aprobaciones_seguidas_no_dejan_una_zona_con_dos_intervenciones(app: Application) -> laravel::Result<()> {
    let user = planeacion().await?;
    let cuerpo = json!({ "monto": CINCO_MIL, "criterio": "costo_beneficio" });

    // Qué prueba: dos aprobaciones lanzadas a la vez no dejan una zona repetida. Qué no prueba: que
    // el cerrojo `panel.cambio` sea lo que lo impide, porque SQLite serializa las escrituras y este
    // test pasaría también sin el cerrojo; probarlo exigiría una base con escrituras concurrentes.
    let (a, b) = tokio::join!(
        app.post("/api/decisiones").acting_as(&user).json(cuerpo.clone()),
        app.post("/api/decisiones").acting_as(&user).json(json!({ "monto": 80_000_000, "criterio": "criticos" })),
    );
    a.assert_created();
    b.assert_created();

    let zonas = vigentes(&app, &user).await;
    let unicas: BTreeSet<&String> = zonas.iter().collect();
    assert_eq!(zonas.len(), unicas.len(), "{zonas:?}");
    Ok(())
}

#[laravel::test]
async fn sin_zonas_libres_las_estrategias_lo_dicen_y_no_se_aprueban(app: Application) -> laravel::Result<()> {
    let user = planeacion().await?;
    let (plan, _) = motor();
    let total: f64 = plan.zonas.iter().map(|z| z.costo).sum();
    assert!(total * 1000.0 < 2_000_000_000.0);
    let todo = aprobar(&app, &user, 2_000_000_000, "criticos").await;
    assert_eq!(zonas_de(&todo).len(), plan.zonas.len());

    let cuerpo = estrategias(&app, &user, CINCO_MIL).await;
    assert_eq!(cuerpo["sin_plan"], 0);
    assert_eq!(cuerpo["en_plan"].as_array().unwrap().len(), plan.zonas.len());
    for e in cuerpo["estrategias"].as_array().unwrap() {
        assert_eq!(e["aprobable"], false);
        assert_eq!(e["motivo"], SIN_ZONAS);
        assert_eq!(e["zonas"], json!([]));
    }
    let response = app
        .post("/api/decisiones")
        .acting_as(&user)
        .json(json!({ "monto": CINCO_MIL, "criterio": "costo_beneficio" }))
        .await;
    response.assert_status(422);
    assert_eq!(response.json()["errors"]["monto"][0], SIN_ZONAS);
    app.assert_database_count("decisiones", 1).await;
    Ok(())
}

#[laravel::test]
async fn estrategias_trae_en_plan_y_sin_plan(app: Application) -> laravel::Result<()> {
    let user = planeacion().await?;
    let (plan, _) = motor();
    let antes = estrategias(&app, &user, CINCO_MIL).await;
    assert_eq!(antes["en_plan"], json!([]));
    assert_eq!(antes["sin_plan"], plan.zonas.len());

    let primero = aprobar(&app, &user, CINCO_MIL, "costo_beneficio").await;
    avanzar(&app, &user, &primero["intervenciones"][1]["id"], "en_ejecucion").await;
    avanzar(&app, &user, &primero["intervenciones"][2]["id"], "cancelada").await;

    let cuerpo = estrategias(&app, &user, CINCO_MIL).await;
    assert_eq!(
        cuerpo["en_plan"],
        json!([{ "zona": "ZD-01", "estado": "aprobada" }, { "zona": "ZF-01", "estado": "en_ejecucion" }])
    );
    assert_eq!(cuerpo["sin_plan"], plan.zonas.len() - 2);
    assert_eq!(cuerpo["criticos_antes"], 88, "lo demás del contrato no cambia");
    Ok(())
}

#[laravel::test]
async fn la_segunda_opinion_compara_y_sigue_sobre_las_zonas_sin_plan(_app: Application) -> laravel::Result<()> {
    let panel = laravel::resolve::<Panel>().await?;
    let actual = panel.actual();
    let motor = actual.motor().unwrap();
    let ocupadas: BTreeMap<String, EstadoIntervencion> =
        ["ZD-01", "ZF-01", "ZF-02"].into_iter().map(|z| (z.to_owned(), EstadoIntervencion::Aprobada)).collect();
    let ctx = Contexto::new(motor, actual.vista(Rol::Planeacion), ocupadas.clone(), CINCO_MIL, Criterio::CostoBeneficio);
    let mut hechos = Hechos::default();

    herramientas::ejecutar(&ctx, "comparar_estrategias", &json!({}), &mut hechos);
    herramientas::ejecutar(&ctx, "siguiente_zona", &json!({ "criterio": "costo_beneficio" }), &mut hechos);

    let valor = |texto: &str| {
        hechos.lista().iter().find(|h| h.texto == texto).unwrap_or_else(|| panic!("no hay «{texto}»")).valor.clone()
    };
    let financiadas = valor("Zonas que financia «Mejor costo-beneficio»");
    assert_ne!(financiadas, "ninguna");
    let siguiente = valor("Primera zona sin financiar con «Mejor costo-beneficio»");
    for z in ocupadas.keys() {
        assert!(!financiadas.contains(z.as_str()), "{financiadas}");
        assert_ne!(&siguiente, z);
    }
    assert_eq!(valor("¿Se puede aprobar «Mejor costo-beneficio»?"), "sí");
    Ok(())
}

#[laravel::test]
async fn una_zona_verificada_por_campo_no_la_financia_un_plan_posterior(app: Application) -> laravel::Result<()> {
    let user = planeacion().await?;
    let campo = User::factory().con_rol(Rol::Campo).create().await?;
    let primero = aprobar(&app, &user, CINCO_MIL, "costo_beneficio").await;
    let intervencion = &primero["intervenciones"][0];
    let zona = intervencion["zona"].as_str().unwrap().to_owned();
    avanzar(&app, &user, &intervencion["id"], "en_ejecucion").await;
    app.post(format!("/api/intervenciones/{}/avanzar", intervencion["id"]))
        .acting_as(&campo)
        .json(json!({ "a": "verificada", "nota": "Listo" }))
        .await
        .assert_ok();

    let segundo = aprobar(&app, &user, 80_000_000, "criticos").await;

    let zonas = zonas_de(&segundo);
    assert!(!zonas.is_empty());
    assert!(!zonas.contains(&zona), "{zona} ya verificada: {zonas:?}");
    assert!(zonas.iter().all(|z| !zonas_de(&primero).contains(z)), "{zonas:?}");
    Ok(())
}
