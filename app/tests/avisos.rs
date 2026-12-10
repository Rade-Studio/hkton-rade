use app::models::{Aviso, AvisoEnvio, EstadoAviso, EstadoEnvio, NivelAviso, OrigenAviso, Rol, User};
use app::services::avisos::{self, TAREA};
use app::services::panel::Panel;
use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use laravel::db;
use laravel::http::client;
use laravel::model::create;
use laravel::testing::prelude::*;
use ring::signature::{Ed25519KeyPair, KeyPair};

const DESTINOS: [&str; 2] = ["+573001110001", "+573001110002"];
const SEMILLA: [u8; 32] = [7; 32];

fn con_telnyx() -> Application {
    app::testing::configure()
        .with_envs([
            ("TELNYX_API_KEY", "KEY_TEST"),
            ("TELNYX_FROM", "+15555550100"),
            ("TELNYX_PERFIL", "perfil-hkton-rade"),
            ("TELNYX_DESTINOS_PRUEBA", " +573001110001, +573001110002 "),
        ])
        .create()
}

fn con_firma() -> Application {
    let llave = Ed25519KeyPair::from_seed_unchecked(&SEMILLA).unwrap();
    let publica = STANDARD.encode(llave.public_key().as_ref());
    app::testing::configure()
        .with_envs([
            ("TELNYX_API_KEY", "KEY_TEST"),
            ("TELNYX_FROM", "+15555550100"),
            ("TELNYX_DESTINOS_PRUEBA", "+573001110001"),
        ])
        .with_env("TELNYX_PUBLIC_KEY", publica)
        .create()
}

fn sin_automaticos() -> Application {
    app::testing::configure()
        .with_envs([
            ("TELNYX_API_KEY", "KEY_TEST"),
            ("TELNYX_FROM", "+15555550100"),
            ("TELNYX_DESTINOS_PRUEBA", "+573001110001"),
            ("AVISOS_AUTOMATICOS", "false"),
        ])
        .create()
}

fn telnyx_falso() -> client::HttpFake {
    let siguiente = std::sync::atomic::AtomicU32::new(0);
    client::fake()
        .with("api.telnyx.com/*", move |_: &client::Request| {
            let n = siguiente.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            json!({ "data": { "id": format!("msg-{n}") } })
        })
        .prevent_stray_requests()
}

/// Panel mínimo: ZT-01 en Alerta y ZT-02 normal en Condición de hoy.
fn panel_con_alerta() -> Panel {
    Panel::desde(json!({
        "zonas": {
            "ZT-01": { "nom": "Cañada Río Ánimas", "tipo": "inundacion", "hog": 80, "acep": 59 },
            "ZT-02": { "nom": "Ladera Sur", "tipo": "deslizamiento", "hog": 20, "acep": 12 },
        },
        "cond": { "var": {
            "11": [
                { "id_zona": "ZT-01", "nivel": "alerta", "resumen": "Lluvia por encima del umbral." },
                { "id_zona": "ZT-02", "nivel": "normal", "resumen": "Sin lluvia importante." },
            ],
            "01": [
                { "id_zona": "ZT-01", "nivel": "normal", "resumen": "Sin lluvia importante." },
                { "id_zona": "ZT-02", "nivel": "atencion", "resumen": "Suelo saturado según NASA POWER." },
            ],
        } },
    }))
}

/// Panel con dos zonas en Alerta: ZT-01 y ZT-03.
fn panel_con_dos_alertas() -> Panel {
    Panel::desde(json!({
        "zonas": {
            "ZT-01": { "nom": "Cañada", "tipo": "inundacion", "hog": 80, "acep": 59 },
            "ZT-03": { "nom": "Loma", "tipo": "deslizamiento", "hog": 10, "acep": 4 },
        },
        "cond": { "var": { "11": [
            { "id_zona": "ZT-01", "nivel": "alerta", "resumen": "Lluvia por encima del umbral." },
            { "id_zona": "ZT-03", "nivel": "alerta", "resumen": "Lluvia por encima del umbral." },
        ] } },
    }))
}

async fn planeacion() -> laravel::Result<User> {
    User::factory().con_rol(Rol::Planeacion).create().await
}

