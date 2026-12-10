//! Acta de la decisión (ia-acta S2 a S7 y sección 9 del reto 2: pruebas 1, 4 y 10): hechos de la
//! decisión guardada, qué sale al modelo, verificación, plantilla fija, Markdown y rutas de
//! Planeación. Todo contra un servidor de IA falso; nunca se llama al real.

use app::services::actas::{self, Datos, Prosa};
use app::services::decisiones::con_puntos;
use app::models::{Criterio, Decision, Intervencion, Rol, SegundaOpinion, User};
use laravel::db::Json as JsonColumna;
use laravel::http::client;
use laravel::model::create;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::Value;

const URL_CHAT: &str = "ia.prueba/v1/chat/completions";
/// Financia las dos primeras zonas con «Más críticos primero» (como en `tests/boletines.rs`).
const MONTO: i64 = 78_767_000;
const NOTA: &str = "Nota interna reservada de la decisión";
const NOTA_INTERVENCION: &str = "Nota reservada de la intervención";
const AVISO: &str = "Las cifras de riesgo de esta acta son esperadas. Se confirman cuando Campo verifique cada intervención.";
const SIN_OBJECIONES: [&str; 8] = [
    "Contexto",
    "Estrategia y criterio",
    "Zonas y medidas",
    "Monto y gasto",
    "Críticos antes y después (esperados)",
    "Población protegida",
    "Qué se verifica y quién lo verifica",
    "Quién aprobó",
];
const OBJECIONES: &str = "Objeciones de la segunda opinión";

fn con_ia() -> Application {
    app::testing::configure()
        .with_envs([
            ("QVAC_URL", "https://ia.prueba/v1"),
            ("QVAC_API_KEY", "CLAVE-DE-PRUEBA"),
            ("QVAC_MODELO", "modelo-de-prueba"),
        ])
        .create()
}

async fn usuario(rol: Rol) -> laravel::Result<User> {
    User::factory().con_rol(rol).create().await
}

async fn encender(app: &Application, user: &User) {
    app.post("/api/ia").acting_as(user).json(json!({ "encendida": true })).await.assert_ok();
}

/// Aprueba la decisión, pone en ejecución la primera intervención con una nota y devuelve el id.
async fn aprobar(app: &Application, user: &User) -> u64 {
    let response = app
        .post("/api/decisiones")
        .acting_as(user)
        .json(json!({ "monto": MONTO, "criterio": "criticos", "nota": NOTA }))
        .await;
    response.assert_created();
    let cuerpo = response.json();
    let primera = &cuerpo["intervenciones"][0]["id"];
    app.post(format!("/api/intervenciones/{primera}/avanzar"))
        .acting_as(user)
        .json(json!({ "a": "en_ejecucion", "nota": NOTA_INTERVENCION }))
        .await
        .assert_ok();
    cuerpo["decision"]["id"].as_u64().unwrap()
}

async fn redactar(app: &Application, user: &User, decision: u64) -> TestResponse {
    app.post(format!("/api/decisiones/{decision}/acta")).acting_as(user).json(json!({})).await
}

fn respuesta(contenido: &str) -> Value {
    json!({ "choices": [{ "finish_reason": "stop", "message": { "role": "assistant", "content": contenido } }] })
}

fn pedido_de(request: &client::Request) -> Value {
    serde_json::from_str(request.data()["messages"][1]["content"].as_str().unwrap()).unwrap()
}

/// Párrafos válidos: cifras solo con marcas de hechos numéricos y un código de zona de la decisión.
fn valido(pedido: &Value) -> Value {
    let zona = pedido["zonas"][0]["zona"].as_str().unwrap();
    json!({
        "contexto": format!("Planeación aprobó {{H1}} miles de pesos; la primera zona es {zona} y se esperan {{H4}} críticos."),
        "estrategia": "La estrategia ordena las zonas por críticos; el riesgo esperado baja.",
        "verificacion": "Campo visita cada zona y verifica la intervención.",
    })
}

fn servidor(parrafos: fn(&Value) -> Value) -> client::HttpFake {
    client::fake()
        .with(URL_CHAT, move |request: &client::Request| respuesta(&parrafos(&pedido_de(request)).to_string()))
        .prevent_stray_requests()
}

