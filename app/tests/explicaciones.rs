//! Biblioteca de explicaciones para «Mi vivienda» (ia-biblioteca S2 a S10 y sección 9 del reto 2):
//! combinaciones, generación contra un servidor de IA falso, verificación, plantilla fija, estados y
//! rutas de Planeación. Nunca se llama al servidor real.

use std::time::Duration;

use app::config::ia::Ia;
use app::models::{EstadoExplicacion, Explicacion, Rol, User};
use app::services::explicaciones::{self, Combinacion, Texto};
use app::services::guias;
use app::services::panel::Panel;
use laravel::http::client;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::Value;

const URL_CHAT: &str = "ia.prueba/v1/chat/completions";
/// Tríos (amenaza de la zona, nivel y medida de la vivienda) de los datos del reto.
const COMBINACIONES_DEL_EJEMPLO: usize = 25;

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

async fn encender(app: &Application, user: &User, encendida: bool) {
    app.post("/api/ia").acting_as(user).json(json!({ "encendida": encendida })).await.assert_ok();
}

async fn generar(app: &Application, user: &User, cuerpo: Value) -> TestResponse {
    app.post("/api/explicaciones/generar").acting_as(user).json(cuerpo).await
}

fn respuesta(contenido: &str) -> Value {
    json!({ "choices": [{ "finish_reason": "stop", "message": { "role": "assistant", "content": contenido } }] })
}

fn pedido_de(request: &client::Request) -> Value {
    serde_json::from_str(request.data()["messages"][1]["content"].as_str().unwrap()).unwrap()
}

/// Una explicación válida para la combinación del pedido, con marcadores de la lista.
fn valida(pedido: &Value) -> Value {
    let guias: Vec<&str> = pedido["guias"].as_array().unwrap().iter().take(2).map(|g| g["id"].as_str().unwrap()).collect();
    json!({
        "resumen": "Tu vivienda en {barrio} tiene riesgo {nivel}, con un puntaje de {puntaje}.",
        "por_que": ["La amenaza de la zona es alta.", "La medida protege a las familias."],
        "guias": guias,
    })
}

fn servidor_valido() -> client::HttpFake {
    client::fake()
        .with(URL_CHAT, |request: &client::Request| respuesta(&valida(&pedido_de(request)).to_string()))
        .prevent_stray_requests()
}

fn chats(http: &client::HttpFake) -> Vec<client::Request> {
    http.sent().into_iter().filter(|r| r.url().contains("/chat/completions")).collect()
}

async fn combinaciones() -> laravel::Result<Vec<Combinacion>> {
    let actual = laravel::resolve::<Panel>().await?.actual();
    Ok(explicaciones::combinaciones(actual.motor().unwrap()))
}

fn texto(resumen: &str) -> Texto {
    Texto {
        resumen: resumen.to_owned(),
        por_que: vec!["La amenaza de la zona es alta.".to_owned()],
        guias: vec![guias::para("inundacion")[0].id.clone()],
    }
}

// ------------------------------------------------------------------ combinaciones (S2)

#[laravel::test]
async fn las_combinaciones_salen_de_la_version_activa_con_clave_legible(_app: Application) -> laravel::Result<()> {
    let combinaciones = combinaciones().await?;
    assert!(!combinaciones.is_empty());
    let mut claves: Vec<String> = combinaciones.iter().map(Combinacion::clave).collect();
    let total = claves.len();
    claves.dedup();
    assert_eq!(claves.len(), total, "sin repetidas");
    for c in &combinaciones {
        let clave = c.clave();
        assert_eq!(clave, format!("{}|{}|{}", c.amenaza, c.nivel, c.medida));
        assert!(["inundacion", "deslizamiento", "incendio"].contains(&c.amenaza.as_str()), "{clave}");
        assert!(["critico", "alto", "medio", "bajo"].contains(&c.nivel.as_str()), "{clave}");
        assert_eq!(Combinacion::de_clave(&clave).as_ref(), Some(c));
    }
    Ok(())
}

// ------------------------------------------------------------------ generación y contrato (S4, S7)