fn telefonos_de_hogares() -> Vec<String> {
    let csv = std::fs::read_to_string(format!(
        "{}/../docs/sample_datos_reto_prevencion/hogares.csv",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap();
    csv.lines()
        .skip(1)
        .filter_map(|l| l.split(',').nth(11).map(str::to_owned))
        .collect()
}

fn sin_datos_personales(texto: &str) {
    assert!(texto.len() <= 160, "{texto}");
    for prohibido in ["***", "HOG-", "INM-", "@"] {
        assert!(!texto.contains(prohibido), "{texto}");
    }
}

#[laravel::test(app = con_telnyx)]
async fn el_aviso_manual_va_solo_a_los_celulares_de_prueba(app: Application) -> laravel::Result<()> {
    let user = planeacion().await?;
    let http = telnyx_falso();

    let response = app
        .post("/api/avisos")
        .acting_as(&user)
        .json(json!({ "zona": "ZI-06", "nivel": "alerta" }))
        .await;

    response.assert_created();
    let aviso = response.json();
    assert_eq!(aviso["estado"], "enviado");
    assert_eq!(aviso["modo_registro"], false);
    assert_eq!(aviso["destinatarios"], 2);
    let hogares = aviso["hogares"].as_i64().unwrap();
    assert!(hogares > 0);

    http.assert_sent_count(2);
    let hogares_tel = telefonos_de_hogares();
    for request in http.sent() {
        let cuerpo = request.data();
        let to = cuerpo["to"].as_str().unwrap();
        assert!(DESTINOS.contains(&to), "{to}");
        assert!(!hogares_tel.iter().any(|t| t == to));
        assert_eq!(cuerpo["from"], "+15555550100");
        assert_eq!(cuerpo["messaging_profile_id"], "perfil-hkton-rade");
        assert!(request.has_header("authorization", "Bearer KEY_TEST"));
        let texto = cuerpo["text"].as_str().unwrap();
        assert!(texto.contains("ZI-06") && texto.contains("ALERTA"), "{texto}");
        assert!(
            texto.contains(&format!("Prueba: llegaria a {hogares} hogares")),
            "{texto}"
        );
        sin_datos_personales(texto);
    }

    let envios = AvisoEnvio::query().get().await?;
    assert_eq!(envios.len(), 2);
    assert!(
        envios
            .iter()
            .all(|e| e.estado == EstadoEnvio::Enviado && e.telnyx_id.is_some())
    );
    assert_eq!(envios[0].destino, "***0001");
    let fila = Aviso::query().first_or_fail().await?;
    assert_eq!((fila.origen, fila.user_id), (OrigenAviso::Manual, Some(user.id)));

    Ok(())
}

#[laravel::test(app = con_telnyx)]
async fn un_error_de_telnyx_queda_en_el_envio(app: Application) -> laravel::Result<()> {
    let user = planeacion().await?;
    let http = client::fake().with(
        "api.telnyx.com/*",
        client::response()
            .status(403)
            .json(json!({ "errors": [{ "detail": "Destino no permitido" }] })),
    );

    let response = app
        .post("/api/avisos")
        .acting_as(&user)
        .json(json!({ "zona": "ZI-06" }))
        .await;

    response.assert_created();
    assert_eq!(response.json()["estado"], "error");
    http.assert_sent_count(2);
    let envios = AvisoEnvio::query().get().await?;
    assert!(
        envios.iter().all(|e| e.estado == EstadoEnvio::Error
            && e.error.as_deref().is_some_and(|x| x.contains("Destino no permitido")))
    );

    Ok(())
}

#[laravel::test]
async fn sin_telnyx_el_aviso_queda_en_modo_registro(app: Application) -> laravel::Result<()> {
    let user = planeacion().await?;
    let http = client::fake();

    let response = app
        .post("/api/avisos")
        .acting_as(&user)
        .json(json!({ "zona": "ZI-06", "motivo": "Prueba del botón" }))
        .await;

    response.assert_created();
    let aviso = response.json();
    assert_eq!(aviso["estado"], "registro");
    assert_eq!(aviso["modo_registro"], true);
    assert_eq!(aviso["envios"], json!([]));
    assert_eq!(aviso["motivo"], "Prueba del botón");
    http.assert_nothing_sent();
    app.assert_database_count("aviso_envios", 0).await;

    Ok(())
}

#[laravel::test]
async fn solo_planeacion_ve_y_envia_avisos(app: Application) -> laravel::Result<()> {
    let http = client::fake();
    app.post("/api/avisos")
        .json(json!({ "zona": "ZI-06" }))
        .await
        .assert_forbidden();
    app.get("/api/avisos").await.assert_forbidden();

    for rol in [Rol::Campo, Rol::Publico] {
        let user = User::factory().con_rol(rol).create().await?;
        app.post("/api/avisos")
            .acting_as(&user)
            .json(json!({ "zona": "ZI-06" }))
            .await
            .assert_forbidden();
        app.get("/api/avisos").acting_as(&user).await.assert_forbidden();
    }

    http.assert_nothing_sent();
    app.assert_database_count("avisos", 0).await;
    Ok(())
}

#[laravel::test]
async fn una_zona_que_no_existe_no_se_avisa(app: Application) -> laravel::Result<()> {
    let user = planeacion().await?;

    let response = app
        .post("/api/avisos")
        .acting_as(&user)
        .json(json!({ "zona": "ZZ-99" }))
        .await;

    response.assert_invalid(&["zona"]);
    assert_eq!(response.json()["errors"]["zona"][0], "La zona ZZ-99 no existe.");
    assert!(response.json()["errors"]["nivel"].is_null());

    app.assert_database_count("avisos", 0).await;
    Ok(())
}

#[laravel::test]
async fn planeacion_lista_los_avisos_recientes(app: Application) -> laravel::Result<()> {
    let user = planeacion().await?;
    app.post("/api/avisos")
        .acting_as(&user)
        .json(json!({ "zona": "ZI-06" }))
        .await
        .assert_created();

    let response = app.get("/api/avisos").acting_as(&user).await;

    response.assert_ok();
    let lista = response.json();
    assert_eq!(lista["modo_registro"], true);
    assert_eq!(lista["destinos"], 0);
    assert_eq!(lista["avisos"].as_array().unwrap().len(), 1);
    assert_eq!(lista["avisos"][0]["zona"], "ZI-06");
    Ok(())
}

#[laravel::test(app = con_telnyx)]
async fn la_tarea_avisa_una_vez_por_zona_en_alerta_cada_12_horas(app: Application) -> laravel::Result<()> {
    app.swap(panel_con_alerta());
    let http = telnyx_falso();

    app.tick(TAREA).await?;

    let avisos = Aviso::query().get().await?;
    assert_eq!(avisos.len(), 1);
    assert_eq!(avisos[0].zona, "ZT-01");
    assert_eq!(avisos[0].origen, OrigenAviso::Automatico);
    assert_eq!(avisos[0].estado, EstadoAviso::Enviado);
    assert_eq!(avisos[0].hogares, 59);
    assert_eq!(avisos[0].user_id, None);
    http.assert_sent_count(2);
    let texto = &avisos[0].texto;
    assert_eq!(
        texto,
        "Previene ALERTA: Cañada Rio Animas (ZT-01). Alejese de cauces y suba a zona alta. Prueba: llegaria a 59 hogares."
    );
    sin_datos_personales(texto);

    app.tick(TAREA).await?;
    app.travel(11.hours());
    app.tick(TAREA).await?;
    assert_eq!(Aviso::query().count().await?, 1);
    http.assert_sent_count(2);

    app.travel(2.hours());
    app.tick(TAREA).await?;
    assert_eq!(Aviso::query().count().await?, 2);
    http.assert_sent_count(4);

    Ok(())
}

#[laravel::test(app = con_telnyx)]
async fn un_aviso_manual_no_frena_el_automatico(app: Application) -> laravel::Result<()> {
    app.swap(panel_con_alerta());
    let user = planeacion().await?;
    let _http = telnyx_falso();
    app.post("/api/avisos")
        .acting_as(&user)
        .json(json!({ "zona": "ZT-01" }))
        .await
        .assert_created();

    assert_eq!(avisos::automaticos().await?, 1);
    assert_eq!(Aviso::query().count().await?, 2);
    Ok(())
}

#[laravel::test(app = sin_automaticos)]
async fn con_avisos_automaticos_apagados_la_tarea_no_envia(app: Application) -> laravel::Result<()> {
    app.swap(panel_con_alerta());
    let http = telnyx_falso();

    app.tick(TAREA).await?;

    http.assert_nothing_sent();
    app.assert_database_count("avisos", 0).await;
    Ok(())
}

fn finalizado(id: &str, estado: &str) -> String {
    json!({ "data": { "event_type": "message.finalized", "payload": { "id": id, "to": [{ "status": estado }] } } })
        .to_string()
}

async fn aviso_enviado(app: &Application) -> laravel::Result<String> {
    let user = planeacion().await?;
    app.post("/api/avisos")
        .acting_as(&user)
        .json(json!({ "zona": "ZI-06" }))
        .await
        .assert_created();
    Ok(AvisoEnvio::query().first_or_fail().await?.telnyx_id.unwrap())
}

fn firma(momento: &str, cuerpo: &str) -> String {
    let llave = Ed25519KeyPair::from_seed_unchecked(&SEMILLA).unwrap();
    STANDARD.encode(llave.sign(format!("{momento}|{cuerpo}").as_bytes()).as_ref())
}

async fn webhook_firmado(app: &Application, cuerpo: String) -> laravel::testing::TestResponse {
    let momento = laravel::now().timestamp().as_second().to_string();
    app.post("/api/telnyx/webhook")
        .header("content-type", "application/json")
        .header("telnyx-timestamp", &momento)
        .header("telnyx-signature-ed25519", firma(&momento, &cuerpo))
        .body(cuerpo)
        .await
}

#[laravel::test(app = con_firma)]
async fn el_webhook_marca_el_envio_entregado(app: Application) -> laravel::Result<()> {
    let _http = telnyx_falso();
    let id = aviso_enviado(&app).await?;

    let response = webhook_firmado(&app, finalizado(&id, "delivered")).await;

    response.assert_no_content();
    let envio = AvisoEnvio::first_where(AvisoEnvio::telnyx_id.eq(id.as_str()))
        .await?
        .unwrap();
    assert_eq!(envio.estado, EstadoEnvio::Entregado);
    Ok(())
}

#[laravel::test(app = con_firma)]
async fn el_webhook_ignora_ids_desconocidos_sin_devolver_datos(app: Application) -> laravel::Result<()> {
    let _http = telnyx_falso();
    aviso_enviado(&app).await?;

    let response = webhook_firmado(&app, finalizado("otro", "delivered")).await;

    response.assert_not_found();
    assert_eq!(response.text(), "");
    let envios = AvisoEnvio::query().get().await?;
    assert!(envios.iter().all(|e| e.estado == EstadoEnvio::Enviado));
    Ok(())
}

#[laravel::test(app = con_firma)]
async fn con_llave_publica_el_webhook_exige_la_firma(app: Application) -> laravel::Result<()> {
    let _http = telnyx_falso();
    let id = aviso_enviado(&app).await?;
    let cuerpo = finalizado(&id, "delivery_failed");
    let momento = laravel::now().timestamp().as_second().to_string();
    let firma = |texto: &str| {
        let llave = Ed25519KeyPair::from_seed_unchecked(&SEMILLA).unwrap();
        STANDARD.encode(llave.sign(format!("{momento}|{texto}").as_bytes()).as_ref())
    };

    app.post("/api/telnyx/webhook")
        .header("content-type", "application/json")
        .body(cuerpo.clone())
        .await
        .assert_forbidden();
    app.post("/api/telnyx/webhook")
        .header("content-type", "application/json")
        .header("telnyx-timestamp", &momento)
        .header("telnyx-signature-ed25519", firma("{}"))
        .body(cuerpo.clone())
        .await
        .assert_forbidden();
    let envio = AvisoEnvio::first_where(AvisoEnvio::telnyx_id.eq(id.as_str()))
        .await?
        .unwrap();
    assert_eq!(envio.estado, EstadoEnvio::Enviado);

    app.post("/api/telnyx/webhook")
        .header("content-type", "application/json")
        .header("telnyx-timestamp", &momento)
        .header("telnyx-signature-ed25519", firma(&cuerpo))
        .body(cuerpo.clone())
        .await
        .assert_no_content();
    let envio = AvisoEnvio::first_where(AvisoEnvio::telnyx_id.eq(id.as_str()))
        .await?
        .unwrap();
    assert_eq!(envio.estado, EstadoEnvio::Fallido);

    Ok(())
}

#[laravel::test(app = con_telnyx)]
async fn con_telnyx_y_sin_llave_publica_el_webhook_se_rechaza(app: Application) -> laravel::Result<()> {
    let _http = telnyx_falso();
    let id = aviso_enviado(&app).await?;

    app.post("/api/telnyx/webhook")
        .header("content-type", "application/json")
        .body(finalizado(&id, "delivered"))
        .await
        .assert_unauthorized();

    let envio = AvisoEnvio::first_where(AvisoEnvio::telnyx_id.eq(id.as_str()))
        .await?
        .unwrap();
    assert_eq!(envio.estado, EstadoEnvio::Enviado);
    Ok(())
}

#[laravel::test(app = con_firma)]
async fn una_firma_valida_pero_vieja_se_rechaza(app: Application) -> laravel::Result<()> {
    let _http = telnyx_falso();
    let id = aviso_enviado(&app).await?;
    let cuerpo = finalizado(&id, "delivered");
    let momento = (laravel::now().timestamp().as_second() - 600).to_string();

    app.post("/api/telnyx/webhook")
        .header("content-type", "application/json")
        .header("telnyx-timestamp", &momento)
        .header("telnyx-signature-ed25519", firma(&momento, &cuerpo))
        .body(cuerpo)
        .await
        .assert_forbidden();

    let envio = AvisoEnvio::first_where(AvisoEnvio::telnyx_id.eq(id.as_str()))
        .await?
        .unwrap();
    assert_eq!(envio.estado, EstadoEnvio::Enviado);
    Ok(())
}

#[laravel::test(app = con_telnyx)]
async fn un_aviso_automatico_fallido_se_reintenta_en_la_siguiente_hora(app: Application) -> laravel::Result<()> {
    app.swap(panel_con_alerta());
    let http = client::fake()
        .with(
            "api.telnyx.com/*",
            client::sequence()
                .push(
                    client::response()
                        .status(503)
                        .json(json!({ "errors": [{ "detail": "Caido" }] })),
                )
                .push(
                    client::response()
                        .status(503)
                        .json(json!({ "errors": [{ "detail": "Caido" }] })),
                )
                .when_empty(json!({ "data": { "id": "msg-ok" } })),
        )
        .prevent_stray_requests();

    app.tick(TAREA).await?;
    let primero = Aviso::query().first_or_fail().await?;
    assert_eq!(primero.estado, EstadoAviso::Error);

    app.travel(1.hours());
    app.tick(TAREA).await?;

    let avisos = Aviso::query().order_by(Aviso::id).get().await?;
    assert_eq!(avisos.len(), 2);
    assert_eq!(avisos[1].estado, EstadoAviso::Enviado);
    http.assert_sent_count(4);
    Ok(())
}

#[laravel::test(app = con_telnyx)]
async fn un_aviso_en_modo_registro_no_frena_el_automatico(app: Application) -> laravel::Result<()> {
    app.swap(panel_con_alerta());
    let http = telnyx_falso();
    create!(Aviso {
        zona: "ZT-01".to_owned(),
        nivel: NivelAviso::Alerta,
        origen: OrigenAviso::Automatico,
        motivo: None,
        texto: "Previene ALERTA".to_owned(),
        hogares: 59,
        destinatarios: 0,
        estado: EstadoAviso::Registro,
        user_id: None,
    })
    .await?;

    app.tick(TAREA).await?;

    assert_eq!(Aviso::query().count().await?, 2);
    http.assert_sent_count(2);
    Ok(())
}

#[laravel::test(app = con_telnyx)]
async fn el_error_de_una_zona_no_frena_las_demas(app: Application) -> laravel::Result<()> {
    app.swap(panel_con_dos_alertas());
    let http = telnyx_falso();
    db::query!(
        "CREATE TRIGGER falla_zt01 BEFORE INSERT ON avisos WHEN NEW.zona = 'ZT-01'
         BEGIN SELECT RAISE(ABORT, 'falla de prueba'); END;"
    )
    .unprepared()
    .await?;

    app.tick(TAREA).await?;

    let avisos = Aviso::query().get().await?;
    assert_eq!(avisos.len(), 1);
    assert_eq!(avisos[0].zona, "ZT-03");
    http.assert_sent_count(2);
    Ok(())
}

#[laravel::test]
async fn planeacion_lista_avisos_aunque_no_haya_ninguno(app: Application) -> laravel::Result<()> {
    let user = planeacion().await?;

    let response = app.get("/api/avisos").acting_as(&user).await;

    response.assert_ok();
    assert_eq!(response.json()["avisos"], json!([]));
    Ok(())
}

#[laravel::test(app = con_telnyx)]
async fn el_boton_de_condicion_usa_la_variante_que_ve_planeacion(app: Application) -> laravel::Result<()> {
    app.swap(panel_con_alerta());
    let user = planeacion().await?;
    let _http = telnyx_falso();

    let response = app
        .post("/api/avisos")
        .acting_as(&user)
        .json(json!({ "zona": "ZT-02", "nivel": "atencion", "condicion": "01" }))
        .await;
    response.assert_created();
    assert_eq!(response.json()["nivel"], "atencion");
    assert_eq!(response.json()["motivo"], "Suelo saturado según NASA POWER.");

    app.post("/api/avisos")
        .acting_as(&user)
        .json(json!({ "zona": "ZT-02", "nivel": "atencion", "condicion": "11" }))
        .await
        .assert_invalid(&["nivel"]);
    app.post("/api/avisos")
        .acting_as(&user)
        .json(json!({ "zona": "ZT-02", "condicion": "99" }))
        .await
        .assert_invalid(&["condicion"]);

    assert_eq!(Aviso::query().count().await?, 1);
    Ok(())
}

#[laravel::test(app = con_telnyx)]
async fn un_sms_que_no_salio_por_falta_de_conexion_se_reintenta(app: Application) -> laravel::Result<()> {
    app.swap(panel_con_alerta());
    let http = client::fake()
        .with(
            "api.telnyx.com/*",
            client::sequence()
                .push(client::failed_connection())
                .push(client::failed_connection())
                .when_empty(json!({ "data": { "id": "msg-ok" } })),
        )
        .prevent_stray_requests();

    app.tick(TAREA).await?;
    let envios = AvisoEnvio::query().get().await?;
    assert!(envios.iter().all(|e| e.estado == EstadoEnvio::Error));

    app.travel(1.hours());
    app.tick(TAREA).await?;

    http.assert_sent_count(4);
    let avisos = Aviso::query().order_by(Aviso::id).get().await?;
    assert_eq!(avisos.len(), 2);
    assert_eq!(avisos[1].estado, EstadoAviso::Enviado);
    Ok(())
}

#[laravel::test(app = con_telnyx)]
async fn un_sms_aceptado_con_respuesta_ilegible_no_se_reenvia(app: Application) -> laravel::Result<()> {
    app.swap(panel_con_alerta());
    let http = client::fake()
        .with(
            "api.telnyx.com/*",
            client::sequence()
                .push(client::response().status(200).body("<html>ok</html>"))
                .push(
                    client::response()
                        .status(503)
                        .json(json!({ "errors": [{ "detail": "Caido" }] })),
                )
                .when_empty(json!({ "data": { "id": "msg-ok" } })),
        )
        .prevent_stray_requests();

    app.tick(TAREA).await?;
    let envios = AvisoEnvio::query().order_by(AvisoEnvio::id).get().await?;
    assert_eq!(envios[0].estado, EstadoEnvio::Incierto);
    assert_eq!(envios[1].estado, EstadoEnvio::Error);

    app.travel(1.hours());
    app.tick(TAREA).await?;

    let enviados = http.sent();
    assert_eq!(enviados.len(), 3);
    assert_eq!(enviados[2].data()["to"], DESTINOS[1]);
    let avisos = Aviso::query().order_by(Aviso::id).get().await?;
    assert_eq!(avisos.len(), 2);
    assert_eq!(avisos[1].estado, EstadoAviso::Enviado);

    app.travel(1.hours());
    app.tick(TAREA).await?;
    http.assert_sent_count(3);
    Ok(())
}

#[laravel::test]
async fn en_modo_registro_la_tarea_anota_una_vez_por_zona_cada_12_horas(app: Application) -> laravel::Result<()> {
    app.swap(panel_con_alerta());
    let http = client::fake();

    app.tick(TAREA).await?;
    app.travel(1.hours());
    app.tick(TAREA).await?;
    app.travel(10.hours());
    app.tick(TAREA).await?;
    assert_eq!(Aviso::query().count().await?, 1);

    app.travel(2.hours());
    app.tick(TAREA).await?;
    assert_eq!(Aviso::query().count().await?, 2);
    assert!(
        Aviso::query()
            .get()
            .await?
            .iter()
            .all(|a| a.estado == EstadoAviso::Registro)
    );
    http.assert_nothing_sent();
    Ok(())
}

#[laravel::test(app = con_telnyx)]
async fn la_tarea_falla_si_fallan_todas_las_zonas(app: Application) -> laravel::Result<()> {
    app.swap(panel_con_dos_alertas());
    let http = telnyx_falso();
    db::query!("CREATE TRIGGER falla_todas BEFORE INSERT ON avisos BEGIN SELECT RAISE(ABORT, 'falla de prueba'); END;")
        .unprepared()
        .await?;

    assert!(app.tick(TAREA).await.is_err());

    app.assert_database_count("avisos", 0).await;
    http.assert_nothing_sent();
    Ok(())
}