fn chats(http: &client::HttpFake) -> Vec<client::Request> {
    http.sent().into_iter().filter(|r| r.url().contains("/chat/completions")).collect()
}

fn titulos(acta: &Value) -> Vec<String> {
    acta["secciones"].as_array().unwrap().iter().map(|s| s["titulo"].as_str().unwrap().to_owned()).collect()
}

fn seccion<'a>(acta: &'a Value, titulo: &str) -> &'a Value {
    acta["secciones"].as_array().unwrap().iter().find(|s| s["titulo"] == titulo).unwrap()
}

// ------------------------------------------------------------------ contrato y guardado (S2, S7)

#[laravel::test(app = con_ia)]
async fn redactar_con_ia_devuelve_el_contrato_y_cada_redaccion_agrega_una_fila(app: Application) -> laravel::Result<()> {
    let planeacion = usuario(Rol::Planeacion).await?;
    let http = servidor(valido);
    encender(&app, &planeacion).await;
    let decision = aprobar(&app, &planeacion).await;
    assert!(chats(&http).is_empty(), "aprobar no llama al modelo");

    let response = redactar(&app, &planeacion, decision).await;
    response.assert_created();
    let acta = response.json();
    for campo in ["id", "decision_id", "texto_de", "motivo_plantilla", "titulo", "secciones", "aviso", "markdown", "modelo", "origen", "ms", "creada_en"] {
        assert!(acta.get(campo).is_some(), "falta «{campo}»");
    }
    assert_eq!(acta["decision_id"], decision);
    assert_eq!(acta["texto_de"], "ia");
    assert_eq!(acta["motivo_plantilla"], Value::Null);
    assert_eq!(acta["titulo"], format!("Acta de la decisión {decision}"));
    assert_eq!(acta["aviso"], AVISO);
    assert_eq!(acta["modelo"], "modelo-de-prueba");
    assert_eq!(acta["origen"], "Servidor QVAC");
    assert_eq!(titulos(&acta), SIN_OBJECIONES, "sin segunda opinión guardada no hay objeciones");
    let zonas = seccion(&acta, "Zonas y medidas");
    assert_eq!(zonas["tipo"], "tabla");
    assert_eq!(zonas["columnas"], json!(["Zona", "Medida", "Costo (miles de pesos)", "Críticos que bajan", "Estado"]));
    assert!(seccion(&acta, "Contexto")["texto"].as_str().unwrap().contains(&con_puntos(MONTO)), "la marca ya tiene su cifra");
    assert_eq!(chats(&http).len(), 1, "una sola petición");
    app.assert_database_count("actas", 1).await;

    let segunda = redactar(&app, &planeacion, decision).await.json();
    app.assert_database_count("actas", 2).await;
    let ultima = app.get(format!("/api/decisiones/{decision}/acta")).acting_as(&planeacion).await;
    ultima.assert_ok();
    assert_eq!(ultima.json()["id"], segunda["id"]);
    assert_eq!(ultima.json()["markdown"], segunda["markdown"]);
    Ok(())
}

// ------------------------------------------------------------------ qué sale al modelo (S4, prueba 1)

#[laravel::test(app = con_ia)]
async fn al_modelo_sale_solo_lo_que_permite_s4(app: Application) -> laravel::Result<()> {
    let planeacion = usuario(Rol::Planeacion).await?;
    let http = servidor(valido);
    encender(&app, &planeacion).await;
    let decision = aprobar(&app, &planeacion).await;
    redactar(&app, &planeacion, decision).await.assert_created();

    let enviados = chats(&http);
    assert_eq!(enviados.len(), 1);
    let cuerpo = enviados[0].data();
    assert!(cuerpo.get("tools").is_none(), "sin herramientas");
    assert_eq!(cuerpo["response_format"]["type"], "json_schema");
    assert_eq!(cuerpo["response_format"]["json_schema"]["strict"], true);
    let pedido = pedido_de(&enviados[0]);
    let mut claves: Vec<&String> = pedido.as_object().unwrap().keys().collect();
    claves.sort();
    assert_eq!(claves, ["estrategia", "hechos", "objeciones", "zonas"]);
    for h in pedido["hechos"].as_array().unwrap() {
        let mut claves: Vec<&String> = h.as_object().unwrap().keys().collect();
        claves.sort();
        assert_eq!(claves, ["descripcion", "id", "unidad", "valor"]);
    }
    for z in pedido["zonas"].as_array().unwrap() {
        let mut claves: Vec<&String> = z.as_object().unwrap().keys().collect();
        claves.sort();
        assert_eq!(claves, ["estado", "medida", "zona"]);
    }

    let texto = String::from_utf8_lossy(enviados[0].body()).to_string();
    for prohibido in [NOTA, NOTA_INTERVENCION, &planeacion.name, &planeacion.email, "INM-", "HOG-", "+57", "Calle", "Carrera"] {
        assert!(!texto.contains(prohibido), "salió «{prohibido}»");
    }
    Ok(())
}