#[laravel::test(app = con_ia)]
async fn generar_crea_un_borrador_por_combinacion_con_el_contrato(app: Application) -> laravel::Result<()> {
    let planeacion = usuario(Rol::Planeacion).await?;
    let http = servidor_valido();
    encender(&app, &planeacion, true).await;
    let total = combinaciones().await?.len();

    let response = generar(&app, &planeacion, json!({})).await;
    response.assert_ok();
    let cuerpo = response.json();
    assert_eq!(cuerpo["pendientes"], 0);
    let resultado = cuerpo["resultado"].as_array().unwrap();
    assert_eq!(resultado.len(), total);
    assert!(resultado.iter().all(|r| r["estado"] == "generada"), "{resultado:?}");
    assert_eq!(chats(&http).len(), total, "una petición por combinación");
    app.assert_database_count("explicaciones", total as u64).await;

    let lista = app.get("/api/explicaciones").acting_as(&planeacion).await;
    lista.assert_ok();
    let lista = lista.json();
    assert_eq!(lista["pendientes"], 0);
    let e = &lista["explicaciones"][0];
    for campo in [
        "id", "clave", "amenaza", "nivel", "medida", "estado", "texto_de", "motivo_plantilla", "plantilla", "ejemplo",
        "marcadores", "modelo", "ms", "creada_en", "aprobada_en",
    ] {
        assert!(e.get(campo).is_some(), "falta «{campo}»");
    }
    assert_eq!(e["estado"], "borrador");
    assert_eq!(e["texto_de"], "ia");
    assert_eq!(e["modelo"], "modelo-de-prueba");
    assert!(e["plantilla"]["resumen"].as_str().unwrap().contains("{puntaje}"));
    let ejemplo = e["ejemplo"]["resumen"].as_str().unwrap();
    assert!(!ejemplo.contains('{') && !ejemplo.contains('}'), "{ejemplo}");
    let acciones = e["ejemplo"]["acciones"].as_array().unwrap();
    assert_eq!(acciones.len(), 2);
    for a in acciones {
        assert!(a["texto"].is_string() && a["fuente"].is_string() && a["url"].is_string());
    }
    let nombres: Vec<&str> = e["marcadores"].as_array().unwrap().iter().map(|m| m["nombre"].as_str().unwrap()).collect();
    assert_eq!(nombres, ["{nivel}", "{puntaje}", "{medida}", "{barrio}", "{zona}"]);

    let otra = generar(&app, &planeacion, json!({})).await;
    otra.assert_ok();
    assert!(otra.json()["resultado"].as_array().unwrap().is_empty(), "nada que generar si todas tienen borrador");
    assert_eq!(chats(&http).len(), total);
    Ok(())
}

// ------------------------------------------------------------------ qué sale al modelo (S3, prueba 1)

#[laravel::test(app = con_ia)]
async fn al_modelo_sale_solo_lo_que_permite_s3(app: Application) -> laravel::Result<()> {
    let planeacion = usuario(Rol::Planeacion).await?;
    let http = servidor_valido();
    encender(&app, &planeacion, true).await;
    generar(&app, &planeacion, json!({})).await.assert_ok();

    let datos = app.get("/api/panel").acting_as(&planeacion).await.json();
    let inm = datos["inm"].as_array().unwrap();
    let zonas: Vec<&String> = datos["zonas"].as_object().unwrap().keys().collect();
    let enviados = chats(&http);
    assert!(!enviados.is_empty());
    for request in &enviados {
        let cuerpo = request.data();
        assert!(cuerpo.get("tools").is_none(), "sin herramientas");
        assert_eq!(cuerpo["response_format"]["type"], "json_schema");
        assert_eq!(cuerpo["response_format"]["json_schema"]["strict"], true);
        let pedido = pedido_de(request);
        let mut claves: Vec<&str> = pedido.as_object().unwrap().keys().map(String::as_str).collect();
        claves.sort_unstable();
        assert_eq!(claves, ["amenaza", "guias", "marcadores", "medida", "nivel"]);
        let amenaza = pedido["amenaza"]["clave"].as_str().unwrap();
        for g in pedido["guias"].as_array().unwrap() {
            assert!(guias::para(amenaza).iter().any(|v| v.id == g["id"].as_str().unwrap()));
        }

        // Los dígitos del esquema (`maxItems`) son instrucciones; en los mensajes no hay ninguno.
        // Los textos de las guías revisadas salen tal cual (S3) y se quitan antes de buscar.
        let mut sin_guias = pedido.clone();
        sin_guias["guias"] = json!(pedido["guias"].as_array().unwrap().iter().map(|g| &g["id"]).collect::<Vec<_>>());
        let enviado = format!("{} {sin_guias}", cuerpo["messages"][0]["content"]);
        assert_eq!(cuerpo["messages"].as_array().unwrap().len(), 2);
        assert!(!enviado.chars().any(|c| c.is_ascii_digit()), "ningún dígito fuera de las instrucciones: {enviado}");
        for z in &zonas {
            assert!(!enviado.contains(z.as_str()), "sale la zona {z}");
        }
        for i in inm {
            assert!(!enviado.contains(i["id"].as_str().unwrap()), "sale un código de inmueble");
            let dir = i["dir"].as_str().unwrap();
            assert!(dir.is_empty() || !enviado.contains(dir), "sale una dirección");
        }
        for prohibido in ["telefono", "teléfono", "celular", "HOG-", "hogar", "direccion"] {
            assert!(!enviado.to_lowercase().contains(&prohibido.to_lowercase()), "sale «{prohibido}»");
        }
    }
    Ok(())
}

