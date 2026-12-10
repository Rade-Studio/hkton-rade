//! Boletín por zona (ia-boletin S4 a S11 y sección 9 del reto 2): redacción contra un servidor de
//! IA falso, verificación, plantilla fija, estados, rutas de Planeación, vista pública y «Usar como
//! aviso». Nunca se llama al servidor real.

use app::models::{Boletin, Decision, EstadoBoletin, EstadoIntervencion, Intervencion, Rol, User};
use app::services::boletines::{self, CUANDO_LLAMAR, Texto, Zona};
use app::services::guias;
use app::services::panel::MINIMO_PUBLICO;
use laravel::db::Json as JsonColumna;
use laravel::http::client;
use laravel::model::create;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::Value;

const URL_CHAT: &str = "ia.prueba/v1/chat/completions";
/// Financia las dos primeras zonas con «Más críticos primero» (como en `tests/decisiones.rs`).
const MONTO: i64 = 78_767_000;
const NOTA: &str = "Nota interna reservada";

fn con_ia() -> Application {
    app::testing::configure()
        .with_envs([
            ("QVAC_URL", "https://ia.prueba/v1"),
            ("QVAC_API_KEY", "CLAVE-DE-PRUEBA"),
            ("QVAC_MODELO", "modelo-de-prueba"),
            ("TELNYX_API_KEY", "KEY_TEST"),
            ("TELNYX_FROM", "+15555550100"),
            ("TELNYX_DESTINOS_PRUEBA", "+573001110001"),
            ("AVISOS_AUTOMATICOS", "false"),
        ])
        .create()
}

async fn usuario(rol: Rol) -> laravel::Result<User> {
    User::factory().con_rol(rol).create().await
}

async fn encender(app: &Application, user: &User, encendida: bool) {
    app.post("/api/ia").acting_as(user).json(json!({ "encendida": encendida })).await.assert_ok();
}

/// Aprueba la decisión y devuelve su id y las intervenciones.
async fn aprobar(app: &Application, user: &User) -> (u64, Vec<Value>) {
    let response = app
        .post("/api/decisiones")
        .acting_as(user)
        .json(json!({ "monto": MONTO, "criterio": "criticos", "nota": NOTA }))
        .await;
    response.assert_created();
    let cuerpo = response.json();
    (cuerpo["decision"]["id"].as_u64().unwrap(), cuerpo["intervenciones"].as_array().unwrap().clone())
}

async fn redactar(app: &Application, user: &User, decision: u64) -> TestResponse {
    app.post(format!("/api/decisiones/{decision}/boletines")).acting_as(user).json(json!({})).await
}

fn respuesta(contenido: &str) -> Value {
    json!({ "choices": [{ "finish_reason": "stop", "message": { "role": "assistant", "content": contenido } }] })
}

fn pedido_de(request: &client::Request) -> Value {
    let cuerpo = request.data();
    serde_json::from_str(cuerpo["messages"][1]["content"].as_str().unwrap()).unwrap()
}

/// Un boletín válido para la zona del pedido, con `{H1}` si se ofrece.
fn valido(pedido: &Value) -> Value {
    let zona = pedido["zona"].as_str().unwrap();
    let con_h1 = pedido["hechos"].as_array().unwrap().iter().any(|h| h["id"] == "H1");
    let guias: Vec<&str> = pedido["guias"].as_array().unwrap().iter().take(2).map(|g| g["id"].as_str().unwrap()).collect();
    let resumen = if con_h1 {
        format!("En {zona} el Distrito actúa: {{H1}} inmuebles en riesgo crítico bajarían de nivel.")
    } else {
        format!("En {zona} el Distrito actúa para reducir el riesgo.")
    };
    json!({
        "titulo": format!("Prevención en {zona}"),
        "resumen": resumen,
        "que_haremos": ["Trabajar con la comunidad.", "Revisar el avance."],
        "guias": guias,
        "sms": format!("Zona {zona}: hay un plan de prevención. Lee el boletín."),
    })
}

fn servidor_valido() -> client::HttpFake {
    client::fake()
        .with(URL_CHAT, |request: &client::Request| respuesta(&valido(&pedido_de(request)).to_string()))
        .prevent_stray_requests()
}