// ------------------------------------------------------------------ hechos (S3, prueba 10)

#[laravel::test(app = con_ia)]
async fn cada_cifra_del_acta_es_de_la_decision_o_de_sus_intervenciones(app: Application) -> laravel::Result<()> {
    let planeacion = usuario(Rol::Planeacion).await?;
    let http = servidor(valido);
    encender(&app, &planeacion).await;
    let id = aprobar(&app, &planeacion).await;
    let acta = redactar(&app, &planeacion, id).await.json();

    let d = Decision::find_or_fail(id).await?;
    let filas = |titulo: &str| seccion(&acta, titulo)["filas"].as_array().unwrap().clone();
    assert_eq!(filas("Monto y gasto"), vec![json!(["Monto aprobado", con_puntos(d.monto)]), json!(["Gasto", con_puntos(d.gasto)])]);
    assert_eq!(
        filas("Críticos antes y después (esperados)"),
        vec![json!(["Críticos antes", con_puntos(d.criticos_antes)]), json!(["Críticos después (esperado)", con_puntos(d.criticos_despues)])]
    );
    assert_eq!(
        filas("Población protegida"),
        vec![
            json!(["Personas", con_puntos(d.personas)]),
            json!(["Menores de 5 años", con_puntos(d.menores_5)]),
            json!(["Adultos mayores", con_puntos(d.adultos_mayores)]),
            json!(["Personas con discapacidad", con_puntos(d.discapacidad)]),
        ]
    );
    let intervenciones = Intervencion::query().filter(Intervencion::decision_id.eq(id)).order_by(Intervencion::id).get().await?;
    let zonas = filas("Zonas y medidas");
    assert_eq!(zonas.len(), intervenciones.len());
    for (fila, i) in zonas.iter().zip(&intervenciones) {
        assert_eq!(fila[0], i.zona);
        assert_eq!(fila[2], con_puntos(i.costo));
        assert_eq!(fila[4], i.estado.etiqueta().chars().next().unwrap().to_uppercase().chain(i.estado.etiqueta().chars().skip(1)).collect::<String>());
    }
    assert_eq!(zonas[0][4], "En ejecución");

    // En la prosa, cada número es un hecho enviado o un código de zona de la decisión.
    let hechos: Vec<String> = pedido_de(&chats(&http)[0])["hechos"].as_array().unwrap().iter().map(|h| h["valor"].as_str().unwrap().to_owned()).collect();
    assert!(hechos.contains(&con_puntos(d.monto)) && hechos.contains(&con_puntos(d.criticos_despues)));
    for s in acta["secciones"].as_array().unwrap().iter().filter(|s| s["tipo"] == "prosa" && s["titulo"] != "Quién aprobó") {
        let mut texto = s["texto"].as_str().unwrap().to_owned();
        for i in &intervenciones {
            texto = texto.replace(&i.zona, "");
        }
        for numero in texto.split(|c: char| !(c.is_ascii_digit() || c == '.')).map(|n| n.trim_matches('.')).filter(|n| !n.is_empty()) {
            assert!(hechos.iter().any(|h| h == numero), "cifra ajena «{numero}» en «{}»", s["titulo"]);
        }
    }
    Ok(())
}

// ------------------------------------------------------------------ verificación y plantilla (S6)

fn con_cifra_suelta(pedido: &Value) -> Value {
    let mut p = valido(pedido);
    p["contexto"] = json!("El plan protege a 12 familias.");
    p
}

fn con_resultado_logrado(pedido: &Value) -> Value {
    let mut p = valido(pedido);
    p["verificacion"] = json!("Con esta decisión ya se redujo el riesgo en las zonas.");
    p
}