// ------------------------------------------------------------------ verificación y plantilla (S5, S6, prueba 2)

#[test]
fn cada_texto_invalido_se_descarta_con_su_motivo_fijo() {
    let id = guias::para("inundacion")[0].id.clone();
    let casos = [
        ("Tu {direccion} está en riesgo.", explicaciones::MARCADOR),
        ("Tu riesgo es {nivel.", explicaciones::LLAVE),
        ("Tu riesgo es nivel} alto.", explicaciones::LLAVE),
        ("Tu puntaje es 72.", explicaciones::CIFRA),
        (&format!("Sigue la guía {id}."), explicaciones::ID_GUIA),
        ("En diciembre empieza la obra.", explicaciones::PLAZO),
        ("La obra empieza la próxima semana.", explicaciones::PLAZO),
    ];
    for (resumen, motivo) in casos {
        assert_eq!(explicaciones::verificar(&texto(resumen), "inundacion"), Err(motivo), "{resumen}");
    }
    assert_eq!(explicaciones::verificar(&texto("Tu riesgo es {nivel}, con puntaje {puntaje}."), "inundacion"), Ok(()));

    let mut ajena = texto("Tu riesgo es {nivel}.");
    ajena.guias = vec![guias::para("deslizamiento").iter().find(|g| g.amenaza == "deslizamiento").unwrap().id.clone()];
    assert_eq!(explicaciones::verificar(&ajena, "inundacion"), Err(explicaciones::GUIA));
    ajena.guias = vec!["guia-inventada".to_owned()];
    assert_eq!(explicaciones::verificar(&ajena, "inundacion"), Err(explicaciones::GUIA));
    let mut larga = texto(&"palabra ".repeat(61));
    assert_eq!(explicaciones::verificar(&larga, "inundacion"), Err(explicaciones::LARGO));
    larga = texto("Tu riesgo es {nivel}.");
    larga.por_que = vec!["Una.".to_owned(), "Otra.".to_owned(), "Esta.".to_owned(), "Aquella.".to_owned()];
    assert_eq!(explicaciones::verificar(&larga, "inundacion"), Err(explicaciones::LARGO));
}

#[laravel::test(app = con_ia)]
async fn una_respuesta_invalida_se_reintenta_una_vez_y_cae_a_la_plantilla(app: Application) -> laravel::Result<()> {
    let planeacion = usuario(Rol::Planeacion).await?;
    encender(&app, &planeacion, true).await;
    let config = laravel::config().section::<Ia>().clone();
    let combinacion = combinaciones().await?.remove(0);
    let malos: [fn(&Value) -> Value; 5] = [
        |p| json!({ "resumen": "Tu {direccion} está en riesgo.", "por_que": ["Hay amenaza."], "guias": [p["guias"][0]["id"]] }),
        |p| json!({ "resumen": "Tu riesgo es {nivel.", "por_que": ["Hay amenaza."], "guias": [p["guias"][0]["id"]] }),
        |p| json!({ "resumen": "Tu puntaje es 72.", "por_que": ["Hay amenaza."], "guias": [p["guias"][0]["id"]] }),
        |p| json!({ "resumen": format!("Sigue {}.", p["guias"][0]["id"].as_str().unwrap()), "por_que": ["Hay amenaza."], "guias": [] }),
        |p| json!({ "resumen": "En diciembre empieza.", "por_que": ["Hay amenaza."], "guias": [p["guias"][0]["id"]] }),
    ];
    for malo in malos {
        let http = client::fake()
            .with(URL_CHAT, move |request: &client::Request| respuesta(&malo(&pedido_de(request)).to_string()))
            .prevent_stray_requests();
        let redacciones = explicaciones::generar(&config, std::slice::from_ref(&combinacion), explicaciones::PRESUPUESTO).await;
        let r = redacciones[0].as_ref().expect("no queda pendiente");
        assert_eq!(r.texto_de, "plantilla");
        assert_eq!(r.motivo, Some(explicaciones::NO_PASO));
        assert_eq!(r.texto, explicaciones::plantilla(&combinacion));
        assert_eq!(chats(&http).len(), 2, "un reintento");
        assert_eq!(chats(&http)[1].data()["messages"].as_array().unwrap().len(), 4);
    }
    Ok(())
}

