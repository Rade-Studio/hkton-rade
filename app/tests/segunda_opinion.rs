//! Segunda opinión con IA (S5 a S14): interruptor, consulta con herramientas contra un servidor
//! de IA falso, verificación de hechos, registro y privacidad. Nunca se llama al servidor real.

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

use app::models::{Rol, User};
use app::services::panel::Panel;
use app::services::segunda_opinion::herramientas::{self, Contexto, Hecho, Hechos};
use app::services::segunda_opinion::{leer_json, verificar};
use app::models::Criterio;
use laravel::http::client;
use laravel::testing::TestRequest;
use laravel::testing::prelude::*;
use riesgo::Pesos;
use serde_json::Value;

const CLAVE: &str = "CLAVE-SECRETA-DE-PRUEBA-9f3a";
const URL_CHAT: &str = "ia.prueba/v1/chat/completions";
const MONTO: i64 = 45_000_000;

fn con_ia() -> Application {
    app::testing::configure()
        .with_envs([
            ("QVAC_URL", "https://ia.prueba/v1"),
            ("QVAC_API_KEY", CLAVE),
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

async fn pedir(app: &Application, user: &User) -> laravel::testing::TestResponse {
    app.post("/api/segunda-opinion")
        .acting_as(user)
        .json(json!({ "monto": MONTO, "criterio": "criticos" }))
        .await
}

fn llamada(id: &str, nombre: &str, argumentos: Value) -> Value {
    json!({ "id": id, "type": "function", "function": { "name": nombre, "arguments": argumentos.to_string() } })
}

fn con_herramientas(llamadas: Vec<Value>) -> Value {
    json!({ "choices": [{
        "finish_reason": "tool_calls",
        "message": { "role": "assistant", "content": null, "reasoning_content": "Pienso cuál pedir.", "tool_calls": llamadas },
    }] })
}

fn final_con(contenido: &str) -> Value {
    json!({ "choices": [{
        "finish_reason": "stop",
        "message": { "role": "assistant", "content": contenido, "reasoning_content": "Razonamiento aparte." },
    }] })
}

/// Primera respuesta: dos herramientas a la vez (como en el Log L5).
fn dos_herramientas() -> Value {
    con_herramientas(vec![
        llamada("c1", "comparar_estrategias", json!({ "monto": MONTO })),
        llamada("c2", "robustez_de_zonas", json!({ "zonas": ["ZD-01"] })),
    ])
}

fn opinion(objeciones: Value, mejora: Value) -> String {
    json!({ "veredicto": "aprobar_con_reservas", "objeciones": objeciones, "mejora": mejora }).to_string()
}

/// Hechos que dan las dos herramientas de [`dos_herramientas`], para saber qué id tiene cada uno.
fn hechos_esperados(app_motor: &Panel) -> Vec<Hecho> {
    let actual = app_motor.actual();
    let motor = actual.motor().unwrap();
    let vista = actual.vista(Rol::Planeacion);
    let ctx = Contexto::new(motor, vista, Default::default(), MONTO, Criterio::Criticos);
    let mut hechos = Hechos::default();
    herramientas::ejecutar(&ctx, "comparar_estrategias", &json!({ "monto": MONTO }), &mut hechos);
    herramientas::ejecutar(&ctx, "robustez_de_zonas", &json!({ "zonas": ["ZD-01"] }), &mut hechos);
    hechos.lista().to_vec()
}

fn id_de(hechos: &[Hecho], texto: &str) -> String {
    hechos
        .iter()
        .find(|h| h.texto == texto)
        .unwrap_or_else(|| panic!("no hay hecho «{texto}»"))
        .id
        .clone()
}

fn criticos_del_motor(zona: &str) -> usize {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../docs/sample_datos_reto_prevencion");
    let (_, _, resultados) = riesgo::calcular(&dir, &Pesos::default()).unwrap();
    resultados.iter().filter(|r| r.id_zona == zona && r.nivel == "critico").count()
}

fn chats(http: &client::HttpFake) -> Vec<client::Request> {
    http.sent().into_iter().filter(|r| r.url().contains("/chat/completions")).collect()
}

// ------------------------------------------------------------------ camino feliz (S9, S13, S14)

#[laravel::test(app = con_ia)]
async fn la_segunda_opinion_cumple_el_contrato_con_cifras_del_motor(app: Application) -> laravel::Result<()> {
    let planeacion = usuario(Rol::Planeacion).await?;
    let panel = laravel::resolve::<Panel>().await?;
    let esperados = hechos_esperados(&panel);
    let criticos = id_de(&esperados, "Críticos de ZD-01");
    let firmes = id_de(&esperados, "Críticos firmes de ZD-01");
    let gasto = id_de(&esperados, "Gasto con «Más críticos primero»");
    let texto = format!("De los {{{criticos}}} críticos de ZD-01, solo {{{firmes}}} son firmes.");
    let final_ = opinion(
        json!([
            { "titulo": "Críticos poco firmes en ZD-01", "gravedad": "media", "texto": texto, "hechos": [criticos, firmes] },
            { "titulo": "Otra", "gravedad": "alta", "texto": format!("ZD-01 pesa {{{criticos}}} y {{{criticos}}}."), "hechos": [] },
        ]),
        json!({ "titulo": "Revisar el gasto", "texto": format!("Se gastan {{{gasto}}} miles de pesos."), "hechos": [gasto] }),
    );
    let http = client::fake()
        .with(URL_CHAT, client::sequence().push(dos_herramientas()).push(final_con(&final_)))
        .prevent_stray_requests();
    encender(&app, &planeacion).await;

    let response = pedir(&app, &planeacion).await;
    response.assert_ok();
    let cuerpo: Value = response.json();

    assert_eq!(cuerpo["veredicto"], "aprobar_con_reservas");
    assert_eq!(cuerpo["consultas"], json!(["comparar_estrategias", "robustez_de_zonas"]));
    assert_eq!(cuerpo["descartadas"], 0);
    assert_eq!(cuerpo["modelo"], "modelo-de-prueba");
    assert_eq!(cuerpo["origen"], "Servidor del reto");
    assert!(cuerpo["ms"].as_i64().unwrap() >= 0);
    assert!(cuerpo["id"].as_u64().is_some());

    let objeciones = cuerpo["objeciones"].as_array().unwrap();
    assert_eq!(objeciones.len(), 2);
    assert_eq!(objeciones[0]["gravedad"], "alta", "ordenadas por gravedad");
    let valor_criticos = criticos_del_motor("ZD-01").to_string();
    let primera = &objeciones[1];
    assert_eq!(primera["hechos"], json!([criticos, firmes]));
    assert!(primera["texto"].as_str().unwrap().starts_with(&format!("De los {valor_criticos} críticos de ZD-01")));
    assert!(!primera["texto"].as_str().unwrap().contains('{'));
    assert_eq!(cuerpo["mejora"]["hechos"], json!([gasto]));

    let citados: Vec<&str> = cuerpo["hechos"].as_array().unwrap().iter().map(|h| h["id"].as_str().unwrap()).collect();
    assert_eq!(citados.len(), 3, "solo los citados, sin repetir: {citados:?}");
    let h = cuerpo["hechos"].as_array().unwrap().iter().find(|h| h["id"] == criticos.as_str()).unwrap();
    assert_eq!(h["valor"], valor_criticos.as_str(), "la cifra sale del motor");
    assert_eq!(h["texto"], "Críticos de ZD-01");
    assert_eq!(h["herramienta"], "robustez_de_zonas");

    // El modelo recibe la segunda ronda con los resultados y sin su razonamiento.
    let enviados = chats(&http);
    assert_eq!(enviados.len(), 2);
    let segunda = enviados[1].data();
    let mensajes = segunda["messages"].as_array().unwrap();
    let herramientas: Vec<&Value> = mensajes.iter().filter(|m| m["role"] == "tool").collect();
    assert_eq!(herramientas.len(), 2);
    assert_eq!(herramientas[0]["tool_call_id"], "c1");
    assert_eq!(herramientas[1]["tool_call_id"], "c2");
    assert!(!enviados[1].body().windows(17).any(|w| w == b"reasoning_content"));
    assert!(segunda["max_tokens"].as_i64().unwrap() >= 1000);
    assert_eq!(segunda["temperature"], 0.2);
    assert!(mensajes[0]["content"].as_str().unwrap().chars().count() < 2200);
    assert_eq!(segunda["model"], "modelo-de-prueba");

    // S13: se guarda con sus campos.
    app.assert_database_count("segundas_opiniones", 1).await;
    app.assert_database_has(
        "segundas_opiniones",
        json!({
            "id": cuerpo["id"],
            "criterio": "criticos",
            "monto": MONTO,
            "modelo": "modelo-de-prueba",
            "origen": "Servidor del reto",
            "user_id": planeacion.id,
        }),
    )
    .await;
    let guardada = app::models::SegundaOpinion::query().first().await?.unwrap();
    assert_eq!(guardada.version, panel.actual().v);
    assert_eq!(guardada.contenido.0["veredicto"], "aprobar_con_reservas");
    assert_eq!(guardada.ms, cuerpo["ms"].as_i64().unwrap());

    // plan-amplio S5: se agregan campos y siguen todos los de S14.
    for campo in ["id", "veredicto", "objeciones", "mejora", "hechos", "consultas", "descartadas", "modelo", "origen", "ms"] {
        assert!(cuerpo.get(campo).is_some(), "falta «{campo}»");
    }
    for o in objeciones {
        for campo in ["titulo", "gravedad", "texto", "hechos", "partes"] {
            assert!(o.get(campo).is_some(), "falta «{campo}» en {o}");
        }
        assert_eq!(unir(&o["partes"]), o["texto"].as_str().unwrap());
    }
    assert_eq!(unir(&cuerpo["mejora"]["partes"]), cuerpo["mejora"]["texto"].as_str().unwrap());
    assert!(cuerpo["mejora"]["titulo"].is_string(), "los títulos siguen siendo texto llano");
    assert_eq!(
        primera["partes"],
        json!([
            { "t": "De los " },
            { "h": criticos, "v": valor_criticos },
            { "t": " críticos de ZD-01, solo " },
            { "h": firmes, "v": cuerpo["hechos"].as_array().unwrap().iter().find(|h| h["id"] == firmes.as_str()).unwrap()["valor"] },
            { "t": " son firmes." },
        ])
    );
    for h in cuerpo["hechos"].as_array().unwrap() {
        for campo in ["id", "texto", "valor", "unidad", "herramienta", "tipo", "sujeto", "medida"] {
            assert!(h.get(campo).is_some(), "falta «{campo}» en {h}");
        }
    }
    assert_eq!(h["tipo"], "zona");
    assert_eq!(h["sujeto"], "ZD-01");
    assert_eq!(h["medida"], "Críticos");
    assert_eq!(h["unidad"], "inmuebles");
    // Lo guardado lleva los mismos campos nuevos que la respuesta.
    let mut sin_id = cuerpo.clone();
    sin_id.as_object_mut().unwrap().remove("id");
    assert_eq!(guardada.contenido.0, sin_id);
    assert_eq!(guardada.contenido.0["objeciones"][1]["partes"], primera["partes"]);
    assert_eq!(guardada.contenido.0["hechos"][0]["tipo"], cuerpo["hechos"][0]["tipo"]);

    // S6: al modelo le llegan los hechos con la forma de siempre, sin los campos nuevos.
    for r in herramientas.iter() {
        let contenido: Value = serde_json::from_str(r["content"].as_str().unwrap()).unwrap();
        for h in contenido["hechos"].as_array().unwrap() {
            let claves: Vec<&String> = h.as_object().unwrap().keys().collect();
            assert_eq!(claves, vec!["id", "descripcion", "valor", "unidad"], "{h}");
        }
    }
    Ok(())
}

/// Une los `t` y los `v` de `partes` en orden: debe dar exactamente el `texto`.
fn unir(partes: &Value) -> String {
    partes
        .as_array()
        .unwrap_or_else(|| panic!("sin partes: {partes}"))
        .iter()
        .map(|p| p.get("t").or_else(|| p.get("v")).and_then(Value::as_str).unwrap_or_else(|| panic!("parte inválida: {p}")))
        .collect()
}

// ------------------------------------------------------------------ privacidad (S8) y la clave (S5)

#[laravel::test(app = con_ia)]
async fn al_servidor_de_ia_solo_salen_agregados_por_zona_y_la_clave_va_en_authorization(app: Application) -> laravel::Result<()> {
    let planeacion = usuario(Rol::Planeacion).await?;
    // Una decisión con nota, para que haya intervenciones y una nota que no debe salir.
    app.post("/api/decisiones")
        .acting_as(&planeacion)
        .json(json!({ "monto": MONTO, "criterio": "criticos", "nota": "Nota privada de Planeación" }))
        .await
        .assert_created();

    let todas = vec![
        llamada("a", "comparar_estrategias", json!({ "monto": MONTO })),
        llamada("b", "robustez_de_zonas", json!({ "zonas": ["ZD-01", "ZI-05"] })),
        llamada("c", "calidad_de_datos", json!({ "zonas": [] })),
        llamada("d", "condicion_de_hoy", json!({})),
        llamada("e", "siguiente_zona", json!({ "monto": MONTO, "criterio": "vulnerables" })),
        llamada("f", "intervenciones_actuales", json!({})),
    ];
    let http = client::fake()
        .with(
            URL_CHAT,
            client::sequence()
                .push(con_herramientas(todas))
                .push(final_con(&opinion(json!([]), Value::Null))),
        )
        .prevent_stray_requests();
    encender(&app, &planeacion).await;
    pedir(&app, &planeacion).await.assert_ok();

    let enviados = chats(&http);
    assert_eq!(enviados.len(), 2);
    let raiz = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../docs/sample_datos_reto_prevencion");
    let columna = |archivo: &str, nombre: &str| -> Vec<String> {
        let csv = std::fs::read_to_string(raiz.join(archivo)).unwrap();
        let mut lineas = csv.lines();
        let k = lineas.next().unwrap().split(',').position(|c| c == nombre).unwrap();
        lineas.filter_map(|l| l.split(',').nth(k)).filter(|v| v.len() > 4).map(str::to_owned).collect()
    };
    let telefonos = columna("hogares.csv", "telefono_enmascarado");
    let direcciones = columna("inmuebles.csv", "direccion_aprox");
    assert!(!telefonos.is_empty() && !direcciones.is_empty());

    for request in &enviados {
        assert!(request.has_header("authorization", &format!("Bearer {CLAVE}")));
        let cuerpo = String::from_utf8_lossy(request.body()).into_owned();
        assert!(!cuerpo.contains(CLAVE), "la clave solo va en el encabezado");
        for prohibido in [
            "INM-",
            "HOG-",
            "\"id_inmueble\"",
            "\"id_hogar\"",
            "telefono",
            "direccion",
            "jefe_hogar",
            "acepta_notificaciones",
            "canal_contacto",
            "observaciones",
            "Nota privada de Planeación",
            "@",
        ] {
            assert!(!cuerpo.contains(prohibido), "salió «{prohibido}» al servidor de IA");
        }
        for t in &telefonos {
            assert!(!cuerpo.contains(t.as_str()), "salió un teléfono");
        }
        for d in &direcciones {
            assert!(!cuerpo.contains(d.as_str()), "salió una dirección: {d}");
        }
        // plan-amplio S6: los campos nuevos de la respuesta no viajan al servidor de IA.
        for nuevo in ["sujeto", "partes", "\\\"tipo\\\"", "\\\"medida\\\""] {
            assert!(!cuerpo.contains(nuevo), "salió «{nuevo}» al servidor de IA");
        }
    }
    // Las seis herramientas respondieron con hechos.
    let mensajes = enviados[1].data()["messages"].as_array().unwrap().clone();
    let respuestas: Vec<&Value> = mensajes.iter().filter(|m| m["role"] == "tool").collect();
    assert_eq!(respuestas.len(), 6);
    for r in respuestas {
        let contenido: Value = serde_json::from_str(r["content"].as_str().unwrap()).unwrap();
        assert!(!contenido["hechos"].as_array().unwrap().is_empty(), "{contenido}");
    }
    Ok(())
}

#[laravel::test(app = con_ia)]
async fn un_error_del_servidor_de_ia_no_devuelve_la_clave(app: Application) -> laravel::Result<()> {
    let planeacion = usuario(Rol::Planeacion).await?;
    let http = client::fake()
        .with(
            URL_CHAT,
            client::response().status(401).json(json!({ "error": format!("token inválido: Bearer {CLAVE}") })),
        )
        .prevent_stray_requests();
    encender(&app, &planeacion).await;

    let response = pedir(&app, &planeacion).await;
    response.assert_status(503);
    let texto = response.text();
    assert!(!texto.contains(CLAVE), "{texto}");
    assert!(!response.json()["message"].as_str().unwrap().is_empty());
    assert_eq!(chats(&http).len(), 1, "un 401 no se reintenta");
    app.assert_database_count("segundas_opiniones", 0).await;
    Ok(())
}

// ------------------------------------------------------------------ interruptor y disponibilidad (S6, S7)

#[laravel::test(app = con_ia)]
async fn el_interruptor_empieza_apagado_y_se_guarda_en_la_base(app: Application) -> laravel::Result<()> {
    let planeacion = usuario(Rol::Planeacion).await?;
    let http = client::fake()
        .with("ia.prueba/v1/models", json!({ "data": [{ "id": "modelo-de-prueba" }] }))
        .prevent_stray_requests();

    let estado = app.get("/api/ia").acting_as(&planeacion).await;
    estado.assert_ok();
    assert_eq!(
        estado.json(),
        json!({
            "disponible": true, "encendida": false, "modelo": "modelo-de-prueba", "origen": "Servidor del reto",
            "capacidades": { "texto": true, "embeddings": false, "voz": false },
        })
    );

    let encendida = app.post("/api/ia").acting_as(&planeacion).json(json!({ "encendida": true })).await;
    encendida.assert_ok();
    assert_eq!(encendida.json()["encendida"], true);
    let otra = usuario(Rol::Planeacion).await?;
    assert_eq!(app.get("/api/ia").acting_as(&otra).await.json()["encendida"], true, "vale para toda la app");

    app.post("/api/ia").acting_as(&planeacion).json(json!({ "encendida": false })).await.assert_ok();
    assert_eq!(app.get("/api/ia").acting_as(&planeacion).await.json()["encendida"], false);
    assert!(chats(&http).is_empty());
    Ok(())
}

#[laravel::test(app = con_ia)]
async fn con_la_ia_apagada_la_segunda_opinion_da_422_sin_llamar_a_nadie(app: Application) -> laravel::Result<()> {
    let planeacion = usuario(Rol::Planeacion).await?;
    let http = client::fake().prevent_stray_requests();

    let response = pedir(&app, &planeacion).await;
    response.assert_status(422);
    assert_eq!(response.json()["errors"]["ia"][0], "La IA está apagada. Enciéndela para pedir una segunda opinión.");
    http.assert_nothing_sent();
    app.assert_database_count("segundas_opiniones", 0).await;
    Ok(())
}

#[laravel::test]
async fn sin_configurar_la_ia_no_esta_disponible_y_no_se_llama_a_nadie(app: Application) -> laravel::Result<()> {
    let planeacion = usuario(Rol::Planeacion).await?;
    let http = client::fake().prevent_stray_requests();

    let estado = app.get("/api/ia").acting_as(&planeacion).await;
    estado.assert_ok();
    assert_eq!(
        estado.json(),
        json!({
            "disponible": false, "encendida": false, "modelo": null, "origen": "Servidor del reto",
            "capacidades": { "texto": false, "embeddings": false, "voz": false },
        })
    );
    let encender = app.post("/api/ia").acting_as(&planeacion).json(json!({ "encendida": true })).await;
    encender.assert_status(422);
    assert_eq!(
        encender.json()["errors"]["encendida"][0],
        "La IA no está disponible: falta configurar QVAC_URL y QVAC_API_KEY en el servidor."
    );
    let response = pedir(&app, &planeacion).await;
    response.assert_status(422);
    assert!(response.json()["errors"]["ia"][0].as_str().unwrap().contains("no está disponible"));

    http.assert_nothing_sent();
    app.assert_database_count("segundas_opiniones", 0).await;
    app.assert_database_count("ia_interruptor", 0).await;
    Ok(())
}

#[laravel::test(app = con_ia)]
async fn campo_publico_y_sin_sesion_reciben_403_en_las_tres_rutas(app: Application) -> laravel::Result<()> {
    let campo = usuario(Rol::Campo).await?;
    let publico = usuario(Rol::Publico).await?;
    let http = client::fake().prevent_stray_requests();

    for user in [Some(&campo), Some(&publico), None] {
        let como = |r: TestRequest| match user {
            Some(u) => r.acting_as(u),
            None => r,
        };
        como(app.get("/api/ia")).await.assert_forbidden();
        como(app.post("/api/ia").json(json!({ "encendida": true }))).await.assert_forbidden();
        como(app.post("/api/segunda-opinion").json(json!({ "monto": MONTO, "criterio": "criticos" })))
            .await
            .assert_forbidden();
    }
    http.assert_nothing_sent();
    app.assert_database_count("ia_interruptor", 0).await;
    Ok(())
}

#[laravel::test(app = con_ia)]
async fn monto_o_criterio_invalidos_dan_422_como_en_estrategias(app: Application) -> laravel::Result<()> {
    let planeacion = usuario(Rol::Planeacion).await?;
    let http = client::fake().prevent_stray_requests();
    encender(&app, &planeacion).await;

    for (cuerpo, campo, mensaje) in [
        (json!({ "monto": 0, "criterio": "criticos" }), "monto", "Escribe un monto entre 1 y 2.000.000.000 miles de pesos."),
        (json!({ "criterio": "criticos" }), "monto", "Escribe un monto entre 1 y 2.000.000.000 miles de pesos."),
        (json!({ "monto": MONTO, "criterio": "barato" }), "criterio", "Elige una estrategia: criticos, vulnerables o costo_beneficio."),
    ] {
        let response = app.post("/api/segunda-opinion").acting_as(&planeacion).json(cuerpo.clone()).await;
        response.assert_status(422);
        assert_eq!(response.json()["errors"][campo][0], mensaje, "{cuerpo}");
    }
    http.assert_nothing_sent();
    Ok(())
}

// ------------------------------------------------------------------ verificación por código (S9)

#[laravel::test(app = con_ia)]
async fn una_objecion_que_cita_un_hecho_inexistente_se_descarta_y_se_cuenta(app: Application) -> laravel::Result<()> {
    let planeacion = usuario(Rol::Planeacion).await?;
    let final_ = opinion(
        json!([
            { "titulo": "Inventada", "gravedad": "alta", "texto": "Faltan {H99} viviendas.", "hechos": ["H99"] },
            { "titulo": "Con cifra suelta", "gravedad": "media", "texto": "Hay 14 críticos en {H2}.", "hechos": ["H2"] },
            // H2 es «Número de zonas que financia…», una cifra (antes H1, la lista de zonas, que ya no puede ir en una marca).
            { "titulo": "Válida", "gravedad": "baja", "texto": "La estrategia financia {H2} zonas.", "hechos": ["H2"] },
        ]),
        Value::Null,
    );
    let _http = client::fake()
        .with(URL_CHAT, client::sequence().push(dos_herramientas()).push(final_con(&final_)))
        .prevent_stray_requests();
    encender(&app, &planeacion).await;

    let response = pedir(&app, &planeacion).await;
    response.assert_ok();
    let cuerpo: Value = response.json();
    assert_eq!(cuerpo["descartadas"], 2);
    assert_eq!(cuerpo["objeciones"].as_array().unwrap().len(), 1);
    assert_eq!(cuerpo["objeciones"][0]["titulo"], "Válida");
    assert_eq!(cuerpo["mejora"], Value::Null);
    assert_eq!(cuerpo["hechos"].as_array().unwrap().len(), 1);
    assert_eq!(cuerpo["hechos"][0]["id"], "H2");
    Ok(())
}

fn hecho(id: &str, valor: &str) -> Hecho {
    Hecho {
        id: id.to_owned(),
        texto: format!("Hecho {id}"),
        valor: valor.to_owned(),
        unidad: "inmuebles".to_owned(),
        herramienta: "robustez_de_zonas".to_owned(),
        tipo: "general".to_owned(),
        sujeto: None,
        medida: format!("Hecho {id}"),
        numerico: true,
    }
}

/// Un hecho cuyo valor es texto (sí o no, una zona, una lista, un nivel, un estado).
fn hecho_texto(id: &str, valor: &str) -> Hecho {
    Hecho { numerico: false, ..hecho(id, valor) }
}

fn zonas_plan() -> Vec<String> {
    ["ZD-01", "ZI-05"].map(str::to_owned).to_vec()
}

fn objecion(texto: &str) -> Value {
    json!({ "veredicto": "revisar", "objeciones": [{ "titulo": "T", "gravedad": "alta", "texto": texto, "hechos": [] }], "mejora": null })
}

#[test]
fn la_verificacion_resiste_entradas_adversariales() {
    let hechos = vec![hecho("H1", "14"), hecho("H2", "5"), hecho("H3", "39.299.500")];
    let caso = |texto: &str| verificar(&objecion(texto), &hechos, &zonas_plan()).unwrap();

    let ok = caso("De los {H1} críticos de ZD-01, {H2} no son firmes.");
    assert_eq!(ok.descartadas, 0);
    assert_eq!(ok.objeciones[0].texto, "De los 14 críticos de ZD-01, 5 no son firmes.");
    assert_eq!(ok.objeciones[0].hechos, vec!["H1", "H2"]);

    // Hecho desconocido.
    assert_eq!(caso("Faltan {H9} viviendas.").descartadas, 1);
    // Número suelto.
    assert_eq!(caso("Quedan 3 zonas y {H1} críticos.").descartadas, 1);
    // Número pegado a una palabra.
    assert_eq!(caso("La zona ZD01 tiene {H1} críticos.").descartadas, 1);
    assert_eq!(caso("Unos {H1}x2 críticos.").descartadas, 1);
    assert_eq!(caso("Unos 2x{H1} críticos.").descartadas, 1);
    // Dígitos que no son ASCII y cifras en el título.
    assert_eq!(caso("Unos ٣ críticos y {H1}.").descartadas, 1);
    let titulo = json!({ "veredicto": "revisar", "objeciones": [{ "titulo": "5 zonas", "gravedad": "alta", "texto": "{H1}", "hechos": [] }], "mejora": null });
    assert_eq!(verificar(&titulo, &hechos, &zonas_plan()).unwrap().descartadas, 1);
    // Códigos de zona permitidos.
    let zonas = caso("ZD-01 y ZI-05 suman {H1} críticos.");
    assert_eq!(zonas.descartadas, 0);
    assert_eq!(zonas.objeciones[0].texto, "ZD-01 y ZI-05 suman 14 críticos.");
    // Una marca dos veces: dos reemplazos, un solo hecho.
    let doble = caso("{H1} aquí y {H1} allá.");
    assert_eq!(doble.objeciones[0].texto, "14 aquí y 14 allá.");
    assert_eq!(doble.hechos.len(), 1);
    // Una marca mal escrita deja sus dígitos fuera de una marca.
    assert_eq!(caso("Son {H1 } críticos.").descartadas, 1);
    // Un hecho declarado que no existe, aunque el texto no lo marque.
    let declarado = json!({ "veredicto": "revisar", "objeciones": [{ "titulo": "T", "gravedad": "alta", "texto": "Revisar {H1}.", "hechos": ["H7"] }], "mejora": null });
    assert_eq!(verificar(&declarado, &hechos, &zonas_plan()).unwrap().descartadas, 1);
    // Sin hechos citados no hay objeción que sostener.
    assert_eq!(caso("Esto no me convence.").descartadas, 1);
    // Sin hechos en la consulta, toda marca es desconocida.
    let vacia = verificar(&objecion("Son {H1}."), &[], &zonas_plan()).unwrap();
    assert_eq!((vacia.descartadas, vacia.objeciones.len(), vacia.hechos.len()), (1, 0, 0));
    // Solo los citados vuelven.
    assert_eq!(caso("Son {H3}.").hechos.iter().map(|h| h.id.as_str()).collect::<Vec<_>>(), vec!["H3"]);
}

#[test]
fn la_verificacion_ordena_limita_y_rechaza_respuestas_sin_forma() {
    let hechos = vec![hecho("H1", "14")];
    let cuatro = json!({
        "veredicto": "revisar",
        "objeciones": [
            { "titulo": "a", "gravedad": "baja", "texto": "{H1}", "hechos": ["H1"] },
            { "titulo": "b", "gravedad": "alta", "texto": "{H1}", "hechos": ["H1"] },
            { "titulo": "c", "gravedad": "media", "texto": "{H1}", "hechos": ["H1"] },
            { "titulo": "d", "gravedad": "alta", "texto": "{H1}", "hechos": ["H1"] },
        ],
        "mejora": { "titulo": "m", "texto": "Financiar {H1}.", "hechos": ["H1"] },
    });
    let v = verificar(&cuatro, &hechos, &zonas_plan()).unwrap();
    let titulos: Vec<&str> = v.objeciones.iter().map(|o| o.titulo.as_str()).collect();
    assert_eq!(titulos, vec!["b", "d", "c"]);
    assert_eq!(v.descartadas, 0, "las válidas de más se recortan sin contarse");
    assert_eq!(v.mejora.as_ref().unwrap().texto, "Financiar 14.");

    assert!(verificar(&json!({ "veredicto": "quizas", "objeciones": [] }), &hechos, &zonas_plan()).is_none());
    assert!(verificar(&json!("texto"), &hechos, &zonas_plan()).is_none());
    let sin_objeciones = verificar(&json!({ "veredicto": "aprobar", "objeciones": [], "mejora": null }), &hechos, &zonas_plan()).unwrap();
    assert!(sin_objeciones.objeciones.is_empty() && sin_objeciones.mejora.is_none());

    assert_eq!(leer_json("```json\n{\"a\": 1}\n```"), Some(json!({ "a": 1 })));
    assert_eq!(leer_json("Aquí va: {\"a\": 1} listo"), Some(json!({ "a": 1 })));
    assert_eq!(leer_json("no es json"), None);
}

// ------------------------------------------------------------------ reintentos y límites (S12)

#[laravel::test(app = con_ia)]
async fn cinco_503_dan_503_en_espanol_y_no_guardan_opinion(app: Application) -> laravel::Result<()> {
    let planeacion = usuario(Rol::Planeacion).await?;
    let http = client::fake()
        .with(URL_CHAT, client::response().status(503).body("The server is busy, try again later"))
        .prevent_stray_requests();
    encender(&app, &planeacion).await;

    let response = pedir(&app, &planeacion).await;
    response.assert_status(503);
    assert_eq!(
        response.json()["message"],
        "El servidor de IA está ocupado o no responde. Intenta de nuevo en unos minutos; puedes aprobar sin la segunda opinión."
    );
    assert_eq!(chats(&http).len(), 5);
    app.assert_database_count("segundas_opiniones", 0).await;
    Ok(())
}

#[laravel::test(app = con_ia)]
async fn un_503_y_luego_respuesta_da_la_opinion(app: Application) -> laravel::Result<()> {
    let planeacion = usuario(Rol::Planeacion).await?;
    let http = client::fake()
        .with(
            URL_CHAT,
            client::sequence()
                .push(client::response().status(503).body("The server is busy, try again later"))
                .push(dos_herramientas())
                .push(final_con(&opinion(json!([]), Value::Null))),
        )
        .prevent_stray_requests();
    encender(&app, &planeacion).await;

    pedir(&app, &planeacion).await.assert_ok();
    assert_eq!(chats(&http).len(), 3);
    app.assert_database_count("segundas_opiniones", 1).await;
    Ok(())
}

#[laravel::test(app = con_ia)]
async fn json_final_malformado_dos_veces_da_503(app: Application) -> laravel::Result<()> {
    let planeacion = usuario(Rol::Planeacion).await?;
    let http = client::fake()
        .with(
            URL_CHAT,
            client::sequence()
                .push(dos_herramientas())
                .push(final_con("Creo que la estrategia está bien."))
                .push(final_con("{\"veredicto\": \"aprobar\", \"objeciones\": [")),
        )
        .prevent_stray_requests();
    encender(&app, &planeacion).await;

    let response = pedir(&app, &planeacion).await;
    response.assert_status(503);
    assert_eq!(
        response.json()["message"],
        "El servidor de IA respondió algo que no se pudo leer. Intenta de nuevo; puedes aprobar sin la segunda opinión."
    );
    assert_eq!(chats(&http).len(), 3, "un solo reintento del JSON final");
    app.assert_database_count("segundas_opiniones", 0).await;
    Ok(())
}

#[laravel::test(app = con_ia)]
async fn un_json_malformado_y_luego_valido_da_la_opinion(app: Application) -> laravel::Result<()> {
    let planeacion = usuario(Rol::Planeacion).await?;
    let _http = client::fake()
        .with(
            URL_CHAT,
            client::sequence()
                .push(final_con("Sin JSON."))
                .push(final_con(&format!("```json\n{}\n```", opinion(json!([]), Value::Null)))),
        )
        .prevent_stray_requests();
    encender(&app, &planeacion).await;

    let response = pedir(&app, &planeacion).await;
    response.assert_ok();
    assert_eq!(response.json()["consultas"], json!([]));
    Ok(())
}

/// Un servidor que siempre pide `por_ronda` herramientas, salvo cuando la app ya no ofrece ninguna.
fn insistente(por_ronda: usize) -> (client::HttpFake, Arc<AtomicU32>) {
    let rondas = Arc::new(AtomicU32::new(0));
    let cuenta = rondas.clone();
    let http = client::fake()
        .with(URL_CHAT, move |request: &client::Request| {
            let cuerpo = request.data();
            if cuerpo["tool_choice"] == "none" || cuerpo.get("tools").is_none() {
                return final_con(&opinion(json!([]), Value::Null));
            }
            let n = cuenta.fetch_add(1, Ordering::Relaxed);
            con_herramientas(
                (0..por_ronda)
                    .map(|k| llamada(&format!("r{n}-{k}"), "condicion_de_hoy", json!({})))
                    .collect(),
            )
        })
        .prevent_stray_requests();
    (http, rondas)
}

#[laravel::test(app = con_ia)]
async fn la_consulta_para_a_las_seis_rondas(app: Application) -> laravel::Result<()> {
    let planeacion = usuario(Rol::Planeacion).await?;
    let (http, rondas) = insistente(1);
    encender(&app, &planeacion).await;

    let response = pedir(&app, &planeacion).await;
    response.assert_ok();
    assert_eq!(rondas.load(Ordering::Relaxed), 6);
    assert_eq!(chats(&http).len(), 7, "seis rondas y una respuesta final sin herramientas");
    assert_eq!(response.json()["consultas"].as_array().unwrap().len(), 6);
    Ok(())
}

#[laravel::test(app = con_ia)]
async fn la_consulta_para_a_las_doce_llamadas(app: Application) -> laravel::Result<()> {
    let planeacion = usuario(Rol::Planeacion).await?;
    let (http, _) = insistente(5);
    encender(&app, &planeacion).await;

    let response = pedir(&app, &planeacion).await;
    response.assert_ok();
    assert_eq!(response.json()["consultas"].as_array().unwrap().len(), 12);
    let ultima = chats(&http).last().unwrap().data();
    let mensajes = ultima["messages"].as_array().unwrap();
    let respondidas = mensajes.iter().filter(|m| m["role"] == "tool").count();
    assert_eq!(respondidas, 15, "toda llamada pedida recibe respuesta, aunque sea de límite");
    let limite = mensajes
        .iter()
        .filter(|m| m["role"] == "tool" && m["content"].as_str().unwrap().contains("límite"))
        .count();
    assert_eq!(limite, 3);
    assert_eq!(ultima["tool_choice"], "none");
    Ok(())
}

// ------------------------------------------------------------------ nunca bloquea aprobar (S6)

#[laravel::test(app = con_ia)]
async fn aprobar_funciona_con_la_ia_encendida_y_caida(app: Application) -> laravel::Result<()> {
    let planeacion = usuario(Rol::Planeacion).await?;
    let _http = client::fake().with(URL_CHAT, 503).prevent_stray_requests();
    encender(&app, &planeacion).await;
    pedir(&app, &planeacion).await.assert_status(503);

    app.post("/api/decisiones")
        .acting_as(&planeacion)
        .json(json!({ "monto": MONTO, "criterio": "criticos" }))
        .await
        .assert_created();
    app.assert_database_count("decisiones", 1).await;
    Ok(())
}

// ------------------------------------------------------------------ herramientas (S10)

#[laravel::test]
async fn las_seis_herramientas_devuelven_hechos_por_zona(_app: Application) -> laravel::Result<()> {
    let panel = laravel::resolve::<Panel>().await?;
    let actual = panel.actual();
    let motor = actual.motor().unwrap();
    let ctx = Contexto::new(motor, actual.vista(Rol::Planeacion), Default::default(), MONTO, Criterio::Criticos);
    let mut hechos = Hechos::default();
    for (nombre, args) in [
        ("comparar_estrategias", json!({ "monto": MONTO })),
        ("robustez_de_zonas", json!({ "zonas": ["ZD-01"] })),
        ("calidad_de_datos", json!({ "zonas": ["ZD-01"] })),
        ("condicion_de_hoy", json!({})),
        ("siguiente_zona", json!({ "monto": MONTO, "criterio": "criticos" })),
        ("intervenciones_actuales", json!({})),
    ] {
        let antes = hechos.lista().len();
        let salida = herramientas::ejecutar(&ctx, nombre, &args, &mut hechos);
        assert!(hechos.lista().len() > antes, "{nombre} sin hechos");
        for h in &salida["hechos"].as_array().unwrap()[..] {
            for campo in ["id", "descripcion", "valor", "unidad"] {
                assert!(h[campo].is_string(), "{nombre}: {h}");
            }
        }
        if std::env::var("VER_HECHOS").is_ok() {
            println!("{nombre}: {salida}");
        }
    }
    let ids: Vec<&str> = hechos.lista().iter().map(|h| h.id.as_str()).collect();
    assert_eq!(ids[0], "H1");
    assert_eq!(ids.len(), ids.iter().collect::<std::collections::BTreeSet<_>>().len(), "ids únicos");

    let desconocida = herramientas::ejecutar(&ctx, "borrar_todo", &json!({}), &mut hechos);
    assert!(desconocida["error"].is_string());

    // Robustez con el análisis del motor: los críticos de ZD-01 coinciden con el motor.
    let criticos = hechos.lista().iter().find(|h| h.texto == "Críticos de ZD-01").unwrap();
    assert_eq!(criticos.valor, criticos_del_motor("ZD-01").to_string());
    Ok(())
}

// ------------------------------------------------------------------ hechos que se leen bien (S9, S10, Log L8)

fn contexto_de(actual: &app::services::panel::Version) -> Contexto<'_> {
    Contexto::new(actual.motor().unwrap(), actual.vista(Rol::Planeacion), Default::default(), MONTO, Criterio::Criticos)
}

#[laravel::test]
async fn un_monto_enviado_por_el_modelo_no_cambia_nada(_app: Application) -> laravel::Result<()> {
    let panel = laravel::resolve::<Panel>().await?;
    let actual = panel.actual();
    let ctx = contexto_de(&actual);
    for nombre in ["comparar_estrategias", "siguiente_zona"] {
        let mut sin = Hechos::default();
        let mut con = Hechos::default();
        herramientas::ejecutar(&ctx, nombre, &json!({}), &mut sin);
        herramientas::ejecutar(&ctx, nombre, &json!({ "monto": 45_000 }), &mut con);
        assert_eq!(sin.lista(), con.lista(), "{nombre}");
    }
    for d in herramientas::definiciones().as_array().unwrap() {
        assert!(d["function"]["parameters"]["properties"].get("monto").is_none(), "{d}");
    }
    Ok(())
}

#[laravel::test]
async fn los_hechos_dicen_sobrante_costo_y_debilidades_sin_anios(_app: Application) -> laravel::Result<()> {
    let panel = laravel::resolve::<Panel>().await?;
    let actual = panel.actual();
    let ctx = contexto_de(&actual);
    let mut hechos = Hechos::default();
    for nombre in ["comparar_estrategias", "calidad_de_datos", "condicion_de_hoy", "siguiente_zona"] {
        herramientas::ejecutar(&ctx, nombre, &json!({ "zonas": ["ZD-01"] }), &mut hechos);
    }
    let lista = hechos.lista();
    let valor = |texto: &str| {
        lista
            .iter()
            .find(|h| h.texto == texto)
            .unwrap_or_else(|| panic!("no hay «{texto}»: {lista:?}"))
            .valor
            .clone()
    };
    let numero = |v: String| v.replace('.', "").parse::<i64>().unwrap();
    let gasto = numero(valor("Gasto con «Más críticos primero»"));
    assert_eq!(numero(valor("Lo que sobra del monto con «Más críticos primero»")), MONTO - gasto);
    valor("Personas que salen del riesgo crítico con «Más críticos primero»");
    valor("Viviendas con datos faltantes rellenados por estimación en ZD-01");
    valor("Construcciones nuevas sin visita en ZD-01");
    let zona = valor("Primera zona sin financiar con «Más críticos primero»");
    let costo = numero(valor(&format!("Costo de {zona}")));
    assert_eq!(numero(valor(&format!("Dinero adicional al monto para incluir {zona}"))), (costo - (MONTO - gasto)).max(0));
    assert!(lista.iter().all(|h| !h.texto.contains("2026") && !h.texto.contains("Lo que falta")));

    for h in lista.iter().filter(|h| h.herramienta == "condicion_de_hoy" && h.unidad == "nivel") {
        assert!(["alerta", "atención"].contains(&h.valor.as_str()), "{h:?}");
    }
    let definiciones = herramientas::definiciones().to_string();
    assert!(!definiciones.contains("2026"));
    let calidad = herramientas::definiciones()
        .as_array()
        .unwrap()
        .iter()
        .find(|d| d["function"]["name"] == "calidad_de_datos")
        .unwrap()["function"]["description"]
        .as_str()
        .unwrap()
        .to_owned();
    assert!(calidad.contains("debilidad"), "{calidad}");
    Ok(())
}

// ------------------------------------------------------------------ marcas sueltas y zonas del plan (S9)

#[test]
fn las_marcas_no_se_pegan_para_formar_cifras() {
    let h = vec![hecho("H1", "14"), hecho("H2", "5")];
    for t in [
        "{H1}{H2} críticos.",
        "{H2}.{H1} %",
        "{H2},{H1}",
        "-{H1}",
        "ZD-{H2} y {H1}",
        "ZD-450 y {H1}",
        "ZZ-999 y {H1}",
        "ZDX-01 y {H1}",
        "Son {H1}a críticos.",
        "Son a{H1} críticos.",
        "Son 1{H1} críticos.",
        "Son {H1}.5 críticos.",
        "Son {H1},{H2} críticos.",
    ] {
        assert_eq!(verificar(&objecion(t), &h, &zonas_plan()).unwrap().descartadas, 1, "{t}");
    }
    for (t, esperado) in [
        ("Son {H1}.", "Son 14."),
        ("{H1}, {H2} y nada más", "14, 5 y nada más"),
        ("Pasa ({H1}) en ZD-01", "Pasa (14) en ZD-01"),
        ("Un {H1} % y un {H2}%", "Un 14 % y un 5%"),
        ("Dice «{H1}» en ZI-05.", "Dice «14» en ZI-05."),
        ("De {H2} a {H1} críticos", "De 5 a 14 críticos"),
    ] {
        let v = verificar(&objecion(t), &h, &zonas_plan()).unwrap();
        assert_eq!(v.descartadas, 0, "{t}");
        assert_eq!(v.objeciones[0].texto, esperado);
    }
}

#[test]
fn titulos_y_textos_demasiado_largos_se_descartan() {
    let h = vec![hecho("H1", "14")];
    let largo = |titulo: String, texto: String| {
        json!({ "veredicto": "revisar", "objeciones": [{ "titulo": titulo, "gravedad": "alta", "texto": texto, "hechos": ["H1"] }], "mejora": null })
    };
    let ok = verificar(&largo("t".repeat(160), format!("{} {{H1}}", "a".repeat(1194))), &h, &zonas_plan()).unwrap();
    assert_eq!(ok.descartadas, 0);
    assert_eq!(verificar(&largo("t".repeat(161), "{H1}".into()), &h, &zonas_plan()).unwrap().descartadas, 1);
    assert_eq!(verificar(&largo("t".into(), format!("{} {{H1}}", "a".repeat(1196))), &h, &zonas_plan()).unwrap().descartadas, 1);
}

#[laravel::test(app = con_ia)]
async fn mas_de_24_llamadas_en_una_respuesta_es_ilegible(app: Application) -> laravel::Result<()> {
    let planeacion = usuario(Rol::Planeacion).await?;
    let muchas = (0..25).map(|k| llamada(&format!("x{k}"), "condicion_de_hoy", json!({}))).collect();
    let http = client::fake()
        .with(URL_CHAT, client::sequence().push(con_herramientas(muchas)))
        .prevent_stray_requests();
    encender(&app, &planeacion).await;

    let response = pedir(&app, &planeacion).await;
    response.assert_status(503);
    assert_eq!(
        response.json()["message"],
        "El servidor de IA respondió algo que no se pudo leer. Intenta de nuevo; puedes aprobar sin la segunda opinión."
    );
    assert_eq!(chats(&http).len(), 1);
    app.assert_database_count("segundas_opiniones", 0).await;
    Ok(())
}

#[laravel::test]
async fn las_zonas_repetidas_se_quitan_aunque_no_esten_juntas(_app: Application) -> laravel::Result<()> {
    let panel = laravel::resolve::<Panel>().await?;
    let actual = panel.actual();
    let ctx = contexto_de(&actual);
    let mut hechos = Hechos::default();
    herramientas::ejecutar(&ctx, "robustez_de_zonas", &json!({ "zonas": ["ZD-01", "ZI-05", "ZD-01"] }), &mut hechos);
    let zonas: Vec<&str> = hechos
        .lista()
        .iter()
        .filter_map(|h| h.texto.strip_prefix("Críticos de "))
        .collect();
    assert_eq!(zonas, vec!["ZD-01", "ZI-05"]);
    assert_eq!(ctx.zonas_del_plan().iter().filter(|z| *z == "ZD-01").count(), 1);
    Ok(())
}

// ------------------------------------------------------------------ citas entre paréntesis y número de zonas (S9, S10, Log L11)

#[test]
fn una_cita_entre_parentesis_se_quita_y_cuenta_como_citada() {
    let h = vec![hecho("H1", "14"), hecho("H2", "5")];
    for (t, esperado, ids) in [
        ("Su nivel es «atención» (H1), pero sigue.", "Su nivel es «atención», pero sigue.", vec!["H1"]),
        ("Financia muchas zonas (H1, H2).", "Financia muchas zonas.", vec!["H1", "H2"]),
        ("Financia muchas zonas (H1 y H2).", "Financia muchas zonas.", vec!["H1", "H2"]),
        ("Son {H1} críticos (H2).", "Son 14 críticos.", vec!["H1", "H2"]),
    ] {
        let v = verificar(&objecion(t), &h, &zonas_plan()).unwrap();
        assert_eq!(v.descartadas, 0, "{t}");
        assert_eq!(v.objeciones[0].texto, esperado);
        assert_eq!(v.objeciones[0].hechos, ids);
    }
    for t in ["Nivel alto (H99).", "Nivel alto (H1 14).", "Nivel alto (H1) 3.", "Nivel alto H1.", "H13 lista zonas", "Nivel alto (h1).", "Nivel alto ( H1 )."] {
        assert_eq!(verificar(&objecion(t), &h, &zonas_plan()).unwrap().descartadas, 1, "{t}");
    }
}

// ------------------------------------------------------------------ hechos con estructura y texto en partes (plan-amplio S5)

#[laravel::test]
async fn cada_hecho_dice_su_tipo_su_sujeto_y_su_medida(_app: Application) -> laravel::Result<()> {
    let panel = laravel::resolve::<Panel>().await?;
    let actual = panel.actual();
    let ctx = contexto_de(&actual);
    let mut hechos = Hechos::default();
    for nombre in ["comparar_estrategias", "robustez_de_zonas", "calidad_de_datos", "condicion_de_hoy", "siguiente_zona", "intervenciones_actuales"] {
        herramientas::ejecutar(&ctx, nombre, &json!({ "zonas": ["ZD-01"] }), &mut hechos);
    }
    let lista = hechos.lista();
    let buscar = |texto: &str| lista.iter().find(|h| h.texto == texto).unwrap_or_else(|| panic!("no hay «{texto}»: {lista:?}"));
    let como = |h: &Hecho| (h.tipo.clone(), h.sujeto.clone(), h.medida.clone());
    let estrategia = "Más críticos primero";
    let e = |medida: &str| ("estrategia".to_owned(), Some(estrategia.to_owned()), medida.to_owned());
    let z = |zona: &str, medida: &str| ("zona".to_owned(), Some(zona.to_owned()), medida.to_owned());

    // Estrategia.
    let sobra = buscar("Lo que sobra del monto con «Más críticos primero»");
    assert_eq!(como(sobra), e("Lo que sobra del monto"));
    assert_eq!(sobra.unidad, "miles de pesos");
    assert_eq!(como(buscar("Críticos que quedan con «Más críticos primero»")), e("Críticos que quedan"));
    assert_eq!(como(buscar("¿Se puede aprobar «Más críticos primero»?")), e("¿Se puede aprobar?"));
    let primera = buscar("Primera zona sin financiar con «Más críticos primero»");
    assert_eq!(como(primera), e("Primera zona sin financiar"));
    let siguiente = primera.valor.clone();
    // Zona.
    assert_eq!(como(buscar("Críticos de ZD-01")), z("ZD-01", "Críticos"));
    assert_eq!(como(buscar("Viviendas pendientes de visita en ZD-01")), z("ZD-01", "Viviendas pendientes de visita"));
    assert_eq!(
        como(buscar("Viviendas con datos faltantes rellenados por estimación en ZD-01")),
        z("ZD-01", "Viviendas con datos faltantes rellenados por estimación")
    );
    let costo = buscar(&format!("Costo de {siguiente}"));
    assert_eq!(como(costo), z(&siguiente, "Costo"));
    assert_eq!(costo.unidad, "miles de pesos");
    // General: sin sujeto y con la descripción entera como medida.
    let general = buscar("Zonas con intervención activa");
    assert_eq!(como(general), ("general".to_owned(), None, "Zonas con intervención activa".to_owned()));

    // En todos: tipo conocido, sujeto dentro del texto y medida sin el sujeto.
    for h in lista {
        match (h.tipo.as_str(), &h.sujeto) {
            ("general", None) => assert_eq!(h.medida, h.texto, "{h:?}"),
            ("estrategia" | "zona", Some(s)) => {
                assert!(h.texto.contains(s.as_str()) && !h.medida.contains(s.as_str()) && !h.medida.is_empty(), "{h:?}");
            }
            _ => panic!("tipo o sujeto inválido: {h:?}"),
        }
    }
    if std::env::var("VER_HECHOS").is_ok() {
        println!("{}", serde_json::to_string_pretty(lista).unwrap());
    }
    Ok(())
}

fn partes_de(texto: &str) -> (String, Value) {
    let h = vec![hecho("H1", "14"), hecho("H2", "5")];
    let v = verificar(&objecion(texto), &h, &zonas_plan()).unwrap();
    assert_eq!(v.descartadas, 0, "{texto}");
    let o = &v.objeciones[0];
    let partes = serde_json::to_value(&o.partes).unwrap();
    assert_eq!(unir(&partes), o.texto, "unir las partes da el texto: {texto}");
    (o.texto.clone(), partes)
}

#[test]
fn el_texto_se_reparte_en_partes_que_dan_el_texto_exacto() {
    // Dos marcas.
    assert_eq!(
        partes_de("De los {H1} críticos, {H2} no son firmes.").1,
        json!([{ "t": "De los " }, { "h": "H1", "v": "14" }, { "t": " críticos, " }, { "h": "H2", "v": "5" }, { "t": " no son firmes." }])
    );
    // Una marca usada dos veces: una parte por cada vez.
    assert_eq!(
        partes_de("{H1} aquí y {H1} allá.").1,
        json!([{ "h": "H1", "v": "14" }, { "t": " aquí y " }, { "h": "H1", "v": "14" }, { "t": " allá." }])
    );
    // Marca al principio y al final.
    assert_eq!(
        partes_de("{H1} críticos frente a {H2}").1,
        json!([{ "h": "H1", "v": "14" }, { "t": " críticos frente a " }, { "h": "H2", "v": "5" }])
    );
    // Sin marcas (el hecho se cita entre paréntesis): una sola parte de texto.
    assert_eq!(partes_de("Sigue en atención (H1)."), ("Sigue en atención.".to_owned(), json!([{ "t": "Sigue en atención." }])));
    // Los códigos de zona quedan dentro del texto.
    assert_eq!(
        partes_de("ZD-01 y ZI-05 suman {H1}.").1,
        json!([{ "t": "ZD-01 y ZI-05 suman " }, { "h": "H1", "v": "14" }, { "t": "." }])
    );
    // La cita entre paréntesis quitada no deja parte, tampoco su espacio.
    assert_eq!(
        partes_de("Son {H1} críticos (H2), pero {H2} firmes (H1 y H2)."),
        (
            "Son 14 críticos, pero 5 firmes.".to_owned(),
            json!([{ "t": "Son " }, { "h": "H1", "v": "14" }, { "t": " críticos, pero " }, { "h": "H2", "v": "5" }, { "t": " firmes." }])
        )
    );
    assert_eq!(partes_de("Son {H1} (H2)").1, json!([{ "t": "Son " }, { "h": "H1", "v": "14" }]));
    // La mejora también lleva partes.
    let h = vec![hecho("H1", "14")];
    let con_mejora = json!({ "veredicto": "revisar", "objeciones": [], "mejora": { "titulo": "M", "texto": "Financiar {H1} más.", "hechos": [] } });
    let mejora = verificar(&con_mejora, &h, &zonas_plan()).unwrap().mejora.unwrap();
    assert_eq!(serde_json::to_value(&mejora.partes).unwrap(), json!([{ "t": "Financiar " }, { "h": "H1", "v": "14" }, { "t": " más." }]));
}

// ------------------------------------------------------------------ marcas solo para cifras (S9, plan-amplio S6)

/// Verifica `texto` como objeción y, si pasa, comprueba que sus partes dan el texto.
fn veredicto_de(texto: &str, citados: Value, hechos: &[Hecho]) -> app::services::segunda_opinion::Opinion {
    let r = json!({ "veredicto": "revisar", "objeciones": [{ "titulo": "T", "gravedad": "alta", "texto": texto, "hechos": citados }], "mejora": null });
    let v = verificar(&r, hechos, &zonas_plan()).unwrap();
    for o in &v.objeciones {
        assert_eq!(unir(&serde_json::to_value(&o.partes).unwrap()), o.texto, "{texto}");
    }
    v
}

#[test]
fn una_marca_de_un_hecho_de_texto_se_descarta_pero_se_puede_citar() {
    let hechos = vec![
        hecho("H1", "31"),
        hecho_texto("H2", "sí"),
        hecho_texto("H3", "ZI-05"),
        hecho_texto("H4", "ZI-05, ZD-01, ZD-03"),
        hecho_texto("H5", "atención"),
        hecho_texto("H6", "En ejecución"),
    ];
    for id in ["H2", "H3", "H4", "H5", "H6"] {
        // En una marca: descartada.
        let v = veredicto_de(&format!("Hay {{H1}} pendientes y {{{id}}} rellenados."), json!([]), &hechos);
        assert_eq!((v.descartadas, v.objeciones.len()), (1, 0), "{id}");
        // En la lista o entre paréntesis: válida.
        let lista = veredicto_de("Hay {H1} pendientes.", json!([id]), &hechos);
        assert_eq!(lista.descartadas, 0, "{id}");
        assert_eq!(lista.objeciones[0].hechos, vec!["H1", id]);
        let cita = veredicto_de(&format!("La estrategia no alcanza ({id})."), json!([]), &hechos);
        assert_eq!(cita.descartadas, 0, "{id}");
        assert_eq!(cita.objeciones[0].texto, "La estrategia no alcanza.");
    }
    // También en la mejora y en el título.
    let mejora = json!({ "veredicto": "revisar", "objeciones": [], "mejora": { "titulo": "M", "texto": "Aprobar: {H2}.", "hechos": [] } });
    assert_eq!(verificar(&mejora, &hechos, &zonas_plan()).unwrap().descartadas, 1);
    let titulo = json!({ "veredicto": "revisar", "objeciones": [{ "titulo": "Nivel {H5}", "gravedad": "alta", "texto": "{H1}", "hechos": [] }], "mejora": null });
    assert_eq!(verificar(&titulo, &hechos, &zonas_plan()).unwrap().descartadas, 1);
}

#[laravel::test]
async fn los_hechos_del_motor_saben_si_su_valor_es_una_cifra(_app: Application) -> laravel::Result<()> {
    let panel = laravel::resolve::<Panel>().await?;
    let actual = panel.actual();
    let ctx = contexto_de(&actual);
    let mut hechos = Hechos::default();
    for nombre in ["comparar_estrategias", "robustez_de_zonas", "calidad_de_datos", "condicion_de_hoy", "siguiente_zona", "intervenciones_actuales"] {
        herramientas::ejecutar(&ctx, nombre, &json!({ "zonas": ["ZD-01"] }), &mut hechos);
    }
    let lista = hechos.lista();
    let es = |medida: &str| lista.iter().find(|h| h.medida == medida).unwrap_or_else(|| panic!("no hay «{medida}»")).numerico;
    for medida in ["Zonas que financia", "¿Se puede aprobar?", "Primera zona sin financiar"] {
        assert!(!es(medida), "{medida} es de texto");
    }
    for medida in ["Número de zonas que financia", "Gasto", "Críticos", "Costo", "Zonas con intervención activa"] {
        assert!(es(medida), "{medida} es una cifra");
    }
    for h in lista.iter().filter(|h| h.medida == "Condición de hoy") {
        assert!(!h.numerico, "{h:?}");
    }
    // El caso visto en producción: «sí» y la lista de zonas dentro de una frase de cifras.
    let id = |medida: &str| lista.iter().find(|h| h.medida == medida).unwrap().id.clone();
    let (pendientes, aprobar, zonas) = (id("Viviendas pendientes de visita"), id("¿Se puede aprobar?"), id("Zonas que financia"));
    let texto = format!("{{{pendientes}}} viviendas pendientes de visita, {{{aprobar}}} con datos rellenados y {{{zonas}}} dentro del polígono.");
    let v = verificar(&objecion(&texto), lista, &ctx.zonas_del_plan()).unwrap();
    assert_eq!((v.descartadas, v.objeciones.len()), (1, 0));
    // El flag no sale ni al modelo ni en la respuesta.
    let salida = herramientas::ejecutar(&ctx, "comparar_estrategias", &json!({}), &mut Hechos::default()).to_string();
    assert!(!salida.contains("numerico"));
    assert!(!serde_json::to_string(lista).unwrap().contains("numerico"));
    Ok(())
}

#[test]
fn toda_marca_mal_escrita_o_desconocida_se_descarta() {
    let hechos = vec![hecho("H1", "14"), hecho("H3", "5")];
    for t in ["Son {H1} y {Hn} críticos.", "Son {H1} y {H} críticos.", "Son {H1} y {H 3} críticos.", "Son {H1} y {h3} críticos.", "Son {H1} y {H9} críticos.", "Son {H1} y {Hx} críticos.", "Son {H1} y {H3 } críticos.", "Son {H1} y {H3"] {
        let v = veredicto_de(t, json!(["H1"]), &hechos);
        assert_eq!((v.descartadas, v.objeciones.len()), (1, 0), "{t}");
    }
    // Las llaves sin marca siguen valiendo.
    let v = veredicto_de("Son {H1} críticos {sin cifra}.", json!([]), &hechos);
    assert_eq!(v.descartadas, 0);
}

#[test]
fn el_prompt_no_trae_ids_que_se_puedan_copiar() {
    use app::services::segunda_opinion::SISTEMA;
    let marcas: Vec<&str> = SISTEMA.match_indices("{H").map(|(k, _)| &SISTEMA[k..]).collect();
    for m in &marcas {
        let id: String = m[2..].chars().take_while(|c| c.is_ascii_digit()).collect();
        assert!(id.is_empty(), "el ejemplo trae una marca copiable: {}", &m[..6.min(m.len())]);
    }
    assert!(!SISTEMA.contains("{H1}") && !SISTEMA.contains("{H2}"));
    assert!(!SISTEMA.contains("\"H1\"") && !SISTEMA.contains("\"H3\""), "la lista del ejemplo tampoco trae ids reales");
    assert!(SISTEMA.contains("solo ejemplos"), "{SISTEMA}");
    assert!(SISTEMA.contains("descripción"), "{SISTEMA}");
    assert!(SISTEMA.chars().count() < 2200);
}

#[test]
fn el_prompt_prohibe_ids_en_la_frase() {
    use app::services::segunda_opinion::SISTEMA;
    assert!(SISTEMA.contains("No escribas identificadores de hechos en la frase"), "{SISTEMA}");
    assert!(SISTEMA.chars().count() < 2200);
}

#[laravel::test]
async fn comparar_estrategias_da_el_numero_de_zonas_tras_la_lista(_app: Application) -> laravel::Result<()> {
    let panel = laravel::resolve::<Panel>().await?;
    let actual = panel.actual();
    let ctx = contexto_de(&actual);
    let mut hechos = Hechos::default();
    herramientas::ejecutar(&ctx, "comparar_estrategias", &json!({}), &mut hechos);
    let lista = hechos.lista();
    for c in Criterio::TODOS {
        let k = lista.iter().position(|h| h.texto == format!("Zonas que financia «{}»", c.nombre())).unwrap();
        let n = &lista[k + 1];
        assert_eq!(n.texto, format!("Número de zonas que financia «{}»", c.nombre()));
        assert_eq!(n.unidad, "zonas");
        let esperado = if lista[k].valor == "ninguna" { 0 } else { lista[k].valor.split(", ").count() };
        assert_eq!(n.valor, esperado.to_string());
    }
    Ok(())
}

// ------------------------------------------------------------------ última opinión guardada (ia-comunidad RF-C1, 9.8)

const ULTIMA: &str = "/api/segunda-opinion/ultima";

async fn guardar(version: i64, criterio: Criterio, monto: i64, veredicto: &str) -> laravel::Result<app::models::SegundaOpinion> {
    let contenido = json!({
        "veredicto": veredicto,
        "objeciones": [{ "titulo": "T", "gravedad": "alta", "texto": "De 3 críticos.", "hechos": ["H1"],
            "partes": [{ "t": "De " }, { "h": "H1", "v": "3" }, { "t": " críticos." }] }],
        "mejora": null,
        "hechos": [{ "id": "H1", "texto": "Críticos de ZD-01", "valor": "3", "unidad": "inmuebles",
            "tipo": "zona", "sujeto": "ZD-01", "medida": "Críticos" }],
        "consultas": ["robustez_de_zonas"],
        "descartadas": 0,
        "modelo": "modelo-de-prueba",
        "origen": "Servidor del reto",
        "ms": 1200,
    });
    laravel::model::create!(app::models::SegundaOpinion {
        version,
        criterio,
        monto,
        contenido: laravel::db::Json(contenido),
        modelo: "modelo-de-prueba".to_string(),
        origen: "Servidor del reto".to_string(),
        ms: 1200,
        user_id: None,
        created_at: laravel::now(),
    })
    .await
}

fn esperado(guardada: &app::models::SegundaOpinion, coincide: bool) -> Value {
    let mut cuerpo = guardada.contenido.0.clone();
    cuerpo["id"] = json!(guardada.id);
    cuerpo["guardada"] = json!(true);
    cuerpo["guardada_en"] = json!(guardada.created_at);
    cuerpo["criterio"] = json!(guardada.criterio.clave());
    cuerpo["monto"] = json!(guardada.monto);
    cuerpo["coincide"] = json!(coincide);
    cuerpo
}

async fn ultima(app: &Application, user: &User, criterio: &str, monto: i64) -> laravel::testing::TestResponse {
    app.get(format!("{ULTIMA}?criterio={criterio}&monto={monto}")).acting_as(user).await
}

#[laravel::test(app = con_ia)]
async fn la_ultima_guardada_que_coincide_se_devuelve_tal_cual_sin_llamar_al_modelo(app: Application) -> laravel::Result<()> {
    let planeacion = usuario(Rol::Planeacion).await?;
    let http = client::fake().prevent_stray_requests();
    let v = laravel::resolve::<Panel>().await?.actual().v;
    let vieja = guardar(v, Criterio::Criticos, MONTO, "revisar").await?;
    let buena = guardar(v, Criterio::Criticos, MONTO, "aprobar").await?;
    guardar(v, Criterio::Vulnerables, MONTO, "revisar").await?;
    assert!(buena.id > vieja.id);

    let response = ultima(&app, &planeacion, "criticos", MONTO).await;
    response.assert_ok();
    let cuerpo: Value = response.json();
    assert_eq!(cuerpo, esperado(&buena, true));
    assert!(cuerpo["guardada_en"].is_string());
    http.assert_nothing_sent();
    app.assert_database_count("segundas_opiniones", 3).await;
    Ok(())
}

#[laravel::test(app = con_ia)]
async fn sin_coincidencia_da_la_ultima_de_la_version_con_coincide_false(app: Application) -> laravel::Result<()> {
    let planeacion = usuario(Rol::Planeacion).await?;
    let http = client::fake().prevent_stray_requests();
    let v = laravel::resolve::<Panel>().await?.actual().v;
    guardar(v, Criterio::Criticos, MONTO, "revisar").await?;
    let ultima_de_la_version = guardar(v, Criterio::Vulnerables, 10_000, "aprobar").await?;

    for (criterio, monto) in [("costo_beneficio", MONTO), ("criticos", 10_000)] {
        let response = ultima(&app, &planeacion, criterio, monto).await;
        response.assert_ok();
        assert_eq!(response.json(), esperado(&ultima_de_la_version, false), "{criterio} {monto}");
    }
    http.assert_nothing_sent();
    Ok(())
}

#[laravel::test(app = con_ia)]
async fn nunca_devuelve_una_opinion_de_otra_version_de_datos(app: Application) -> laravel::Result<()> {
    let planeacion = usuario(Rol::Planeacion).await?;
    let http = client::fake().prevent_stray_requests();
    let v = laravel::resolve::<Panel>().await?.actual().v;
    let propia = guardar(v, Criterio::Vulnerables, 10_000, "revisar").await?;
    guardar(v + 1, Criterio::Criticos, MONTO, "aprobar").await?;
    guardar(v - 1, Criterio::Criticos, MONTO, "aprobar").await?;

    let response = ultima(&app, &planeacion, "criticos", MONTO).await;
    response.assert_ok();
    assert_eq!(response.json(), esperado(&propia, false));
    http.assert_nothing_sent();
    Ok(())
}

#[laravel::test(app = con_ia)]
async fn sin_opinion_guardada_en_la_version_da_404_en_espanol(app: Application) -> laravel::Result<()> {
    let planeacion = usuario(Rol::Planeacion).await?;
    let http = client::fake().prevent_stray_requests();
    let v = laravel::resolve::<Panel>().await?.actual().v;
    guardar(v + 1, Criterio::Criticos, MONTO, "aprobar").await?;

    let response = ultima(&app, &planeacion, "criticos", MONTO).await;
    response.assert_status(404);
    assert_eq!(response.json()["message"], "Todavía no hay una opinión guardada para esta versión de datos.");
    http.assert_nothing_sent();
    Ok(())
}

#[laravel::test(app = con_ia)]
async fn la_ultima_guardada_da_403_a_campo_publico_y_sin_sesion(app: Application) -> laravel::Result<()> {
    let campo = usuario(Rol::Campo).await?;
    let publico = usuario(Rol::Publico).await?;
    let http = client::fake().prevent_stray_requests();
    let v = laravel::resolve::<Panel>().await?.actual().v;
    guardar(v, Criterio::Criticos, MONTO, "aprobar").await?;

    for user in [Some(&campo), Some(&publico), None] {
        let pedido = app.get(format!("{ULTIMA}?criterio=criticos&monto={MONTO}"));
        let pedido = match user {
            Some(u) => pedido.acting_as(u),
            None => pedido,
        };
        pedido.await.assert_forbidden();
    }
    http.assert_nothing_sent();
    Ok(())
}

#[laravel::test(app = con_ia)]
async fn la_ultima_guardada_valida_como_el_post(app: Application) -> laravel::Result<()> {
    let planeacion = usuario(Rol::Planeacion).await?;
    let http = client::fake().prevent_stray_requests();
    guardar(laravel::resolve::<Panel>().await?.actual().v, Criterio::Criticos, MONTO, "aprobar").await?;

    for (consulta, campo, mensaje) in [
        ("criterio=criticos&monto=0", "monto", "Escribe un monto entre 1 y 2.000.000.000 miles de pesos."),
        ("criterio=criticos", "monto", "Escribe un monto entre 1 y 2.000.000.000 miles de pesos."),
        ("criterio=criticos&monto=abc", "monto", "Escribe un monto entre 1 y 2.000.000.000 miles de pesos."),
        ("criterio=criticos&monto=2000000001", "monto", "Escribe un monto entre 1 y 2.000.000.000 miles de pesos."),
        ("criterio=barato&monto=45000000", "criterio", "Elige una estrategia: criticos, vulnerables o costo_beneficio."),
        ("monto=45000000", "criterio", "Elige una estrategia: criticos, vulnerables o costo_beneficio."),
    ] {
        let response = app
            .get(format!("{ULTIMA}?{consulta}"))
            .acting_as(&planeacion)
            .header("Accept", "application/json")
            .await;
        response.assert_status(422);
        assert_eq!(response.json()["errors"][campo][0], mensaje, "{consulta}");
    }
    http.assert_nothing_sent();
    Ok(())
}

#[laravel::test(app = con_ia)]
async fn la_ultima_guardada_sirve_con_la_ia_apagada_y_con_el_servidor_caido(app: Application) -> laravel::Result<()> {
    let planeacion = usuario(Rol::Planeacion).await?;
    let http = client::fake().with(URL_CHAT, client::response().status(503)).prevent_stray_requests();
    let v = laravel::resolve::<Panel>().await?.actual().v;
    let guardada = guardar(v, Criterio::Criticos, MONTO, "aprobar").await?;

    let apagada = ultima(&app, &planeacion, "criticos", MONTO).await;
    apagada.assert_ok();
    assert_eq!(apagada.json(), esperado(&guardada, true));

    encender(&app, &planeacion).await;
    let caida = ultima(&app, &planeacion, "criticos", MONTO).await;
    caida.assert_ok();
    assert_eq!(caida.json(), esperado(&guardada, true));
    http.assert_nothing_sent();
    Ok(())
}

#[laravel::test]
async fn la_ultima_guardada_sirve_sin_configurar_la_ia(app: Application) -> laravel::Result<()> {
    let planeacion = usuario(Rol::Planeacion).await?;
    let http = client::fake().prevent_stray_requests();
    let v = laravel::resolve::<Panel>().await?.actual().v;
    let guardada = guardar(v, Criterio::Criticos, MONTO, "aprobar").await?;

    let response = ultima(&app, &planeacion, "criticos", MONTO).await;
    response.assert_ok();
    assert_eq!(response.json(), esperado(&guardada, true));
    http.assert_nothing_sent();
    Ok(())
}

// ------------------------------------------------------------------ capacidades del servidor (ia-comunidad S4)

/// Cada prueba usa su propia URL: la lista de modelos se guarda una vez por proceso y por URL.
fn servidor(url: &'static str) -> Application {
    app::testing::configure()
        .with_envs([("QVAC_URL", url), ("QVAC_API_KEY", CLAVE), ("QVAC_MODELO", "")])
        .create()
}

fn srv_solo_chat() -> Application {
    servidor("https://solo-chat.prueba/v1")
}

fn srv_completo() -> Application {
    servidor("https://completo.prueba/v1")
}

fn srv_una_vez() -> Application {
    servidor("https://una-vez.prueba/v1")
}

fn srv_caido() -> Application {
    servidor("https://caido.prueba/v1")
}

fn srv_secreto() -> Application {
    servidor("https://secreto.prueba/v1")
}

fn srv_fijado() -> Application {
    app::testing::configure()
        .with_envs([("QVAC_URL", "https://fijado.prueba/v1"), ("QVAC_API_KEY", CLAVE), ("QVAC_MODELO", "mi-modelo")])
        .create()
}

fn capacidades_de(cuerpo: &Value) -> Value {
    cuerpo["capacidades"].clone()
}

#[laravel::test(app = srv_solo_chat)]
async fn solo_un_modelo_de_chat_da_solo_texto(app: Application) -> laravel::Result<()> {
    let planeacion = usuario(Rol::Planeacion).await?;
    let _http = client::fake()
        .with("solo-chat.prueba/v1/models", json!({ "data": [{ "id": "qwen4-mtp" }] }))
        .prevent_stray_requests();

    let estado = app.get("/api/ia").acting_as(&planeacion).await;
    estado.assert_ok();
    assert_eq!(capacidades_de(&estado.json()), json!({ "texto": true, "embeddings": false, "voz": false }));
    assert_eq!(estado.json()["modelo"], "qwen4-mtp");
    Ok(())
}

#[laravel::test(app = srv_completo)]
async fn modelos_de_embeddings_y_de_voz_dan_las_tres(app: Application) -> laravel::Result<()> {
    let planeacion = usuario(Rol::Planeacion).await?;
    let _http = client::fake()
        .with(
            "completo.prueba/v1/models",
            json!({ "data": [{ "id": "qwen4-mtp" }, { "id": "gte-large-fp16" }, { "id": "supertonic-es" }] }),
        )
        .prevent_stray_requests();

    let get = app.get("/api/ia").acting_as(&planeacion).await;
    get.assert_ok();
    assert_eq!(capacidades_de(&get.json()), json!({ "texto": true, "embeddings": true, "voz": true }));
    let post = app.post("/api/ia").acting_as(&planeacion).json(json!({ "encendida": true })).await;
    post.assert_ok();
    assert_eq!(capacidades_de(&post.json()), json!({ "texto": true, "embeddings": true, "voz": true }));
    Ok(())
}

#[laravel::test(app = srv_una_vez)]
async fn la_lista_de_modelos_se_consulta_una_sola_vez(app: Application) -> laravel::Result<()> {
    let planeacion = usuario(Rol::Planeacion).await?;
    let http = client::fake()
        .with("una-vez.prueba/v1/models", json!({ "data": [{ "id": "qwen4-mtp" }, { "id": "bge-m3" }] }))
        .prevent_stray_requests();

    for _ in 0..3 {
        let estado = app.get("/api/ia").acting_as(&planeacion).await;
        assert_eq!(capacidades_de(&estado.json()), json!({ "texto": true, "embeddings": true, "voz": false }));
    }
    app.post("/api/ia").acting_as(&planeacion).json(json!({ "encendida": false })).await.assert_ok();
    assert_eq!(http.sent().len(), 1, "una sola consulta a /models y ninguna otra petición");
    assert!(http.sent()[0].url().ends_with("/models"));
    Ok(())
}

#[laravel::test(app = srv_caido)]
async fn una_consulta_fallida_no_se_guarda(app: Application) -> laravel::Result<()> {
    let planeacion = usuario(Rol::Planeacion).await?;
    let http = client::fake().with("caido.prueba/v1/models", 503).prevent_stray_requests();

    for _ in 0..2 {
        let estado = app.get("/api/ia").acting_as(&planeacion).await;
        estado.assert_ok();
        assert_eq!(capacidades_de(&estado.json()), json!({ "texto": false, "embeddings": false, "voz": false }));
    }
    assert_eq!(http.sent().len(), 2, "el fallo no se guarda: se vuelve a consultar");
    Ok(())
}

#[laravel::test(app = srv_fijado)]
async fn con_el_modelo_fijado_un_fallo_deja_solo_texto(app: Application) -> laravel::Result<()> {
    let planeacion = usuario(Rol::Planeacion).await?;
    let _http = client::fake().with("fijado.prueba/v1/models", 404).prevent_stray_requests();

    let estado = app.get("/api/ia").acting_as(&planeacion).await;
    assert_eq!(capacidades_de(&estado.json()), json!({ "texto": true, "embeddings": false, "voz": false }));
    Ok(())
}

#[laravel::test(app = srv_secreto)]
async fn la_respuesta_no_trae_la_clave_ni_la_url(app: Application) -> laravel::Result<()> {
    let planeacion = usuario(Rol::Planeacion).await?;
    let _http = client::fake()
        .with("secreto.prueba/v1/models", json!({ "data": [{ "id": "qwen4-mtp" }, { "id": "tts-es" }] }))
        .prevent_stray_requests();

    for response in [
        app.get("/api/ia").acting_as(&planeacion).await,
        app.post("/api/ia").acting_as(&planeacion).json(json!({ "encendida": true })).await,
    ] {
        response.assert_ok();
        let texto = response.json().to_string();
        assert!(!texto.contains(CLAVE) && !texto.contains("secreto.prueba"), "{texto}");
        assert_eq!(capacidades_de(&response.json()), json!({ "texto": true, "embeddings": false, "voz": true }));
    }
    Ok(())
}

fn srv_vacio() -> Application {
    servidor("https://vacio.prueba/v1")
}

fn srv_orden() -> Application {
    servidor("https://orden.prueba/v1")
}

#[laravel::test(app = srv_vacio)]
async fn una_lista_de_modelos_vacia_no_se_guarda(app: Application) -> laravel::Result<()> {
    let planeacion = usuario(Rol::Planeacion).await?;
    let http = client::fake().with("vacio.prueba/v1/models", json!({ "data": [] })).prevent_stray_requests();

    for _ in 0..2 {
        let estado = app.get("/api/ia").acting_as(&planeacion).await;
        estado.assert_ok();
        assert_eq!(capacidades_de(&estado.json()), json!({ "texto": false, "embeddings": false, "voz": false }));
    }
    assert_eq!(http.sent().len(), 2, "la lista vacía cuenta como consulta fallida: se vuelve a consultar");
    Ok(())
}

#[laravel::test(app = srv_orden)]
async fn sin_modelo_fijado_el_de_texto_es_el_primero_que_no_es_de_embeddings_ni_de_voz(app: Application) -> laravel::Result<()> {
    let planeacion = usuario(Rol::Planeacion).await?;
    let _http = client::fake()
        .with("orden.prueba/v1/models", json!({ "data": [{ "id": "gte-large-fp16" }, { "id": "tts-es" }, { "id": "qwen4-mtp" }] }))
        .prevent_stray_requests();

    let estado = app.get("/api/ia").acting_as(&planeacion).await;
    estado.assert_ok();
    assert_eq!(estado.json()["modelo"], "qwen4-mtp");
    Ok(())
}