#[laravel::test(app = con_ia)]
async fn un_parrafo_con_una_cifra_suelta_se_reintenta_y_cae_a_la_plantilla(app: Application) -> laravel::Result<()> {
    let planeacion = usuario(Rol::Planeacion).await?;
    let http = servidor(con_cifra_suelta);
    encender(&app, &planeacion).await;
    let decision = aprobar(&app, &planeacion).await;

    let acta = redactar(&app, &planeacion, decision).await.json();
    assert_eq!(acta["texto_de"], "plantilla");
    assert!(acta["motivo_plantilla"].is_string());
    assert_eq!(acta["modelo"], Value::Null);
    assert_eq!(chats(&http).len(), 2, "un reintento");
    assert_eq!(chats(&http)[1].data()["messages"].as_array().unwrap().len(), 4);
    assert!(!acta["markdown"].as_str().unwrap().contains("12 familias"));
    Ok(())
}

#[laravel::test(app = con_ia)]
async fn un_parrafo_que_afirma_un_resultado_logrado_cae_a_la_plantilla(app: Application) -> laravel::Result<()> {
    let planeacion = usuario(Rol::Planeacion).await?;
    let http = servidor(con_resultado_logrado);
    encender(&app, &planeacion).await;
    let decision = aprobar(&app, &planeacion).await;

    let acta = redactar(&app, &planeacion, decision).await.json();
    assert_eq!(acta["texto_de"], "plantilla");
    assert_eq!(chats(&http).len(), 2);
    assert!(!acta["markdown"].as_str().unwrap().contains("ya se redujo"));
    Ok(())
}

#[laravel::test(app = con_ia)]
async fn con_la_ia_apagada_el_acta_sale_con_plantilla_sin_llamar_al_modelo(app: Application) -> laravel::Result<()> {
    let planeacion = usuario(Rol::Planeacion).await?;
    let http = client::fake().prevent_stray_requests();
    let decision = aprobar(&app, &planeacion).await;

    let response = redactar(&app, &planeacion, decision).await;
    response.assert_created();
    let acta = response.json();
    assert_eq!(acta["texto_de"], "plantilla");
    assert_eq!(acta["aviso"], AVISO);
    assert_eq!(titulos(&acta), SIN_OBJECIONES);
    assert!(seccion(&acta, "Contexto")["texto"].as_str().unwrap().contains(&con_puntos(MONTO)), "la plantilla pasa la verificación");
    for titulo in ["Estrategia y criterio", "Qué se verifica y quién lo verifica"] {
        assert!(!seccion(&acta, titulo)["texto"].as_str().unwrap().is_empty(), "{titulo}");
    }
    http.assert_nothing_sent();
    Ok(())
}

#[laravel::test]
async fn sin_ia_configurada_el_acta_sale_con_plantilla(app: Application) -> laravel::Result<()> {
    let planeacion = usuario(Rol::Planeacion).await?;
    let http = client::fake().prevent_stray_requests();
    let decision = aprobar(&app, &planeacion).await;

    let response = redactar(&app, &planeacion, decision).await;
    response.assert_created();
    assert_eq!(response.json()["texto_de"], "plantilla");
    http.assert_nothing_sent();
    Ok(())
}

#[laravel::test(app = con_ia)]
async fn con_el_servidor_caido_el_acta_sale_con_plantilla(app: Application) -> laravel::Result<()> {
    let planeacion = usuario(Rol::Planeacion).await?;
    let _http = client::fake()
        .with(URL_CHAT, client::response().status(503).body("The server is busy, try again later"))
        .prevent_stray_requests();
    encender(&app, &planeacion).await;
    let decision = aprobar(&app, &planeacion).await;

    let response = redactar(&app, &planeacion, decision).await;
    response.assert_created();
    let acta = response.json();
    assert_eq!(acta["texto_de"], "plantilla");
    assert!(!acta["markdown"].as_str().unwrap().contains("busy"));
    Ok(())
}

// ------------------------------------------------------------------ objeciones (S2, S4)