#[laravel::test]
async fn la_plantilla_pasa_la_verificacion_en_cada_combinacion_del_ejemplo(_app: Application) -> laravel::Result<()> {
    for c in combinaciones().await? {
        let t = explicaciones::plantilla(&c);
        assert_eq!(explicaciones::verificar(&t, &c.amenaza), Ok(()), "{}: {t:?}", c.clave());
        assert!(!t.guias.is_empty(), "{}", c.clave());
    }
    Ok(())
}

// ------------------------------------------------------------------ lote (S7)

#[laravel::test(app = con_ia)]
async fn un_fallo_en_una_combinacion_no_detiene_el_lote(app: Application) -> laravel::Result<()> {
    let planeacion = usuario(Rol::Planeacion).await?;
    let http = client::fake()
        .with(
            URL_CHAT,
            client::sequence()
                .push(500)
                .when_empty(|request: &client::Request| respuesta(&valida(&pedido_de(request)).to_string())),
        )
        .prevent_stray_requests();
    encender(&app, &planeacion, true).await;
    let total = combinaciones().await?.len();
    assert!(total > 1);

    let cuerpo = generar(&app, &planeacion, json!({})).await.json();
    let estados: Vec<&str> = cuerpo["resultado"].as_array().unwrap().iter().map(|r| r["estado"].as_str().unwrap()).collect();
    assert_eq!(estados[0], "plantilla");
    assert!(estados[1..].iter().all(|e| *e == "generada"), "{estados:?}");
    assert_eq!(chats(&http).len(), total);
    assert_eq!(cuerpo["pendientes"], 0);
    let primera = cuerpo["explicaciones"].as_array().unwrap().iter().find(|e| e["texto_de"] == "plantilla").unwrap();
    assert_eq!(primera["motivo_plantilla"], explicaciones::SIN_SERVIDOR);
    Ok(())
}

#[laravel::test(app = con_ia)]
async fn sin_presupuesto_las_que_faltan_quedan_pendientes(app: Application) -> laravel::Result<()> {
    let planeacion = usuario(Rol::Planeacion).await?;
    let http = servidor_valido();
    encender(&app, &planeacion, true).await;
    let config = laravel::config().section::<Ia>().clone();
    let todas = combinaciones().await?;

    let redacciones = explicaciones::generar(&config, &todas, Duration::ZERO).await;
    assert_eq!(redacciones.len(), todas.len());
    assert!(redacciones.iter().all(Option::is_none), "todas pendientes");
    http.assert_nothing_sent();
    assert_eq!(explicaciones::PRESUPUESTO, Duration::from_secs(90));
    Ok(())
}

// ------------------------------------------------------------------ estados (S8)