fn chats(http: &client::HttpFake) -> Vec<client::Request> {
    http.sent().into_iter().filter(|r| r.url().contains("/chat/completions")).collect()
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

fn zona_de_prueba() -> Zona {
    Zona {
        codigo: "ZD-01".to_owned(),
        tipo: "deslizamiento".to_owned(),
        medida: "obra".to_owned(),
        estado: EstadoIntervencion::Aprobada,
        nivel: Some("alto"),
        hechos: boletines::hechos("ZD-01", 12),
    }
}

fn texto(resumen: &str) -> Texto {
    Texto {
        titulo: "Prevención en ZD-01".to_owned(),
        resumen: resumen.to_owned(),
        que_haremos: vec!["Construir una obra.".to_owned()],
        guias: vec![guias::para("deslizamiento")[0].id.clone()],
        sms: "Zona ZD-01: hay un plan.".to_owned(),
    }
}

fn motivo(t: &Texto) -> Option<String> {
    let z = zona_de_prueba();
    boletines::verificar(t, &z.codigo, &z.tipo, &z.hechos).err().map(|r| r.motivo)
}

// ------------------------------------------------------------------ redacción y contrato (S5, S10)

#[laravel::test(app = con_ia)]
async fn redactar_crea_un_borrador_por_zona_con_el_contrato(app: Application) -> laravel::Result<()> {
    let planeacion = usuario(Rol::Planeacion).await?;
    let http = servidor_valido();
    encender(&app, &planeacion, true).await;
    let (decision, intervenciones) = aprobar(&app, &planeacion).await;
    assert!(chats(&http).is_empty(), "aprobar no llama al modelo");

    let response = redactar(&app, &planeacion, decision).await;
    response.assert_ok();
    let cuerpo = response.json();
    assert_eq!(cuerpo["con_ia"], intervenciones.len());
    assert_eq!(cuerpo["con_plantilla"], 0);
    let lista = cuerpo["boletines"].as_array().unwrap();
    assert_eq!(lista.len(), intervenciones.len());
    assert_eq!(chats(&http).len(), intervenciones.len(), "una petición por zona");

    let b = &lista[0];
    for campo in [
        "id", "decision_id", "zona", "amenaza", "medida", "estado", "texto_de", "motivo_plantilla", "plantilla", "vista", "hechos",
        "guias_disponibles", "modelo", "origen", "ms", "creado_en", "publicado_en",
    ] {
        assert!(b.get(campo).is_some(), "falta «{campo}»");
    }
    assert_eq!(b["decision_id"], decision);
    assert_eq!(b["estado"], "borrador");
    assert_eq!(b["texto_de"], "ia");
    assert_eq!(b["motivo_plantilla"], Value::Null);
    assert_eq!(b["modelo"], "modelo-de-prueba");
    assert_eq!(b["origen"], "Servidor QVAC");
    assert_eq!(b["publicado_en"], Value::Null);
    assert_eq!(b["vista"]["cuando_llamar"], CUANDO_LLAMAR);
    assert_eq!(CUANDO_LLAMAR, "En una emergencia llama al 123. Para reportes y trámites del Distrito, Línea 195.");
    let acciones = b["vista"]["acciones"].as_array().unwrap();
    assert_eq!(acciones.len(), 2);
    for a in acciones {
        assert!(a["texto"].is_string() && a["fuente"].is_string() && a["url"].is_string() && a["id"].is_string());
    }
    if let Some(h1) = b["hechos"].as_array().unwrap().first() {
        assert_eq!(h1["id"], "H1");
        assert_eq!(h1["texto"], "Inmuebles en riesgo crítico que bajarían de nivel en la zona");
        assert_eq!(h1["unidad"], "inmuebles");
        assert!(b["plantilla"]["resumen"].as_str().unwrap().contains("{H1}"));
        assert!(b["vista"]["resumen"].as_str().unwrap().contains(h1["valor"].as_str().unwrap()));
    }
    app.assert_database_count("boletines", intervenciones.len() as u64).await;

    let lista = app.get(format!("/api/boletines?decision={decision}")).acting_as(&planeacion).await;
    lista.assert_ok();
    assert_eq!(lista.json()["boletines"].as_array().unwrap().len(), intervenciones.len());
    Ok(())
}

// ------------------------------------------------------------------ qué sale al modelo (S4, prueba 1)

#[laravel::test(app = con_ia)]
async fn al_modelo_sale_solo_lo_que_permite_s4(app: Application) -> laravel::Result<()> {
    let planeacion = usuario(Rol::Planeacion).await?;
    let http = servidor_valido();
    encender(&app, &planeacion, true).await;
    let (decision, intervenciones) = aprobar(&app, &planeacion).await;
    redactar(&app, &planeacion, decision).await.assert_ok();

    let zonas: Vec<&str> = intervenciones.iter().map(|i| i["zona"].as_str().unwrap()).collect();
    let costos: Vec<String> = intervenciones.iter().map(|i| i["costo"].to_string()).collect();
    let enviados = chats(&http);
    assert_eq!(enviados.len(), zonas.len());
    for request in &enviados {
        let cuerpo = request.data();
        assert!(cuerpo.get("tools").is_none(), "sin herramientas");
        assert_eq!(cuerpo["response_format"]["type"], "json_schema");
        assert_eq!(cuerpo["response_format"]["json_schema"]["strict"], true);
        let mensajes = cuerpo["messages"].as_array().unwrap();
        assert_eq!(mensajes.len(), 2);

        let pedido = pedido_de(request);
        let mut claves: Vec<&String> = pedido.as_object().unwrap().keys().collect();
        claves.sort();
        assert_eq!(claves, ["amenaza", "estado_intervencion", "guias", "hechos", "medida", "nivel", "zona"]);
        let propia = pedido["zona"].as_str().unwrap();
        for h in pedido["hechos"].as_array().unwrap() {
            assert_eq!(h["id"], "H1");
            assert!(h["valor"].as_str().unwrap().parse::<u64>().unwrap() >= MINIMO_PUBLICO);
        }
        for g in pedido["guias"].as_array().unwrap() {
            let mut claves: Vec<&String> = g.as_object().unwrap().keys().collect();
            claves.sort();
            assert_eq!(claves, ["id", "texto"]);
            assert!(guias::todas().iter().any(|r| r.id == g["id"].as_str().unwrap()), "solo guías revisadas");
        }

        let texto = String::from_utf8_lossy(request.body()).to_string();
        for prohibido in [MONTO.to_string(), NOTA.to_owned(), "Más críticos primero".to_owned(), "criticos".to_owned()]
            .iter()
            .chain(&costos)
        {
            assert!(!texto.contains(prohibido.as_str()), "salió «{prohibido}»");
        }
        for prohibido in ["INM-", "HOG-", "+57", "Calle", "Carrera", "\"bar\""] {
            assert!(!texto.contains(prohibido), "salió «{prohibido}»");
        }
        // El sistema nombra montos y costos para prohibirlos; el pedido de la zona no los lleva...
        for prohibido in ["costo", "monto", "gasto", "nota", "criterio", "estrategia"] {
            assert!(!pedido.to_string().contains(prohibido), "salió «{prohibido}»");
        }
        for otra in zonas.iter().filter(|z| **z != propia) {
            assert!(!texto.contains(otra), "salió la zona ajena {otra}");
        }
    }
    Ok(())
}

#[test]
fn h1_no_se_ofrece_bajo_el_minimo_publico() {
    assert!(boletines::hechos("ZD-01", MINIMO_PUBLICO as i64 - 1).is_empty());
    let h = boletines::hechos("ZD-01", MINIMO_PUBLICO as i64);
    assert_eq!(h.len(), 1);
    assert_eq!(h[0].id, "H1");
    assert_eq!(h[0].valor, MINIMO_PUBLICO.to_string());
}

// ------------------------------------------------------------------ verificación (S6, prueba 2)

#[test]
fn la_verificacion_rechaza_cifras_marcas_ids_meses_plazos_y_zonas_ajenas() {
    assert_eq!(motivo(&texto("Con el plan {H1} inmuebles bajarían de nivel.")), None);
    assert_eq!(motivo(&texto("Con el plan (H1) bajan los críticos.")), None, "una cita entre paréntesis se quita");
    assert_eq!(motivo(&texto("Con el plan 12 inmuebles bajan.")).as_deref(), Some(boletines::CIFRA));
    assert_eq!(motivo(&texto("También en ZD-02 hay obra.")).as_deref(), Some(boletines::CIFRA));
    assert_eq!(motivo(&texto("Con el plan {H2} bajan.")).as_deref(), Some(boletines::MARCA));
    assert_eq!(motivo(&texto("Con el plan {H 1} bajan.")).as_deref(), Some(boletines::MARCA));
    assert_eq!(motivo(&texto("Con el plan {h1} bajan.")).as_deref(), Some(boletines::MARCA));
    let id = &guias::para("deslizamiento")[0].id;
    assert_eq!(motivo(&texto(&format!("Sigue la guía {id}."))).as_deref(), Some(boletines::ID_GUIA));
    for plazo in ["La obra empieza en marzo.", "Terminamos mañana.", "Llegamos la próxima semana.", "Será este mes.", "Antes de terminar este año.", "Listo en pocos días."] {
        assert_eq!(motivo(&texto(plazo)).as_deref(), Some(boletines::PLAZO), "{plazo}");
    }

    let mut sin_h1 = texto("Con el plan {H1} bajan.");
    let z = zona_de_prueba();
    assert!(boletines::verificar(&sin_h1, &z.codigo, &z.tipo, &[]).is_err(), "sin H1 ofrecido, la marca no vale");

    sin_h1.resumen = "Bien.".to_owned();
    sin_h1.sms = format!("Zona ZD-01. {}", "a".repeat(150));
    assert_eq!(motivo(&sin_h1).as_deref(), Some("El SMS puede tener hasta 160 caracteres."));

    let mut guias_malas = texto("Bien.");
    guias_malas.guias = vec!["inundacion-limpiar-canales".to_owned()];
    assert_eq!(motivo(&guias_malas).as_deref(), Some(boletines::GUIA), "guía de otra amenaza");
    guias_malas.guias = vec!["no-existe".to_owned()];
    assert_eq!(motivo(&guias_malas).as_deref(), Some(boletines::GUIA));
    let una = guias::para("deslizamiento")[0].id.clone();
    guias_malas.guias = vec![una.clone(), una];
    assert_eq!(motivo(&guias_malas).as_deref(), Some(boletines::GUIA), "repetida");
}

#[test]
fn las_longitudes_se_miden_con_las_marcas_puestas() {
    let z = Zona { hechos: boletines::hechos("ZD-01", 5), ..zona_de_prueba() };
    // 76 letras + «{H1}» (4) = 80 con marca; 77 con el valor «5»: pasa.
    let mut t = texto("Bien.");
    t.titulo = format!("{} {{H1}}", "a".repeat(75));
    assert!(boletines::verificar(&t, &z.codigo, &z.tipo, &z.hechos).is_ok());
    t.titulo = format!("{} {{H1}}", "a".repeat(79));
    assert!(boletines::verificar(&t, &z.codigo, &z.tipo, &z.hechos).is_err());
}

#[test]
fn la_plantilla_pasa_la_misma_verificacion_en_cada_medida_y_amenaza() {
    for tipo in ["inundacion", "deslizamiento", "incendio_forestal"] {
        for medida in ["reubicar", "obra", "mejoramiento", "vigilar", "comunicar"] {
            for bajan in [0, 12] {
                let z = Zona { tipo: tipo.to_owned(), medida: medida.to_owned(), hechos: boletines::hechos("ZD-01", bajan), ..zona_de_prueba() };
                let t = boletines::plantilla(&z);
                assert_eq!(boletines::verificar(&t, &z.codigo, &z.tipo, &z.hechos), Ok(()), "{tipo} {medida} {bajan}");
                assert_eq!(t.guias.len(), 3);
                assert_eq!(t.guias, z.guias().iter().take(3).map(|g| g.id.clone()).collect::<Vec<_>>());
            }
        }
    }
}

#[laravel::test(app = con_ia)]
async fn una_respuesta_que_no_pasa_se_reintenta_una_vez_y_cae_a_la_plantilla(app: Application) -> laravel::Result<()> {
    let planeacion = usuario(Rol::Planeacion).await?;
    // Como en la prueba en vivo: el modelo escribe ids de guía y una marca dentro del `sms`.
    let http = client::fake()
        .with(URL_CHAT, |request: &client::Request| {
            let pedido = pedido_de(request);
            let mut malo = valido(&pedido);
            let id = pedido["guias"][0]["id"].as_str().unwrap();
            malo["sms"] = json!(format!("Sigue {id} y llama al 123."));
            respuesta(&malo.to_string())
        })
        .prevent_stray_requests();
    encender(&app, &planeacion, true).await;
    let (decision, intervenciones) = aprobar(&app, &planeacion).await;

    let cuerpo = redactar(&app, &planeacion, decision).await.json();
    assert_eq!(cuerpo["con_ia"], 0);
    assert_eq!(cuerpo["con_plantilla"], intervenciones.len());
    assert_eq!(chats(&http).len(), 2 * intervenciones.len(), "un reintento por zona");
    let segunda = chats(&http)[1].data();
    assert_eq!(segunda["messages"].as_array().unwrap().len(), 4);
    for b in cuerpo["boletines"].as_array().unwrap() {
        assert_eq!(b["texto_de"], "plantilla");
        assert_eq!(b["motivo_plantilla"], boletines::NO_PASO);
        assert_eq!(b["modelo"], Value::Null);
        let sms = b["vista"]["sms"].as_str().unwrap().replace(b["zona"].as_str().unwrap(), "");
        assert!(!sms.chars().any(|c| c.is_ascii_digit()), "{sms}");
    }
    Ok(())
}

#[laravel::test(app = con_ia)]
async fn con_el_servidor_ocupado_sale_la_plantilla_y_no_se_insiste(app: Application) -> laravel::Result<()> {
    let planeacion = usuario(Rol::Planeacion).await?;
    let http = client::fake()
        .with(URL_CHAT, client::response().status(503).body("The server is busy, try again later"))
        .prevent_stray_requests();
    encender(&app, &planeacion, true).await;
    let (decision, intervenciones) = aprobar(&app, &planeacion).await;

    let response = redactar(&app, &planeacion, decision).await;
    response.assert_ok();
    let cuerpo = response.json();
    assert_eq!(cuerpo["con_plantilla"], intervenciones.len());
    let n = chats(&http).len();
    assert!((5..=5 * intervenciones.len()).contains(&n), "cinco intentos por zona que alcanzó a llamar: {n}");
    for b in cuerpo["boletines"].as_array().unwrap() {
        assert_eq!(b["motivo_plantilla"], boletines::SIN_SERVIDOR);
        assert_eq!(b["estado"], "borrador");
    }
    Ok(())
}

// ------------------------------------------------------------------ roles y switch (prueba 4, S9)

#[laravel::test(app = con_ia)]
async fn campo_publico_y_sin_sesion_reciben_403_en_todo(app: Application) -> laravel::Result<()> {
    let planeacion = usuario(Rol::Planeacion).await?;
    let _http = servidor_valido();
    encender(&app, &planeacion, true).await;
    let (decision, _) = aprobar(&app, &planeacion).await;
    let id = redactar(&app, &planeacion, decision).await.json()["boletines"][0]["id"].as_u64().unwrap();

    for rol in [Some(Rol::Campo), Some(Rol::Publico), None] {
        let user = match rol {
            Some(r) => Some(usuario(r).await?),
            None => None,
        };
        let pedidos = [
            app.post(format!("/api/decisiones/{decision}/boletines")),
            app.get(format!("/api/boletines?decision={decision}")),
            app.patch(format!("/api/boletines/{id}")).json(json!({ "titulo": "Otro" })),
            app.post(format!("/api/boletines/{id}/publicar")),
            app.post(format!("/api/boletines/{id}/retirar")),
        ];
        for pedido in pedidos {
            let pedido = match &user {
                Some(u) => pedido.acting_as(u),
                None => pedido,
            };
            pedido.await.assert_forbidden();
        }
    }
    let b = Boletin::find_or_fail(id).await?;
    assert_eq!(b.estado, EstadoBoletin::Borrador);
    Ok(())
}

#[laravel::test(app = con_ia)]
async fn redactar_con_la_ia_apagada_da_422(app: Application) -> laravel::Result<()> {
    let planeacion = usuario(Rol::Planeacion).await?;
    let http = client::fake().prevent_stray_requests();
    let (decision, _) = aprobar(&app, &planeacion).await;

    let response = redactar(&app, &planeacion, decision).await;
    response.assert_status(422);
    assert_eq!(response.json()["errors"]["ia"][0], "La IA está apagada. Enciéndela para redactar boletines.");
    http.assert_nothing_sent();
    app.assert_database_count("boletines", 0).await;
    Ok(())
}

#[laravel::test]
async fn redactar_sin_ia_configurada_da_422(app: Application) -> laravel::Result<()> {
    let planeacion = usuario(Rol::Planeacion).await?;
    let http = client::fake().prevent_stray_requests();
    let (decision, _) = aprobar(&app, &planeacion).await;

    let response = redactar(&app, &planeacion, decision).await;
    response.assert_status(422);
    assert!(response.json()["errors"]["ia"][0].as_str().unwrap().contains("QVAC_URL"));
    http.assert_nothing_sent();
    Ok(())
}

// ------------------------------------------------------------------ estados (S9)

async fn estados(decision: u64, zona: &str) -> laravel::Result<Vec<EstadoBoletin>> {
    Ok(Boletin::query()
        .filter(Boletin::decision_id.eq(decision) & Boletin::zona.eq(zona))
        .order_by(Boletin::id)
        .get()
        .await?
        .into_iter()
        .map(|b| b.estado)
        .collect())
}

#[laravel::test(app = con_ia)]
async fn un_borrador_y_un_publicado_por_zona_y_redactar_no_toca_el_publicado(app: Application) -> laravel::Result<()> {
    use EstadoBoletin::{Borrador, Publicado, Retirado};
    let planeacion = usuario(Rol::Planeacion).await?;
    let _http = servidor_valido();
    encender(&app, &planeacion, true).await;
    let (decision, _) = aprobar(&app, &planeacion).await;

    let primero = redactar(&app, &planeacion, decision).await.json()["boletines"][0].clone();
    let zona = primero["zona"].as_str().unwrap().to_owned();
    let publicado = app.post(format!("/api/boletines/{}/publicar", primero["id"])).acting_as(&planeacion).await;
    publicado.assert_ok();
    assert_eq!(publicado.json()["estado"], "publicado");
    assert!(publicado.json()["publicado_en"].is_string());
    let b = Boletin::find_or_fail(primero["id"].as_u64().unwrap()).await?;
    assert_eq!(b.publicado_por, Some(planeacion.id));

    redactar(&app, &planeacion, decision).await.assert_ok();
    assert_eq!(estados(decision, &zona).await?, [Publicado, Borrador]);
    let tercero = redactar(&app, &planeacion, decision).await.json()["boletines"][0].clone();
    assert_eq!(estados(decision, &zona).await?, [Publicado, Retirado, Borrador], "redactar retira el borrador anterior");

    app.post(format!("/api/boletines/{}/publicar", primero["id"])).acting_as(&planeacion).json(json!({})).await.assert_status(422);
    app.post(format!("/api/boletines/{}/publicar", tercero["id"])).acting_as(&planeacion).await.assert_ok();
    assert_eq!(estados(decision, &zona).await?, [Retirado, Retirado, Publicado], "el publicado anterior se retira");

    app.post(format!("/api/boletines/{}/retirar", tercero["id"])).acting_as(&planeacion).await.assert_ok();
    assert_eq!(estados(decision, &zona).await?, [Retirado, Retirado, Retirado]);
    app.post(format!("/api/boletines/{}/retirar", tercero["id"])).acting_as(&planeacion).json(json!({})).await.assert_status(422);
    Ok(())
}

#[laravel::test(app = con_ia)]
async fn editar_pasa_por_las_mismas_reglas(app: Application) -> laravel::Result<()> {
    let planeacion = usuario(Rol::Planeacion).await?;
    let _http = servidor_valido();
    encender(&app, &planeacion, true).await;
    let (decision, _) = aprobar(&app, &planeacion).await;
    let b = redactar(&app, &planeacion, decision).await.json()["boletines"][0].clone();
    let (id, zona) = (b["id"].as_u64().unwrap(), b["zona"].as_str().unwrap().to_owned());
    let ruta = format!("/api/boletines/{id}");
    let editar = |cuerpo: Value| app.patch(ruta.clone()).acting_as(&planeacion).json(cuerpo);

    let r = editar(json!({ "resumen": "Bajan 12 inmuebles." })).await;
    r.assert_status(422);
    assert_eq!(r.json()["errors"]["resumen"][0], boletines::CIFRA);
    let r = editar(json!({ "sms": "La obra termina en enero." })).await;
    r.assert_status(422);
    assert_eq!(r.json()["errors"]["sms"][0], boletines::PLAZO);
    let id_guia = b["guias_disponibles"][0]["id"].as_str().unwrap().to_owned();
    let r = editar(json!({ "que_haremos": ["Bien.", format!("Ver {id_guia}.")] })).await;
    r.assert_status(422);
    assert_eq!(r.json()["errors"]["que_haremos.1"][0], boletines::ID_GUIA);
    let r = editar(json!({ "guias": ["no-existe"] })).await;
    assert_eq!(r.json()["errors"]["guias"][0], boletines::GUIA);
    assert_eq!(Boletin::find_or_fail(id).await?.contenido.0["plantilla"], b["plantilla"], "lo rechazado no cambia nada");

    let r = editar(json!({ "titulo": format!("Nuevo boletín de {zona}"), "guias": [id_guia] })).await;
    r.assert_ok();
    let editado = r.json();
    assert_eq!(editado["plantilla"]["titulo"], format!("Nuevo boletín de {zona}"));
    assert_eq!(editado["plantilla"]["resumen"], b["plantilla"]["resumen"], "lo que no viene queda igual");
    assert_eq!(editado["vista"]["acciones"].as_array().unwrap().len(), 1);

    app.post(format!("/api/boletines/{id}/publicar")).acting_as(&planeacion).await.assert_ok();
    let r = editar(json!({ "titulo": "Otro" })).await;
    r.assert_status(422);
    assert_eq!(r.json()["errors"]["estado"][0], "Solo se edita un borrador.");
    Ok(())
}

// ------------------------------------------------------------------ IA apagada, cancelar y panel (pruebas 5, 6, 9)

#[laravel::test(app = con_ia)]
async fn publicar_editar_y_retirar_funcionan_con_la_ia_apagada(app: Application) -> laravel::Result<()> {
    let planeacion = usuario(Rol::Planeacion).await?;
    let http = servidor_valido();
    encender(&app, &planeacion, true).await;
    let (decision, _) = aprobar(&app, &planeacion).await;
    let lista = redactar(&app, &planeacion, decision).await.json()["boletines"].as_array().unwrap().clone();
    let llamadas = chats(&http).len();
    encender(&app, &planeacion, false).await;

    let (a, b) = (&lista[0], &lista[1]);
    app.patch(format!("/api/boletines/{}", a["id"])).acting_as(&planeacion).json(json!({ "titulo": "Plan de la zona" })).await.assert_ok();
    app.post(format!("/api/boletines/{}/publicar", a["id"])).acting_as(&planeacion).await.assert_ok();
    app.post(format!("/api/boletines/{}/retirar", b["id"])).acting_as(&planeacion).await.assert_ok();
    assert_eq!(chats(&http).len(), llamadas, "ninguna llamada nueva al modelo");

    let publico = panel(&app, None).await;
    assert_eq!(publico["zonas"][a["zona"].as_str().unwrap()]["boletin"]["titulo"], "Plan de la zona", "lo publicado sigue visible");
    assert!(publico["zonas"][b["zona"].as_str().unwrap()].get("boletin").is_none());
    Ok(())
}

#[laravel::test(app = con_ia)]
async fn el_panel_publica_solo_el_boletin_publicado_igual_para_los_tres_roles(app: Application) -> laravel::Result<()> {
    let planeacion = usuario(Rol::Planeacion).await?;
    let campo = usuario(Rol::Campo).await?;
    let _http = servidor_valido();
    encender(&app, &planeacion, true).await;
    let (decision, _) = aprobar(&app, &planeacion).await;
    let lista = redactar(&app, &planeacion, decision).await.json()["boletines"].as_array().unwrap().clone();
    let (a, b) = (&lista[0], &lista[1]);
    let (za, zb) = (a["zona"].as_str().unwrap(), b["zona"].as_str().unwrap());
    assert!(panel(&app, None).await["zonas"][za].get("boletin").is_none(), "un borrador no es público");

    app.post(format!("/api/boletines/{}/publicar", a["id"])).acting_as(&planeacion).await.assert_ok();
    let publico = panel(&app, None).await;
    let boletin = &publico["zonas"][za]["boletin"];
    let mut claves: Vec<&String> = boletin.as_object().unwrap().keys().collect();
    claves.sort();
    assert_eq!(claves, ["acciones", "con_ia", "cuando_llamar", "publicado_en", "que_haremos", "resumen", "titulo"]);
    assert_eq!(boletin["con_ia"], true);
    assert_eq!(boletin["titulo"], a["vista"]["titulo"]);
    assert_eq!(boletin["resumen"], a["vista"]["resumen"]);
    for accion in boletin["acciones"].as_array().unwrap() {
        let mut claves: Vec<&String> = accion.as_object().unwrap().keys().collect();
        claves.sort();
        assert_eq!(claves, ["fuente", "texto", "url"]);
    }
    assert!(publico["zonas"][zb].get("boletin").is_none());
    assert!(publico.get("boletin").is_none() && publico.get("boletines").is_none(), "sin clave de primer nivel");
    let texto = publico.to_string();
    assert!(!texto.contains("modelo-de-prueba") && !texto.contains(a["vista"]["sms"].as_str().unwrap()));

    for user in [Some(&planeacion), Some(&campo)] {
        assert_eq!(panel(&app, user).await["zonas"][za]["boletin"], *boletin);
    }
    Ok(())
}

#[laravel::test(app = con_ia)]
async fn cancelar_la_intervencion_retira_sus_boletines(app: Application) -> laravel::Result<()> {
    let planeacion = usuario(Rol::Planeacion).await?;
    let http = servidor_valido();
    encender(&app, &planeacion, true).await;
    let (decision, intervenciones) = aprobar(&app, &planeacion).await;
    let lista = redactar(&app, &planeacion, decision).await.json()["boletines"].as_array().unwrap().clone();
    let a = lista.iter().find(|b| b["zona"] == intervenciones[0]["zona"]).unwrap();
    app.post(format!("/api/boletines/{}/publicar", a["id"])).acting_as(&planeacion).await.assert_ok();
    redactar(&app, &planeacion, decision).await.assert_ok();
    let llamadas = chats(&http).len();

    let zona = intervenciones[0]["zona"].as_str().unwrap();
    app.post(format!("/api/intervenciones/{}/avanzar", intervenciones[0]["id"]))
        .acting_as(&planeacion)
        .json(json!({ "a": "cancelada" }))
        .await
        .assert_ok();
    assert!(estados(decision, zona).await?.iter().all(|e| *e == EstadoBoletin::Retirado));
    assert!(panel(&app, None).await["zonas"][zona].get("boletin").is_none());
    let otra = intervenciones[1]["zona"].as_str().unwrap();
    assert!(estados(decision, otra).await?.contains(&EstadoBoletin::Borrador), "la otra zona no cambia");

    app.post(format!("/api/intervenciones/{}/avanzar", intervenciones[1]["id"]))
        .acting_as(&planeacion)
        .json(json!({ "a": "en_ejecucion" }))
        .await
        .assert_ok();
    assert_eq!(chats(&http).len(), llamadas, "avanzar y cancelar no llaman al modelo");
    Ok(())
}

// ------------------------------------------------------------------ «Usar como aviso» (RF-A7)

async fn publicado(app: &Application, planeacion: &User) -> Value {
    encender(app, planeacion, true).await;
    let (decision, _) = aprobar(app, planeacion).await;
    let b = redactar(app, planeacion, decision).await.json()["boletines"][0].clone();
    app.post(format!("/api/boletines/{}/publicar", b["id"])).acting_as(planeacion).await.json()
}

fn con_telnyx_falso() -> client::HttpFake {
    client::fake()
        .with(URL_CHAT, |request: &client::Request| respuesta(&valido(&pedido_de(request)).to_string()))
        .with("api.telnyx.com/*", json!({ "data": { "id": "msg-1" } }))
        .prevent_stray_requests()
}

#[laravel::test(app = con_ia)]
async fn usar_como_aviso_manda_el_sms_del_boletin_publicado(app: Application) -> laravel::Result<()> {
    let planeacion = usuario(Rol::Planeacion).await?;
    let http = con_telnyx_falso();
    let b = publicado(&app, &planeacion).await;

    let response = app
        .post("/api/avisos")
        .acting_as(&planeacion)
        .json(json!({ "zona": b["zona"], "boletin_id": b["id"] }))
        .await;
    response.assert_created();
    let esperado = b["vista"]["sms"].as_str().unwrap().replace('ó', "o").replace('í', "i").replace('á', "a").replace('ú', "u");
    assert!(esperado.is_ascii(), "{esperado}");
    assert_eq!(response.json()["texto"], esperado.as_str(), "con la misma normalización del aviso manual");
    let sms: Vec<client::Request> = http.sent().into_iter().filter(|r| r.url().contains("telnyx")).collect();
    assert_eq!(sms.len(), 1);
    assert_eq!(sms[0].data()["text"], esperado.as_str());
    Ok(())
}

#[laravel::test(app = con_ia)]
async fn un_boletin_sin_publicar_o_de_otra_version_no_sirve_de_aviso(app: Application) -> laravel::Result<()> {
    let planeacion = usuario(Rol::Planeacion).await?;
    let http = con_telnyx_falso();
    encender(&app, &planeacion, true).await;
    let (decision, _) = aprobar(&app, &planeacion).await;
    let lista = redactar(&app, &planeacion, decision).await.json()["boletines"].as_array().unwrap().clone();
    let (borrador, retirado) = (&lista[0], &lista[1]);
    app.post(format!("/api/boletines/{}/retirar", retirado["id"])).acting_as(&planeacion).await.assert_ok();
    let b = Boletin::find_or_fail(borrador["id"].as_u64().unwrap()).await?;
    let de_otra_version = create!(Boletin {
        version: b.version + 1,
        decision_id: b.decision_id,
        zona: b.zona.clone(),
        estado: EstadoBoletin::Publicado,
        contenido: JsonColumna(b.contenido.0.clone()),
        modelo: None::<String>,
        origen: None::<String>,
        ms: 0,
        creado_por: None::<u64>,
        publicado_por: None::<u64>,
        publicado_en: None::<laravel::time::Timestamp>,
    })
    .await?;

    for (zona, id) in [(&borrador["zona"], json!(borrador["id"])), (&retirado["zona"], json!(retirado["id"])), (&borrador["zona"], json!(de_otra_version.id))] {
        let response = app.post("/api/avisos").acting_as(&planeacion).json(json!({ "zona": zona, "boletin_id": id })).await;
        response.assert_status(422);
        assert_eq!(
            response.json()["errors"]["boletin_id"][0],
            "Solo se puede usar como aviso un boletín publicado de los datos en uso."
        );
    }
    app.assert_database_count("avisos", 0).await;
    assert!(http.sent().iter().all(|r| !r.url().contains("telnyx")));
    Ok(())
}

// ------------------------------------------------------------------ correcciones del verificador (L5)

fn config_ia() -> app::config::ia::Ia {
    app::config::ia::Ia {
        url: Some("https://ia.prueba/v1".to_owned()),
        clave: Some("CLAVE-DE-PRUEBA".to_owned()),
        modelo: Some("modelo-de-prueba".to_owned()),
        origen: "Servidor QVAC".to_owned(),
    }
}

fn zonas_de_prueba(n: usize) -> Vec<Zona> {
    (1..=n).map(|k| Zona { codigo: format!("ZD-0{k}"), ..zona_de_prueba() }).collect()
}

#[laravel::test(app = con_ia)]
async fn sin_presupuesto_todas_las_zonas_salen_con_plantilla_en_orden(app: Application) -> laravel::Result<()> {
    let planeacion = usuario(Rol::Planeacion).await?;
    let http = servidor_valido();
    encender(&app, &planeacion, true).await;

    let lote = boletines::redactar_lote(&config_ia(), Some("modelo-de-prueba"), zonas_de_prueba(5), std::time::Duration::ZERO).await;
    assert_eq!(lote.iter().map(|(z, _)| z.codigo.as_str()).collect::<Vec<_>>(), ["ZD-01", "ZD-02", "ZD-03", "ZD-04", "ZD-05"]);
    assert!(lote.iter().all(|(_, r)| r.motivo == Some(boletines::SIN_TIEMPO)));
    assert!(chats(&http).is_empty());

    let lote = boletines::redactar_lote(&config_ia(), Some("modelo-de-prueba"), zonas_de_prueba(8), boletines::TOTAL).await;
    assert_eq!(lote.iter().map(|(z, _)| z.codigo.as_str()).collect::<Vec<_>>(), ["ZD-01", "ZD-02", "ZD-03", "ZD-04", "ZD-05", "ZD-06", "ZD-07", "ZD-08"], "el orden no cambia");
    assert!(lote.iter().all(|(_, r)| r.texto_de == "ia"));
    Ok(())
}

#[laravel::test(app = con_ia)]
async fn con_la_ia_apagada_a_mitad_del_lote_sale_la_plantilla(app: Application) -> laravel::Result<()> {
    let planeacion = usuario(Rol::Planeacion).await?;
    let http = servidor_valido();
    encender(&app, &planeacion, true).await;
    encender(&app, &planeacion, false).await;

    let lote = boletines::redactar_lote(&config_ia(), Some("modelo-de-prueba"), zonas_de_prueba(4), boletines::TOTAL).await;
    assert_eq!(lote.len(), 4);
    assert!(lote.iter().all(|(_, r)| r.motivo == Some(boletines::APAGADA)));
    assert!(chats(&http).is_empty());
    Ok(())
}

#[test]
fn el_codigo_propio_vale_tal_cual_y_la_plantilla_siempre_pasa() {
    for codigo in ["Z-01", "ZD-0001", "zd-01", "NORTE-1", "ZD-01"] {
        let z = Zona { codigo: codigo.to_owned(), ..zona_de_prueba() };
        let t = boletines::plantilla(&z);
        assert_eq!(boletines::verificar(&t, &z.codigo, &z.tipo, &z.hechos), Ok(()), "{codigo}");
        let pegado = texto(&format!("En {codigo}1 hay obra."));
        assert!(boletines::verificar(&pegado, codigo, &z.tipo, &z.hechos).is_err(), "{codigo} con un dígito pegado");
    }
    let mut otra = texto("En ZD-02 hay obra.");
    otra.titulo = "Prevención".to_owned();
    otra.sms = "Hay un plan.".to_owned();
    assert!(boletines::verificar(&otra, "NORTE-1", "deslizamiento", &[]).is_err(), "un código ajeno no pasa");
}

#[test]
fn una_plantilla_que_no_pasa_no_se_guarda() {
    let z = Zona { codigo: "MARZO-1".to_owned(), ..zona_de_prueba() };
    let r = boletines::con_plantilla(&z, boletines::SIN_SERVIDOR, std::time::Instant::now());
    assert!(boletines::valido(&z, &r).is_err(), "un mes en el código hace fallar la plantilla");
}

#[test]
fn marcas_unidas_por_barra_o_dos_puntos_ids_de_guias_y_que_haremos_vacio() {
    assert_eq!(motivo(&texto("Son {H1}/{H1} casas.")).as_deref(), Some(boletines::MARCA));
    assert_eq!(motivo(&texto("Son {H1}:{H1} casas.")).as_deref(), Some(boletines::MARCA));
    assert_eq!(motivo(&texto("Son {H1}/ casas.")), None);
    // Desde planes S6 todas están revisadas: vale cualquier id del archivo.
    let id = guias::ids().last().unwrap();
    assert_eq!(motivo(&texto(&format!("Lee {id}."))).as_deref(), Some(boletines::ID_GUIA));
    let mut vacio = texto("Bien.");
    vacio.que_haremos = Vec::new();
    assert_eq!(motivo(&vacio), None, "S5: hasta tres, también ninguna");
}

#[test]
fn los_digitos_unicode_se_rechazan_en_cada_texto() {
    for cifra in ["１２", "²", "٣", "Ⅻ", "𝟙", "⑫", "½"] {
        let con = format!("Son {cifra} casas.");
        let mut t = texto("Bien.");
        t.titulo = con.clone();
        assert!(motivo(&t).is_some(), "título {cifra}");
        assert!(motivo(&texto(&con)).is_some(), "resumen {cifra}");
        let mut t = texto("Bien.");
        t.que_haremos = vec![con.clone()];
        assert!(motivo(&t).is_some(), "qué haremos {cifra}");
        let mut t = texto("Bien.");
        t.sms = con;
        assert!(motivo(&t).is_some(), "sms {cifra}");
    }
}

#[test]
fn ningun_texto_de_guia_del_archivo_trae_digitos() {
    for g in serde_json::from_str::<Value>(include_str!("../data/guias.json")).unwrap()["guias"].as_array().unwrap() {
        assert!(!g["texto"].as_str().unwrap().chars().any(char::is_numeric), "{}", g["id"]);
    }
}

#[test]
fn el_sms_se_mide_con_lo_que_se_envia() {
    let mut t = texto("Bien.");
    t.sms = format!("Zona ZD-01 {}", "ó".repeat(149));
    assert_eq!(motivo(&t), None);
    t.sms.push('ó');
    assert!(motivo(&t).is_some());
}

/// Un boletín guardado a mano para probar lo que la API no deja crear.
async fn guardado(decision: &Value, zona: &str, version_mas: i64, estado: EstadoBoletin, plantilla: Value) -> laravel::Result<Boletin> {
    let d = Decision::find_or_fail(decision.as_u64().unwrap()).await?;
    create!(Boletin {
        version: d.version + version_mas,
        decision_id: d.id,
        zona: zona.to_owned(),
        estado,
        contenido: JsonColumna(json!({ "tipo": "deslizamiento", "medida": "obra", "texto_de": "plantilla", "motivo_plantilla": null, "plantilla": plantilla, "hechos": [] })),
        modelo: None::<String>,
        origen: None::<String>,
        ms: 0,
        creado_por: None::<u64>,
        publicado_por: None::<u64>,
        publicado_en: Some(laravel::now()),
    })
    .await
}

fn plantilla_rota(zona: &str) -> Value {
    json!({ "titulo": "Son 12", "resumen": "En enero", "que_haremos": [], "guias": [], "sms": format!("Zona {zona} 7") })
}

#[laravel::test(app = con_ia)]
async fn un_boletin_en_blanco_no_se_publica_ni_sirve_de_aviso(app: Application) -> laravel::Result<()> {
    let planeacion = usuario(Rol::Planeacion).await?;
    let http = con_telnyx_falso();
    let (decision, intervenciones) = aprobar(&app, &planeacion).await;
    let zona = intervenciones[0]["zona"].as_str().unwrap();

    let borrador = guardado(&json!(decision), zona, 0, EstadoBoletin::Borrador, plantilla_rota(zona)).await?;
    let r = app.post(format!("/api/boletines/{}/publicar", borrador.id)).acting_as(&planeacion).json(json!({})).await;
    r.assert_status(422);
    assert_eq!(r.json()["errors"]["estado"][0], boletines::EN_BLANCO);

    let publicado = guardado(&json!(decision), zona, 0, EstadoBoletin::Publicado, plantilla_rota(zona)).await?;
    let r = app.post("/api/avisos").acting_as(&planeacion).json(json!({ "zona": zona, "boletin_id": publicado.id })).await;
    r.assert_status(422);
    assert_eq!(r.json()["errors"]["boletin_id"][0], boletines::EN_BLANCO);
    assert!(http.sent().is_empty());
    Ok(())
}

#[laravel::test(app = con_ia)]
async fn no_se_publica_ni_se_guarda_un_boletin_de_una_intervencion_cancelada(app: Application) -> laravel::Result<()> {
    let planeacion = usuario(Rol::Planeacion).await?;
    let _http = servidor_valido();
    let (decision, intervenciones) = aprobar(&app, &planeacion).await;
    let zona = intervenciones[0]["zona"].as_str().unwrap();
    let actual = laravel::resolve::<app::services::panel::Panel>().await?.actual();
    let i = Intervencion::find_or_fail(intervenciones[0]["id"].as_u64().unwrap()).await?;
    assert!(actual.motor().is_some());
    let z = Zona { codigo: zona.to_owned(), hechos: Vec::new(), ..zona_de_prueba() };
    let redaccion = boletines::con_plantilla(&z, boletines::SIN_SERVIDOR, std::time::Instant::now());
    let borrador = guardado(&json!(decision), zona, 0, EstadoBoletin::Borrador, json!(redaccion.texto)).await?;

    app.post(format!("/api/intervenciones/{}/avanzar", i.id)).acting_as(&planeacion).json(json!({ "a": "cancelada" })).await.assert_ok();
    laravel::model::update!(Boletin::query().filter(Boletin::id.eq(borrador.id)) { estado: EstadoBoletin::Borrador }).await?;
    let r = app.post(format!("/api/boletines/{}/publicar", borrador.id)).acting_as(&planeacion).json(json!({})).await;
    r.assert_status(422);
    assert_eq!(r.json()["errors"]["estado"][0], boletines::CANCELADA);

    // Redactado antes de cancelar, guardado después: la zona cancelada se salta.
    let d = Decision::find_or_fail(decision).await?;
    let (guardados, sin_boletin) = boletines::guardar(&d, vec![(z, redaccion)], Some(planeacion.id)).await?;
    assert!(guardados.is_empty());
    assert_eq!(sin_boletin[0]["zona"], zona);
    Ok(())
}

#[laravel::test(app = con_ia)]
async fn un_publicado_de_otra_version_no_sale_en_el_panel(app: Application) -> laravel::Result<()> {
    let planeacion = usuario(Rol::Planeacion).await?;
    let (decision, intervenciones) = aprobar(&app, &planeacion).await;
    let zona = intervenciones[0]["zona"].as_str().unwrap();
    let z = Zona { codigo: zona.to_owned(), ..zona_de_prueba() };
    guardado(&json!(decision), zona, 1, EstadoBoletin::Publicado, json!(boletines::plantilla(&z))).await?;
    assert!(panel(&app, None).await["zonas"][zona].get("boletin").is_none());
    Ok(())
}

#[laravel::test(app = con_ia)]
async fn aprobar_y_avanzar_no_hacen_ninguna_peticion_externa(app: Application) -> laravel::Result<()> {
    let planeacion = usuario(Rol::Planeacion).await?;
    let http = client::fake().prevent_stray_requests();
    let (_, intervenciones) = aprobar(&app, &planeacion).await;
    app.post(format!("/api/intervenciones/{}/avanzar", intervenciones[0]["id"]))
        .acting_as(&planeacion)
        .json(json!({ "a": "en_ejecucion" }))
        .await
        .assert_ok();
    http.assert_nothing_sent();
    Ok(())
}

// ------------------------------------------------------------------ cifras en palabras (ia-boletin T3, S6)

/// Ejemplos del verificador independiente: cifras escritas con palabras.
const EN_PALABRAS: [&str; 5] = [
    "Los críticos pasan de ochenta y ocho a setenta y cuatro.",
    "El plan protege a doscientas familias.",
    "Son ochenta y cinco viviendas.",
    "En dos semanas empieza la obra.",
    "La obra se hace en cuarenta días.",
];

#[test]
fn las_cifras_en_palabras_se_rechazan_en_cada_texto_y_al_editar() {
    for frase in EN_PALABRAS.iter().chain(&["VEINTIDÓS familias.", "Unas Cuatrocientas casas.", "Una docena de casas."]) {
        assert_eq!(motivo(&texto(frase)).as_deref(), Some("cifra en palabras"), "{frase}");
        let mut t = texto("Bien.");
        t.sms = (*frase).to_owned();
        assert_eq!(motivo(&t).as_deref(), Some("cifra en palabras"), "sms: {frase}");
        let mut t = texto("Bien.");
        t.que_haremos = vec![(*frase).to_owned()];
        assert_eq!(motivo(&t).as_deref(), Some("cifra en palabras"), "que_haremos: {frase}");
    }
    for frase in ["Un plan para una zona: primero la obra y luego la segunda visita.", "Uno de los barrios tiene una obra; la tercera fase sigue."] {
        assert_eq!(motivo(&texto(frase)), None, "{frase}");
    }
}

// ------------------------------------------------------------------ varios planes (planes S2)

#[laravel::test(app = con_ia)]
async fn cada_plan_redacta_los_boletines_de_sus_zonas(app: Application) -> laravel::Result<()> {
    let planeacion = usuario(Rol::Planeacion).await?;
    let _http = servidor_valido();
    encender(&app, &planeacion, true).await;
    let (primera, de_la_primera) = aprobar(&app, &planeacion).await;
    let (segunda, de_la_segunda) = aprobar(&app, &planeacion).await;
    let zonas = |l: &[Value]| l.iter().map(|i| i["zona"].as_str().unwrap().to_owned()).collect::<Vec<_>>();
    assert!(zonas(&de_la_segunda).iter().all(|z| !zonas(&de_la_primera).contains(z)));

    for (decision, intervenciones) in [(primera, &de_la_primera), (segunda, &de_la_segunda)] {
        let response = redactar(&app, &planeacion, decision).await;
        response.assert_ok();
        let lista = response.json()["boletines"].as_array().unwrap().clone();
        assert_eq!(zonas(&lista), zonas(intervenciones), "decisión {decision}");
    }
    Ok(())
}

/// Si la decisión se borró mientras se redactaba (reinicio de la demo), guardar responde 404 y no deja borradores.
#[laravel::test(app = con_ia)]
async fn guardar_boletines_de_una_decision_borrada_es_404_sin_fila(app: Application) -> laravel::Result<()> {
    let planeacion = usuario(Rol::Planeacion).await?;
    let (decision, intervenciones) = aprobar(&app, &planeacion).await;
    let d = Decision::find_or_fail(decision).await?;
    let z = Zona { codigo: intervenciones[0]["zona"].as_str().unwrap().to_owned(), ..zona_de_prueba() };
    let redaccion = boletines::con_plantilla(&z, boletines::SIN_SERVIDOR, std::time::Instant::now());
    for tabla in ["intervencion_eventos", "intervenciones", "decisiones"] {
        laravel::db::table(tabla).delete().await?;
    }
    let error = boletines::guardar(&d, vec![(z, redaccion)], Some(planeacion.id)).await.unwrap_err();
    assert_eq!(error.status().as_u16(), 404);
    assert_eq!(laravel::db::table("boletines").count().await?, 0);
    Ok(())
}