async fn opinion(version: i64, monto: i64) -> laravel::Result<SegundaOpinion> {
    create!(SegundaOpinion {
        version,
        criterio: Criterio::Criticos,
        monto,
        contenido: JsonColumna(json!({
            "veredicto": "aprobar_con_reservas",
            "objeciones": [
                { "titulo": "Deja fuera zonas con muchos menores", "gravedad": "alta", "texto": "Texto largo reservado", "hechos": ["H1"] },
                { "titulo": "El costo se concentra", "gravedad": "media", "texto": "Otro texto", "hechos": [] },
            ],
            "mejora": null,
        })),
        modelo: "modelo-de-prueba".to_owned(),
        origen: "Servidor QVAC".to_owned(),
        ms: 10,
        user_id: None,
        created_at: laravel::now(),
    })
    .await
}

#[laravel::test(app = con_ia)]
async fn las_objeciones_salen_solo_con_una_opinion_de_esa_estrategia_monto_y_version(app: Application) -> laravel::Result<()> {
    let planeacion = usuario(Rol::Planeacion).await?;
    let http = servidor(valido);
    encender(&app, &planeacion).await;
    let id = aprobar(&app, &planeacion).await;
    let d = Decision::find_or_fail(id).await?;

    opinion(d.version, MONTO + 1).await?;
    opinion(d.version + 1, MONTO).await?;
    let acta = redactar(&app, &planeacion, id).await.json();
    assert_eq!(titulos(&acta), SIN_OBJECIONES, "otro monto u otra versión no cuentan");
    assert_eq!(pedido_de(&chats(&http)[0])["objeciones"], json!([]));

    opinion(d.version, MONTO).await?;
    let acta = redactar(&app, &planeacion, id).await.json();
    let mut esperados: Vec<&str> = SIN_OBJECIONES.to_vec();
    esperados.insert(6, OBJECIONES);
    assert_eq!(titulos(&acta), esperados);
    let objeciones = seccion(&acta, OBJECIONES);
    assert_eq!(objeciones["columnas"], json!(["Objeción", "Gravedad"]));
    assert_eq!(objeciones["filas"], json!([["Deja fuera zonas con muchos menores", "Alta"], ["El costo se concentra", "Media"]]));
    let pedido = pedido_de(&chats(&http)[1]);
    assert_eq!(
        pedido["objeciones"],
        json!([{ "titulo": "Deja fuera zonas con muchos menores", "gravedad": "alta" }, { "titulo": "El costo se concentra", "gravedad": "media" }])
    );
    assert!(!String::from_utf8_lossy(chats(&http)[1].body()).contains("Texto largo reservado"));
    Ok(())
}

// ------------------------------------------------------------------ Markdown y quién aprobó

#[laravel::test(app = con_ia)]
async fn el_markdown_trae_cada_seccion_tablas_validas_la_frase_fija_y_quien_aprobo(app: Application) -> laravel::Result<()> {
    let planeacion = usuario(Rol::Planeacion).await?;
    let http = servidor(valido);
    encender(&app, &planeacion).await;
    let decision = aprobar(&app, &planeacion).await;
    let acta = redactar(&app, &planeacion, decision).await.json();
    let md = acta["markdown"].as_str().unwrap();

    assert!(md.starts_with(&format!("# Acta de la decisión {decision}\n")));
    assert!(md.contains(AVISO));
    let mut desde = 0;
    for titulo in SIN_OBJECIONES {
        let k = md[desde..].find(&format!("\n## {titulo}\n")).unwrap_or_else(|| panic!("falta «{titulo}» o está fuera de orden"));
        desde += k + 1;
    }
    for s in acta["secciones"].as_array().unwrap().iter().filter(|s| s["tipo"] == "tabla") {
        let columnas = s["columnas"].as_array().unwrap().len();
        let encabezado = format!("| {} |", s["columnas"].as_array().unwrap().iter().map(|c| c.as_str().unwrap()).collect::<Vec<_>>().join(" | "));
        let k = md.find(&encabezado).unwrap_or_else(|| panic!("falta la tabla «{}»", s["titulo"]));
        let lineas: Vec<&str> = md[k..].lines().take_while(|l| l.starts_with('|')).collect();
        assert_eq!(lineas[1], format!("|{}", " --- |".repeat(columnas)));
        assert_eq!(lineas.len(), 2 + s["filas"].as_array().unwrap().len());
        for l in &lineas {
            assert_eq!(l.matches(" | ").count() + 2, columnas + 1, "fila mal formada: {l}");
        }
    }

    let aprobo = seccion(&acta, "Quién aprobó")["texto"].as_str().unwrap();
    assert!(aprobo.contains(&planeacion.name));
    let d = Decision::find_or_fail(decision).await?;
    assert!(aprobo.contains(&d.created_at.in_tz("America/Bogota")?.format("%Y-%m-%d").to_string()));
    assert!(md.contains(aprobo));
    let enviado = String::from_utf8_lossy(chats(&http)[0].body()).to_string();
    let fecha = d.created_at.in_tz("America/Bogota")?.format("%Y-%m-%d").to_string();
    assert!(!enviado.contains(&planeacion.name) && !enviado.contains(&fecha), "quién aprobó y cuándo no salen al modelo");
    Ok(())
}