#[laravel::test(app = con_ia)]
async fn regenerar_no_toca_la_aprobada_y_aprobar_otra_retira_la_anterior(app: Application) -> laravel::Result<()> {
    let planeacion = usuario(Rol::Planeacion).await?;
    let _http = servidor_valido();
    encender(&app, &planeacion, true).await;
    let cuerpo = generar(&app, &planeacion, json!({})).await.json();
    let primera = &cuerpo["explicaciones"][0];
    let (id, clave) = (primera["id"].as_u64().unwrap(), primera["clave"].as_str().unwrap().to_owned());

    let aprobada = app.post(format!("/api/explicaciones/{id}/aprobar")).acting_as(&planeacion).json(json!({})).await;
    aprobada.assert_ok();
    assert_eq!(aprobada.json()["estado"], "aprobada");
    assert!(aprobada.json()["aprobada_en"].is_string());

    let otra = generar(&app, &planeacion, json!({ "claves": [clave] })).await;
    otra.assert_ok();
    assert_eq!(otra.json()["resultado"][0]["estado"], "generada");
    assert_eq!(Explicacion::find_or_fail(id).await?.estado, EstadoExplicacion::Aprobada);
    let nueva = Explicacion::query()
        .filter(Explicacion::clave.eq(clave.clone()) & Explicacion::estado.eq(EstadoExplicacion::Borrador))
        .first()
        .await?
        .unwrap();

    encender(&app, &planeacion, false).await;
    app.post(format!("/api/explicaciones/{}/aprobar", nueva.id)).acting_as(&planeacion).json(json!({})).await.assert_ok();
    assert_eq!(Explicacion::find_or_fail(id).await?.estado, EstadoExplicacion::Retirada);
    assert_eq!(Explicacion::find_or_fail(nueva.id).await?.estado, EstadoExplicacion::Aprobada);

    let de_nuevo = app.post(format!("/api/explicaciones/{id}/aprobar")).acting_as(&planeacion).json(json!({})).await;
    de_nuevo.assert_status(422);
    Ok(())
}

// ------------------------------------------------------------------ roles e interruptor (prueba 4, S7)

#[laravel::test(app = con_ia)]
async fn campo_publico_y_sin_sesion_reciben_403_en_las_tres_rutas(app: Application) -> laravel::Result<()> {
    let planeacion = usuario(Rol::Planeacion).await?;
    let http = servidor_valido();
    encender(&app, &planeacion, true).await;
    let id = generar(&app, &planeacion, json!({})).await.json()["explicaciones"][0]["id"].as_u64().unwrap();
    let enviados = chats(&http).len();

    for rol in [Some(Rol::Campo), Some(Rol::Publico), None] {
        let user = match rol {
            Some(r) => Some(usuario(r).await?),
            None => None,
        };
        let pedidos = [
            app.post("/api/explicaciones/generar").json(json!({})),
            app.get("/api/explicaciones"),
            app.post(format!("/api/explicaciones/{id}/aprobar")).json(json!({})),
        ];
        for pedido in pedidos {
            let pedido = match &user {
                Some(u) => pedido.acting_as(u),
                None => pedido,
            };
            pedido.await.assert_forbidden();
        }
    }
    assert_eq!(Explicacion::find_or_fail(id).await?.estado, EstadoExplicacion::Borrador);
    assert_eq!(chats(&http).len(), enviados);
    Ok(())
}

#[laravel::test(app = con_ia)]
async fn generar_con_la_ia_apagada_da_422(app: Application) -> laravel::Result<()> {
    let planeacion = usuario(Rol::Planeacion).await?;
    let http = client::fake().prevent_stray_requests();

    let response = generar(&app, &planeacion, json!({})).await;
    response.assert_status(422);
    assert_eq!(response.json()["errors"]["ia"][0], explicaciones::APAGADA);
    http.assert_nothing_sent();
    app.assert_database_count("explicaciones", 0).await;
    Ok(())
}

#[laravel::test]
async fn generar_sin_ia_configurada_da_422(app: Application) -> laravel::Result<()> {
    let planeacion = usuario(Rol::Planeacion).await?;
    let http = client::fake().prevent_stray_requests();

    let response = generar(&app, &planeacion, json!({})).await;
    response.assert_status(422);
    assert!(response.json()["errors"]["ia"][0].as_str().unwrap().contains("QVAC_URL"));
    http.assert_nothing_sent();
    Ok(())
}