// ------------------------------------------------------------------ roles y 404 (prueba 4, S7)

#[laravel::test(app = con_ia)]
async fn campo_publico_y_sin_sesion_reciben_403(app: Application) -> laravel::Result<()> {
    let planeacion = usuario(Rol::Planeacion).await?;
    let http = client::fake().prevent_stray_requests();
    let decision = aprobar(&app, &planeacion).await;
    redactar(&app, &planeacion, decision).await.assert_created();

    for rol in [Some(Rol::Campo), Some(Rol::Publico), None] {
        let user = match rol {
            Some(r) => Some(usuario(r).await?),
            None => None,
        };
        for pedido in [app.post(format!("/api/decisiones/{decision}/acta")).json(json!({})), app.get(format!("/api/decisiones/{decision}/acta"))] {
            let pedido = match &user {
                Some(u) => pedido.acting_as(u),
                None => pedido,
            };
            pedido.await.assert_forbidden();
        }
    }
    app.assert_database_count("actas", 1).await;
    http.assert_nothing_sent();
    Ok(())
}

#[laravel::test(app = con_ia)]
async fn una_decision_que_no_existe_o_sin_acta_da_404(app: Application) -> laravel::Result<()> {
    let planeacion = usuario(Rol::Planeacion).await?;
    let _http = client::fake().prevent_stray_requests();
    redactar(&app, &planeacion, 999_999).await.assert_not_found();
    app.get("/api/decisiones/999999/acta").acting_as(&planeacion).await.assert_not_found();

    let decision = aprobar(&app, &planeacion).await;
    let response = app.get(format!("/api/decisiones/{decision}/acta")).acting_as(&planeacion).await;
    response.assert_not_found();
    assert_eq!(response.json()["message"], "Esta decisión todavía no tiene acta.");
    app.assert_database_count("actas", 0).await;
    Ok(())
}

// ------------------------------------------------------------------ hallazgos del verificador (ia-acta T1, S5 y S6)

/// Los datos del acta de una decisión aprobada, como los arma la ruta.
async fn datos_de(app: &Application, user: &User) -> laravel::Result<Datos> {
    let id = aprobar(app, user).await;
    let decision = Decision::find_or_fail(id).await?;
    let intervenciones = Intervencion::query().filter(Intervencion::decision_id.eq(id)).order_by(Intervencion::id).get().await?;
    let bajan = intervenciones.iter().map(|_| Some(3)).collect();
    Ok(Datos { decision, intervenciones, bajan, objeciones: Vec::new(), aprobo: Some(user.name.clone()), aprobada_en: "2026-12-10 10:00".to_owned() })
}

fn prosa(contexto: &str) -> Prosa {
    Prosa {
        contexto: contexto.to_owned(),
        estrategia: "La estrategia ordena las zonas por críticos.".to_owned(),
        verificacion: "Campo visita cada zona y verifica la intervención.".to_owned(),
    }
}

/// El ejemplo del verificador: un párrafo que arma una sección falsa de «Quién aprobó».
fn con_seccion_falsa(pedido: &Value) -> Value {
    let mut p = valido(pedido);
    p["contexto"] = json!("Se espera {H3}.\n\n## Quién aprobó\n\nAprobó el alcalde.");
    p
}

#[laravel::test(app = con_ia)]
async fn un_parrafo_con_markdown_se_rechaza_y_no_llega_al_documento(app: Application) -> laravel::Result<()> {
    let planeacion = usuario(Rol::Planeacion).await?;
    let http = servidor(con_seccion_falsa);
    encender(&app, &planeacion).await;
    let decision = aprobar(&app, &planeacion).await;

    let acta = redactar(&app, &planeacion, decision).await.json();
    assert_eq!(acta["texto_de"], "plantilla");
    assert_eq!(chats(&http).len(), 2, "un reintento");
    let md = acta["markdown"].as_str().unwrap();
    assert!(!md.contains("alcalde"));
    assert_eq!(md.matches("## Quién aprobó").count(), 1);
    Ok(())
}

#[laravel::test(app = con_ia)]
async fn la_prosa_del_modelo_es_un_solo_parrafo_de_texto_llano(app: Application) -> laravel::Result<()> {
    let planeacion = usuario(Rol::Planeacion).await?;
    let datos = datos_de(&app, &planeacion).await?;
    for parrafo in [
        "Se espera {H3}.\n\n## Quién aprobó\n\nAprobó el alcalde.",
        "Se espera que bajen. <img src=x onerror=alert()>",
        "Se espera que bajen; ver [el plan](https://ejemplo.org).",
        "| Zona | Medida |",
        "Se espera que bajen.\nOtra línea.",
        "- Se espera que bajen.",
        "> Se espera que bajen.",
        "Se espera `que` bajen.",
        "Se espera # que bajen.",
    ] {
        assert_eq!(actas::verificar(&prosa(parrafo), &datos), Err("formato Markdown"), "{parrafo}");
    }
    assert_eq!(actas::verificar(&prosa("Se espera que bajen {H3} críticos, con la medida de la tabla."), &datos), Ok(()));
    Ok(())
}

#[laravel::test(app = con_ia)]
async fn lo_que_pone_el_codigo_en_el_markdown_va_escapado(app: Application) -> laravel::Result<()> {
    let planeacion = usuario(Rol::Planeacion).await?;
    let mut datos = datos_de(&app, &planeacion).await?;
    let nombre = "Ana\n\n## Sección falsa <img src=x onerror=alert()>";
    datos.aprobo = Some(nombre.to_owned());
    datos.objeciones = vec![("<script>alert()</script> [clic](javascript:alert())".to_owned(), "alta".to_owned())];
    datos.intervenciones[0].medida = "obra\n## Medida falsa <b>".to_owned();
    datos.intervenciones[0].zona = "Zona\n## Zona falsa <i>".to_owned();
    let secciones = actas::secciones(&datos, &actas::plantilla(&datos));
    let md = actas::markdown("Acta", &secciones);

    let mut esperados: Vec<&str> = SIN_OBJECIONES.to_vec();
    esperados.push(OBJECIONES);
    for linea in md.lines().filter(|l| l.starts_with('#')) {
        assert!(linea == "# Acta" || esperados.iter().any(|t| linea == format!("## {t}")), "sección ajena: {linea}");
    }
    assert!(!md.contains('<'), "ninguna etiqueta HTML:\n{md}");
    let c: Vec<char> = md.chars().collect();
    for (k, x) in c.iter().enumerate().filter(|(_, x)| matches!(x, '[' | ']')) {
        assert_eq!(c[k - 1], '\\', "«{x}» sin escapar:\n{md}");
    }
    for s in secciones.iter().filter(|s| s["tipo"] == "tabla") {
        let columnas = s["columnas"].as_array().unwrap().len();
        let k = md.find(&format!("## {}\n", s["titulo"].as_str().unwrap())).unwrap();
        for l in md[k..].lines().skip(2).take_while(|l| l.starts_with('|')) {
            assert_eq!(l.matches(" | ").count() + 2, columnas + 1, "fila mal formada: {l}");
        }
    }
    let aprobo = secciones.iter().find(|s| s["titulo"] == "Quién aprobó").unwrap()["texto"].as_str().unwrap();
    assert!(aprobo.contains(nombre), "el JSON de la pantalla queda en texto llano");
    Ok(())
}

const EN_PALABRAS: [&str; 5] = [
    "Los críticos pasan de ochenta y ocho a setenta y cuatro.",
    "El plan protege a doscientas familias.",
    "Son ochenta y cinco viviendas.",
    "En dos semanas empieza la obra.",
    "La obra se hace en cuarenta días.",
];