#[laravel::test]
async fn la_medida_de_la_clave_es_la_que_ve_la_familia(app: Application) -> laravel::Result<()> {
    let planeacion = usuario(Rol::Planeacion).await?;
    let inm = app.get("/api/panel").acting_as(&planeacion).await.json()["inm"].as_array().unwrap().clone();
    let actual = laravel::resolve::<Panel>().await?.actual();
    let motor = actual.motor().unwrap();
    let todas = explicaciones::combinaciones(motor);
    assert_eq!(todas.len(), COMBINACIONES_DEL_EJEMPLO);

    let mut distintas = 0;
    for i in inm.iter().filter(|i| i["me"].is_string()) {
        let (z, me) = (i["z"].as_str().unwrap(), i["me"].as_str().unwrap());
        let c = explicaciones::de_vivienda(motor, z, i["n"].as_str().unwrap(), me).unwrap();
        assert_eq!(c.medida, me, "{}", c.clave());
        assert!(todas.contains(&c), "{}", c.clave());
        if motor.plan.zonas.iter().find(|p| p.zona == z).unwrap().medida != me {
            distintas += 1;
        }
    }
    assert!(distintas > 0, "el ejemplo tiene viviendas con otra medida que la de su zona");
    Ok(())
}

#[laravel::test(app = con_ia)]
async fn de_a_tres_el_orden_del_resultado_se_mantiene_y_un_fallo_no_detiene_el_lote(app: Application) -> laravel::Result<()> {
    let planeacion = usuario(Rol::Planeacion).await?;
    encender(&app, &planeacion, true).await;
    let config = laravel::config().section::<Ia>().clone();
    let todas = combinaciones().await?;
    let falla = todas[1].clone();
    let clave = falla.clave();
    let http = client::fake()
        .with(URL_CHAT, move |request: &client::Request| {
            let p = pedido_de(request);
            let k = format!("{}|{}|{}", p["amenaza"]["clave"].as_str().unwrap(), p["nivel"]["clave"].as_str().unwrap(), p["medida"]["clave"].as_str().unwrap());
            if k == clave {
                client::response().status(500)
            } else {
                client::response().body(respuesta(&valida(&p).to_string()).to_string())
            }
        })
        .prevent_stray_requests();

    let redacciones = explicaciones::generar(&config, &todas, explicaciones::PRESUPUESTO).await;
    assert_eq!(redacciones.len(), todas.len());
    for (k, (c, r)) in todas.iter().zip(&redacciones).enumerate() {
        let r = r.as_ref().unwrap();
        assert_eq!(r.texto_de, if k == 1 { "plantilla" } else { "ia" }, "{}", c.clave());
        if r.texto_de == "ia" {
            let primera = r.texto.guias[0].as_str();
            assert!(c.guias().iter().any(|g| g.id == primera), "la redacción de {} es la suya", c.clave());
        }
    }
    assert_eq!(chats(&http).len(), todas.len());
    assert_eq!(explicaciones::A_LA_VEZ, 3);
    Ok(())
}

// ------------------------------------------------------------------ cifras en palabras e ids sin revisar (ia-biblioteca T1, S6)

const EN_PALABRAS: [&str; 5] = [
    "Los críticos pasan de ochenta y ocho a setenta y cuatro.",
    "El plan protege a doscientas familias.",
    "Son ochenta y cinco viviendas.",
    "En dos semanas empieza la obra.",
    "La obra se hace en cuarenta días.",
];

#[test]
fn las_cifras_en_palabras_se_rechazan_y_los_articulos_y_ordinales_pasan() {
    for frase in EN_PALABRAS.iter().chain(&["VEINTIDÓS familias.", "Mil casas."]) {
        assert_eq!(explicaciones::verificar(&texto(frase), "inundacion"), Err("cifra en palabras"), "{frase}");
        let mut t = texto("Tu riesgo es {nivel}.");
        t.por_que = vec![(*frase).to_owned()];
        assert_eq!(explicaciones::verificar(&t, "inundacion"), Err("cifra en palabras"), "por_que: {frase}");
    }
    for frase in ["Un plan para una zona: primero la obra y luego la segunda visita.", "Uno de los barrios tiene una obra."] {
        assert_eq!(explicaciones::verificar(&texto(frase), "inundacion"), Ok(()), "{frase}");
    }
}

#[test]
fn un_id_de_guia_sin_revisar_dentro_del_texto_se_rechaza() {
    let sin_revisar = serde_json::from_str::<Value>(include_str!("../data/guias.json")).unwrap()["guias"]
        .as_array()
        .unwrap()
        .iter()
        .find(|g| g["revisado_por"].is_null())
        .map(|g| g["id"].as_str().unwrap().to_owned())
        .unwrap();
    assert_eq!(explicaciones::verificar(&texto(&format!("Lee {sin_revisar}.")), "inundacion"), Err(explicaciones::ID_GUIA));
}