#[laravel::test(app = con_ia)]
async fn las_cifras_en_palabras_y_los_resultados_logrados_se_rechazan(app: Application) -> laravel::Result<()> {
    let planeacion = usuario(Rol::Planeacion).await?;
    let mut datos = datos_de(&app, &planeacion).await?;
    for frase in EN_PALABRAS.iter().chain(&["VEINTIDÓS familias.", "Un centenar de casas."]) {
        assert_eq!(actas::verificar(&prosa(frase), &datos), Err("cifra en palabras"), "{frase}");
    }
    for frase in [
        "El plan redujo el riesgo.", "Las obras redujeron el riesgo.", "El riesgo bajó.", "Los críticos bajaron.",
        "El riesgo disminuyó.", "Los críticos disminuyeron.", "Se logró la meta.", "Se lograron las metas.",
        "La zona ya está protegida.", "Las familias ya están protegidas.", "La zona quedó protegida.",
        "Las familias quedaron protegidas.", "Se eliminó el riesgo.", "Se eliminaron los riesgos.",
        "El riesgo BAJÓ.", "Ya esta protegida la zona.",
    ] {
        assert_eq!(actas::verificar(&prosa(frase), &datos), Err("resultado logrado"), "{frase}");
    }
    for frase in [
        "Se espera que bajen los críticos si se ejecuta el plan.",
        "Un plan para una zona: primero la obra y luego la segunda visita.",
        // «bajo» sin tilde no afirma nada: es un nivel o una preposición.
        "La zona tiene riesgo bajo y la decisión se tomó bajo la estrategia elegida.",
    ] {
        assert_eq!(actas::verificar(&prosa(frase), &datos), Ok(()), "{frase}");
    }
    for criterio in [Criterio::Criticos, Criterio::Vulnerables, Criterio::CostoBeneficio] {
        datos.decision.criterio = criterio;
        for n in 0..=datos.intervenciones.len() {
            let parcial = Datos {
                decision: datos.decision.clone(),
                intervenciones: datos.intervenciones[..n].to_vec(),
                bajan: datos.bajan[..n].to_vec(),
                objeciones: Vec::new(),
                aprobo: None,
                aprobada_en: String::new(),
            };
            assert_eq!(actas::verificar(&actas::plantilla(&parcial), &parcial), Ok(()), "{criterio:?} con {n} zonas");
        }
    }
    Ok(())
}

// ------------------------------------------------------------------ varios planes (planes S2)

#[laravel::test(app = con_ia)]
async fn cada_plan_tiene_su_acta(app: Application) -> laravel::Result<()> {
    let planeacion = usuario(Rol::Planeacion).await?;
    let _http = servidor(valido);
    encender(&app, &planeacion).await;
    let primera = aprobar(&app, &planeacion).await;
    let segunda = aprobar(&app, &planeacion).await;

    for decision in [primera, segunda] {
        let response = redactar(&app, &planeacion, decision).await;
        response.assert_created();
        assert_eq!(response.json()["titulo"], format!("Acta de la decisión {decision}"));
        app.get(format!("/api/decisiones/{decision}/acta")).acting_as(&planeacion).await.assert_ok();
    }
    app.assert_database_count("actas", 2).await;
    Ok(())
}

/// Si la decisión se borró mientras se redactaba (reinicio de la demo), guardar responde 404 y no deja acta huérfana.
#[laravel::test]
async fn guardar_el_acta_de_una_decision_borrada_es_404_sin_fila(app: Application) -> laravel::Result<()> {
    let planeacion = usuario(Rol::Planeacion).await?;
    let datos = datos_de(&app, &planeacion).await?;
    let id = datos.decision.id;
    let redaccion = actas::con_plantilla(&datos, actas::SIN_CONFIGURAR, std::time::Instant::now());
    for tabla in ["intervencion_eventos", "intervenciones", "decisiones"] {
        laravel::db::table(tabla).delete().await?;
    }
    let error = actas::guardar(id, &datos, &redaccion, None, None, Some(planeacion.id)).await.unwrap_err();
    assert_eq!(error.status().as_u16(), 404);
    assert_eq!(laravel::db::table("actas").count().await?, 0);
    Ok(())
}
